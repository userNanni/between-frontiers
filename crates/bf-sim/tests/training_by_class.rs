//! GV3 (switch `training_by_class`, `war::training`): with the quality of 1925, the armies'
//! training improves over the years, a class at a time, instead of within months.

use std::path::PathBuf;
use std::sync::OnceLock;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use bf_sim::war::Domain;
use laplace_schelling::{Date, Fixed, hash_of};

fn data(quality: bool, by_class: bool) -> GameData {
    static DATA: OnceLock<GameData> = OnceLock::new();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = DATA
        .get_or_init(|| GameData::load(&root).unwrap_or_else(|e| panic!("{e}")))
        .clone();
    d.switches.forces_1925_quality = quality;
    d.switches.training_by_class = by_class;
    d
}

fn run(d: &GameData, to: Date) -> GameWorld {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.sim.run_until(to);
    s.world().clone()
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

/// The mean training of the land formations of `tag`.
fn training(d: &GameData, w: &GameWorld, tag: &str) -> Fixed {
    let mil = &d.war.as_ref().unwrap().military;
    let (mut sum, mut all) = (Fixed::ZERO, Fixed::ZERO);
    for f in &w.war.countries[index(w, tag)].formations {
        if mil.types[f.unit as usize].domain == Domain::Land {
            sum += f.training * f.elements;
            all += f.elements;
        }
    }
    sum / all
}

/// Two years on, China's army is still ill trained but better than in 1925, and never above its
/// standard; without the switch it is fully trained.
#[test]
fn an_illiterate_army_improves_over_years() {
    let end = Date::new(1927, 2, 1);
    let (on, off) = (data(true, true), data(true, false));
    let start = on.new_world();
    let (a, b) = (run(&on, end), run(&off, end));
    for tag in ["CHN", "RAJ", "TUR", "JAP", "GBR"] {
        println!(
            "{tag}: 1925 {:?}, on {:?} (standard {:?}), off {:?}",
            training(&on, &start, tag),
            training(&on, &a, tag),
            a.training.of(index(&a, tag)),
            training(&off, &b, tag)
        );
    }
    let half = Fixed::from_ratio(1, 2);
    assert!(training(&off, &b, "CHN") > Fixed::from_ratio(9, 10));
    assert!(training(&on, &a, "CHN") < half);
    assert!(a.training.of(index(&a, "CHN")) > Some(training(&on, &start, "CHN")));
    // A trained army of a literate country keeps what it had.
    assert!(training(&on, &a, "GBR") > Fixed::from_ratio(95, 100));
    assert!(b.training.is_empty());
}

/// Without the quality of 1925 the switch does nothing: full armies have nothing to improve.
#[test]
fn it_needs_the_quality_of_1925() {
    let end = Date::new(1925, 2, 1);
    let (on, off) = (run(&data(false, true), end), run(&data(false, false), end));
    assert!(on.training.is_empty());
    assert_eq!(hash_of(&on), hash_of(&off));
}
