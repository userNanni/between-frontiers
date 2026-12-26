//! H7 (switch `characters`): the historical characters of `data/history/characters.ron` appear
//! by their own draw, only with their condition, die by their country's mortality and fill the
//! head-of-government slot; they write nothing else.

use std::path::PathBuf;

use bf_sim::characters::{APPEAR_ONE_IN, CharactersFile, month};
use bf_sim::data::GameData;
use bf_sim::demography::AGE_GROUPS;
use bf_sim::game::GameWorld;
use laplace_schelling::{Date, Fixed};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn data(rules: &str) -> GameData {
    GameData::load_with(&root(), rules).unwrap_or_else(|e| panic!("{e}"))
}

fn file() -> CharactersFile {
    ron::from_str(&std::fs::read_to_string(root().join("data/history/characters.ron")).unwrap())
        .unwrap()
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

fn character(key: &str) -> usize {
    file().characters.iter().position(|c| c.key == key).unwrap()
}

#[test]
fn off_nothing_is_followed() {
    assert!(data("").rules().characters.is_none());
    assert!(data("characters").rules().characters.is_some());
    assert!(data("").new_world().characters.is_empty());
}

/// Every line has its Wikidata item, both dates and an entry it moves (HR9).
#[test]
fn every_line_has_its_source() {
    for c in file().characters {
        assert!(c.wikidata.starts_with('Q'), "{}", c.key);
        assert!(bf_sim::history_entries::parse_date(&c.born).is_some());
        assert!(bf_sim::history_entries::parse_date(&c.died).is_some());
        assert!(!c.moves.is_empty());
    }
}

/// Those in office before 1925 hold the slot from the first month; the others never appear
/// before their window, and without their condition never at all.
#[test]
fn seated_from_the_start_and_no_condition_no_appearance() {
    let d = data("characters");
    let setup = d.rules().characters.unwrap();
    let mut w = d.new_world();
    w.characters = month(&setup, &w, Date::new(1925, 1, 8), 7);
    assert_eq!(
        w.characters.head(index(&w, "ITA")),
        Some(character("mussolini"))
    );
    assert_eq!(
        w.characters.head(index(&w, "SOV")),
        Some(character("stalin"))
    );
    assert_eq!(w.characters.head(index(&w, "USA")), None);
    // Roosevelt: window 1932–1936, unemployment of at least 150 per mille. With everyone
    // employed, 20 years of months never bring him.
    let usa = index(&w, "USA");
    for r in w
        .econ
        .regions
        .iter_mut()
        .filter(|r| usize::from(r.market) == usa)
    {
        for p in &mut r.pops {
            p.employed = i64::MAX;
        }
    }
    for y in 1925..1945 {
        for m in 1..=12 {
            w.characters = month(&setup, &w, Date::new(y, m, 8), 7);
        }
    }
    assert_eq!(
        w.characters.characters[character("roosevelt")].appeared,
        None
    );
}

/// Same seed, same months; another seed, other months. Over many seeds a character with its
/// condition always true appears in about `APPEAR_ONE_IN` months.
#[test]
fn the_draw_is_its_own_and_deterministic() {
    let d = data("characters");
    let setup = d.rules().characters.unwrap();
    let chiang = character("chiang");
    let base = d.new_world();
    let first = |seed: u64| {
        let mut w = base.clone();
        for y in 1926..=1931 {
            for m in 1..=12 {
                w.characters = month(&setup, &w, Date::new(y, m, 8), seed);
                if let Some((y, m, _)) = w.characters.characters[chiang].appeared {
                    return Some((y - 1926) * 12 + i32::from(m) - 1);
                }
            }
        }
        None
    };
    assert_eq!(first(11), first(11));
    let months: Vec<i32> = (0..200).filter_map(first).collect();
    // 72 months at 1/24: about 95 % appear, after about 23 months on average.
    assert!(months.len() > 170, "{}", months.len());
    let mean = months.iter().sum::<i32>() as f64 / months.len() as f64;
    assert!(
        (15.0..30.0).contains(&mean),
        "mean {mean}, one in {APPEAR_ONE_IN}"
    );
}

/// The day each character of the file dies by the end of 1990, by the draw alone, in a world
/// where every newborn lives 50 years.
fn deaths(d: &GameData, seed: u64) -> Vec<Option<(i32, u8, u8)>> {
    let setup = d.rules().characters.unwrap();
    let mut w = d.new_world();
    let vital = bf_sim::demography::Vital {
        life: Fixed::from_int(50),
        ..Default::default()
    };
    w.demography.vital = vec![vital; w.econ.regions.len()];
    // The people of each region weigh its life expectancy: one per age group.
    w.demography.ages = vec![[1; AGE_GROUPS]; w.econ.regions.len()];
    for y in 1925..=1990 {
        for m in 1..=12 {
            w.characters = month(&setup, &w, Date::new(y, m, 8), seed);
        }
    }
    w.characters.characters.iter().map(|c| c.died).collect()
}

/// `historical_lives`: nobody dies before the day of their death in history; after it they die by
/// the same draw as without it, not on the day.
#[test]
fn nobody_dies_before_their_day_in_history() {
    let (off, on) = (data("characters"), data("characters,historical_lives"));
    assert!(data("historical_lives").rules().characters.is_none());
    let (mut early, mut later) = (0, 0);
    for seed in 0..4 {
        let (a, b) = (deaths(&off, seed), deaths(&on, seed));
        for ((c, a), b) in file().characters.iter().zip(a).zip(b) {
            let day = bf_sim::history_entries::parse_date(&c.died).unwrap();
            let day = (day.year, day.month, day.day);
            assert!(b.is_none_or(|b| b >= day), "{} died on {b:?}", c.key);
            if a.is_some_and(|a| a < day) {
                early += 1;
            } else {
                assert_eq!(a, b, "{}: the draws after the day are the same", c.key);
            }
            later += usize::from(b.is_some_and(|b| b.0 > day.0));
        }
    }
    // The world is one where the old rule takes many of them early, and the new one lets them
    // outlive their day.
    assert!(early > 6, "{early} early deaths without it");
    assert!(later > 12, "{later} outlived their year");
}
