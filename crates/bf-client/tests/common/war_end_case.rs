//! A war that ends while the window reads it (`tests/war_end_layout.rs`,
//! `tests/shots_war_end.rs`): Poland, played, demands Czechoslovakia whole, declares on 20 March
//! 1925 and attacks, with the fronts drawn (the war thread's recipe); Poland gives the war up
//! (no peace signed: it ends as it began) on 22 September. The case stops on 16 September, still
//! at war. The data must be loaded with
//! [`RULES`].
#![allow(dead_code)]

use bf_sim::game::{GameCommand, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use bf_sim::treaty_table::{Closed, Outcome};
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str = "forces,crisis,war,supply_path,army_transport,fronts";

pub fn before_peace(d: &bf_sim::data::GameData) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "POL".into() });
    s.sim.run_until(Date::new(1925, 3, 2));
    s.submit(GameCommand::Demand {
        tag: "POL".into(),
        target: "CZE".into(),
        demand: Proposal {
            side_a: vec!["POL".into()],
            side_b: vec!["CZE".into()],
            clauses: vec![Clause {
                kind: ClauseKind::Union,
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
    s.sim.run_until(Date::new(1925, 3, 20));
    let id = s.world().war.conflicts.crises[0].id;
    s.submit(GameCommand::Declare {
        tag: "POL".into(),
        crisis: id,
        war: true,
    });
    s.sim.step();
    s.submit(GameCommand::SetPosture {
        tag: "POL".into(),
        enemy: "CZE".into(),
        attack: true,
    });
    s.sim.run_until(Date::new(1925, 9, 16));
    assert!(
        !s.world().war.conflicts.wars.is_empty(),
        "still at war on 16 September"
    );
    s
}

/// Puts a peace of the 18th on the table's record, Poland recognised by Czechoslovakia and
/// each bound not to attack the other: the war's end, on the 22nd, then reads as this peace.
pub fn sign_peace(s: &mut Session) {
    let clause = |kind, giver, receiver| Clause {
        kind,
        giver,
        receiver,
        until: None,
        note: None,
    };
    s.sim.world_mut().treaties.table.closed.push(Closed {
        id: 9_000,
        from: "POL".into(),
        to: "CZE".into(),
        proposal: Proposal {
            side_a: vec!["POL".into()],
            side_b: vec!["CZE".into()],
            clauses: vec![
                clause(
                    ClauseKind::Recognition { border: true },
                    Side::Junior,
                    Side::Senior,
                ),
                clause(ClauseKind::NonAggression, Side::Junior, Side::Senior),
                clause(ClauseKind::NonAggression, Side::Senior, Side::Junior),
            ],
            term_years: None,
            notice_years: 0,
        },
        date: Date::new(1925, 9, 18),
        outcome: Outcome::Signed(9_000),
    });
}
