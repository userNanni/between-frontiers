//! IS1, the industry and the services of 1925 by the census (switch `trades_by_census`, off;
//! docs/land-people.pt-BR.md, "A fábrica e o serviço de 1925 pelo censo (IS1)").

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::sectors::{INDUSTRY, SERVICES};
use bf_sim::econ::workers;
use bf_sim::game::GameWorld;
use bf_sim::save_format::{decode_world, encode_world};
use laplace_schelling::Fixed;
use laplace_schelling::hash::hash_of;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

/// The farm rules this one is made for, and how rd1 fills the jobs.
const FIELD: &str = "jobs_beyond_town_room,farm_by_land,farm_wage_picks_method";

/// Percent of a country's own workers with a job in farms, in industry with the mines, and in
/// services with the state's servants.
fn shares(d: &GameData, w: &GameWorld, tag: &str) -> [f64; 3] {
    let mi = w.country_by_tag(tag).unwrap().index();
    let (mut hands, mut all) = ([0i64; 3], 0);
    for r in &w.econ.regions {
        if usize::from(r.market) == mi && !r.colony {
            all += workers(r.population());
            for p in &r.plants {
                let b = &d.catalogue.buildings[usize::from(p.kind)];
                let at = match b.sector {
                    Some(SERVICES) => 2,
                    None if b.farm.is_some() => 0,
                    _ => 1,
                };
                hands[at] += b.methods[usize::from(p.method)].workers * p.levels;
            }
        }
    }
    // The state's servants, soldiers and clergy (`monthly::STATE_SHARE`).
    hands[2] += all * 27 / 1000;
    let total = hands.iter().sum::<i64>().max(1) as f64;
    hands.map(|h| h as f64 * 100.0 / total)
}

/// Off, one productivity for both. On, the jobs of the three countries the rule was judged by
/// are split as the census says, and the farms keep theirs.
#[test]
fn the_jobs_of_1925_follow_the_census() {
    let (d, d_on) = (data(FIELD), data(&format!("{FIELD},trades_by_census")));
    let (off, on) = (d.new_world(), d_on.new_world());
    assert!(off.sectors.is_empty());
    assert!(!on.sectors.is_empty());
    // `workforce` of data/scenario/1925/population.ron: industry, services.
    for w in d.population.as_ref().unwrap().workforce.iter() {
        if w.colonies || !["ITA", "GER", "POL"].contains(&w.country.as_str()) {
            continue;
        }
        let (before, after) = (shares(&d, &off, &w.country), shares(&d_on, &on, &w.country));
        let census = [w.agriculture, w.industry, w.services].map(|x| f64::from(x) * 100.0);
        assert!(
            (after[1] - census[1]).abs() <= 3.0 && (after[2] - census[2]).abs() <= 3.0,
            "{}: {before:.1?} -> {after:.1?}, census {census:.1?}",
            w.country
        );
        assert!((after[0] - before[0]).abs() <= 1.5, "{}: farms", w.country);
    }
}

/// The two productivities stay around 1, by their mean weighted by the census's hands, so what
/// they have in common is in the country's own (`Region::tfp`), where the mines see it.
#[test]
fn the_two_productivities_are_held_around_one() {
    let d = data(&format!("{FIELD},trades_by_census"));
    let w = d.new_world();
    let mut seen = 0;
    for c in d.population.as_ref().unwrap().workforce.iter() {
        let Some(mi) = w.country_by_tag(&c.country).map(|i| i.index()) else {
            continue;
        };
        let hands = [c.industry, c.services].map(|x| f64::from(x).max(0.001));
        for r in &w.econ.regions {
            if usize::from(r.market) != mi || r.colony != c.colonies {
                continue;
            }
            let ln = r.trade_tfp.map(|x| x.to_f64_lossy().ln());
            let mean = (hands[0] * ln[0] + hands[1] * ln[1]) / (hands[0] + hands[1]);
            let at_bound = !(0.21..11.9).contains(&r.tfp.to_f64_lossy());
            assert!(at_bound || mean.abs() < 0.002, "{}: {ln:?}", c.country);
            seen += 1;
        }
    }
    assert!(seen > 100, "{seen}");
}

/// The save keeps the two productivities, the regions get their copies back, and the world goes
/// on the same.
#[test]
fn a_save_keeps_the_sectors() {
    let on = data(&format!("{FIELD},trades_by_census")).new_world();
    let back = decode_world(&encode_world(&on, None).unwrap()).unwrap();
    assert_eq!(back.sectors, on.sectors);
    assert_eq!(hash_of(&back), hash_of(&on));
    let own = |w: &GameWorld| {
        w.econ
            .regions
            .iter()
            .map(|r| r.trade_tfp)
            .collect::<Vec<_>>()
    };
    assert_eq!(own(&back), own(&on));
}

/// A plant works at its sector's productivity; a mine and a farm keep theirs.
#[test]
fn a_plant_follows_its_sector() {
    let d = data("");
    let mut r = d.new_world().econ.regions[0].clone();
    let of = |key: &str| &d.catalogue.buildings[d.catalogue.building(key).unwrap()];
    let keys = [
        "textile_mill",
        "construction_sector",
        "railway",
        "bank",
        "coal_mine",
        "grain_farm",
    ];
    let before = keys.map(|k| r.tfp_for(of(k)));
    r.trade_tfp[usize::from(INDUSTRY)] = Fixed::from_ratio(1, 2);
    r.trade_tfp[usize::from(SERVICES)] = Fixed::from_int(2);
    let after = keys.map(|k| r.tfp_for(of(k)));
    let by = [
        Fixed::from_ratio(1, 2),
        Fixed::from_ratio(1, 2),
        Fixed::from_int(2),
        Fixed::from_int(2),
        Fixed::ONE,
        Fixed::ONE,
    ];
    for i in 0..keys.len() {
        assert_eq!(after[i], before[i] * by[i], "{}", keys[i]);
    }
}
