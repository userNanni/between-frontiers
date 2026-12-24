//! NE1-B, the custom of small families (switch `fertility_custom`, off;
//! docs/fertility-schooling.pt-BR.md).

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::demography::communities::IN_TRANSITION;
use bf_sim::demography::{CUSTOM_WHOLE, F_CUSTOM, FertilityUnit};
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

/// Children per woman of every country's metropole and of its colonies (`tag`, `colony`).
fn children(w: &GameWorld) -> std::collections::BTreeMap<(String, bool), f64> {
    let tags: Vec<&str> = w.countries.iter().map(|(_, c)| c.tag.as_str()).collect();
    let mut by = std::collections::BTreeMap::new();
    for (r, v) in w.econ.regions.iter().zip(&w.demography.vital) {
        let n = r.population() as f64;
        let e = by
            .entry((tags[usize::from(r.market)].to_string(), r.colony))
            .or_insert((0.0, 0.0));
        e.0 += v.tfr.to_f64_lossy() * n;
        e.1 += n;
    }
    by.into_iter()
        .filter(|(_, (_, n))| *n > 0.0)
        .map(|(k, (s, n))| (k, s / n))
        .collect()
}

/// NT1 (`fertility_start_1925`): the 34 countries start at their children per woman of 1925, all
/// the others and the colonies at their custom without it; then the custom climbs and does not
/// fall back.
/// Before the pill the rule goes no lower than 2.25 (`TFR_LOW` + `TFR_WITHOUT_PILL`), so Britain
/// (2.2) and Germany (2.21) stop there.
#[test]
fn the_34_countries_start_at_their_children_of_1925() {
    let d = data("");
    let start = d.fertility_1925.as_ref().expect("fertility.ron");
    assert_eq!(start.units.len(), 34);
    assert!(start.units.iter().all(|u| u.tfr < IN_TRANSITION));

    let first = Date::new(1925, 1, 20);
    let base = "schooling,fertility_custom";
    let with = "schooling,fertility_custom,fertility_start_1925";
    let (off, on) = (at(base, first), at(with, first));
    let after = children(&on);
    let floor = 2.25;
    let at_floor = |u: &&FertilityUnit| u.tfr.to_f64_lossy() < floor;
    let low: Vec<&str> = (start.units.iter().filter(at_floor))
        .map(|u| u.tag.as_str())
        .collect();
    assert_eq!(low, ["GBR", "GER"]);
    let known = |k: &(String, bool)| !k.1 && start.units.iter().any(|u| u.tag == k.0);
    assert_eq!(after.keys().filter(|k| known(k)).count(), 34);
    for (k, got) in &after {
        if let Some(u) = start.units.iter().find(|u| known(k) && u.tag == k.0) {
            let want = u.tfr.to_f64_lossy().max(floor);
            assert!((got - want).abs() < 0.02, "{}: {got} for {want}", k.0);
        }
    }
    // The others and the colonies start at the custom they have without it. Their children of
    // January are not the same: the start counts the diffusion from the first month.
    let tags: Vec<&str> = (on.countries.iter()).map(|(_, c)| c.tag.as_str()).collect();
    for (ri, r) in on.econ.regions.iter().enumerate() {
        if !known(&(tags[usize::from(r.market)].to_string(), r.colony)) {
            assert_eq!(on.family_custom[ri], off.family_custom[ri], "region {ri}");
        }
    }

    let later = at(with, Date::new(1926, 1, 20));
    let pairs = || on.family_custom.iter().zip(&later.family_custom);
    assert!(pairs().all(|(a, b)| a <= b && (0..=2 * CUSTOM_WHOLE).contains(b)));
}

/// With the communities the diffusion of the transition enters the births, and it is read from the
/// month before. The start counts it from the first month, so the children of 1925 are still there
/// in February: before, Japan fell from 5.2 to 4.4 in that month.
#[test]
fn the_children_of_1925_outlive_january() {
    let d = data("");
    let start = d.fertility_1925.as_ref().expect("fertility.ron");
    let rules = "schooling,fertility_custom,fertility_start_1925";
    for month in [1, 2] {
        let got = children(&at(rules, Date::new(1925, month, 20)));
        let gaps: Vec<(f64, &str)> = (start.units.iter())
            .map(|u| {
                let want = u.tfr.to_f64_lossy().max(2.25);
                let gap = got[&(u.tag.clone(), false)] - want;
                (gap.abs(), u.tag.as_str())
            })
            .collect();
        let mean = gaps.iter().map(|g| g.0).sum::<f64>() / gaps.len() as f64;
        println!("month {month}: mean gap {mean:.3}, {gaps:.3?}");
        // February has its own mortality and comfort, so a small gap is the rule's.
        let limit = if month == 1 { 0.02 } else { 0.15 };
        assert!(mean < limit, "month {month}: {mean:.3}, {gaps:.3?}");
    }
}

/// Without the custom the start has nothing to set.
#[test]
fn the_start_needs_the_custom() {
    let first = Date::new(1925, 2, 20);
    assert_eq!(
        hash_of(&at("fertility_start_1925", first)),
        hash_of(&at("", first))
    );
}
