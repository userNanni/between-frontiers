//! EP1 (switch `ai_economic_pressure`): each quarter a country without a player raises its
//! tariff on a partner it is hostile to and depends little on, in steps; embargoes only at war
//! or in a crisis; never against a supplier without a substitute.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use bf_sim::pressure::{Move, dependence, moves, without_substitute};
use laplace_schelling::Date;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn data(rules: &str) -> GameData {
    GameData::load_with(&root(), rules).unwrap_or_else(|e| panic!("{e}"))
}

fn session(d: &GameData) -> Session {
    Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    )
}

fn tag(w: &GameWorld, i: u16) -> String {
    w.countries
        .iter()
        .nth(usize::from(i))
        .unwrap()
        .1
        .tag
        .clone()
}

#[test]
fn off_there_is_no_system() {
    assert!(data("").rules().pressure.is_none());
    assert!(data("ai_economic_pressure").rules().pressure.is_some());
}

/// After a year of trade: the moves go one step, only against partners the country depends
/// little on and that have a substitute; a crisis opens an embargo.
#[test]
fn the_tariff_goes_by_steps_and_the_embargo_waits_for_a_crisis() {
    let d = data("ai_economic_pressure,trade_by_pair");
    let setup = d.rules().pressure.unwrap();
    let mut s = session(&d);
    s.sim.run_until(Date::new(1926, 1, 2));
    let mut w = s.world().clone();
    let rel = bf_sim::relations::measure(
        &setup.relations,
        &setup.cat,
        &w,
        setup.table.as_deref(),
        1926,
    );
    let m = moves(&setup.rules, &w, &rel);
    let first = setup.rules.steps[0].1 as i16;
    let (mut tariffs, mut ups) = (0, 0);
    for x in &m {
        match x {
            Move::Tariff(a, b, v) => {
                tariffs += 1;
                let now = w.tariffs.countries.get(usize::from(*a)).map_or(0, |t| {
                    t.partners
                        .iter()
                        .find(|(k, _)| k == b)
                        .map_or(0, |(_, p)| *p)
                });
                // Up: only against a partner it depends little on, with a substitute, and from
                // the rule a single step. Down (its own surcharge undone) may be for either.
                if v.unwrap_or(0) > now {
                    ups += 1;
                    assert!(
                        dependence(&w, usize::from(*a), usize::from(*b))
                            <= setup.rules.dependence_max
                    );
                    assert!(!without_substitute(
                        &w,
                        usize::from(*a),
                        usize::from(*b),
                        setup.rules.substitute_min
                    ));
                    if now == 0 {
                        assert_eq!(*v, Some(first));
                    }
                }
            }
            Move::Embargo(..) => panic!("an embargo without war or crisis: {x:?}"),
        }
    }
    println!("{tariffs} tariff moves in January 1926, {ups} up");
    assert!(ups > 0);
    // A crisis between a pressed pair: the embargo follows.
    let Some(Move::Tariff(a, b, _)) = m
        .iter()
        .find(|x| matches!(x, Move::Tariff(_, _, Some(v)) if *v > 0))
        .cloned()
    else {
        unreachable!()
    };
    w.war.conflicts.crises = vec![bf_sim::war::crisis::Crisis {
        id: 0,
        by: a,
        target: b,
        demand: bf_sim::treaty::Proposal {
            side_a: vec![tag(&w, a)],
            side_b: vec![tag(&w, b)],
            clauses: Vec::new(),
            term_years: None,
            notice_years: 0,
        },
        weeks_left: 2,
        stage: bf_sim::war::crisis::Stage::Waiting,
        casus_belli: false,
    }];
    let m = moves(&setup.rules, &w, &rel);
    println!(
        "with a crisis {} -> {}: {:?}",
        tag(&w, a),
        tag(&w, b),
        m.iter()
            .filter(|x| matches!(x, Move::Embargo(..)))
            .collect::<Vec<_>>()
    );
    assert!(m.contains(&Move::Embargo(a, b, true)));
}

/// A century with the switch: the surcharges and embargoes in force by decade, the largest
/// ones, and the world's trade against the run without it. `BF_AI_RULES` adds rules.
#[test]
#[ignore]
fn a_century_of_pressure() {
    let extra = std::env::var("BF_AI_RULES").unwrap_or_default();
    let years: i32 = std::env::var("BF_YEARS")
        .ok()
        .and_then(|y| y.parse().ok())
        .unwrap_or(100);
    let run = |on: bool| {
        let rules = if on {
            format!("ai_economic_pressure{extra}")
        } else {
            extra.trim_start_matches(',').to_string()
        };
        println!("rules: {rules}");
        let d = data(&rules);
        let mut s = session(&d);
        let mut out = Vec::new();
        for y in (1930..=1925 + years).step_by(10) {
            s.sim.run_until(Date::new(y, 1, 15));
            let w = s.world();
            let trade: f64 = w
                .econ
                .trade
                .last_year
                .iter()
                .map(|v| v.to_f64_lossy())
                .sum();
            let gdp: f64 = w
                .econ
                .markets
                .iter()
                .map(|m| m.gdp_last_year.to_f64_lossy())
                .sum();
            let mut pairs: Vec<(i16, String)> = Vec::new();
            for (a, t) in w.tariffs.countries.iter().enumerate() {
                for &(b, p) in &t.partners {
                    if p > 0 {
                        pairs.push((p, format!("{}>{}", tag(w, a as u16), tag(w, b))));
                    }
                }
            }
            pairs.sort();
            pairs.reverse();
            let top: Vec<String> = pairs
                .iter()
                .take(8)
                .map(|(p, s)| format!("{s} {p}"))
                .collect();
            println!(
                "{y}: {} surcharges, {} embargoes, trade/GDP {:.4}; {:?}",
                pairs.len(),
                w.tariffs.embargoes.len(),
                trade / gdp.max(1.0),
                top
            );
            out.push(trade / gdp.max(1.0));
        }
        out
    };
    let off = run(false);
    let on = run(true);
    for (i, (a, b)) in off.iter().zip(&on).enumerate() {
        println!("{}: trade/GDP off {a:.4} on {b:.4}", 1930 + 10 * i);
    }
}
