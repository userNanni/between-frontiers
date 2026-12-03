//! A war economy to show the Budget's line with (EG1, `tests/war_economy_layout.rs`,
//! `tests/shots_war_economy.rs`): the United States, played, fix 30 % of the civilian sources in
//! January 1925 (as `bf-sim`'s `tests/war_economy.rs`), so by August levels have arrived in the
//! military plants and others are still in conversion; then fix 10 %, and in September levels
//! are on their way back too. The data must be loaded with `war_economy`.
#![allow(dead_code)]

use bf_sim::game::{GameCommand, Session};
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str = "war_economy";

/// The game just begun, on the rule: nothing converted.
pub fn rule(d: &bf_sim::data::GameData) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "USA".into() });
    s.sim.run_until(Date::new(1925, 1, 10));
    s
}

/// Levels converted, in conversion and going back.
pub fn converting(d: &bf_sim::data::GameData) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "USA".into() });
    s.sim.run_until(Date::new(1925, 1, 2));
    s.submit(GameCommand::SetWarEconomy {
        tag: "USA".into(),
        share: Some(300),
    });
    s.sim.run_until(Date::new(1925, 8, 10));
    s.submit(GameCommand::SetWarEconomy {
        tag: "USA".into(),
        share: Some(100),
    });
    s.sim.run_until(Date::new(1925, 9, 10));
    let w = s.world();
    assert!(!w.war_economy.converted.is_empty(), "levels converted");
    assert!(
        w.war_economy.batches.iter().any(|b| b.back),
        "levels going back"
    );
    s
}
