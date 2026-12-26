//! EF1, the last plant of a kind in a country (switches `last_plant_upkeep` and
//! `builder_from_goods`, off; docs/economy.pt-BR.md, "A última fábrica de um tipo"): a last level
//! that earns is kept while the fund pays for its wear, and a country without a building trade
//! raises its first builder from goods and hands that somebody is paid for.

use std::path::PathBuf;
use std::sync::Arc;

use bf_sim::data::GameData;
use bf_sim::econ::construction::{Waiting, deliver};
use bf_sim::econ::last_plant::{builds, mend, raise_first_builders, without_builder};
use bf_sim::econ::state::Project;
use bf_sim::econ::yearly::Yearly;
use bf_sim::game::{GameWorld, Session};
use laplace_schelling::schedule::{System, TickCtx};
use laplace_schelling::{Date, Fixed};

fn world() -> (GameData, GameWorld) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = GameData::load_with(&root, "").unwrap_or_else(|e| panic!("{e}"));
    let w = d.new_world();
    (d, w)
}

fn yearly(d: &GameData, on: bool) -> Yearly {
    Yearly {
        by_level: false,
        tractor: false,
        bank_borders: None,
        family_hours: false,
        real_loss: false,
        if_sold: false,
        cat: Arc::clone(&d.catalogue),
        tree: None,
        wage_floor: false,
        foreign_contract: false,
        media: None,
        fixed_methods: false,
        loop_fix: false,
        fear_keeps: false,
        dividend: None,
        own_input: false,
        // The methods stay as they are: only the wear is under test.
        gradual: true,
        scarcity: false,
        input_loss: false,
        last_plant_upkeep: on,
        farm_gap: false,
        taxes_climb_back: false,
        taxes_come_down: false,
        hand_farms: false,
    }
}

/// A country's market and a region of it with labourers.
fn place(w: &GameWorld) -> (usize, usize) {
    let ri = (0..w.econ.regions.len())
        .find(|&i| {
            let r = &w.econ.regions[i];
            !r.colony && r.pops[bf_sim::econ::prof::LABORER].size > 100_000
        })
        .expect("a region with labourers");
    (usize::from(w.econ.regions[ri].market), ri)
}

/// Leaves a single level of `kind` in market `mi`, at `ri`, new and earning.
fn single(w: &mut GameWorld, mi: usize, ri: usize, kind: u16) {
    for r in &mut w.econ.regions {
        if usize::from(r.market) == mi {
            for p in r.plants.iter_mut().filter(|p| p.kind == kind) {
                p.levels = 0;
            }
        }
    }
    let p = w.econ.regions[ri].plant_mut(kind);
    p.levels = 1;
    p.wear = Fixed::ZERO;
    p.losing_weeks = 0;
    p.profit = Fixed::from_int(100_000);
}

/// Januaries until the level is gone, up to 80, with `pool` in the fund each year; and what the
/// fund ordered.
fn januaries(on: bool, pool: i64, profit: i64) -> (Option<i32>, bool) {
    let (d, mut w) = world();
    let kind = d.catalogue.building("power_plant").unwrap() as u16;
    let (mi, ri) = place(&w);
    single(&mut w, mi, ri, kind);
    w.econ.regions[ri].plant_mut(kind).profit = Fixed::from_int(profit);
    let y = yearly(&d, on);
    let mut ordered = false;
    for n in 1..=80 {
        let m = &mut w.econ.markets[mi];
        m.pool = Fixed::from_int(pool);
        m.construction.fill(Fixed::ZERO);
        m.buy_ratio.fill(Fixed::ONE);
        let ctx = TickCtx {
            date: Date::new(1925 + n, 1, 1),
            tick: 1,
            seed: 7,
            stream: 0,
        };
        let c = y.compute(&ctx, &w);
        y.apply(&ctx, c, &mut w);
        ordered |= w.econ.markets[mi]
            .construction
            .iter()
            .any(|q| q.is_positive());
        if w.econ.regions[ri].plant_mut(kind).levels == 0 {
            return (Some(n), ordered);
        }
    }
    (None, ordered)
}

#[test]
fn a_last_level_that_earns_is_kept_while_the_fund_pays() {
    const RICH: i64 = 1_000_000_000_000;
    assert_eq!(januaries(false, RICH, 100_000), (Some(67), false));
    assert_eq!(januaries(true, RICH, 100_000), (None, true));
    // No cash, or no profit: it wears out as before, and nothing is ordered.
    assert_eq!(januaries(true, 0, 100_000), (Some(67), false));
    assert_eq!(januaries(true, RICH, -1), (Some(67), false));
    // Cash for a part of it: a longer life, not an endless one or a free one.
    let (life, ordered) = januaries(true, 200_000, 100_000);
    assert!(ordered);
    assert!(life.is_none_or(|n| n > 67), "{life:?}");
}

/// A year of `upkeep_replaces_wear` over a market's only private plant, 100 levels, with `pool` in
/// the fund each month: the wear left to it, and what the fund paid.
fn mended(pool: i64, profit: i64) -> (Fixed, Fixed) {
    let (d, mut w) = world();
    let kind = d.catalogue.building("power_plant").unwrap() as u16;
    let (mi, ri) = place(&w);
    for r in &mut w.econ.regions {
        if usize::from(r.market) == mi {
            r.plants.iter_mut().for_each(|p| p.levels = 0);
        }
    }
    let p = w.econ.regions[ri].plant_mut(kind);
    (p.levels, p.wear, p.profit) = (100, Fixed::ZERO, Fixed::from_int(profit));
    w.econ.markets[mi].buy_ratio.fill(Fixed::ONE);
    let mut cost = Fixed::ZERO;
    for month in 1..=12 {
        w.econ.markets[mi].pool = Fixed::from_int(pool);
        w.econ.markets[mi].construction.fill(Fixed::ZERO);
        let done = mend(&d.catalogue, &w, 150, month, false);
        cost += done.cost(mi);
        done.apply(&mut w.econ);
        let ordered = (w.econ.markets[mi].construction.iter()).any(|q| q.is_positive());
        assert_eq!(ordered, done.cost(mi).is_positive());
    }
    (w.econ.regions[ri].plant_mut(kind).wear, cost)
}

#[test]
fn the_fund_makes_good_a_years_wear_by_month_and_what_it_cannot_pay_stays() {
    const RICH: i64 = 1_000_000_000_000;
    let year = Fixed::from_ratio(3, 2);
    let (left, all) = mended(RICH, 100_000);
    assert!(left < Fixed::from_ratio(1, 100), "{left:?}");
    assert!(all.is_positive());
    // No cash, or no profit: the whole 1.5 levels wear out, and nothing is paid.
    assert_eq!(mended(0, 100_000), (year, Fixed::ZERO));
    assert_eq!(mended(RICH, -1), (year, Fixed::ZERO));
    // Cash for a part of it: never more than the fund holds.
    let month = all.to_int_floor() / 24;
    let (left, cost) = mended(month, 100_000);
    assert!(left.is_positive() && left < year, "{left:?}");
    assert!(cost <= Fixed::from_int(month * 12));
}

#[test]
fn the_switches_reach_the_catalogue_and_the_tree() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let load = |rules| GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    let (off, on) = (
        load(""),
        load("households_spend_spare,upkeep_replaces_wear,mechanized_works_by_technology"),
    );
    assert_eq!(off.catalogue.replaced_wear, None);
    assert_eq!(on.catalogue.replaced_wear, Some(150));
    assert!(on.catalogue.spare_ceiling > off.catalogue.spare_ceiling);
    let kind = off.catalogue.building("construction_sector").unwrap();
    let builders = |d: &GameData| {
        let w = d.new_world();
        let tree = d.tree.as_ref().expect("a technology tree");
        (0..w.countries.len())
            .filter(|&c| w.research.can_build(tree, c, kind, 1))
            .count()
    };
    assert_eq!(builders(&off), off.new_world().countries.len());
    assert_eq!(builders(&on), 0);
}

/// A country without a builder raises one in half a year: the wages leave the fund and reach the
/// labourers to the last unit, and the materials wait to be bought like any work's.
#[test]
fn the_first_builder_goes_up_and_no_money_is_made() {
    let (d, mut w) = world();
    let cat = &d.catalogue;
    let kind = cat.building("construction_sector").unwrap();
    assert!(builds(cat, kind));
    let (mi, ri) = place(&w);
    assert!(!without_builder(cat, &w.econ)[mi]);
    let project = |public| Project {
        region: ri as u32,
        kind: kind as u16,
        method: 0,
        public,
        points: Fixed::from_int(60_000),
        left: Fixed::from_int(60_000),
    };
    let m = &mut w.econ.markets[mi];
    m.queue = vec![project(false)];
    m.construction.fill(Fixed::ZERO);
    m.buy_ratio.fill(Fixed::ONE);
    m.pool = Fixed::from_int(1_000_000_000_000);
    // With a builder in the country nothing happens: the work waits for its points.
    raise_first_builders(cat, &mut w, false, None);
    assert_eq!(w.econ.markets[mi].queue[0].left, Fixed::from_int(60_000));
    for r in &mut w.econ.regions {
        if usize::from(r.market) == mi {
            r.plant_mut(kind as u16).levels = 0;
        }
    }
    assert!(without_builder(cat, &w.econ)[mi]);
    let money = |w: &GameWorld| {
        let savings: Fixed = w
            .econ
            .regions
            .iter()
            .flat_map(|r| r.pops.iter())
            .map(|p| p.savings)
            .sum();
        savings + w.econ.markets.iter().map(|m| m.pool).sum::<Fixed>()
    };
    let (before, pool) = (money(&w), w.econ.markets[mi].pool);
    let mut months = 0;
    while w.econ.markets[mi].queue[0].left > Fixed::ZERO {
        raise_first_builders(cat, &mut w, false, None);
        months += 1;
        assert!(months <= 7, "the work does not end");
        assert_eq!(money(&w), before, "month {months}");
    }
    assert!(months >= 6);
    let m = &mut w.econ.markets[mi];
    assert!(m.pool < pool, "nobody paid the hands");
    let ordered = m.construction.iter().filter(|q| q.is_positive()).count();
    assert_eq!(ordered, cat.buildings[kind].methods[0].inputs.len());
    // The week takes it out of the queue, with no point on the market.
    let done = deliver(m, Fixed::ZERO, Fixed::ONE, Waiting::default());
    assert_eq!(done.done.len(), 1);
    assert_eq!(done.private_cost, Fixed::ZERO);
}

/// An empty fund raises nothing, a missing material slows the work, and land the enemy holds waits.
#[test]
fn the_first_builder_needs_money_materials_and_land() {
    let (d, w) = world();
    let cat = &d.catalogue;
    let kind = cat.building("construction_sector").unwrap() as u16;
    let (mi, ri) = place(&w);
    let left = |pool: i64, buy: Fixed, held: bool| {
        let mut w = w.clone();
        for r in &mut w.econ.regions {
            if usize::from(r.market) == mi {
                r.plant_mut(kind).levels = 0;
            }
        }
        let m = &mut w.econ.markets[mi];
        m.queue = vec![Project {
            region: ri as u32,
            kind,
            method: 0,
            public: false,
            points: Fixed::from_int(60_000),
            left: Fixed::from_int(60_000),
        }];
        m.buy_ratio.fill(buy);
        m.pool = Fixed::from_int(pool);
        let mut stopped = vec![false; w.econ.regions.len()];
        stopped[ri] = !held;
        raise_first_builders(cat, &mut w, false, Some(&stopped));
        assert!(w.econ.markets[mi].pool >= Fixed::ZERO);
        w.econ.markets[mi].queue[0].left
    };
    const RICH: i64 = 1_000_000_000_000;
    let all = Fixed::from_int(60_000);
    let full = left(RICH, Fixed::ONE, true);
    assert_eq!(full, Fixed::from_int(50_000));
    assert_eq!(left(0, Fixed::ONE, true), all);
    assert_eq!(left(RICH, Fixed::ONE, false), all);
    let short = left(RICH, Fixed::from_ratio(1, 2), true);
    assert!(short > full && short < all, "{short:?}");
}

/// Materials short all along slow the work, and it still ends: no last stretch is left over.
#[test]
fn a_short_material_does_not_keep_the_first_builder_from_ending() {
    let (d, mut w) = world();
    let cat = &d.catalogue;
    let kind = cat.building("construction_sector").unwrap() as u16;
    let (mi, ri) = place(&w);
    for r in &mut w.econ.regions {
        if usize::from(r.market) == mi {
            r.plant_mut(kind).levels = 0;
        }
    }
    let m = &mut w.econ.markets[mi];
    m.queue = vec![Project {
        region: ri as u32,
        kind,
        method: 0,
        public: false,
        points: Fixed::from_ratio(2_328_729, 10),
        left: Fixed::from_ratio(2_328_729, 10),
    }];
    m.buy_ratio.fill(Fixed::from_ratio(97, 100));
    m.buy_ratio[cat.good("tools").unwrap() as usize] = Fixed::ZERO;
    m.pool = Fixed::from_int(1_000_000_000_000);
    let mut months = 0;
    while w.econ.markets[mi].queue[0].left > Fixed::ZERO {
        raise_first_builders(cat, &mut w, false, None);
        months += 1;
        assert!(months <= 8, "left {:?}", w.econ.markets[mi].queue[0].left);
    }
    assert!(months > 6);
}

/// Two years of the whole game from 1925 with every builder of Iceland gone: whether it has one
/// again, and whether a microstate that never had one, and whose market sells no tools, has one
/// built or on its way.
fn two_years(on: bool) -> (bool, bool) {
    let (d, mut w) = world();
    let cat = &d.catalogue;
    let kind = cat.building("construction_sector").unwrap() as u16;
    let market = |w: &GameWorld, tag: &str| {
        w.countries
            .iter()
            .position(|(_, c)| c.tag == tag)
            .unwrap_or_else(|| panic!("{tag}"))
    };
    let (isl, lie) = (market(&w, "ISL"), market(&w, "LIE"));
    for r in &mut w.econ.regions {
        if usize::from(r.market) == isl {
            r.plant_mut(kind).levels = 0;
        }
    }
    w.econ.markets[isl].queue.clear();
    assert!(without_builder(cat, &w.econ)[isl] && without_builder(cat, &w.econ)[lie]);
    let mut rules = d.rules();
    rules.switches.builder_from_goods = on;
    let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(rules));
    s.sim.run_until(Date::new(1927, 1, 1));
    let w = s.world();
    let without = without_builder(cat, &w.econ);
    let coming = |mi: usize| w.econ.markets[mi].queue.iter().any(|p| p.kind == kind);
    (!without[isl], !without[lie] || coming(lie))
}

#[test]
fn with_the_switch_a_country_without_a_builder_builds_again() {
    assert_eq!(two_years(true), (true, true));
}

#[test]
fn without_the_switch_it_never_does() {
    assert!(!two_years(false).0);
}
