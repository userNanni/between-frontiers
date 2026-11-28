//! The state builds industry (`econ::industry`, `Switches::state_industry`, owner's decisions E0
//! to E4 of 2026-11-28) on the real scenario: Switzerland asks for a level of commerce in its
//! first state; the treasury pays the work, and when it is done the level is the state's, in
//! the common plant, on the plant's method. The player closes it; the private levels stay. Off,
//! the same work adds a private level.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, Session};
use laplace_schelling::Date;

fn run(on: bool) -> (Session, usize, u16) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = GameData::load(&root).unwrap_or_else(|e| panic!("{e}"));
    d.switches.state_industry = on;
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.sim.step();
    let kind = d
        .catalogue
        .buildings
        .iter()
        .position(|b| b.key == "trade_center")
        .expect("trade_center") as u16;
    let w = s.world();
    let ci = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "CHE")
        .unwrap();
    let ri = w
        .econ
        .regions
        .iter()
        .position(|r| {
            usize::from(r.market) == ci && r.plants.iter().any(|p| p.kind == kind && p.levels > 0)
        })
        .expect("a Swiss state with commerce");
    s.submit(GameCommand::AddWork {
        tag: "CHE".into(),
        region: ri as u32,
        kind,
    });
    s.sim.run_until(Date::new(1926, 9, 1));
    (s, ri, kind)
}

#[test]
fn the_level_the_treasury_paid_for_is_the_states_and_the_player_closes_it() {
    let (mut s, ri, kind) = run(true);
    let w = s.world();
    assert_eq!(
        w.industry.state_level(ri, kind),
        1,
        "the work should be done and the state's"
    );
    let levels = w.econ.regions[ri]
        .plants
        .iter()
        .find(|p| p.kind == kind)
        .unwrap()
        .levels;
    s.submit(GameCommand::CloseStateLevels {
        tag: "CHE".into(),
        region: ri as u32,
        kind,
        levels: 5,
    });
    s.sim.step();
    let w = s.world();
    assert_eq!(w.industry.state_level(ri, kind), 0);
    let after = w.econ.regions[ri]
        .plants
        .iter()
        .find(|p| p.kind == kind)
        .unwrap()
        .levels;
    // One state level closed; the private ones stay (a week's private change aside).
    assert!(
        (levels - 1 - after).abs() <= 1,
        "{levels} -> {after}: only the state's level should go"
    );
    assert!(w.industry.is_empty(), "{:?}", w.industry);
}

#[test]
fn off_the_level_is_private() {
    let (s, ri, kind) = run(false);
    assert_eq!(s.world().industry.state_level(ri, kind), 0);
    assert!(s.world().industry.is_empty());
}
