//! FN14 on screen (`tests/raid_layout.rs`, `tests/shots_raid.rs`): Britain, played, declares on
//! Italy in March 1925, as in `bf-sim`'s `tests/ai_fleet.rs`; in May Italy, weaker on the
//! surface, raids Britain's trade with its submarines. The data must be loaded with [`RULES`].
#![allow(dead_code)]

use bf_sim::game::{GameCommand, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str = "war,crisis,ai_fleet";

pub fn raided(d: &bf_sim::data::GameData) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "GBR".into() });
    s.sim.run_until(Date::new(1925, 3, 2));
    s.submit(GameCommand::Demand {
        tag: "GBR".into(),
        target: "ITA".into(),
        demand: Proposal {
            side_a: vec!["GBR".into()],
            side_b: vec!["ITA".into()],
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
        tag: "GBR".into(),
        crisis: id,
        war: true,
    });
    s.sim.run_until(Date::new(1925, 5, 4));
    s
}
