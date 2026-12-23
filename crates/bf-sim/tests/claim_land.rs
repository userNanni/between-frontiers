//! Switch `claim_land` (`docs/relations.pt-BR.md`, "Reivindicações"): a claim that names states
//! weighs only while the target holds one of them, and again if it takes one back. Off, the
//! claim's dates alone.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use bf_sim::treaty::Proposal;
use bf_sim::war::casus_belli::{Source, gather};
use laplace_schelling::Date;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

/// Hands the whole state over.
fn hand(d: &GameData, w: &mut GameWorld, state: &str, to: u16) {
    let id = d.border_rules.state_ids[state];
    for r in w.econ.regions.iter_mut().filter(|r| r.state == id) {
        r.market = to;
    }
}

const BASE: &str = "war,crisis,forces,reputation,casus_belli,ai_join_war";

/// Germany's claim on the Polish Corridor in 1926: (the claim's term of the pair's hostility,
/// whether it is a casus belli).
fn weighs(d: &GameData, w: &GameWorld) -> (i32, bool) {
    let (ger, pol) = (index(w, "GER"), index(w, "POL"));
    let s = d.relations_setup().unwrap();
    let rel = bf_sim::relations::measure(&s, &d.catalogue, w, d.community_table.as_deref(), 1926);
    let open = gather(&d.rules().casus_belli.unwrap(), w, Date::new(1926, 1, 1));
    (
        rel.pair(ger, pol).map_or(0, |p| p.terms.claim),
        open.contains(&(ger, pol, Source::Claim)),
    )
}

#[test]
fn land_handed_over_ends_the_claim_and_land_retaken_brings_it_back() {
    let on = data(&format!("{BASE},claim_land"));
    let off = data(BASE);
    let mut w = on.new_world();
    let (ger, pol) = (index(&w, "GER"), index(&w, "POL"));
    assert_eq!(weighs(&on, &w), (1000, true));
    hand(&on, &mut w, "POL-POMORZE", ger);
    assert_eq!(weighs(&on, &w), (0, false));
    assert_eq!(weighs(&off, &w), (1000, true), "off, the dates alone");
    hand(&on, &mut w, "POL-POMORZE", pol);
    assert_eq!(weighs(&on, &w), (1000, true));
}

/// A claim without states (Bolivia's on the Chaco) follows its dates, whoever holds the land.
#[test]
fn a_claim_without_states_follows_its_dates() {
    let d = data(&format!("{BASE},claim_land"));
    let w = d.new_world();
    let land = d.relations_setup().unwrap().claim_land;
    let (bol, pry) = (index(&w, "BOL"), index(&w, "PRY"));
    assert!(land.on && !land.states.contains_key(&(bol, pry)));
    assert!(land.weighs(&w, bol, pry));
}

/// On the map of 1925 every claim that names states finds one with its holder: the switch
/// silences no claim at the start.
#[test]
fn every_claim_finds_its_land_in_1925() {
    let d = data(&format!("{BASE},claim_land"));
    let w = d.new_world();
    let land = d.relations_setup().unwrap().claim_land;
    let tag = |c: u16| &w.countries.iter().nth(usize::from(c)).unwrap().1.tag;
    let without: Vec<_> = land
        .states
        .keys()
        .filter(|(a, b)| !land.held(&w, *a, *b))
        .map(|(a, b)| (tag(*a), tag(*b)))
        .collect();
    assert!(!land.states.is_empty());
    assert!(without.is_empty(), "{without:?}");
}

/// A third country (Lithuania, for Vilna) weighs entering a war against Poland for its claim:
/// not once Vilna is no longer Polish.
#[test]
fn a_third_country_does_not_enter_for_land_the_target_lost() {
    let enters = |rules: &str, lost: bool| {
        let d = data(rules);
        let setup = d.rules().ai_join.unwrap();
        let mut s = bf_sim::game::Session::new(
            d.new_world(),
            1925,
            Date::new(1925, 1, 1),
            2,
            Some(d.rules()),
        );
        s.sim.run_until(Date::new(1925, 2, 1));
        let mut w = s.world().clone();
        let (sov, pol, lit) = (index(&w, "SOV"), index(&w, "POL"), index(&w, "LTU"));
        let none = Proposal {
            side_a: Vec::new(),
            side_b: Vec::new(),
            clauses: Vec::new(),
            term_years: None,
            notice_years: 0,
        };
        let at = Date::new(1925, 1, 1);
        bf_sim::war::crisis::open_war(&mut w, vec![sov], vec![pol], u32::MAX, none, at, false);
        if lost {
            hand(&d, &mut w, "POL-WILNO", sov);
        }
        let table = setup.table.as_deref();
        let rel = bf_sim::relations::measure(&setup.relations, &setup.cat, &w, table, 1925);
        bf_sim::war::join::entries(&setup, &rel, &w, 1925)
            .iter()
            .any(|e| e.party == lit && e.against == pol)
    };
    let on = format!("{BASE},claim_land");
    assert!(enters(&on, false));
    assert!(!enters(&on, true));
    assert!(enters(BASE, true), "off, the dates alone");
}
