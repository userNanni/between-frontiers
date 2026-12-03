//! A crisis under a nuclear umbrella to show the reach of the launchers with (N-IA and FN3,
//! `tests/nuclear_reach_layout.rs`, `tests/shots_nuclear_reach.rs`): Poland, played, in March
//! 1925, demands a Soviet state. The United States defend Poland by agreement and hold a base in
//! one of its states; their arsenal is tested (600 thermonuclear warheads on 300 B-29s, which
//! reach Moscow only from the Polish base). The Soviet Union holds 40 warheads on 20 B-29s, which
//! reach Warsaw but not Washington. The data must be loaded with `RULES`.
#![allow(dead_code)]

use bf_sim::game::{GameCommand, Session};
use bf_sim::treaty::{Agreement, AgreementStatus, Clause, ClauseKind, Proposal, Side};
use laplace_schelling::Fixed;
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str =
    "forces,crisis,war,negotiation,ai_peace,launcher_range,ai_crisis,ai_deterrence,ai_nuclear";

fn ix(w: &bf_sim::game::GameWorld, t: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == t).unwrap() as u16
}

/// The key of a metropolitan state of `tag`.
fn state_of(d: &bf_sim::data::GameData, w: &bf_sim::game::GameWorld, tag: &str) -> String {
    let c = ix(w, tag);
    let id = w
        .econ
        .regions
        .iter()
        .find(|r| r.market == c && !r.colony)
        .map(|r| r.state)
        .unwrap();
    d.border_rules
        .state_ids
        .iter()
        .find(|(_, v)| **v == id)
        .map(|(k, _)| k.clone())
        .unwrap()
}

/// The world of the case, before the demand.
pub fn world(d: &bf_sim::data::GameData) -> bf_sim::game::GameWorld {
    let mil = d.war.as_ref().expect("war data").military.clone();
    let mut w = d.new_world();
    for (tag, key, g, n) in [
        ("USA", "nuclear_warhead", 1, 600),
        ("USA", "strategic_bomber", 0, 300),
        ("SOV", "nuclear_warhead", 0, 40),
        ("SOV", "strategic_bomber", 0, 20),
    ] {
        let c = usize::from(ix(&w, tag));
        w.war.countries[c].formations.push(bf_sim::war::Formation {
            unit: mil.unit(key).unwrap(),
            generation: g,
            elements: Fixed::from_int(n),
            colonial: false,
            called_up: false,
            equipment: Vec::new(),
            training: Fixed::ONE,
            raised: true,
        });
    }
    let usa = ix(&w, "USA");
    w.war.nuclear.tested.push(usa);
    w.war.nuclear.tested.sort_unstable();
    let base = state_of(d, &w, "POL");
    let clause = |kind, giver, receiver| Clause {
        kind,
        giver,
        receiver,
        until: None,
        note: None,
    };
    w.treaties.sign(Agreement {
        id: 0,
        key: "test_umbrella".into(),
        side_a: vec!["USA".into()],
        side_b: vec!["POL".into()],
        signed: 1924,
        term_years: None,
        notice_years: 0,
        kept: vec![
            clause(ClauseKind::Defence, Side::Senior, Side::Junior),
            clause(
                ClauseKind::Base { at: vec![base] },
                Side::Junior,
                Side::Senior,
            ),
        ],
        status: AgreementStatus::InForce,
    });
    w
}

/// Poland's demand on the Soviet Union, a few days into the crisis.
pub fn crisis(d: &bf_sim::data::GameData) -> Session {
    let w = world(d);
    let soviet = state_of(d, &w, "SOV");
    let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
    s.submit(GameCommand::ChoosePlayer { tag: "POL".into() });
    while s.clock().date < Date::new(1925, 3, 2) {
        s.sim.step();
    }
    s.submit(GameCommand::Demand {
        tag: "POL".into(),
        target: "SOV".into(),
        demand: Proposal {
            side_a: vec!["POL".into()],
            side_b: vec!["SOV".into()],
            clauses: vec![Clause {
                kind: ClauseKind::CedeStates {
                    states: vec![soviet],
                },
                giver: Side::Junior,
                receiver: Side::Senior,
                until: None,
                note: None,
            }],
            term_years: None,
            notice_years: 0,
        },
        weeks: None,
    });
    while s.clock().date < Date::new(1925, 3, 4) {
        s.sim.step();
    }
    assert!(
        !s.world().war.conflicts.crises.is_empty(),
        "Poland's demand opens a crisis"
    );
    s
}
