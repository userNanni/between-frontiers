//! The economy catalogue is consistent: every reference resolves, every land use and deposit
//! has its building, every method only uses goods that exist by its year, and every good is
//! made by something and used by something.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use bf_sim::economy::{
    BUILDING_GROUPS, BuildingsFile, GOOD_CATEGORIES, GoodsFile, NeedsFile, PROFESSIONS,
    PurchasesFile,
};
use bf_sim::resources::{FARMS, RESOURCES};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn load<T: serde::de::DeserializeOwned>(path: &str) -> T {
    let text = std::fs::read_to_string(root().join(path)).unwrap();
    ron::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

struct Catalogue {
    goods: GoodsFile,
    buildings: BuildingsFile,
    needs: NeedsFile,
    purchases: PurchasesFile,
}

fn catalogue() -> Catalogue {
    Catalogue {
        goods: load("data/economy/goods.ron"),
        buildings: load("data/economy/buildings.ron"),
        needs: load("data/economy/needs.ron"),
        purchases: load("data/economy/purchases.ron"),
    }
}

#[test]
fn references_resolve() {
    let c = catalogue();
    let mut since = BTreeMap::new();
    for g in &c.goods.goods {
        assert!(
            GOOD_CATEGORIES.contains(&g.category.as_str()),
            "{}: category {}",
            g.key,
            g.category
        );
        assert!(
            since.insert(g.key.as_str(), g.available_from).is_none(),
            "duplicate good {}",
            g.key
        );
        assert!(g.base_price > 0, "{}", g.key);
    }
    let mut keys = BTreeSet::new();
    for b in &c.buildings.buildings {
        assert!(keys.insert(b.key.as_str()), "duplicate building {}", b.key);
        assert!(
            BUILDING_GROUPS.contains(&b.group.as_str()),
            "{}: group",
            b.key
        );
        assert!(!b.methods.is_empty(), "{} has no method", b.key);
        for m in &b.methods {
            for (good, qty) in m.inputs.iter().chain(&m.outputs) {
                let from = since
                    .get(good.as_str())
                    .unwrap_or_else(|| panic!("{}/{}: unknown good {good}", b.key, m.key));
                assert!(
                    *from <= m.available_from,
                    "{}/{} ({}) uses {good}, available from {from}",
                    b.key,
                    m.key,
                    m.available_from
                );
                assert!(*qty > 0.0, "{}/{}: {good}", b.key, m.key);
            }
            // Only the work of a monument makes nothing: it names the construction in the queue.
            let monument = b.key == bf_sim::monuments::BUILDING;
            assert_eq!(
                m.outputs.is_empty(),
                monument,
                "{}/{}: only a monument makes nothing",
                b.key,
                m.key
            );
            for (p, n) in &m.jobs {
                assert!(
                    PROFESSIONS.contains(&p.as_str()),
                    "{}/{}: profession {p}",
                    b.key,
                    m.key
                );
                assert!(*n > 0);
            }
        }
    }
    for n in &c.needs.needs {
        assert!((1..=4).contains(&n.tier), "{}", n.key);
        for (good, w) in &n.goods {
            assert!(
                since.contains_key(good.as_str()),
                "need {}: unknown good {good}",
                n.key
            );
            assert!(*w > 0.0);
        }
    }
}

#[test]
fn every_land_use_and_deposit_has_its_building() {
    let c = catalogue();
    for farm in FARMS {
        let n = c
            .buildings
            .buildings
            .iter()
            .filter(|b| b.farm.as_deref() == Some(farm))
            .count();
        assert_eq!(n, 1, "land use {farm}");
    }
    for res in RESOURCES {
        let n = c
            .buildings
            .buildings
            .iter()
            .filter(|b| b.resource.as_deref() == Some(res))
            .count();
        assert!(n >= 1, "deposit {res} has no building");
    }
}

#[test]
fn every_good_is_made_and_used() {
    let c = catalogue();
    let made: BTreeSet<&str> = c
        .buildings
        .buildings
        .iter()
        .flat_map(|b| &b.methods)
        .flat_map(|m| &m.outputs)
        .map(|(g, _)| g.as_str())
        .collect();
    let used: BTreeSet<&str> = c
        .buildings
        .buildings
        .iter()
        .flat_map(|b| &b.methods)
        .flat_map(|m| &m.inputs)
        .map(|(g, _)| g.as_str())
        .chain(
            c.needs
                .needs
                .iter()
                .flat_map(|n| &n.goods)
                .map(|(g, _)| g.as_str()),
        )
        .collect();
    // Armies and the state consume these from the war and politics phases on; the state buys
    // what public services make, and construction is bought by the queue of works.
    let consumed_later = ["military", "capital", "public"];
    for g in &c.goods.goods {
        assert!(made.contains(g.key.as_str()), "nothing makes {}", g.key);
        if !consumed_later.contains(&g.category.as_str()) {
            assert!(used.contains(g.key.as_str()), "nothing uses {}", g.key);
        }
    }
}

#[test]
fn local_goods_clear_by_state_and_freight_joins_shipping_plants() {
    let c = catalogue();
    let cat =
        bf_sim::econ::Catalogue::build(&c.goods, &c.buildings, &c.needs, &c.purchases).unwrap();
    // The client's infrastructure lens (`map::lens::LOCAL_GOODS`) relies on this order.
    let keys: Vec<&str> = cat
        .local
        .iter()
        .map(|&g| cat.goods[g as usize].key.as_str())
        .collect();
    assert_eq!(keys, ["electricity", "transportation"]);
    for &g in &cat.local {
        assert!(
            !cat.goods[g as usize].tradable,
            "a local good is not traded abroad"
        );
    }
    let freight = cat.freight.expect("transport exists");
    // Every mine, farm and factory that ships goods pays freight; services and power do not.
    for b in &cat.buildings {
        let ships = c
            .purchases
            .groups
            .iter()
            .any(|g| g.group == b.group && g.freight > 0);
        for m in &b.methods {
            let sells_goods = m
                .outputs
                .iter()
                .any(|(g, _)| cat.goods[*g as usize].tradable);
            if ships && sells_goods {
                assert!(
                    m.freight > laplace_schelling::Fixed::ZERO,
                    "{}.{}",
                    b.key,
                    m.key
                );
                assert!(
                    m.inputs.iter().any(|(g, _)| *g == freight),
                    "{}.{}",
                    b.key,
                    m.key
                );
            } else {
                assert_eq!(
                    m.freight,
                    laplace_schelling::Fixed::ZERO,
                    "{}.{}",
                    b.key,
                    m.key
                );
            }
        }
    }
}

#[test]
fn purchases_cover_every_group_and_spend_all_the_money() {
    let c = catalogue();
    let p = &c.purchases;
    for group in BUILDING_GROUPS {
        let n = p.groups.iter().filter(|g| g.group == *group).count();
        assert_eq!(n, 1, "group {group} listed {n} times in purchases.ron");
    }
    let baskets = [("state", &p.state), ("upkeep", &p.upkeep)]
        .into_iter()
        .chain(p.groups.iter().map(|g| (g.group.as_str(), &g.construction)));
    for (name, basket) in baskets {
        let total: i64 = basket.iter().map(|(_, share)| share).sum();
        assert_eq!(total, 1000, "{name}: shares add up to {total} per mille");
    }
}

/// FX1: whatever somebody builds has its own cost; what nobody builds, or adds no value, has none.
#[test]
fn every_building_somebody_builds_has_its_own_cost() {
    for b in &catalogue().buildings.buildings {
        let built = !b.informal && !b.traditional && b.key != bf_sim::monuments::BUILDING;
        assert_eq!(b.capital_years.is_some(), built, "{}", b.key);
        assert!(b.capital_years.is_none_or(|y| y > 0.0), "{}", b.key);
    }
}

#[test]
fn the_switch_gives_a_level_its_own_cost() {
    use bf_sim::econ::monthly::level_capital;
    use laplace_schelling::Fixed;
    let load = |switches: &str| {
        bf_sim::data::GameData::load_with(&root(), switches)
            .unwrap_or_else(|e| panic!("{e}"))
            .catalogue
    };
    let (off, on) = (load(""), load("cost_by_building"));
    assert!(off.buildings.iter().all(|b| b.capital_years.is_none()));
    let cost = |c: &bf_sim::econ::catalogue::Catalogue, key: &str| {
        level_capital(c, c.building(key).unwrap(), 0, Fixed::ONE).to_f64_lossy()
    };
    for b in &on.buildings {
        let (before, after) = (cost(&off, &b.key), cost(&on, &b.key));
        let years = b.capital_years.map_or(3.0, |y| y.to_f64_lossy());
        assert!(
            (after - before * years / 3.0).abs() <= before * 1e-3 + 1e-3,
            "{}: {before} to {after} at {years} years",
            b.key
        );
    }
    assert!(cost(&on, "railway") > cost(&off, "railway"));
    assert!(cost(&on, "trade_center") < cost(&off, "trade_center"));
}
