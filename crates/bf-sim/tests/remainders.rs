//! The fractions of births and deaths, kept for the next month (switch `carry_vital_rest`, off;
//! docs/rounding.pt-BR.md).

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::Session;
use bf_sim::save_format::{WORLD_MAGIC, decode_world, encode_world};
use laplace_schelling::Date;
use laplace_schelling::hash::hash_of;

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

/// Off, nothing is kept; on, every region has its remainder, and stopping to save in the
/// middle of the year changes nothing.
#[test]
fn a_save_keeps_the_remainders() {
    let (middle, end) = (Date::new(1926, 3, 20), Date::new(1927, 2, 1));
    let d = data("");
    let mut s = session(&d);
    s.sim.run_until(Date::new(1926, 1, 20));
    assert!(s.world().remainders.is_empty());

    let d = data("carry_vital_rest");
    let mut s = session(&d);
    s.sim.run_until(middle);
    let w = s.world().clone();
    let rest = &w.remainders.vital;
    assert_eq!(rest.len(), w.econ.regions.len());
    assert!(rest.iter().any(|x| x.births > 0 && x.deaths > 0));
    let back = decode_world(&encode_world(&w, None).unwrap()).unwrap();
    assert_eq!(back.remainders, w.remainders);
    let mut other = w.clone();
    other.remainders.vital[0].deaths ^= 1;
    assert_ne!(hash_of(&other), hash_of(&w));

    let bytes = s.save("test", "remainders").unwrap();
    let mut again = Session::load(&bytes, 2, Some(d.rules())).unwrap();
    s.sim.run_until(end);
    again.sim.run_until(end);
    assert_eq!(again.state_hash(), s.state_hash());
}

/// A version 89 save has no remainders: they start from zero.
#[test]
fn a_save_of_89_opens() {
    let w = data("").new_world();
    let mut b = encode_world(&w, None).unwrap();
    // The empty pace of the tractor (100), monuments (99), land of the farms (98), custom of small families (97), rivalry (96), training (95), land's pay (94), rearmament (93), tension (92), claim memory (91) and remainders (90).
    assert_eq!(std::array::from_fn(|_| b.pop()), [Some(0); 11]);
    let at = WORLD_MAGIC.len();
    b[at..at + 4].copy_from_slice(&89u32.to_le_bytes());
    let old = decode_world(&b).unwrap();
    assert_eq!(old, w);
    assert!(old.remainders.is_empty());
}

/// `mothers_schooling_step` has no part in the first month, which starts the mothers' schooling at
/// their literacy; a year later the schooling has moved.
#[test]
fn small_schooling_steps_leave_the_start_alone() {
    let run = |rules: &str, end: Date| {
        let d = data(rules);
        let mut s = session(&d);
        s.sim.run_until(end);
        s.world().demography.clone()
    };
    let start = Date::new(1925, 2, 1);
    let later = Date::new(1926, 2, 1);
    let on = "mothers_schooling_step";
    assert!(run("", start) == run(on, start));
    assert!(run("", later).schooling != run(on, later).schooling);
}
