//! Wars to show the supply by the path with (FN1, FN1b; `tests/supply_layout.rs`,
//! `tests/shots_supply.rs`): `me`, played, demands `foe` whole, hears the refusal, declares and
//! attacks, as in `bf-sim`'s `tests/army_transport.rs`. The data must be loaded with [`RULES`].
#![allow(dead_code)]

use bf_sim::game::{GameCommand, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str = "forces,crisis,war,supply_path,army_transport";

pub fn at_war(d: &bf_sim::data::GameData, me: &str, foe: &str, until: Date) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: me.into() });
    s.sim.run_until(Date::new(1925, 3, 2));
    s.submit(GameCommand::Demand {
        tag: me.into(),
        target: foe.into(),
        demand: Proposal {
            side_a: vec![me.into()],
            side_b: vec![foe.into()],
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
        tag: me.into(),
        crisis: id,
        war: true,
    });
    s.sim.step();
    s.submit(GameCommand::SetPosture {
        tag: me.into(),
        enemy: foe.into(),
        attack: true,
    });
    s.sim.run_until(until);
    s
}
