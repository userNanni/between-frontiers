//! Temporary probe: the hash of a year with trade by pair, to check that optimizations keep it.
use std::path::PathBuf;

#[test]
#[ignore]
fn probe() {
    let d = bf_sim::data::GameData::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .unwrap();
    let rules = d.rules_with(bf_sim::game::Switches {
        trade_by_pair: true,
        ..bf_sim::game::Switches::shipped()
    });
    let mut s = bf_sim::game::Session::new(
        d.new_world(),
        1925,
        laplace_schelling::Date::new(1925, 1, 1),
        2,
        Some(rules),
    );
    s.sim.run_until(laplace_schelling::Date::new(1926, 3, 1));
    println!("PROBE {}", s.state_hash());
}
