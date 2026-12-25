//! Grain, maize and rice farms change method only where the country sells the harvest (switch
//! `staple_farms_switch_if_sold`, off; docs/trades-1925.pt-BR.md, "Só moderniza quem vende").

use std::path::PathBuf;
use std::sync::Arc;

use bf_sim::data::GameData;
use bf_sim::econ::state::{Project, YearRecord};
use bf_sim::econ::yearly::{MethodSwitches, SwitchRule, unsold};
use bf_sim::game::GameWorld;
use laplace_schelling::schedule::{System, TickCtx};
use laplace_schelling::{Date, Fixed};

const STAPLES: [&str; 3] = ["grain_farm", "maize_farm", "rice_paddy"];

fn milli(n: i64) -> Fixed {
    Fixed::from_int(n) / 1000
}

/// The world of 1925 with every plant at `used` per mille, `sold` per mille of every good sold
/// and funds that can pay any switch.
fn world(d: &GameData, used: i64, sold: i64) -> GameWorld {
    let mut w = d.new_world();
    for r in &mut w.econ.regions {
        for p in &mut r.plants {
            p.utilization = milli(used);
        }
    }
    for m in &mut w.econ.markets {
        m.sell_ratio.fill(milli(sold));
        m.pool = Fixed::from_int(1_000_000_000);
    }
    // The first year keeps the methods of 1925: one year closed.
    w.econ.history.push(YearRecord {
        year: 1949,
        market: 0,
        population: 0,
        gdp: Fixed::ZERO,
        literacy: Fixed::ZERO,
        urban: Fixed::ZERO,
        basic_needs: Fixed::ZERO,
    });
    w
}

/// The plants that change method in January 1950, those of the staple farms and the others.
fn switched(d: &GameData, mut w: GameWorld, if_sold: bool) -> (Vec<usize>, Vec<usize>) {
    let rule = MethodSwitches {
        rule: SwitchRule {
            cat: Arc::clone(&d.catalogue),
            tree: None,
            wage_floor: false,
            fixed_methods: true,
            loop_fix: false,
            fear_keeps: false,
            own_input: false,
            input_loss: false,
            scarcity: false,
            by_level: false,
            family_hours: false,
            real_loss: false,
            tractor: false,
            if_sold,
        },
    };
    let methods = |w: &GameWorld| -> Vec<(u16, u8)> {
        let plants = w.econ.regions.iter().flat_map(|r| &r.plants);
        plants.map(|p| (p.kind, p.method)).collect()
    };
    let before = methods(&w);
    let ctx = TickCtx {
        date: Date::new(1950, 1, 1),
        tick: 1,
        seed: 7,
        stream: 0,
    };
    let changes = rule.compute(&ctx, &w);
    rule.apply(&ctx, changes, &mut w);
    let after = methods(&w);
    let staple = |k: u16| STAPLES.contains(&d.catalogue.buildings[usize::from(k)].key.as_str());
    (0..before.len())
        .filter(|&i| before[i] != after[i])
        .partition(|&i| staple(before[i].0))
}

fn data() -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, "").unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_farm_whose_harvest_finds_no_buyer_keeps_its_method() {
    let d = data();
    // Every harvest sold: the rule holds nobody.
    let off = switched(&d, world(&d, 1000, 1000), false);
    assert!(!off.0.is_empty() && !off.1.is_empty());
    assert_eq!(switched(&d, world(&d, 1000, 1000), true), off);
    // Half the land idle, or a fifth of the harvest left over: no staple farm moves. The money
    // it leaves in the fund may pay for others, and holds none of them.
    for (used, sold) in [(500, 1000), (1000, 800)] {
        let off = switched(&d, world(&d, used, sold), false);
        let on = switched(&d, world(&d, used, sold), true);
        assert!(!off.0.is_empty() && on.0.is_empty());
        assert!(off.1.iter().all(|i| on.1.contains(i)));
    }
}

#[test]
fn a_method_the_government_ordered_is_not_held() {
    let d = data();
    let kind = d.catalogue.building("grain_farm").unwrap() as u16;
    let mut w = world(&d, 500, 1000);
    // A country with grain farms worked by hand, under a law that lets it order.
    let r = w.econ.regions.iter().find(|r| {
        r.market > 0 && (r.plants.iter()).any(|p| p.kind == kind && p.method == 0 && p.levels > 0)
    });
    let mi = usize::from(r.unwrap().market);
    w.econ.markets[mi].laws.effects[0].state_ownership = Fixed::ONE;
    w.industry.set_method(mi, kind, Some(1));
    assert!(!switched(&d, w, true).0.is_empty());
}

#[test]
fn the_bar_is_nine_tenths_of_the_levels_built_and_being_built() {
    let d = data();
    let kind = d.catalogue.building("grain_farm").unwrap();
    let shut = |w: &GameWorld, mi: usize| unsold(&d.catalogue, &w.econ)[mi][kind];
    let mut w = world(&d, 900, 1000);
    let region = (0..w.econ.regions.len())
        .find(|&i| w.econ.regions[i].levels_of(kind as u16) > 0)
        .unwrap();
    let mi = usize::from(w.econ.regions[region].market);
    assert!(!shut(&w, mi));
    // A level under construction counts as idle.
    w.econ.markets[mi].queue.push(Project {
        region: region as u32,
        kind: kind as u16,
        method: 0,
        public: false,
        points: Fixed::ONE,
        left: Fixed::ONE,
    });
    assert!(shut(&w, mi));
    // The use and the sales count together.
    assert!(shut(&world(&d, 940, 950), mi));
    assert!(!shut(&world(&d, 960, 950), mi));
    // No other kind of plant is ever held.
    let all = unsold(&d.catalogue, &world(&d, 100, 100).econ);
    for (k, b) in d.catalogue.buildings.iter().enumerate() {
        let held = all.iter().any(|m| m[k]);
        assert_eq!(held, STAPLES.contains(&b.key.as_str()), "{}", b.key);
    }
}
