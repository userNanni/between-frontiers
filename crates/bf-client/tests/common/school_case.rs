//! The staff school in the budget to show the forces tab with (FN6,
//! `tests/officer_school_layout.rs`, `tests/shots_officer_school.rs`): France, played, in
//! February 1925, its government putting 4 % of the military budget in the school (twice the
//! reference). The data must be loaded with `RULES`.
#![allow(dead_code)]

use bf_sim::game::{GameCommand, Session};
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str = "forces,crisis,war,officer_school";

pub fn funded(d: &bf_sim::data::GameData) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "FRA".into() });
    s.submit(GameCommand::SetOfficerSchool {
        tag: "FRA".into(),
        share: Some(40),
    });
    s.sim.run_until(Date::new(1925, 2, 10));
    s
}
