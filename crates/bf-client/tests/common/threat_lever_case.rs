//! The player's orders by the threat (IU2, `tests/threat_lever_layout.rs`,
//! `tests/shots_threat_lever.rs`): the United Kingdom played in March 1926, off or on since the
//! start. The data must be loaded with `RULES`.
#![allow(dead_code)]

use bf_sim::game::{GameCommand, Session};
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str = "war,crisis,forces,ai_budget,threat_orders";

pub fn ordering(d: &bf_sim::data::GameData, on: bool) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "GBR".into() });
    if on {
        s.submit(GameCommand::SetThreatOrders {
            tag: "GBR".into(),
            on: true,
        });
    }
    s.sim.run_until(Date::new(1926, 3, 1));
    s
}
