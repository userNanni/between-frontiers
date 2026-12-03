//! NB1 (switch `blockade_grievance`): a neutral whose trade with a blockaded country is cut
//! accumulates a grievance against the blockader, which raises the pair's hostility and falls
//! slowly without a cut.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use bf_sim::war::grievance::{GrievanceRules, month};
use laplace_schelling::Date;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn data(rules: &str) -> GameData {
    GameData::load_with(&root(), rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, t: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == t).unwrap() as u16
}

/// A year of trade, so that last year's flows are measured.
fn world_of(d: &GameData) -> GameWorld {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.sim.run_until(Date::new(1926, 1, 10));
    s.world().clone()
}

fn rules(d: &GameData) -> GrievanceRules {
    d.relations.as_ref().unwrap().grievance.clone().unwrap()
}

#[test]
fn off_there_is_no_system() {
    assert!(data("war,crisis,forces").rules().grievance.is_none());
    assert!(data("blockade_grievance").rules().grievance.is_none());
    assert!(
        data("war,crisis,forces,blockade_grievance")
            .rules()
            .grievance
            .is_some()
    );
}

/// Britain blockades Germany; the United States, at peace, lose their trade with Germany: their
/// grievance against Britain grows month by month, raises the pair's hostility, and falls once
/// the blockade is lifted.
#[test]
fn the_neutral_holds_the_cut_against_the_blockader() {
    let d = data("war,crisis,forces,blockade_grievance");
    let r = rules(&d);
    let mut w = world_of(&d);
    let (gbr, ger, usa) = (index(&w, "GBR"), index(&w, "GER"), index(&w, "USA"));
    w.war.sea.blockades = vec![(gbr, ger)];
    w.war.sea.cut = vec![(ger.min(usa), ger.max(usa))];
    let setup = d.relations_setup().unwrap();
    let hostility = |w: &GameWorld| {
        bf_sim::relations::measure(&setup, &d.catalogue, w, None, 1926)
            .pair(gbr, usa)
            .map_or(0, |p| p.hostility)
    };
    let before = hostility(&w);
    let mut values = Vec::new();
    for _ in 0..12 {
        w.grievance = month(&r, &w);
        values.push(w.grievance.of(usa, gbr));
    }
    let after = hostility(&w);
    // Germany is not a neutral harmed: it is the blockaded one.
    assert_eq!(w.grievance.of(ger, gbr), 0);
    println!("USA against GBR, a year of blockade: {values:?}; hostility {before} -> {after}");
    assert!(values[0] > 0);
    assert!(values.windows(2).all(|x| x[1] >= x[0]));
    assert!(after > before);
    // Lifted: it falls.
    w.war.sea.blockades.clear();
    w.war.sea.cut.clear();
    let top = w.grievance.of(usa, gbr);
    for _ in 0..12 {
        w.grievance = month(&r, &w);
    }
    let later = w.grievance.of(usa, gbr);
    println!("a year after: {later} (from {top})");
    assert!(later < top);
}

/// The grievances are saved: a world with one reloads with it, and the same hash.
#[test]
fn the_grievance_is_saved() {
    let d = data("war,crisis,forces,blockade_grievance");
    let mut w = world_of(&d);
    let (gbr, ger, usa) = (index(&w, "GBR"), index(&w, "GER"), index(&w, "USA"));
    w.war.sea.blockades = vec![(gbr, ger)];
    w.war.sea.cut = vec![(ger.min(usa), ger.max(usa))];
    w.grievance = month(&rules(&d), &w);
    assert!(!w.grievance.is_empty());
    let bytes = bf_sim::save_format::encode_world(&w, None).unwrap();
    let back = bf_sim::save_format::decode_world(&bytes).unwrap();
    assert_eq!(back.grievance, w.grievance);
    assert_eq!(
        laplace_schelling::hash::hash_of(&back),
        laplace_schelling::hash::hash_of(&w)
    );
}
