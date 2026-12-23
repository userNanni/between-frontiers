//! FN13 (switch `ai_fronts`, with `war`): an army without a player weighs a segment into a
//! state it claims as an objective and puts a reserve on the segments of its most threatening
//! enemy.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use bf_sim::treaty::Proposal;
use bf_sim::war::fronts::{AiFrontRules, ai_weights};
use laplace_schelling::{Date, Fixed};

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

const BASE: &str = "war,crisis,forces";

#[test]
fn off_there_is_no_setup() {
    let f = |r: &str| data(r).rules().fight.and_then(|f| f.ai_fronts.clone());
    assert!(f(BASE).is_none());
    let on = f(&format!("{BASE},ai_fronts")).unwrap();
    let d = data(BASE);
    let pomorze = d.border_rules.state_ids["POL-POMORZE"];
    let ger = d
        .countries
        .countries
        .iter()
        .position(|c| c.tag == "GER")
        .unwrap() as u16;
    let mut w = d.new_world();
    assert!(on.claims(&w, ger, pomorze, 1925));
    assert!(
        !on.claims(&w, ger, pomorze, 1935),
        "the Corridor's claim ends in 1934"
    );
    // `claim_land`: with the state in other hands than the claim's holder's, no objective.
    let land = f(&format!("{BASE},ai_fronts,claim_land")).unwrap();
    assert!(land.claims(&w, ger, pomorze, 1925));
    let sov = index(&w, "SOV");
    for r in w.econ.regions.iter_mut().filter(|r| r.state == pomorze) {
        r.market = sov;
    }
    assert!(!land.claims(&w, ger, pomorze, 1925));
    assert!(on.claims(&w, ger, pomorze, 1925));
}

/// Four segments, the second into the objective, the last two against the strongest enemy:
/// objective 2,000 and a reserve of 200 per mille.
#[test]
fn the_weights() {
    let r = AiFrontRules {
        objective_weight: 2000,
        reserve_share: 200,
    };
    let w = ai_weights(
        &r,
        &[false, true, false, false],
        &[
            Fixed::from_int(1),
            Fixed::from_int(1),
            Fixed::from_int(3),
            Fixed::from_int(3),
        ],
    );
    let sum: Fixed = w.iter().copied().sum();
    println!("weights {w:?}, sum {sum}");
    assert!((sum - Fixed::from_int(4)).abs() < Fixed::from_ratio(1, 1000));
    // The line: 0.8 × 4 × (1, 2, 1, 1) / 5; the reserve 0.8 split on the last two.
    let want = [0.64, 1.28, 1.04, 1.04];
    for (x, y) in w.iter().zip(want) {
        assert!((x.to_f64_lossy() - y).abs() < 0.001, "{x} against {y}");
    }
    // No objective and no reserve: even.
    let even = ai_weights(
        &AiFrontRules {
            objective_weight: 1000,
            reserve_share: 0,
        },
        &[false, true],
        &[Fixed::ONE, Fixed::from_int(2)],
    );
    assert_eq!(even, vec![Fixed::ONE, Fixed::ONE]);
}

/// A German war on Poland opened in January 1925: after two weeks, the German power on the
/// segments into Pomorze (the Corridor, claimed) over all the German power on the line, with and
/// without the switch.
#[test]
fn germany_aims_at_the_corridor() {
    let run = |rules: &str| -> f64 {
        let d = data(rules);
        let mut w = d.new_world();
        let (ger, pol) = (index(&w, "GER"), index(&w, "POL"));
        bf_sim::war::crisis::open_war(
            &mut w,
            vec![ger],
            vec![pol],
            u32::MAX,
            Proposal {
                side_a: Vec::new(),
                side_b: Vec::new(),
                clauses: Vec::new(),
                term_years: None,
                notice_years: 0,
            },
            Date::new(1925, 1, 1),
            false,
        );
        let pomorze = d.border_rules.state_ids["POL-POMORZE"];
        let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
        s.sim.run_until(Date::new(1925, 1, 15));
        let w = s.world();
        let (mut on, mut all) = (0.0, 0.0);
        for seg in &w.war.fighting.last_week {
            let (side, into) = if seg.a == ger {
                (0, seg.into)
            } else if seg.b == ger {
                (1, seg.from)
            } else {
                continue;
            };
            let p = seg.outcome.power[side].to_f64_lossy();
            all += p;
            if w.econ.regions[into as usize].state == pomorze {
                on += p;
            }
        }
        let share = if all > 0.0 { on / all } else { 0.0 };
        println!(
            "{rules}: German power into Pomorze {on:.1} of {all:.1} ({:.1} %)",
            share * 100.0
        );
        share
    };
    let off = run(BASE);
    let on = run(&format!("{BASE},ai_fronts"));
    assert!(off > 0.0, "the line touches Pomorze");
    assert!(on > off, "on, Germany weighs its objective");
}

/// The conference, 1925 to `BF_YEARS` (25) later, with IA13 and the 1925 forces (`BF_AI_RULES`
/// replaces them), with and without the switch: each month, every war and the regions each side
/// holds of the other.
#[test]
#[ignore = "long: two runs of 25 years, run in the slot"]
fn wars_with_ai_fronts() {
    let years: i32 = std::env::var("BF_YEARS")
        .ok()
        .and_then(|y| y.parse().ok())
        .unwrap_or(25);
    let extra = std::env::var("BF_AI_RULES").unwrap_or_else(|_| {
        "negotiation,ai_peace,ai_crisis,forces_1925_quality,forces_1925_standard".into()
    });
    for on in [false, true] {
        let mut rules = format!("{BASE},{extra}");
        if on {
            rules += ",ai_fronts";
        }
        println!("== rules: {rules}");
        let d = data(&rules);
        let mut s = Session::new(
            d.new_world(),
            1925,
            Date::new(1925, 1, 1),
            2,
            Some(d.rules()),
        );
        for m in 0..years * 12 {
            let (y, mo) = (1925 + m / 12, (m % 12 + 1) as u8);
            s.sim.run_until(Date::new(y, mo, 1));
            let w = s.world();
            let tag = |c: u16| {
                w.countries
                    .iter()
                    .nth(usize::from(c))
                    .unwrap()
                    .1
                    .tag
                    .clone()
            };
            for war in &w.war.conflicts.wars {
                let held = |by: &[u16], of: &[u16]| {
                    w.war
                        .fighting
                        .control
                        .iter()
                        .filter(|(r, occ)| {
                            by.contains(occ) && of.contains(&w.econ.regions[*r as usize].market)
                        })
                        .count()
                };
                println!(
                    "  {y}-{mo:02} war {}: {:?} hold {} regions of {:?}, which hold {} of theirs",
                    war.id,
                    war.side_a.iter().map(|c| tag(*c)).collect::<Vec<_>>(),
                    held(&war.side_a, &war.side_b),
                    war.side_b.iter().map(|c| tag(*c)).collect::<Vec<_>>(),
                    held(&war.side_b, &war.side_a)
                );
            }
        }
    }
}
