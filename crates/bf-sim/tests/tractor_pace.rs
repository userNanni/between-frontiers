//! TR1, how fast the farms take up the tractor (switch `tractor_pace_by_gain`, off;
//! docs/trades-1925.pt-BR.md, "O ritmo da troca para o trator").

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::catalogue::Catalogue;
use bf_sim::econ::quota::Quota;
use bf_sim::econ::tractor::{Methods, US_1925, count};
use bf_sim::game::{GameWorld, Session};
use bf_sim::save_format::{WORLD_MAGIC, decode_world, encode_world};
use laplace_schelling::Date;
use laplace_schelling::hash::hash_of;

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

fn at(w: &GameWorld, tag: &str) -> usize {
    w.country_by_tag(tag).unwrap().index()
}

/// Levels of the four crops and those with a tractor in a country's own states. The source counts
/// the farms of the US without the colonies, whose rice paddies are a quarter of the market's.
fn at_home(cat: &Catalogue, w: &GameWorld, mi: usize) -> (i64, i64) {
    let tractor = Methods::new(cat, true);
    let states = w.econ.regions.iter().filter(|r| !r.colony);
    let mut out = (0, 0);
    for p in states
        .filter(|r| usize::from(r.market) == mi)
        .flat_map(|r| &r.plants)
        .filter(|p| tractor.covers(p.kind))
    {
        out.0 += p.levels;
        if tractor.uses(p.kind, p.method) {
            out.1 += p.levels;
        }
    }
    out
}

/// The harvest of a country's farms at base productivity, by building.
fn harvest(d: &GameData, w: &GameWorld, mi: usize, kind: u16) -> f64 {
    let b = &d.catalogue.buildings[usize::from(kind)];
    w.econ
        .regions
        .iter()
        .filter(|r| usize::from(r.market) == mi)
        .flat_map(|r| &r.plants)
        .filter(|p| p.kind == kind)
        .map(|p| b.methods[usize::from(p.method)].outputs[0].1.to_f64_lossy() * p.levels as f64)
        .sum()
}

/// Only four crops have a tractor.
#[test]
fn the_rule_is_about_four_crops() {
    let d = data("");
    let cat = &d.catalogue;
    let on = Methods::new(cat, true);
    let kinds: Vec<&str> = (0..cat.buildings.len())
        .filter(|&k| on.covers(k as u16))
        .map(|k| cat.buildings[k].key.as_str())
        .collect();
    assert_eq!(
        kinds,
        ["grain_farm", "maize_farm", "rice_paddy", "sugar_beet_farm"]
    );
    let off = Methods::new(cat, false);
    assert!((0..cat.buildings.len()).all(|k| !off.covers(k as u16)));
}

/// The US start with the share of the source and the harvest they had; nobody else has one.
#[test]
fn the_us_start_with_their_tractors() {
    let (d, d_on) = (data(""), data("tractor_pace_by_gain"));
    let (off, on) = (d.new_world(), d_on.new_world());
    let us = at(&on, "USA");
    let (before, after) = (count(&d.catalogue, &off), count(&d.catalogue, &on));
    assert!(before.iter().all(|c| c.1 == 0));
    for (mi, &(levels, with)) in after.iter().enumerate() {
        if mi == us {
            let (own, mech) = at_home(&d.catalogue, &on, us);
            assert_eq!(mech, with, "a tractor in the colonies");
            let share = mech as f64 / own as f64;
            let seen = format!("{mech} of {own} ({levels} with the colonies)");
            assert!((share - US_1925).abs() < 0.003, "{seen}");
        } else {
            assert_eq!((levels, with), before[mi], "market {mi}");
        }
    }
    for kind in 0..d.catalogue.buildings.len() as u16 {
        if Methods::new(&d.catalogue, true).covers(kind) {
            let (a, b) = (harvest(&d, &off, us, kind), harvest(&d, &on, us, kind));
            assert!((b - a).abs() <= a * 0.01 + 1e4, "{kind}: {a} to {b}");
        }
    }
}

/// By a switch or as a new level, no country puts more levels on a tractor than its quotas let.
#[test]
fn no_country_outruns_its_quota() {
    const RULES: &str = "gradual_switches,farm_wage_picks_method,farm_by_land,farm_levels_put_back";
    let until = Date::new(1929, 1, 2);
    let on = format!("{RULES},tractor_pace_by_gain");
    let free = run(RULES, until);
    let held = run(&on, until);
    let d = data(&on);
    let (cat, start) = (&d.catalogue, count(&d.catalogue, &d.new_world()));
    let (free, now) = (count(cat, &free), count(cat, &held));
    let us = at(&held, "USA");
    // The quota counts the whole market, colonies included, so the US start below the 7.4 % of
    // their own states. They may reach it in the first year; from there the logit moves 0.28 a
    // year at most.
    let logit = |s: f64| (s / (1.0 - s)).ln();
    let share = |(levels, with): (i64, i64)| with as f64 / levels as f64;
    let top = logit(US_1925) + 4.0 * 0.28;
    let seen = format!("{:?} to {:?}", start[us], now[us]);
    assert!(share(now[us]) > share(start[us]), "{seen}");
    assert!(logit(share(now[us])) <= top, "{seen}");
    for (mi, &(levels, with)) in now.iter().enumerate() {
        let left = held.tractors.countries[mi].quota;
        assert!(left >= Quota::default(), "market {mi}: {left:?}");
        // Nobody else starts with one, and none reaches the US.
        if mi != us {
            assert!(with <= 1 + levels / 5, "market {mi}: {with} of {levels}");
        }
    }
    let sum = |c: &[(i64, i64)]| c.iter().map(|x| x.1).sum::<i64>();
    assert!(sum(&now) < sum(&free), "{} of {}", sum(&now), sum(&free));
}

/// A country of cheap hands looks for fewer tractors than the US.
#[test]
fn cheap_hands_wait_longer() {
    let w = run(
        "farm_wage_picks_method,tractor_pace_by_gain",
        Date::new(1926, 1, 2),
    );
    let cost = |tag: &str| w.tractors.countries[at(&w, tag)].cost_1925;
    assert!(cost("USA") > 0);
    assert!(
        cost("CHN") > 2 * cost("USA"),
        "{} {}",
        cost("CHN"),
        cost("USA")
    );
}

#[test]
fn a_save_keeps_the_quotas() {
    let w = run("tractor_pace_by_gain", Date::new(1925, 3, 2));
    assert!(!w.tractors.is_empty());
    let back = decode_world(&encode_world(&w, None).unwrap()).unwrap();
    assert_eq!(back.tractors, w.tractors);
    assert_eq!(hash_of(&back), hash_of(&w));
    // A version 99 save lacks the field.
    let mut w = run("", Date::new(1925, 1, 9));
    // What is kept only to be shown (110) is not empty: the armies of January.
    w.records = Default::default();
    assert!(w.tractors.is_empty());
    let mut b = encode_world(&w, None).unwrap();
    // The field, and the folders of the government after it (101, five bytes).
    for _ in 0..6 {
        assert_eq!(b.pop(), Some(0));
    }
    let v = WORLD_MAGIC.len();
    b[v..v + 4].copy_from_slice(&99u32.to_le_bytes());
    assert_eq!(decode_world(&b).unwrap(), w);
}
