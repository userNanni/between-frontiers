//! FN16 (`tests/exit_layout.rs`, `tests/shots_exit.rs`): the AI leaves its pacts in January 1925;
//! Yugoslavia breaks its pact with Romania, without notice. `player` plays (Romania: the pact
//! was with it). The data must be loaded with [`RULES`].
#![allow(dead_code)]

use bf_sim::game::{GameCommand, Session};
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str = "war,crisis,forces,treaties_in_force,reputation,ai_alliance,ai_denounce";
/// The same without the AI leaving its pacts.
pub const OFF: &str = "war,crisis,forces,treaties_in_force,reputation,ai_alliance";

pub fn exit(d: &bf_sim::data::GameData, player: &str) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: player.into() });
    s.sim.run_until(Date::new(1925, 2, 1));
    s
}
