//! FR1, the factories of 1925 that rounding country by country loses (switch
//! `first_levels_by_remainder`, off; docs/rounding.pt-BR.md).

use std::collections::BTreeMap;
use std::path::PathBuf;

use bf_sim::data::GameData;

/// Levels of each building in the world as the game starts, after every cut of the seed, with the
/// profile `rd1` and `rules` on top of it.
fn levels(rules: &str) -> BTreeMap<String, i64> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let rd1 = GameData::profile(&root.join("data"), "rd1").unwrap_or_else(|e| panic!("{e}"));
    let d = GameData::load_with(&root, &format!("{rd1},{rules}")).unwrap_or_else(|e| panic!("{e}"));
    let mut out = BTreeMap::new();
    for p in d.new_world().econ.regions.iter().flat_map(|r| &r.plants) {
        let key = &d.catalogue.buildings[usize::from(p.kind)].key;
        *out.entry(key.clone()).or_insert(0) += p.levels;
    }
    out
}

/// With `rd1` and the farms that ask for no fertilizer yet (GT1, GT2, GT5), the world wants 3.6 plants of
/// it for its explosives and started with none; the switch lays at least half of them.
#[test]
fn the_world_starts_with_its_fertilizer_plants() {
    let farms = "farm_wage_picks_method,farm_by_land,farm_levels_put_back,hand_farms_last";
    let off = levels(farms);
    let on = levels(&format!("{farms},first_levels_by_remainder"));
    let made = |w: &BTreeMap<String, i64>| w.get("fertilizer_plant").copied().unwrap_or(0);
    assert!(made(&off) < 2, "without the switch: {}", made(&off));
    assert!(
        (2..=4).contains(&made(&on)),
        "with the switch: {}",
        made(&on)
    );
}
