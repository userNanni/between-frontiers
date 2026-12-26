//! PS1, the savings go with the person (switch `savings_follow_people`, off;
//! docs/state.pt-BR.md, "A poupança vai com a pessoa"): the month's moves between professions,
//! states and the army keep every market's savings to the last unit, and a pop that was empty
//! receives what its newcomers bring. Off, a pop's savings are scaled by its size.

use std::path::PathBuf;
use std::sync::Arc;

use bf_sim::data::GameData;
use bf_sim::econ::monthly::Labour;
use bf_sim::econ::prof;
use bf_sim::game::GameWorld;
use laplace_schelling::schedule::{System, TickCtx};
use laplace_schelling::{Date, Fixed};

fn labour(d: &GameData, savings_follow: bool) -> Labour {
    Labour {
        cat: Arc::clone(&d.catalogue),
        jobs_follow_use: false,
        laid_off_wait: false,
        colony_distance: false,
        colony_one_road: false,
        soldiers_follow: true,
        to_vacancy: false,
        savings_follow,
        from_all: false,
        lost_living: false,
        own_food: false,
        farm_pay: None,
    }
}

fn ctx(month: u8) -> TickCtx {
    TickCtx {
        date: Date::new(1925, month, 1),
        tick: 1,
        seed: 7,
        stream: 0,
    }
}

/// Raw units of savings by market.
fn by_market(w: &GameWorld) -> Vec<i128> {
    let mut out = vec![0i128; w.econ.markets.len()];
    for r in &w.econ.regions {
        for p in &r.pops {
            out[usize::from(r.market)] += i128::from(p.savings.raw());
        }
    }
    out
}

fn sizes(w: &GameWorld) -> Vec<i64> {
    let pops = w.econ.regions.iter().flat_map(|r| &r.pops);
    pops.map(|p| p.size).collect()
}

fn world() -> (GameData, GameWorld) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = GameData::load_with(&root, "war,forces").unwrap_or_else(|e| panic!("{e}"));
    let w = d.new_world();
    (d, w)
}

fn month(l: &Labour, w: &mut GameWorld, m: u8) {
    let c = l.compute(&ctx(m), w);
    l.apply(&ctx(m), c, w);
}

/// A year of moves with a call-up that multiplies the soldiers by ten and sends them home: each
/// market keeps its savings exactly.
#[test]
fn every_market_keeps_its_savings() {
    let (d, mut w) = world();
    let l = labour(&d, true);
    let (before, heads) = (by_market(&w), sizes(&w).iter().sum::<i64>());
    let peace = w.war.soldiers.clone();
    let mut moved = false;
    for m in 1..=12 {
        let called = (4..=8).contains(&m);
        w.war.soldiers = peace
            .iter()
            .map(|&n| if called { n * 10 } else { n })
            .collect();
        let then = sizes(&w);
        month(&l, &mut w, m);
        moved |= sizes(&w) != then;
        assert_eq!(by_market(&w), before, "month {m}");
        assert_eq!(sizes(&w).iter().sum::<i64>(), heads, "month {m}");
    }
    assert!(moved, "nobody moved: the test proves nothing");
}

/// The first soldiers of a region that had none bring their savings by head; off, they arrive
/// with nothing and the peasants' share vanishes.
#[test]
fn an_empty_pop_receives_what_its_people_bring() {
    let (d, w) = world();
    let ri = (0..w.econ.regions.len())
        .find(|&i| {
            let p = &w.econ.regions[i].pops[prof::PEASANT];
            p.size > 1_000_000 && p.savings > Fixed::ZERO
        })
        .expect("a region with peasants and savings");
    let run = |on: bool| {
        let mut w = w.clone();
        let r = &mut w.econ.regions[ri];
        let soldiers = std::mem::take(&mut r.pops[prof::SOLDIER].size);
        r.pops[prof::SOLDIER].savings = Fixed::ZERO;
        r.pops[prof::PEASANT].size += soldiers;
        w.war.soldiers[ri] = 40_000;
        month(&labour(&d, on), &mut w, 1);
        let p = &w.econ.regions[ri].pops[prof::SOLDIER];
        assert_eq!(p.size, 100_000, "40,000 workers and their families");
        p.savings
    };
    assert!(run(true) > Fixed::ZERO);
    assert_eq!(run(false), Fixed::ZERO);
}
