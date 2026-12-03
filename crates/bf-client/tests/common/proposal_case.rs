//! FN15 on screen (`tests/proposal_layout.rs`, `tests/shots_proposal.rs`): Poland, played, on 15
//! January 1925, with Germany's proposal of non-aggression waiting at the table, as in `bf-sim`'s
//! `tests/ai_agreements.rs`. The data must be loaded with [`RULES`].
#![allow(dead_code)]

use bf_sim::game::{GameCommand, Session};
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str = "war,crisis,forces,negotiation,ai_alliance,ai_agreements";

pub fn asked(d: &bf_sim::data::GameData) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "POL".into() });
    s.sim.run_until(Date::new(1925, 1, 15));
    assert!(
        s.world().treaties.table.open.iter().any(|p| p.to == "POL"),
        "a proposal waits for Poland"
    );
    s
}
