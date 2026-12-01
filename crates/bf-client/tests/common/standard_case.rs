//! The standard of 1925 (IA10) to show the forces tab with (`tests/standard_layout.rs`,
//! `tests/shots_standard.rs`): China, played, two months in, its army held to the 1925 share of
//! its land equipment. The data must be loaded with `forces_1925_quality,forces_1925_standard`,
//! and the quality of 1925 is a local file (from the Correlates of War, never in the repository):
//! without it the case is skipped.
#![allow(dead_code)]

use bf_sim::game::{GameCommand, Session};
use laplace_schelling::calendar::Date;

pub const RULES: &str = "forces_1925_quality,forces_1925_standard";

/// The local file the case needs; `false` (and why, printed) when it is missing.
pub fn local(root: &std::path::Path) -> bool {
    let p = root.join("data/scenario/1925/forces_quality.ron");
    let ok = p.is_file();
    if !ok {
        println!("{} missing: the case is skipped", p.display());
    }
    ok
}

pub fn china(d: &bf_sim::data::GameData) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "CHN".into() });
    s.sim.run_until(Date::new(1925, 3, 2));
    s
}
