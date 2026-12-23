//! TR1, the tractor's cost, harvest and hands by source (switches `tractor_cost_by_source`,
//! `tractor_harvest_by_source` and `tractor_hands_by_source`, off; docs/trades-1925.pt-BR.md, "O
//! custo e a colheita do trator" and "Os braços que o trator dispensa").

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::catalogue::Method;

const FARMS: [(&str, &str, i64); 4] = [
    ("grain_farm", "grain", 50),
    ("maize_farm", "maize", 50),
    ("rice_paddy", "rice", 25),
    ("sugar_beet_farm", "sugar", 4),
];

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn method<'a>(d: &'a GameData, farm: &str, key: &str) -> &'a Method {
    let b = d.catalogue.buildings.iter().find(|b| b.key == farm);
    b.unwrap().methods.iter().find(|m| m.key == key).unwrap()
}

/// What a level uses up or makes of `good` in a year.
fn a_year(d: &GameData, farm: &str, key: &str, good: &str, output: bool) -> f64 {
    let m = method(d, farm, key);
    let g = d.catalogue.good(good).unwrap();
    let list = if output { &m.outputs } else { &m.inputs };
    let q = list.iter().find(|(x, _)| *x == g).unwrap().1;
    q.to_f64_lossy() * 52.0
}

fn near(a: f64, b: f64) {
    // A week's quantity has three decimals.
    assert!((a - b).abs() <= 0.06, "{a} against {b}");
}

#[test]
fn the_cost_follows_the_land_and_leaves_the_harvest() {
    let (off, on) = (data(""), data("tractor_cost_by_source"));
    for (farm, crop, km2) in FARMS {
        assert_eq!(bf_sim::resources::land_per_level(farm), km2);
        for key in ["mechanized", "fertilized", "green_revolution"] {
            let used = |good| a_year(&on, farm, key, good, false);
            near(used("machinery"), (270.0 * km2 as f64 / 50.0).round());
            near(used("fuel"), (340.0 * km2 as f64 / 50.0).round());
            let (a, b) = (method(&off, farm, key), method(&on, farm, key));
            assert_eq!(a.outputs, b.outputs, "{crop}");
            assert_eq!(a.jobs, b.jobs);
            assert_eq!(a.inputs.len(), b.inputs.len());
        }
        let hand = |d| method(d, farm, "traditional").inputs.clone();
        assert_eq!(hand(&off), hand(&on));
    }
}

#[test]
fn the_tractor_alone_brings_no_harvest() {
    let (off, on) = (data(""), data("tractor_harvest_by_source"));
    for (farm, crop, _) in FARMS {
        let made = |d, key| a_year(d, farm, key, crop, true);
        let extra = made(&off, "mechanized") - made(&off, "traditional");
        assert!(extra > 0.0);
        near(made(&on, "mechanized"), made(&on, "traditional"));
        // Fertilizer and seed keep what they add to the tractor's.
        for key in ["fertilized", "green_revolution"] {
            near(made(&off, key) - made(&on, key), extra);
        }
        for key in ["mechanized", "fertilized", "green_revolution"] {
            let (a, b) = (method(&off, farm, key), method(&on, farm, key));
            // The catalogue adds the freight of what a level makes, so it falls with the harvest.
            let freight = off.catalogue.good("transportation").unwrap();
            let own = |m: &Method| {
                let own = m.inputs.iter().filter(|(g, _)| *g != freight);
                own.copied().collect::<Vec<_>>()
            };
            assert_eq!(own(a), own(b));
            assert_eq!(a.jobs, b.jobs);
        }
    }
}

#[test]
fn the_tractor_frees_a_quarter_of_the_hands() {
    let (off, on) = (data(""), data("tractor_hands_by_source"));
    let hands = |m: &Method| m.jobs.iter().map(|(_, n)| *n).sum::<i64>();
    for (farm, _, _) in FARMS {
        let by_hand = hands(method(&on, farm, "traditional"));
        assert_eq!(by_hand, hands(method(&off, farm, "traditional")));
        for key in ["mechanized", "fertilized"] {
            let (a, b) = (method(&off, farm, key), method(&on, farm, key));
            assert_eq!(hands(b), by_hand * 76 / 100);
            assert_eq!((&a.inputs, &a.outputs), (&b.inputs, &b.outputs));
        }
        // The harvester and the herbicide of 1965 are another matter.
        let (a, b) = (
            method(&off, farm, "green_revolution"),
            method(&on, farm, "green_revolution"),
        );
        assert_eq!(a.jobs, b.jobs);
    }
}

#[test]
fn the_two_act_together_and_on_nothing_else() {
    let (off, on) = (
        data(""),
        data("tractor_cost_by_source,tractor_harvest_by_source"),
    );
    near(
        a_year(&on, "grain_farm", "mechanized", "fuel", false),
        340.0,
    );
    near(
        a_year(&on, "grain_farm", "mechanized", "grain", true),
        6000.0,
    );
    for (a, b) in off.catalogue.buildings.iter().zip(&on.catalogue.buildings) {
        if FARMS.iter().any(|(f, _, _)| *f == a.key) {
            continue;
        }
        for (m, n) in a.methods.iter().zip(&b.methods) {
            assert_eq!((&m.inputs, &m.outputs), (&n.inputs, &n.outputs));
        }
    }
}
