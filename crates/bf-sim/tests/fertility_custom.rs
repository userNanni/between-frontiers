//! NE1-B, the custom of small families (switch `fertility_custom`, off;
//! docs/fertility-schooling.pt-BR.md).

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::demography::{CUSTOM_WHOLE, F_CUSTOM};
use bf_sim::game::{GameWorld, Session};
use bf_sim::save_format::{WORLD_MAGIC, decode_world, encode_world};
use laplace_schelling::Date;
use laplace_schelling::hash::hash_of;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn session(d: &GameData) -> Session {
    Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    )
}

fn at(rules: &str, date: Date) -> GameWorld {
    let d = data(rules);
    let mut s = session(&d);
    s.sim.run_until(date);
    s.world().clone()
}

/// The custom starts at the mothers' schooling: the first month has the births it would have
/// without the rule, and then it only climbs, within its bounds.
#[test]
fn the_first_month_is_the_same_and_the_custom_climbs() {
    for base in ["", "schooling"] {
        let with = format!(
            "{base}{}fertility_custom",
            if base.is_empty() { "" } else { "," }
        );
        let first = Date::new(1925, 1, 20);
        let (off, on) = (at(base, first), at(&with, first));
        assert!(off.family_custom.is_empty());
        assert_eq!(on.family_custom.len(), on.econ.regions.len());
        assert_eq!(off.demography.vital, on.demography.vital, "{base:?}");
        assert_ne!(hash_of(&off), hash_of(&on));

        let later = at(&with, Date::new(1926, 1, 20));
        let pairs = || on.family_custom.iter().zip(&later.family_custom);
        assert!(pairs().all(|(a, b)| a <= b && (0..=CUSTOM_WHOLE).contains(b)));
        assert!(pairs().any(|(a, b)| a < b));
    }
}

/// The screen's terms: the school and the custom share the weight the school had, and the custom
/// is a term only with the rule.
#[test]
fn the_screen_splits_the_weight() {
    let w = at("fertility_custom", Date::new(1925, 1, 20));
    let terms = |c: &[i32]| w.demography.fertility_breakdown(&w.econ, 0, false, c);
    let weight = |t: &[bf_sim::demography::FertilityTerm], k: &str| {
        t.iter().find(|x| x.key == k).map(|x| x.weight)
    };
    let (on, off) = (terms(&w.family_custom), terms(&[]));
    assert_eq!(weight(&on, "custom"), Some(F_CUSTOM));
    assert_eq!(weight(&off, "custom"), None);
    assert_eq!(
        weight(&on, "schooling").unwrap() + F_CUSTOM,
        weight(&off, "schooling").unwrap()
    );
}

/// Saving in the middle changes nothing; a version 96 save opens, without the custom.
#[test]
fn a_save_keeps_the_custom() {
    let d = data("fertility_custom");
    let mut s = session(&d);
    s.sim.run_until(Date::new(1925, 6, 20));
    let bytes = s.save("test", "custom").unwrap();
    let mut again = Session::load(&bytes, 2, Some(d.rules())).unwrap();
    assert_eq!(again.world().family_custom, s.world().family_custom);
    let end = Date::new(1926, 2, 1);
    s.sim.run_until(end);
    again.sim.run_until(end);
    assert_eq!(again.state_hash(), s.state_hash());

    let w = data("").new_world();
    let mut b = encode_world(&w, None).unwrap();
    // The empty pace of the tractor (100), monuments (99), land of the farms (98) and custom (97).
    assert_eq!(std::array::from_fn(|_| b.pop()), [Some(0); 4]);
    let v = WORLD_MAGIC.len();
    b[v..v + 4].copy_from_slice(&96u32.to_le_bytes());
    assert_eq!(decode_world(&b).unwrap(), w);
}
