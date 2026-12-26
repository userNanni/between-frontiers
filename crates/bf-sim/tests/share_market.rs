//! The share market (switch `share_market`, off; docs/confidence.pt-BR.md, "A bolsa").

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::shares::{ONE, start};
use bf_sim::game::{GameWorld, Session};
use bf_sim::save_format::{WORLD_MAGIC, decode_world, encode_world};
use laplace_schelling::Date;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn run(rules: &str, until: Date) -> GameWorld {
    let d = data(rules);
    let from = Date::new(1925, 1, 1);
    let mut s = Session::new(d.new_world(), 1925, from, 2, Some(d.rules()));
    s.sim.run_until(until);
    s.world().clone()
}

/// Every country the data names exists, so no source is lost to a mistyped tag.
#[test]
fn the_data_names_countries_of_1925() {
    let d = data("confidence,share_market");
    let rule = d.shares.as_deref().expect("data/economy/shares.ron");
    let w = d.new_world();
    for (tag, _) in rule.start.iter().chain(&rule.holders) {
        assert!(
            w.countries.iter().any(|(_, c)| c.tag == *tag),
            "no country {tag}"
        );
    }
    assert!(start(rule, "ITA").hope > start(rule, "USA").hope);
    assert_eq!(start(rule, "GER").hope, 0, "no source: it starts at zero");
}

/// Without the switch no share has a price, and neither has one without the confidence it needs.
/// With both, every country has a price near its value in the first months.
#[test]
fn only_under_its_switch() {
    let until = Date::new(1925, 4, 2);
    assert!(run("confidence", until).shares.is_empty());
    assert!(run("share_market", until).shares.is_empty());
    let on = run("confidence,share_market", until);
    assert_eq!(on.shares.markets.len(), on.econ.markets.len());
    for m in &on.shares.markets {
        assert!((ONE / 2..ONE * 2).contains(&m.price), "{m:?}");
        assert!(m.loan >= 0);
    }
}

#[test]
fn a_save_keeps_the_shares() {
    let w = run("confidence,share_market", Date::new(1925, 3, 2));
    let back = decode_world(&encode_world(&w, None).unwrap()).unwrap();
    assert_eq!(back.shares, w.shares);
    // A version 87 save lacks the field; the shares start again.
    let mut w = run("", Date::new(1925, 1, 9));
    // What is kept only to be shown (110) is not empty: the armies of January.
    w.records = Default::default();
    let mut b = encode_world(&w, None).unwrap();
    // The empty pace of the tractor (100), monuments (99), land of the farms (98), custom of small families (97), rivalry (96), training (95), land's pay (94), rearmament (93), tension (92), claim memory (91), remainders (90), mood (89) and shares (88).
    assert_eq!(std::array::from_fn(|_| b.pop()), [Some(0); 13]);
    let at = WORLD_MAGIC.len();
    b[at..at + 4].copy_from_slice(&87u32.to_le_bytes());
    assert_eq!(decode_world(&b).unwrap(), w);
}

/// The mood needs its switch and the share market; with both, every market has one and a chart of
/// its months, the save keeps them and the hash leaves the chart out.
#[test]
fn the_mood_only_under_its_switch() {
    let until = Date::new(1925, 5, 2);
    let off = run("confidence,share_market", until);
    assert!(off.mood.is_empty() && off.mood.of(0).is_none());
    assert!(run("confidence,market_mood", until).mood.is_empty());
    let on = run("confidence,share_market,market_mood", until);
    assert_eq!(on.mood.markets.len(), on.econ.markets.len());
    let usa = on.countries.iter().position(|(_, c)| c.tag == "USA");
    let m = on.mood.of(usa.unwrap()).unwrap();
    assert!(m.now.mood > 0, "the rise of 1924 is good news: {m:?}");
    let last = m.chart.points().last().copied().unwrap();
    assert_eq!((last.0, last.1), (1925, 5));
    let back = decode_world(&encode_world(&on, None).unwrap()).unwrap();
    assert_eq!(back.mood, on.mood);
    let mut other = on.clone();
    other.mood.markets[0].chart.months.clear();
    let hash = |w: &GameWorld| laplace_schelling::hash::hash_of(w);
    assert_eq!(hash(&other), hash(&on));
    other.mood.markets[0].now.mood += 1;
    assert_ne!(hash(&other), hash(&on));
    // A version 88 save lacks the field; the mood starts again.
    let mut w = run("confidence,share_market", Date::new(1925, 3, 2));
    // What is kept only to be shown (110) is not empty with the confidence on.
    w.records = Default::default();
    let mut b = encode_world(&w, None).unwrap();
    // The empty pace of the tractor (100), monuments (99), land of the farms (98), custom of small families (97), rivalry (96), training (95), land's pay (94), rearmament (93), tension (92), claim memory (91), remainders (90) and mood (89).
    assert_eq!(std::array::from_fn(|_| b.pop()), [Some(0); 12]);
    let at = WORLD_MAGIC.len();
    b[at..at + 4].copy_from_slice(&88u32.to_le_bytes());
    let old = decode_world(&b).unwrap();
    assert_eq!((hash(&old), &old.shares), (hash(&w), &w.shares));
    assert!(old.mood.is_empty());
}
