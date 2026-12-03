//! FN3 (switch `launcher_range`): the nuclear launchers reach so many km by type and generation,
//! from the country's states, its bases abroad or, the missile submarine, the coast; the balance
//! counts only the launchers that reach the other side's capital (`docs/war.pt-BR.md`, "Alcance
//! dos lançadores").

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use bf_sim::treaty::{Agreement, AgreementStatus, Clause, ClauseKind, Side};
use bf_sim::war::Formation;
use bf_sim::war::balance::balance;
use bf_sim::war::nuclear_use::{deliverable, deliverable_on};
use laplace_schelling::Fixed;

fn data(on: bool) -> &'static GameData {
    static OFF: OnceLock<GameData> = OnceLock::new();
    static ON: OnceLock<GameData> = OnceLock::new();
    let rules = if on {
        "war,forces,launcher_range"
    } else {
        "war,forces"
    };
    (if on { &ON } else { &OFF }).get_or_init(|| {
        GameData::load_with(
            &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."),
            rules,
        )
        .unwrap_or_else(|e| panic!("{e}"))
    })
}

fn mil(on: bool) -> Arc<bf_sim::war::Military> {
    data(on).rules().war.expect("the war rules").0
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

/// Puts `n` elements of `key`, generation `g`, in `tag`'s forces.
fn give(m: &bf_sim::war::Military, w: &mut GameWorld, tag: &str, key: &str, g: u8, n: i64) {
    let ty = m.unit(key).unwrap();
    let c = usize::from(index(w, tag));
    w.war.countries[c].formations.push(Formation {
        unit: ty,
        generation: g,
        elements: Fixed::from_int(n),
        colonial: false,
        called_up: false,
        equipment: Vec::new(),
        training: Fixed::ONE,
        raised: true,
    });
}

/// The United States with 100 thermonuclear warheads on 100 bombers of `g`.
fn bombers(m: &bf_sim::war::Military, w: &mut GameWorld, g: u8) {
    give(m, w, "USA", "nuclear_warhead", 1, 100);
    give(m, w, "USA", "strategic_bomber", g, 100);
}

/// Poland gives the United States a base in one of its states.
fn base_in_poland(d: &GameData, w: &mut GameWorld) {
    let state = d
        .map
        .states
        .iter()
        .find(|s| s.owner == "POL")
        .expect("a Polish state")
        .key
        .clone();
    w.treaties.sign(Agreement {
        id: 0,
        key: "test_base".into(),
        side_a: vec!["POL".into()],
        side_b: vec!["USA".into()],
        signed: 1925,
        term_years: None,
        notice_years: 0,
        kept: vec![Clause {
            kind: ClauseKind::Base { at: vec![state] },
            giver: Side::Senior,
            receiver: Side::Junior,
            until: None,
            note: None,
        }],
        status: AgreementStatus::InForce,
    });
}

/// The reach of the American force against the Soviet Union, as Washington reads it.
fn reach(m: &bf_sim::war::Military, w: &GameWorld) -> Fixed {
    let (usa, sov) = (index(w, "USA"), index(w, "SOV"));
    let b = balance(m, w, usa, sov, Some(usa)).expect("a balance");
    b.sides[0].side.forces.iter().map(|f| f.reach).sum()
}

/// Off, every launcher reaches: the piston bombers of 1945 reach Moscow from America
/// (100 warheads, two a bomber: 50 armed).
#[test]
fn off_every_launcher_reaches() {
    let m = mil(false);
    assert!(m.range.is_none());
    let mut w = data(false).new_world();
    bombers(&m, &mut w, 0);
    assert_eq!(reach(&m, &w), Fixed::ONE);
    let (usa, sov) = (index(&w, "USA"), index(&w, "SOV"));
    assert_eq!(deliverable_on(&m, &w, usa, sov), 100);
}

/// On, the B-29 (2,600 km) does not reach Moscow from America; the B-52 (7,200 km) does.
#[test]
fn the_generation_sets_the_range() {
    let m = mil(true);
    let mut w = data(true).new_world();
    bombers(&m, &mut w, 0);
    let (usa, sov) = (index(&w, "USA"), index(&w, "SOV"));
    assert_eq!(reach(&m, &w), Fixed::ZERO);
    assert_eq!(deliverable_on(&m, &w, usa, sov), 0);
    // What the screen shows as held is still there.
    assert_eq!(deliverable(&m, &w.war.countries[usize::from(usa)]), 100);
    let mut w = data(true).new_world();
    bombers(&m, &mut w, 1);
    assert_eq!(reach(&m, &w), Fixed::ONE);
}

/// A base in Poland puts Moscow within the B-29's radius.
#[test]
fn an_allied_base_brings_it_in_range() {
    let d = data(true);
    let m = mil(true);
    let mut w = d.new_world();
    bombers(&m, &mut w, 0);
    base_in_poland(d, &mut w);
    let (usa, sov) = (index(&w, "USA"), index(&w, "SOV"));
    assert_eq!(reach(&m, &w), Fixed::ONE);
    assert_eq!(deliverable_on(&m, &w, usa, sov), 100);
}

/// The warheads go first on the launchers that reach: 100 warheads on 60 B-29s and 50 B-52s
/// arm 50 bombers, all of them B-52s.
#[test]
fn the_warheads_go_on_what_reaches() {
    let m = mil(true);
    let mut w = data(true).new_world();
    give(&m, &mut w, "USA", "nuclear_warhead", 1, 100);
    give(&m, &mut w, "USA", "strategic_bomber", 0, 60);
    give(&m, &mut w, "USA", "strategic_bomber", 1, 50);
    assert_eq!(reach(&m, &w), Fixed::ONE);
    let mut w = data(true).new_world();
    give(&m, &mut w, "USA", "nuclear_warhead", 1, 100);
    give(&m, &mut w, "USA", "strategic_bomber", 0, 60);
    give(&m, &mut w, "USA", "strategic_bomber", 1, 10);
    // 50 armed, 10 reach.
    assert_eq!(reach(&m, &w), Fixed::from_ratio(1, 5));
}

/// The missile submarine reaches what lies near an open coast, wherever its own ports are: the
/// Polaris A1's 2,200 km cover every state of the map (the farthest from an open sea's port lies
/// under 2,000 km). A shorter missile would leave the heart of the continents out.
#[test]
fn the_submarine_reaches_from_the_sea() {
    let m = mil(true);
    let range = m.range.as_deref().unwrap();
    let sub = m.unit("missile_submarine").unwrap();
    let w = data(true).new_world();
    let moscow = range.target(&w, index(&w, "SOV")).unwrap();
    assert!(range.reaches(sub, 0, &[], moscow));
    let (inland, km) = range
        .coast_km
        .iter()
        .max_by_key(|(_, km)| **km)
        .map(|(s, km)| (*s, *km))
        .unwrap();
    eprintln!("the state farthest from a port: {inland}, {km} km");
    assert!(range.reaches(sub, 0, &[], inland));
    let mut short = range.clone();
    short.ranges.insert((sub, 0), (km - 1, 0));
    assert!(!short.reaches(sub, 0, &[], inland));
    assert!(short.reaches(sub, 0, &[], moscow));
}
