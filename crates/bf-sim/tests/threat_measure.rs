//! The switches `threat_by_hostility` and `threat_fine_power` (`docs/relations.pt-BR.md`,
//! "Ameaça"): what a rival weighs in the threat, and in which unit the power is read.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::relations::{CountryMeasures, RelationsRules, measure};

fn load(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn rules(switches: &str) -> RelationsRules {
    load(switches).relations_setup().unwrap().rules
}

/// Every country's measures in 1925.
fn in_1925(switches: &str) -> Vec<CountryMeasures> {
    let d = load(switches);
    let s = d.relations_setup().unwrap();
    let w = d.new_world();
    measure(&s, &d.catalogue, &w, d.community_table.as_deref(), 1925).countries
}

#[test]
fn a_rival_counts_by_its_hostility_up_to_an_enemy() {
    let (off, on) = (rules("relations"), rules("relations,threat_by_hostility"));
    assert_eq!(on.threat_whole, 400);
    // Power 100,000, a neighbour. Off: the hostility alone.
    assert_eq!(off.threat_part(40, 1000, 100_000), 4_000);
    assert_eq!(on.threat_part(40, 1000, 100_000), 400);
    assert_eq!(on.threat_part(200, 1000, 100_000), 10_000);
    for h in [400, 700, 1000] {
        assert_eq!(
            on.threat_part(h, 300, 100_000),
            off.threat_part(h, 300, 100_000)
        );
    }
    assert_eq!(on.threat_part(0, 1000, 100_000), 0);
}

#[test]
fn a_country_without_power_is_under_the_whole_threat_or_none() {
    let (off, on) = (rules("relations"), rules("relations,threat_fine_power"));
    assert_eq!(off.threat_over(3, 0), 3_000, "off, a least of one");
    assert_eq!(on.threat_over(3, 0), 1_000_000);
    assert_eq!(on.threat_over(0, 0), 0);
    assert_eq!(on.threat_over(300, 200), 1_500);
}

#[test]
fn in_1925_no_threat_rises_by_hostility_and_the_unit_moves_only_the_small() {
    let base = in_1925("relations");
    let weighed = in_1925("relations,threat_by_hostility");
    let fine = in_1925("relations,threat_fine_power");
    assert!(base.iter().zip(&weighed).all(|(b, w)| w.threat <= b.threat));
    assert!(base.iter().zip(&weighed).any(|(b, w)| w.threat < b.threat));
    for (b, f) in base.iter().zip(&fine) {
        assert_eq!(
            (b.cinc, b.rank, b.great_power),
            (f.cinc, f.rank, f.great_power)
        );
        // The unit only takes the cuts out: each rival's part and power lose less than one per
        // mille each, and the own power less than one.
        if b.great_power {
            let cuts = 2 * base.len() as u64 * 1000 + u64::from(b.threat);
            assert!(
                u64::from(b.threat.abs_diff(f.threat)) * u64::from(b.cinc) <= cuts,
                "country {}: {} per mille, {} per million, power {}",
                b.country,
                b.threat,
                f.threat,
                b.cinc
            );
        }
    }
    for (b, f) in base.iter().zip(&fine).filter(|(b, _)| b.great_power) {
        println!(
            "great power {}: power {}, threat {} and {}",
            b.country, b.cinc, b.threat, f.threat
        );
    }
    // Steps of the whole own power: common per mille, rare per million.
    let steps = |v: &[CountryMeasures]| {
        v.iter()
            .filter(|x| x.threat > 0 && x.threat < 1_000_000 && x.threat % 1000 == 0)
            .count()
    };
    assert!(
        steps(&fine) * 4 < steps(&base),
        "{} of {}",
        steps(&fine),
        steps(&base)
    );
}
