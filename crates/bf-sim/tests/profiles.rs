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
/// call-up ceiling (CV1) and the conscripts' pay with the career cadre (OB1b, QP1) are in, and
/// so is the depot's ammunition at the front (MU1, the owner's decision DA1); the depot's ceiling
/// (D2) and the peace army by budget are not. The custom of small families comes with the schools on
/// account (NE2), and the tax cut climbs back (ES2). The small armies of 1925 are in (FM1a) and
/// so is the law by years (MB2), without the quality of 1925 or the training by class. Hunger
/// reads the first tier's own goods (FO1). Households spend all they do not save (QD1), without the
/// upkeep as replacement or the opening at rest. The shadow AI, which only records, is out too: the
/// same hash for less CPU.
#[test]
fn rd1_is_the_measured_profile() {
    let names = GameData::profile(&data(), "rd1").expect("rd1");
    let list: Vec<&str> = names.split(',').collect();
    assert_eq!(list.len(), 102);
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
    // CV1 acts only with the call-up from every trade.
    for war in ["call_up_from_all", "essential_men"] {
        assert!(list.contains(&war), "{war} is in rd1");
    }
    // OB1b goes with QP1: without the cadre some armies pay under 15 % of the full wage.
    for pay in ["conscript_payroll", "career_cadre"] {
        assert!(list.contains(&pay), "{pay} is in rd1");
    }
    assert!(list.contains(&"depot_ammunition"), "DA1");
    // NE2 and ES2.
    for rule in ["fertility_custom", "schools_on_account", "taxes_climb_back"] {
        assert!(list.contains(&rule), "{rule} is in rd1");
    }
    assert!(list.contains(&"forces_1925_minor"), "FM1a");
    assert!(list.contains(&"law_by_years"), "MB2");
    assert!(list.contains(&"basics_by_own_goods"), "FO1");
    assert!(list.contains(&"households_spend_spare"), "QD1");
    for out in ["upkeep_replaces_wear", "opening_at_rest"] {
        assert!(!list.contains(&out), "{out} is not in rd1");
    }
    for out in ["forces_1925_quality", "training_by_class"] {
        assert!(!list.contains(&out), "{out} is not in rd1");
    }
    for out in ["depot_cap", "peace_army_budget"] {
        assert!(!list.contains(&out), "{out} is not decided yet");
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
