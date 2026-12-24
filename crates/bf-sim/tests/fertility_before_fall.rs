//! Children per woman before the fall (switch `fertility_before_fall`, off;
//! docs/fertility-schooling.pt-BR.md, section 7).

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::demography::TFR_HIGH;
use bf_sim::demography::communities::{IN_TRANSITION, in_transition};
use bf_sim::game::{GameWorld, Session};
use laplace_schelling::{Date, Fixed};

fn january(rules: &str) -> (GameData, GameWorld) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    let start = Date::new(1925, 1, 1);
    let mut s = Session::new(d.new_world(), 1925, start, 2, Some(d.rules()));
    s.sim.run_until(Date::new(1925, 1, 20));
    let w = s.world().clone();
    (d, w)
}

/// January 1925: the states of the two countries have their own level, and no other region has a
/// different number of children, with the diffusion and the custom on too.
#[test]
fn only_the_two_countries_start_lower() {
    for base in ["", "fertility_custom,fertility_start_1925"] {
        let comma = if base.is_empty() { "" } else { "," };
        let (d, off) = january(base);
        let (_, on) = january(&format!("{base}{comma}fertility_before_fall"));
        let mut seen = [0i64; 2];
        let mut births = [0.0f64; 2];
        for (ri, r) in on.econ.regions.iter().enumerate() {
            let state = &d.map.states[usize::from(r.state) - 1];
            assert_eq!(state.id, r.state);
            let (was, is) = (off.demography.vital[ri].tfr, on.demography.vital[ri].tfr);
            let unit = ["CHN", "RAJ"]
                .iter()
                .position(|t| *t == state.owner.as_str() && !state.colony);
            match unit {
                Some(u) => {
                    assert!(is < was, "{}: {was:?} -> {is:?}", state.key);
                    seen[u] += r.population();
                    births[u] += is.to_f64_lossy() * r.population() as f64;
                }
                None => assert_eq!(is, was, "{}", state.key),
            }
        }
        for (u, level) in [5.5, 5.8].into_iter().enumerate() {
            let mean = births[u] / seen[u] as f64;
            println!("{base:?} {u}: {mean:.3}, {} people", seen[u]);
            assert!((mean - level).abs() <= 0.05, "{mean}");
        }
    }
}

/// The transition starts a tenth below the state's own level, and exactly where it was for 6.5.
#[test]
fn the_transition_is_counted_from_the_own_level() {
    let raw = |n: i64| Fixed::from_raw(n);
    assert!(in_transition(IN_TRANSITION, TFR_HIGH));
    assert!(!in_transition(IN_TRANSITION + raw(1), TFR_HIGH));
    assert!(!in_transition(raw(5500), raw(5500)));
    assert!(in_transition(raw(4950), raw(5500)));
    assert!(!in_transition(raw(4951), raw(5500)));
    assert!(!in_transition(Fixed::ZERO, TFR_HIGH));
}
