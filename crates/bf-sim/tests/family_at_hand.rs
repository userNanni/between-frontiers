//! A new farm level counts its family as a farm that switches does (switch
//! `new_level_family_hours`, off; docs/trades-1925.pt-BR.md, "O nível novo").

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::catalogue::Building;
use bf_sim::econ::monthly::family_at_hand;

fn data() -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, "").unwrap_or_else(|e| panic!("{e}"))
}

fn building<'a>(d: &'a GameData, key: &str) -> &'a Building {
    let mut all = d.catalogue.buildings.iter();
    all.find(|b| b.key == key).unwrap()
}

#[test]
fn the_family_is_the_idle_peasants_up_to_the_hand_farm() {
    let d = data();
    let farm = building(&d, "grain_farm");
    let by_hand = farm.methods[0].family_hands();
    assert!(by_hand > 0);
    assert_eq!(family_at_hand(farm, 0), 0);
    assert_eq!(family_at_hand(farm, 100), 100);
    assert_eq!(family_at_hand(farm, by_hand * 10), by_hand);
}

#[test]
fn a_factory_has_no_family() {
    let d = data();
    let works = d.catalogue.buildings.iter();
    let mut works = works.filter(|b| b.methods.iter().all(|m| m.family_hands() == 0));
    assert!(works.all(|b| family_at_hand(b, 1_000_000) == 0));
}
