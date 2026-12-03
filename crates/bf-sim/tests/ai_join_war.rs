//! FN11 (switch `ai_join_war`, with `war`): a country without a player, at no war, enters a war
//! under way on the winning side when the losing side holds its stake, by IA4's account with the
//! stake's gain and IA13's thresholds.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use bf_sim::treaty::Proposal;
use laplace_schelling::Date;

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
    assert!(data(BASE).rules().ai_join.is_none());
    assert!(
        data(&format!("{BASE},ai_join_war"))
            .rules()
            .ai_join
            .is_some()
    );
}

/// A war of the Soviet Union on Poland, opened in January 1925 without calls. Lithuania, which
/// claims Vilna (Wilno), weighs it: the Soviet side is the stronger. With the switch it enters on
/// the Soviet side within three months; off, it stays out. Every entry is printed.
#[test]
fn lithuania_enters_against_poland() {
    let run = |rules: &str| -> Vec<String> {
        let d = data(rules);
        let mut w = d.new_world();
        let (sov, pol) = (index(&w, "SOV"), index(&w, "POL"));
        bf_sim::war::crisis::open_war(
            &mut w,
            vec![sov],
            vec![pol],
            u32::MAX,
            Proposal {
                side_a: vec!["SOV".into()],
                side_b: vec!["POL".into()],
                clauses: Vec::new(),
                term_years: None,
                notice_years: 0,
            },
            Date::new(1925, 1, 1),
            false,
        );
        let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
        s.sim.run_until(Date::new(1925, 4, 2));
        let w = s.world();
        let tag = |c: &u16| {
            w.countries
                .iter()
                .nth(usize::from(*c))
                .unwrap()
                .1
                .tag
                .clone()
        };
        let war = w
            .war
            .conflicts
            .wars
            .iter()
            .find(|x| x.side_b.contains(&pol));
        let sides = war.map_or((Vec::new(), Vec::new()), |x| {
            (
                x.side_a.iter().map(tag).collect::<Vec<_>>(),
                x.side_b.iter().map(tag).collect::<Vec<_>>(),
            )
        });
        println!(
            "{rules}: Soviet side {:?}, Polish side {:?}",
            sides.0, sides.1
        );
        sides.0
    };
    let off = run(BASE);
    let on = run(&format!("{BASE},ai_join_war"));
    assert!(!off.contains(&"LTU".to_string()));
    assert!(
        on.contains(&"LTU".to_string()),
        "Lithuania enters for Vilna"
    );
}

/// The account, read directly in February 1925: Lithuania's entry, its stake, ratio and cost.
#[test]
fn the_account() {
    let d = data(&format!("{BASE},ai_join_war"));
    let setup = d.rules().ai_join.unwrap();
    // A month first, for the forces' orders the cost reads.
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.sim.run_until(Date::new(1925, 2, 1));
    let mut w = s.world().clone();
    let (sov, pol, lit) = (index(&w, "SOV"), index(&w, "POL"), index(&w, "LTU"));
    bf_sim::war::crisis::open_war(
        &mut w,
        vec![sov],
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
    let rel = bf_sim::relations::measure(
        &setup.relations,
        &setup.cat,
        &w,
        setup.table.as_deref(),
        1925,
    );
    let entries = bf_sim::war::join::entries(&setup, &rel, &w, 1925);
    for e in &entries {
        println!("{e:?}");
    }
    let e = entries.iter().find(|e| e.party == lit).expect("Lithuania");
    assert_eq!(e.against, pol);
    assert!(e.ratio >= setup.rules.power_ratio);
    assert!(u64::from(e.stake) * u64::from(setup.rules.value_weight) / 1000 >= u64::from(e.cost));
}

/// The conference, 1925 to `BF_YEARS` (25) later, with IA13 and the 1925 forces (`BF_AI_RULES`
/// replaces them), with and without the switch: each war when first seen, and its sides as they
/// grow.
#[test]
#[ignore = "long: two runs of 25 years, run in the slot"]
fn wars_with_entries() {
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
            rules += ",ai_join_war";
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
        let mut seen: std::collections::BTreeMap<u32, (usize, usize)> = Default::default();
        let mut day = Date::new(1925, 1, 1).to_days();
        let end = Date::new(1925 + years, 1, 1);
        while Date::from_days(day) < end {
            day += 7;
            let date = Date::from_days(day);
            s.sim.run_until(date);
            let w = s.world();
            let tag = |c: &u16| {
                w.countries
                    .iter()
                    .nth(usize::from(*c))
                    .unwrap()
                    .1
                    .tag
                    .clone()
            };
            for war in &w.war.conflicts.wars {
                let n = (war.side_a.len(), war.side_b.len());
                if seen.get(&war.id) != Some(&n) {
                    seen.insert(war.id, n);
                    println!(
                        "  {}-{:02} war {}: {:?} against {:?}",
                        date.year,
                        date.month,
                        war.id,
                        war.side_a.iter().map(tag).collect::<Vec<_>>(),
                        war.side_b.iter().map(tag).collect::<Vec<_>>()
                    );
                }
            }
        }
    }
}
