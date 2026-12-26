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

/// Belgium at war with France since 1 January 1925.
fn at_war(wait: bool) -> Session {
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
    Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()))
}

/// Belgium's proposals of peace to France so far.
fn proposals(s: &Session) -> usize {
    let t = &s.world().treaties.table;
    t.open.iter().filter(|p| p.from == "BEL").count()
        + t.closed.iter().filter(|p| p.from == "BEL").count()
}

fn asked(wait: bool, until: Date) -> usize {
    let mut s = at_war(wait);
    s.sim.run_until(until);
    proposals(&s)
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

/// The day the war window tells (`support::may_propose_on`), read on any day of the wait, is the
/// day the first proposal comes: Belgium wants out from the start.
#[test]
fn the_day_told_is_the_day_it_asks() {
    let mut s = at_war(true);
    // Past the first Monday: the support is there to read.
    s.sim.run_until(Date::new(1925, 1, 8));
    let bel = s.world().countries.iter().position(|(_, c)| c.tag == "BEL");
    let bel = bel.expect("Belgium") as u16;
    let mut told = Vec::new();
    while proposals(&s) == 0 {
        let today = s.clock().date;
        assert!(today < Date::new(1925, 4, 1), "no proposal");
        let asked = s
            .world()
            .war
            .fighting
            .support_of(bel)
            .expect("at war")
            .asked;
        told.push(bf_sim::war::support::may_propose_on(today, asked, 8));
        s.sim.step();
    }
    // The clock is on the day after the one that ran.
    let came = Date::from_days(s.clock().date.to_days() - 1);
    println!("told {:?}, came {came}", told.first());
    assert!(told.len() > 40, "{} days read", told.len());
    assert!(
        told.iter().all(|t| *t == Some(came)),
        "{told:?}, came {came}"
    );
}
