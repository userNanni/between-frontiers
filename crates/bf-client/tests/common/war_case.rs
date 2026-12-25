//! A war to show the war screens with: the Soviet Union, played, at war with Poland and its
//! allies (`tests/fronts_tab.rs`, `tests/shots_fronts.rs`).

use bf_sim::game::{GameCommand, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use laplace_schelling::calendar::Date;

/// [`at_war`], the player having sent the reserve home (the declaration called it up).
#[allow(dead_code)]
pub fn demobilized(d: &bf_sim::data::GameData) -> Session {
    let mut s = at_war(d);
    s.submit(GameCommand::Mobilize {
        tag: "SOV".into(),
        on: false,
    });
    s.sim.step();
    s
}

/// The Soviet Union, played, demands Poland whole, hears the refusal and declares.
pub fn at_war(d: &bf_sim::data::GameData) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "SOV".into() });
    s.sim.run_until(Date::new(1925, 3, 2));
    s.submit(GameCommand::Demand {
        tag: "SOV".into(),
        target: "POL".into(),
        demand: Proposal {
            side_a: vec!["SOV".into()],
            side_b: vec!["POL".into()],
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
        tag: "SOV".into(),
        crisis: id,
        war: true,
    });
    s.sim.run_until(Date::new(1925, 4, 1));
    s
}
