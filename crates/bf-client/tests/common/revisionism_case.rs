//! Germany's revisionism and drive to rearm to show in the country panel (FN18 and FN21,
//! `tests/revisionism_layout.rs`, `tests/shots_revisionism.rs`): France played in February 1926,
//! and Germany, an AI, its revisionist support set by hand to 100 per mille (as `bf-sim`'s
//! `tests/revisionist_drive.rs`). The AI's drive is not read for the player. The data must be
//! loaded with `RULES`.
#![allow(dead_code)]

use bf_sim::game::{GameCommand, Session};
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str =
    "relations,war,crisis,forces,ai_budget,ai_mobilise,lost_territory,revisionist_drive";

pub fn revisionist(d: &bf_sim::data::GameData) -> Session {
    let rules = d.rules();
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(rules.clone()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "FRA".into() });
    s.sim.run_until(Date::new(1926, 2, 1));
    let mut w = s.world().clone();
    let ger = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "GER")
        .unwrap();
    let k = rules
        .politics
        .as_ref()
        .and_then(|p| p.movement("revisionism"))
        .expect("the revisionist movement");
    w.politics.movements[ger][k].support = 100;
    Session::new(w, 1925, Date::new(1926, 2, 1), 2, Some(rules))
}
