//! A crisis the AI opened, to show how the AI reads it (IA13, FN12; `tests/crisis_ai_layout.rs`,
//! `tests/shots_crisis_ai.rs`): the Saar, played; Germany (the AI) demands it in 1925, as in
//! `bf-sim`'s `tests/crisis_mobilise.rs`, and the game runs week by week until Germany stands
//! mobilized while the crisis waits. The data must be loaded with [`RULES`].
#![allow(dead_code)]

use bf_sim::game::{GameCommand, Session};
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str = "war,crisis,forces,negotiation,ai_peace,ai_crisis,crisis_mobilise";

pub fn mobilised(d: &bf_sim::data::GameData) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "SAA".into() });
    let ger = s
        .world()
        .countries
        .iter()
        .position(|(_, c)| c.tag == "GER")
        .expect("Germany");
    let mut day = Date::new(1925, 1, 1).to_days();
    while Date::from_days(day) < Date::new(1926, 1, 1) {
        day += 7;
        s.sim.run_until(Date::from_days(day));
        let w = s.world();
        let open = w
            .war
            .conflicts
            .crises
            .iter()
            .any(|k| usize::from(k.by) == ger);
        if open && w.war.countries[ger].mobilized {
            return s;
        }
    }
    panic!("Germany never stood mobilized in its crisis over the Saar");
}
