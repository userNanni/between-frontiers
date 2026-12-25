//! The sea port only where there is a sea (switch `port_needs_coast`, off;
//! docs/infrastructure.pt-BR.md, "Quem constrói").

use std::collections::BTreeSet;
use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::{levers::state_buildable, public::level_ceiling};
use bf_sim::game::GameWorld;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

/// The regions with a sea coast, by the scenario's land.
fn coastal(d: &GameData, w: &GameWorld) -> BTreeSet<u32> {
    let land = d.land.as_ref().unwrap();
    let coast: BTreeSet<&str> = land
        .states
        .iter()
        .filter(|s| s.coast)
        .map(|s| s.state.as_str())
        .collect();
    let ids: BTreeSet<u16> = d
        .map
        .states
        .iter()
        .filter(|s| coast.contains(s.key.as_str()))
        .map(|s| s.id)
        .collect();
    (0..w.econ.regions.len() as u32)
        .filter(|&r| ids.contains(&w.econ.regions[r as usize].state))
        .collect()
}

/// The regions where some state could order a port of its own.
fn orders(d: &GameData, w: &GameWorld, port: usize) -> BTreeSet<u32> {
    (0..w.econ.markets.len())
        .flat_map(|ci| state_buildable(&d.catalogue, w, d.tree.as_deref(), 1925, ci))
        .filter(|(_, kinds)| kinds.iter().any(|k| usize::from(k.0) == port))
        .map(|(r, _)| r)
        .collect()
}

/// Off, a state without a sea may order a port; on, only the coast has room for one, and the
/// coast loses nothing. No other building changes its ceiling.
#[test]
fn a_port_needs_a_coast() {
    let (off, on) = (data(""), data("port_needs_coast"));
    let w = off.new_world();
    let coast = coastal(&off, &w);
    let port = off.catalogue.building("port").unwrap();
    let (before, after) = (orders(&off, &w, port), orders(&on, &w, port));
    assert!(before.iter().any(|r| !coast.contains(r)));
    assert!(!after.is_empty());
    assert_eq!(after, before.intersection(&coast).copied().collect());
    for (ri, r) in w.econ.regions.iter().enumerate() {
        for kind in 0..off.catalogue.buildings.len() {
            let old = level_ceiling(&off.catalogue, kind, r, 1925);
            let inland_port = kind == port && !coast.contains(&(ri as u32));
            let new = if inland_port { 0 } else { old };
            assert_eq!(level_ceiling(&on.catalogue, kind, r, 1925), new);
        }
    }
}
