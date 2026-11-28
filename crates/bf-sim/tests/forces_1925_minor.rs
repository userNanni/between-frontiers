//! The armies of 1925 that `forces.ron` leaves out, from the COW's `milper` (switch
//! `forces_1925_minor`, off; `data/scenario/1925/forces_minor.ron`, written by
//! `tools/war/forces_minor_1925.py`).

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::GameWorld;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn men(d: &GameData, w: &GameWorld, tag: &str) -> i64 {
    let mil = d.rules().war.unwrap().0;
    let i = w.countries.iter().position(|(_, c)| c.tag == tag).unwrap();
    w.war.countries[i]
        .formations
        .iter()
        .map(|f| bf_sim::war::state::men(&mil, f))
        .sum()
}

/// Off, Ethiopia, Bolivia and Peru have no army; on, the standing army of Ethiopia (5,000) and the
/// COW's men of the others (4,000 and 10,000),
/// and the countries forces.ron has keep theirs.
#[test]
fn the_armies_left_out_come_from_the_cow() {
    let (off, on) = (data(""), data("forces_1925_minor"));
    let (w0, w1) = (off.new_world(), on.new_world());
    for (tag, n) in [
        ("ETH", 5_000),
        ("BOL", 4_000),
        ("PER", 10_000),
        ("AFG", 76_000),
    ] {
        assert_eq!(men(&off, &w0, tag), 0, "{tag} off");
        assert_eq!(men(&on, &w1, tag), n, "{tag} on");
    }
    for tag in ["FRA", "CHL", "GER"] {
        assert_eq!(men(&off, &w0, tag), men(&on, &w1, tag), "{tag}");
    }
    // Panama, with no army after 1904, and the countries COW does not count in 1925 stay out.
    for tag in ["PAN", "TIB", "EGY"] {
        assert_eq!(men(&on, &w1, tag), 0, "{tag}");
    }
}

/// With the quality of 1925 too, their equipment is the COW's expenditure per man.
#[test]
fn their_quality_is_read_with_the_switch() {
    let d = data("forces_1925_minor,forces_1925_quality");
    let w = d.new_world();
    let i = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "NIC")
        .unwrap();
    let mil = d.rules().war.unwrap().0;
    let f = &w.war.countries[i].formations[0];
    let spec = mil.spec(f.unit, f.generation as usize);
    let have: laplace_schelling::Fixed = f.equipment.iter().map(|e| e.1).sum();
    let full: laplace_schelling::Fixed = spec.equipment.iter().map(|e| e.1 * f.elements).sum();
    // Nicaragua: 200 per mille, the floor.
    assert!(have < full.mul_ratio(300, 1000), "{have:?} of {full:?}");
}
