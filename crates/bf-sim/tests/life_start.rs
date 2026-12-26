//! VP1, the life expectancy of 1925 (switch `life_start_1925`, off; docs/population.pt-BR.md).

use std::collections::BTreeMap;
use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use bf_sim::save_format::{WORLD_MAGIC, decode_world, encode_world};
use laplace_schelling::Date;
use laplace_schelling::hash::hash_of;

const RULE: &str = "life_start_1925";

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn session(d: &GameData) -> Session {
    Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    )
}

fn at(rules: &str, date: Date) -> GameWorld {
    let d = data(rules);
    let mut s = session(&d);
    s.sim.run_until(date);
    s.world().clone()
}

/// Life expectancy of every country's metropole and of its colonies (`tag`, `colony`).
fn lives(w: &GameWorld) -> BTreeMap<(String, bool), f64> {
    let tags: Vec<&str> = w.countries.iter().map(|(_, c)| c.tag.as_str()).collect();
    let mut by = BTreeMap::new();
    for (r, v) in w.econ.regions.iter().zip(&w.demography.vital) {
        let n = r.population() as f64;
        let e = by
            .entry((tags[usize::from(r.market)].to_string(), r.colony))
            .or_insert((0.0, 0.0));
        e.0 += v.life.to_f64_lossy() * n;
        e.1 += n;
    }
    by.into_iter()
        .filter(|(_, (_, n))| *n > 0.0)
        .map(|(k, (s, n))| (k, s / n))
        .collect()
}

/// The 29 countries start at their life of 1925, with and without the children of 1925; the others
/// and the colonies start where they did. Then what 1925 added or took only shrinks.
#[test]
fn the_29_countries_start_at_their_life_of_1925() {
    let d = data("");
    let start = d.life_1925.as_ref().expect("life.ron");
    assert_eq!(start.units.len(), 29);
    let first = Date::new(1925, 1, 20);
    for base in ["", "schooling,fertility_custom,fertility_start_1925"] {
        let with = format!("{base}{}{RULE}", if base.is_empty() { "" } else { "," });
        let (off, on) = (at(base, first), at(&with, first));
        assert!(off.life_start.is_empty());
        assert_eq!(on.life_start.len(), on.econ.regions.len());
        assert_ne!(hash_of(&off), hash_of(&on));
        let (before, after) = (lives(&off), lives(&on));
        for (k, got) in &after {
            match start.units.iter().find(|u| !k.1 && u.tag == k.0) {
                Some(u) => {
                    let want = u.life.to_f64_lossy();
                    println!("{base:?} {} {:.1} {got:.1} {want:.1}", k.0, before[k]);
                    assert!((got - want).abs() < 0.15, "{}: {got} for {want}", k.0);
                }
                None => assert_eq!(*got, before[k], "{k:?}"),
            }
        }
        let known = |k: &&(String, bool)| !k.1 && start.units.iter().any(|u| u.tag == k.0);
        assert_eq!(after.keys().filter(known).count(), 29);

        let later = at(&with, Date::new(1925, 4, 20));
        let pairs = || on.life_start.iter().zip(&later.life_start);
        assert!(pairs().all(|(a, b)| a.signum() == b.signum() && a.abs() >= b.abs()));
        assert!(pairs().any(|(a, b)| *a > 0 && a > b));
        assert!(pairs().any(|(a, b)| *a < 0 && a < b));
    }
}

/// Saving in the middle changes nothing; a version 102 save opens without the life of 1925, and
/// a game begun without the rule has nothing to fade.
#[test]
fn a_save_keeps_the_life_of_1925() {
    let d = data(RULE);
    let mut s = session(&d);
    s.sim.run_until(Date::new(1925, 6, 20));
    let bytes = s.save("test", "life").unwrap();
    let mut again = Session::load(&bytes, 2, Some(d.rules())).unwrap();
    assert!(!s.world().life_start.is_empty());
    assert_eq!(again.world().life_start, s.world().life_start);
    let end = Date::new(1926, 2, 1);
    s.sim.run_until(end);
    again.sim.run_until(end);
    assert_eq!(again.state_hash(), s.state_hash());

    let off = data("");
    let mut s = session(&off);
    s.sim.run_until(Date::new(1925, 3, 1));
    let mut w = s.world().clone();
    // What is kept only to be shown (110) is not empty: the armies of January.
    w.records = Default::default();
    let now = encode_world(&w, None).unwrap();
    let mut b = now.clone();
    // The empty productivity of industry and of services (107) and life of 1925 (103).
    assert_eq!(std::array::from_fn(|_| b.pop()), [Some(0); 2]);
    let v = WORLD_MAGIC.len();
    b[v..v + 4].copy_from_slice(&102u32.to_le_bytes());
    // The caches of a world in play are not saved, so the bytes are compared.
    let read = |b: &[u8]| encode_world(&decode_world(b).unwrap(), None).unwrap();
    assert!(read(&b) == now);

    let bytes = s.save("test", "off").unwrap();
    let mut late = Session::load(&bytes, 2, Some(d.rules())).unwrap();
    s.sim.run_until(Date::new(1925, 4, 20));
    late.sim.run_until(Date::new(1925, 4, 20));
    assert_eq!(late.state_hash(), s.state_hash());
}
