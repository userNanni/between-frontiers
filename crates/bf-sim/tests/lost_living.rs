//! DEP1, who lost a living (switch `lost_living`, off; docs/depression.pt-BR.md, "A regra").

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::prof;
use bf_sim::econ::week::own_food_value;
use bf_sim::game::{GameWorld, Session};
use bf_sim::save_format::{WORLD_MAGIC, decode_world, encode_world};
use laplace_schelling::hash::hash_of;
use laplace_schelling::{Date, Fixed};

fn run(rules: &str, until: Date) -> GameWorld {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    let start = Date::new(1925, 1, 1);
    let mut s = Session::new(d.new_world(), 1925, start, 2, Some(d.rules()));
    s.sim.run_until(until);
    s.world().clone()
}

/// Off, nothing is kept. On, politics apart, the economy of the first months is the same: the rule
/// changes no job, wage or purchase.
#[test]
fn only_politics_reads_it() {
    let until = Date::new(1925, 4, 2);
    let (off, on) = (run("", until), run("lost_living", until));
    assert!(off.livelihood.is_empty());
    assert_eq!(on.livelihood.regions.len(), on.econ.regions.len());
    assert_eq!(hash_of(&off.econ), hash_of(&on.econ));
    // The trend starts at the income of the first full month, wherever someone lives off the land.
    for (r, l) in on.econ.regions.iter().zip(&on.livelihood.regions) {
        let income = r.pops[prof::PEASANT].income + r.pops[prof::FARM_LABORER].income;
        assert!(
            income < Fixed::from_int(1_000) || l.trend > Fixed::ZERO,
            "{}",
            r.market
        );
        // Nothing happened yet: the scenario's own incomes, higher than the first week's in many
        // countries, are not the trend.
        assert!(
            l.fall < Fixed::from_ratio(1, 4),
            "{} {:?}",
            r.market,
            l.fall
        );
        assert!(l.laid_off >= 0 && l.fall >= Fixed::ZERO && l.fall <= Fixed::ONE);
    }
}

#[test]
fn a_save_keeps_who_lost_a_living() {
    let w = run("lost_living", Date::new(1925, 3, 2));
    let back = decode_world(&encode_world(&w, None).unwrap()).unwrap();
    assert_eq!(back.livelihood, w.livelihood);
    // A version 86 save lacks the field; the count starts again.
    let mut w = run("", Date::new(1925, 1, 9));
    // What is kept only to be shown (110) is not empty: the armies of January.
    w.records = Default::default();
    let mut b = encode_world(&w, None).unwrap();
    // The empty pace of the tractor (100), monuments (99), land of the farms (98), custom of small families (97), rivalry (96), training (95), land's pay (94), rearmament (93), tension (92), claim memory (91), remainders (90), mood (89), shares (88) and livings (87).
    assert_eq!(std::array::from_fn(|_| b.pop()), [Some(0); 14]);
    let at = WORLD_MAGIC.len();
    b[at..at + 4].copy_from_slice(&86u32.to_le_bytes());
    assert_eq!(decode_world(&b).unwrap(), w);
}

/// RC1 (`own_food_is_income`): the food of the own plot joins the farm income the rule follows,
/// and nothing else changes.
#[test]
fn the_own_food_is_income_of_the_land() {
    let until = Date::new(1925, 4, 2);
    let (money, both) = (
        run("lost_living", until),
        run("lost_living,own_food_is_income", until),
    );
    assert_eq!(hash_of(&money.econ), hash_of(&both.econ));
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cat = GameData::load(&root).unwrap().catalogue;
    let grain = cat.goods[usize::from(cat.grain.unwrap())].base_price;
    let need = cat.needs[cat.staple_need.unwrap()].per_capita;
    let (mut higher, mut plots) = (0, 0);
    for (i, r) in both.econ.regions.iter().enumerate() {
        let food = own_food_value(&cat, r, &both.econ.markets[usize::from(r.market)]);
        // Never worth more than the staples everyone there needs.
        let all = need.mul_ratio(r.population(), 1_000_000) * grain;
        assert!(food >= Fixed::ZERO && food <= all, "{i}: {food:?} {all:?}");
        let (a, b) = (money.livelihood.regions[i], both.livelihood.regions[i]);
        assert_eq!(a.laid_off, b.laid_off);
        assert!(b.trend >= a.trend, "{i}: {a:?} {b:?}");
        if a.trend > Fixed::ZERO && food / r.population().max(1) > Fixed::from_ratio(1, 10) {
            plots += 1;
            higher += usize::from(b.trend > a.trend);
        }
    }
    assert!(plots > 100 && higher == plots, "{higher} of {plots}");
}
