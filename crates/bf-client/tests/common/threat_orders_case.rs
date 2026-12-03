//! The AI's orders of ships and aircraft by the threat ratio to show in the country panel (FN17,
//! `tests/threat_orders_layout.rs`, `tests/shots_threat_orders.rs`): France played in March
//! 1926, and the United Kingdom, an AI, read in its panel. The data must be loaded with `RULES`.
#![allow(dead_code)]

use bf_sim::game::{GameCommand, Session};
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str = "relations,war,crisis,forces,ai_budget,threat_orders";

pub fn ordering(d: &bf_sim::data::GameData) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "FRA".into() });
    s.sim.run_until(Date::new(1926, 3, 1));
    s
}
