//! The named profiles of `data/profiles/` (docs/rules-together.pt-BR.md): each one reads, names
//! only switches that exist, once each, and turns on over `data/rules.ron` without touching it.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::Switches;

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

#[test]
fn every_profile_names_known_switches_once() {
    let mut seen = 0;
    for entry in std::fs::read_dir(data().join("profiles")).expect("data/profiles") {
        let path = entry.expect("entry").path();
        let name = path.file_stem().unwrap().to_str().unwrap().to_string();
        let names = GameData::profile(&data(), &name).expect("profile reads");
        let list: Vec<&str> = names.split(',').collect();
        let mut sorted = list.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), list.len(), "{name}: a switch named twice");
        Switches::default()
            .with(&names)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        seen += 1;
    }
    assert!(seen > 0, "no profile in data/profiles");
}

/// RD1 leaves `account_by_people` out (the owner's decision AB1) and the capital switches of CP1
/// (CP2), takes the migration to the vacancy but not yet the wage by scarcity (EW2), and uses the
/// starting rule H8 in place of the six switches of H2 to H7. The savings follow the person (PS1)
/// and the first builder comes from goods (EF1), but the upkeep of the last plant stays out. The
/// call-up ceiling (CV1) and the depot's ammunition (MU1) are in; the peace army by budget and the
/// conscripts' pay wait for QP1. The shadow AI, which only records, is out too: the same hash for
/// less CPU.
#[test]
fn rd1_is_the_measured_profile() {
    let names = GameData::profile(&data(), "rd1").expect("rd1");
    let list: Vec<&str> = names.split(',').collect();
    assert_eq!(list.len(), 94);
    assert!(!list.contains(&"shadow_ai"), "it only records");
    assert!(!list.contains(&"account_by_people"));
    for cp in ["foreign_flow", "capital_brake", "capital_local_payout"] {
        assert!(!list.contains(&cp), "{cp} is out of rd1 (CP2)");
    }
    assert!(list.contains(&"migration_to_vacancy"));
    assert!(!list.contains(&"wage_by_scarcity"), "out until CG1 (EW2)");
    // PS1 and EF1, without the yearly upkeep of the last plant.
    assert!(list.contains(&"savings_follow_people"));
    assert!(list.contains(&"builder_from_goods"));
    assert!(!list.contains(&"last_plant_upkeep"));
    // CV1 (it acts only with the call-up from every trade) and MU1 with its depot ceiling.
    for war in [
        "call_up_from_all",
        "essential_men",
        "depot_cap",
        "depot_ammunition",
    ] {
        assert!(list.contains(&war), "{war} is in rd1");
    }
    for ob in ["peace_army_budget", "conscript_payroll"] {
        assert!(!list.contains(&ob), "{ob} waits for QP1");
    }
    assert!(list.contains(&"historical_pressure"));
    for h in Switches::HISTORICAL_PRESSURE {
        assert!(!list.contains(h), "{h} comes with historical_pressure");
    }
    let bundled = Switches::default().with(&names).unwrap().bundled();
    let spelled = Switches::default()
        .with(&names)
        .unwrap()
        .with(&Switches::HISTORICAL_PRESSURE.join(","))
        .unwrap();
    assert_eq!(bundled, spelled, "H8 puts on exactly H2 to H7");
}

#[test]
fn a_name_that_is_not_a_profile_is_refused() {
    assert!(GameData::profile(&data(), "../rules").is_err());
    assert!(GameData::profile(&data(), "").is_err());
    assert!(GameData::profile(&data(), "no_such_profile").is_err());
}
