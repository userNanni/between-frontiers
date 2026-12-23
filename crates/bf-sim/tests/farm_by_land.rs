//! GT2, the farms of 1925 by their hands and their land (switch `farm_by_land`, off;
//! docs/land-people.pt-BR.md, "A fazenda de 1925 pela terra (GT2)").

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::{prof, week, workers};
use bf_sim::game::GameWorld;
use bf_sim::save_format::{decode_world, encode_world};
use laplace_schelling::Fixed;
use laplace_schelling::hash::hash_of;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

/// Peasants of a country's own states without a farm, as a share of them.
fn without_a_farm(w: &GameWorld, tag: &str) -> f64 {
    let mi = w.country_by_tag(tag).unwrap().index();
    let (mut idle, mut all) = (0, 0);
    for r in &w.econ.regions {
        if usize::from(r.market) == mi && !r.colony {
            let p = &r.pops[prof::PEASANT];
            all += workers(p.size);
            idle += (workers(p.size) - p.employed).max(0);
        }
    }
    idle as f64 / all.max(1) as f64
}

/// Hands on the farms of a country's own states, as a share of its workers.
fn on_farms(d: &GameData, w: &GameWorld, tag: &str) -> f64 {
    let mi = w.country_by_tag(tag).unwrap().index();
    let (mut hands, mut all) = (0, 0);
    for r in &w.econ.regions {
        if usize::from(r.market) == mi && !r.colony {
            all += workers(r.population());
            for p in &r.plants {
                let b = &d.catalogue.buildings[usize::from(p.kind)];
                if b.farm.is_some() {
                    hands += b.methods[usize::from(p.method)].workers * p.levels;
                }
            }
        }
    }
    hands as f64 / all.max(1) as f64
}

/// Off, no state keeps a size. On, the farms hold the workers the census gives to the land, but
/// for the slack the seed leaves in every trade; the jobless of the towns are labourers, not
/// peasants without a farm; and a level in China holds much less land than one in the United
/// States.
#[test]
fn whoever_works_the_land_has_a_farm() {
    let (d, d_on) = (data(""), data("farm_by_land"));
    let off = d.new_world();
    assert!(off.farm_land.is_empty());
    assert!(off.econ.regions.iter().all(|r| r.land_size() == Fixed::ONE));
    let on = d_on.new_world();
    // `workforce` of data/scenario/1925/population.ron.
    let census = [
        ("USA", 0.24),
        ("RAJ", 0.73),
        ("CHN", 0.79),
        ("GER", 0.305),
        ("FRA", 0.38),
        ("ITA", 0.56),
        ("JAP", 0.51),
        ("BRA", 0.69),
    ];
    for (tag, share) in census {
        let before = on_farms(&d, &off, tag) / share;
        let after = on_farms(&d_on, &on, tag) / share;
        assert!(
            before < 0.5 && (0.88..=1.0).contains(&after),
            "{tag}: {before:.2} -> {after:.2} of the census"
        );
    }
    for tag in ["RAJ", "CHN", "USA"] {
        let (before, after) = (without_a_farm(&off, tag), without_a_farm(&on, tag));
        assert!(
            before > 0.5 && after < 0.25,
            "{tag}: {before:.2} -> {after:.2}"
        );
    }
    let size = |tag: &str| {
        let mi = on.country_by_tag(tag).unwrap().index();
        let own: Vec<Fixed> = on
            .econ
            .regions
            .iter()
            .filter(|r| usize::from(r.market) == mi && !r.colony && r.farm_land > Fixed::ZERO)
            .map(|r| r.farm_land)
            .collect();
        let n = own.len() as i64;
        own.into_iter().fold(Fixed::ZERO, |a, x| a + x) / n.max(1)
    };
    assert!(
        size("CHN") * 5 < size("USA"),
        "{:?} {:?}",
        size("CHN"),
        size("USA")
    );
}

/// The farms work the state's cropland, all of it and no more.
#[test]
fn the_farms_share_the_cropland() {
    let d = data("farm_by_land");
    let w = d.new_world();
    let cat = &d.catalogue;
    for (ri, r) in w.econ.regions.iter().enumerate() {
        if r.farm_land <= Fixed::ZERO {
            continue;
        }
        for p in &r.plants {
            let b = &cat.buildings[usize::from(p.kind)];
            let Some(f) = b.farm else { continue };
            if !bf_sim::resources::on_cropland(bf_sim::resources::FARMS[usize::from(f)]) {
                continue;
            }
            let ceiling: i64 = r.land.iter().filter(|l| l.0 == f).map(|l| l.1).sum();
            assert!(
                p.levels <= ceiling,
                "{ri} {}: {} > {ceiling}",
                b.key,
                p.levels
            );
        }
    }
}

/// The family eats from its own harvest first and sells the rest: never more than a ration a
/// head, never the whole harvest (the tools have to be paid), and only with the switch on.
#[test]
fn the_family_eats_first_and_sells_the_rest() {
    let (d, d_on) = (data(""), data("farm_by_land"));
    let off = d.new_world();
    for r in &off.econ.regions {
        let m = &off.econ.markets[usize::from(r.market)];
        assert_eq!(week::own_table(&d.catalogue, r, m).food, Fixed::ZERO);
    }
    let on = d_on.new_world();
    let cat = &d_on.catalogue;
    let need = cat.staple_need.expect("a staple need");
    let china = on.country_by_tag("CHN").unwrap().index();
    let (mut eaten, mut ration) = (0.0, 0.0);
    for (ri, r) in on.econ.regions.iter().enumerate() {
        let m = &on.econ.markets[usize::from(r.market)];
        let table = week::own_table(cat, r, m);
        // `per_capita` is per million people.
        let peasants = r.pops[prof::PEASANT].size as f64;
        let full = cat.needs[need].per_capita.to_f64_lossy() * peasants / 1e6;
        let food = table.food.to_f64_lossy();
        assert!(food <= full * 1.001 + 0.01, "{ri}: {food} > {full}");
        assert!(table.share < Fixed::ONE, "{ri}: nothing left to sell");
        if usize::from(r.market) == china {
            eaten += food;
            ration += full;
        }
    }
    assert!(eaten > ration * 0.5, "China: {eaten:.0} of {ration:.0}");
}

#[test]
fn a_save_keeps_the_land_of_a_farm() {
    let w = data("farm_by_land").new_world();
    let back = decode_world(&encode_world(&w, None).unwrap()).unwrap();
    assert_eq!(back, w);
    assert_eq!(hash_of(&back), hash_of(&w));
}
