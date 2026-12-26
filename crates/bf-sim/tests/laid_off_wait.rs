//! The laid off wait for a job (switch `laid_off_wait`, off; docs/depression.pt-BR.md, "O demitido
//! espera").

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::gold::unemployment;
use bf_sim::game::{GameWorld, Session, Switches};
use bf_sim::save_format::{decode_world, encode_world};
use laplace_schelling::hash::hash_of;
use laplace_schelling::{Date, Fixed, StateHash};

fn run(rules: &str, until: Date) -> (GameWorld, StateHash) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    let start = Date::new(1925, 1, 1);
    let mut s = Session::new(d.new_world(), 1925, start, 2, Some(d.rules()));
    s.sim.run_until(until);
    (s.world().clone(), s.state_hash())
}

fn idle(w: &GameWorld) -> Fixed {
    unemployment(&w.econ.regions, w.econ.markets.len())
        .into_iter()
        .sum()
}

#[test]
fn off_by_default_and_nothing_without_the_lay_offs() {
    assert!(!Switches::shipped().laid_off_wait);
    let until = Date::new(1925, 3, 2);
    let (off, alone) = (run("", until), run("laid_off_wait", until));
    assert!(alone.0.livelihood.is_empty());
    assert_eq!(off.1, alone.1);
}

#[test]
fn whoever_is_laid_off_counts_as_unemployed() {
    let until = Date::new(1925, 6, 2);
    let (street, _) = run("jobs_follow_use", until);
    let (waits, _) = run("jobs_follow_use,laid_off_wait", until);
    assert!(street.livelihood.is_empty());
    assert_eq!(waits.livelihood.regions.len(), waits.econ.regions.len());
    let stock: i64 = waits.livelihood.regions.iter().map(|l| l.laid_off).sum();
    assert!(stock > 0);
    assert!(idle(&waits) > idle(&street));
    // The land's trend is `lost_living`'s alone.
    let land =
        |l: &bf_sim::econ::livelihood::Livelihood| l.trend == Fixed::ZERO && l.fall == Fixed::ZERO;
    assert!(waits.livelihood.regions.iter().all(land));
    let back = decode_world(&encode_world(&waits, None).unwrap()).unwrap();
    assert_eq!(back.livelihood, waits.livelihood);
}

/// With `lost_living` on too, the movements read the same stock, which counts once: the economy of
/// the first months does not know that they read it.
#[test]
fn the_movements_read_the_same_stock() {
    let until = Date::new(1925, 4, 2);
    let (one, _) = run("jobs_follow_use,laid_off_wait", until);
    let (both, _) = run("jobs_follow_use,laid_off_wait,lost_living", until);
    assert_eq!(hash_of(&one.econ), hash_of(&both.econ));
    for (a, b) in one.livelihood.regions.iter().zip(&both.livelihood.regions) {
        assert_eq!(a.laid_off, b.laid_off);
    }
}
