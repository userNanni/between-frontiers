//! GT1, what the land pays (switch `farm_wage_picks_method`, off; docs/land-people.pt-BR.md,
//! "O salário do campo (GT1)").

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::farm_pay::{FarmPay, pay};
use bf_sim::econ::monthly::{WAGE_READING_HANDS, best_method, market_wages};
use bf_sim::econ::{Unlocks, prof};
use bf_sim::game::{GameWorld, Session};
use bf_sim::save_format::{WORLD_MAGIC, decode_world, encode_world};
use laplace_schelling::hash::hash_of;
use laplace_schelling::{Date, Fixed};

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn run(rules: &str, until: Date) -> GameWorld {
    let d = data(rules);
    let start = Date::new(1925, 1, 1);
    let mut s = Session::new(d.new_world(), 1925, start, 2, Some(d.rules()));
    s.sim.run_until(until);
    s.world().clone()
}

/// Off, nothing is kept and every plant reads the country's average. On, the reading follows the
/// peasants and the farm workers, below the average where the towns pay more.
#[test]
fn the_farm_reads_what_the_land_pays() {
    let until = Date::new(1925, 6, 10);
    assert!(run("", until).farm_pay.is_empty());
    let on = run("farm_wage_picks_method", until);
    assert_eq!(on.farm_pay.markets.len(), on.econ.markets.len());
    let national = market_wages(&on.econ, false);
    let now = pay(&data("").catalogue, &on.econ, national.clone());
    let (mut read, mut below) = (0, 0);
    for (mi, (&land, &all)) in now.iter().zip(&national).enumerate() {
        let hands: i64 = on
            .econ
            .regions
            .iter()
            .filter(|r| usize::from(r.market) == mi)
            .map(|r| r.pops[prof::PEASANT].employed + r.pops[prof::FARM_LABORER].employed)
            .sum();
        if hands < WAGE_READING_HANDS {
            assert_eq!(land, all, "{mi}: too few hands to read");
            continue;
        }
        read += 1;
        below += usize::from(land < all);
        assert!(on.farm_pay.markets[mi] > Fixed::ZERO, "{mi}");
    }
    assert!(read > 50 && below * 10 > read * 8, "{below} of {read}");
}

/// Only a farm reads it.
#[test]
fn a_factory_keeps_the_average() {
    let cat = data("").catalogue;
    let (land, all) = (Fixed::from_int(20), Fixed::from_int(60));
    let kept = FarmPay {
        markets: vec![land],
    };
    for b in &cat.buildings {
        let want = if b.farm.is_some() { land } else { all };
        assert_eq!(kept.wage_for(b, 0, all), want, "{}", b.key);
        assert_eq!(FarmPay::default().wage_for(b, 0, all), all, "{}", b.key);
    }
}

/// The reading starts at the first pay and then closes a twelfth of the distance a month.
#[test]
fn a_year_to_follow() {
    let mut p = FarmPay::default();
    p.follow(vec![Fixed::from_int(60)]);
    assert_eq!(p.markets, [Fixed::from_int(60)]);
    p.follow(vec![Fixed::from_int(120)]);
    assert_eq!(p.markets, [Fixed::from_int(65)]);
    for _ in 0..11 {
        p.follow(vec![Fixed::from_int(120)]);
    }
    let after = p.markets[0].to_f64_lossy();
    assert!((95.0..105.0).contains(&after), "{after}");
}

/// The dearer the hand, the fewer the farm keeps: the reading can only move the choice that way.
#[test]
fn a_cheaper_hand_never_buys_a_machine() {
    let d = data("");
    let (cat, w) = (&d.catalogue, d.new_world());
    let unlocks = Unlocks::new(cat, 1935, None, &w.research);
    let m = &w.econ.markets[0];
    let buy = vec![Fixed::ONE; cat.goods.len()];
    let hands = |k: usize, wage: i64| {
        let wage = Fixed::from_int(wage);
        best_method(cat, k, &unlocks, 0, &m.price, &buy, Fixed::ONE, wage)
            .map(|(me, _)| cat.buildings[k].methods[usize::from(me)].workers)
    };
    for (k, b) in cat.buildings.iter().enumerate() {
        if b.farm.is_none() {
            continue;
        }
        let by_wage: Vec<_> = [5, 20, 60, 200, 600].map(|x| hands(k, x)).to_vec();
        assert!(
            by_wage.is_sorted_by(|a, b| a >= b),
            "{}: {by_wage:?}",
            b.key
        );
    }
}

#[test]
fn a_save_keeps_the_reading() {
    let w = run("farm_wage_picks_method", Date::new(1925, 3, 2));
    assert!(!w.farm_pay.is_empty());
    let back = decode_world(&encode_world(&w, None).unwrap()).unwrap();
    assert_eq!(back.farm_pay, w.farm_pay);
    assert_eq!(hash_of(&back), hash_of(&w));
    // A version 93 save lacks the field; the reading starts again.
    let mut w = run("", Date::new(1925, 1, 9));
    // What is kept only to be shown (110) is not empty: the armies of January.
    w.records = Default::default();
    let mut b = encode_world(&w, None).unwrap();
    // The empty pace of the tractor (100), monuments (99), land of the farms (98), custom of small families (97), rivalry (96), training (95)
    // and reading (94).
    assert_eq!(std::array::from_fn(|_| b.pop()), [Some(0); 7]);
    let at = WORLD_MAGIC.len();
    b[at..at + 4].copy_from_slice(&93u32.to_le_bytes());
    assert_eq!(decode_world(&b).unwrap(), w);
}
