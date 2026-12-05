//! 2a, the first peace waits (switch `peace_ask_wait`, off; docs/war.pt-BR.md, "O fim da
//! guerra"): a country entering a war waits `ask_weeks` before its first proposal of peace.
//! Without it, the side declared on far below a third of the enemy's combat power (IA14) asks
//! in its first week, and the wars of the full profile ended in 7 to 21 days
//! (docs/calibration-war.pt-BR.md).

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::Session;
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use laplace_schelling::{Date, Fixed};

/// Belgium's proposals of peace to France by `until`, at war since 1 January 1925.
fn asked(wait: bool, until: Date) -> usize {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let rules = if wait {
        "war,crisis,forces,negotiation,ai_peace,peace_ask_wait"
    } else {
        "war,crisis,forces,negotiation,ai_peace"
    };
    let d = GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    let mut w = d.new_world();
    let idx = |t: &str| w.countries.iter().position(|(_, c)| c.tag == t).unwrap() as u16;
    let (fra, bel) = (idx("FRA"), idx("BEL"));
    w.war.conflicts.wars.push(bf_sim::war::WarOn {
        id: 0,
        side_a: vec![fra],
        side_b: vec![bel],
        crisis: u32::MAX,
        demand: Proposal {
            side_a: vec!["FRA".into()],
            side_b: vec!["BEL".into()],
            clauses: vec![Clause {
                kind: ClauseKind::Payment {
                    amount: Fixed::from_int(100_000_000),
                },
                giver: Side::Junior,
                receiver: Side::Senior,
                until: None,
                note: None,
            }],
            term_years: None,
            notice_years: 0,
        },
        since: (1925, 1, 1),
    });
    let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
    s.sim.run_until(until);
    let t = &s.world().treaties.table;
    t.open.iter().filter(|p| p.from == "BEL").count()
        + t.closed.iter().filter(|p| p.from == "BEL").count()
}

#[test]
fn the_first_proposal_waits_the_weeks_between_two() {
    // Six weeks in: without the switch Belgium has asked already; with it, not yet.
    let early = Date::new(1925, 2, 12);
    let (off, on) = (asked(false, early), asked(true, early));
    println!("Belgium's proposals by 12 February 1925: off {off}, on {on}");
    assert!(off > 0);
    assert_eq!(on, 0);
    // After the eight weeks of `ask_weeks`, it asks.
    assert!(asked(true, Date::new(1925, 4, 1)) > 0);
}
