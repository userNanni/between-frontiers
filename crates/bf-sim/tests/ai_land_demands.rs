//! Switch `ai_land_demands` (GV1, `docs/ai.pt-BR.md`, "Terra perdida e minoria"), with
//! `ai_crisis`: the AI demands too the states it lost since 1925 and those over the border where
//! most people are of its culture. Off, only the claims.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::treaty::ClauseKind;
use laplace_schelling::Date;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

const BASE: &str = "war,crisis,forces,negotiation,ai_peace,ai_crisis";

/// The keys of the states `a` would demand of `b`.
fn stake(d: &GameData, w: &GameWorld, a: &str, b: &str, minority: bool) -> Vec<String> {
    let ids = bf_sim::relations::states_at_stake(
        &d.relations_setup().unwrap(),
        w,
        d.community_table.as_deref(),
        (index(w, a), index(w, b)),
        minority,
        1,
    );
    d.border_rules
        .state_ids
        .iter()
        .filter(|(_, id)| ids.contains(id))
        .map(|(k, _)| k.clone())
        .collect()
}

/// Hands `state` to `to`.
fn hand(d: &GameData, w: &mut GameWorld, state: &str, to: &str) {
    let (id, to) = (d.border_rules.state_ids[state], index(w, to));
    for r in w.econ.regions.iter_mut().filter(|r| r.state == id) {
        r.market = to;
    }
}

#[test]
fn off_only_the_claims() {
    let lands = |r: &str| data(r).rules().ai_crisis.unwrap().lands;
    assert!(!lands(BASE));
    assert!(lands(&format!("{BASE},ai_land_demands")));
}

/// The minorities of 1925 that make a state's majority over the border, for the document.
#[test]
fn the_minorities_of_1925() {
    let d = data(BASE);
    let w = d.new_world();
    let tags: Vec<String> = w.countries.iter().map(|(_, c)| c.tag.clone()).collect();
    let s = d.relations_setup().unwrap();
    let rel = bf_sim::relations::measure(&s, &d.catalogue, &w, d.community_table.as_deref(), 1925);
    let mut found = 0;
    for (&(a, b), &(_, abroad)) in &rel.stakes {
        if abroad == 0 {
            continue;
        }
        let (a, b) = (&tags[usize::from(a)], &tags[usize::from(b)]);
        let st = stake(&d, &w, a, b, true);
        if !st.is_empty() {
            found += 1;
            println!("{a} -> {b} ({abroad} per mille): {}", st.join(", "));
        }
    }
    assert!(found > 0);
}

/// Pomorze in German hands is Poland's lost land; it is not Germany's. A country born since 1925
/// is asked for nothing.
#[test]
fn the_land_lost_since_1925() {
    let d = data(BASE);
    let mut w = d.new_world();
    assert!(stake(&d, &w, "POL", "GER", false).is_empty());
    hand(&d, &mut w, "POL-POMORZE", "GER");
    assert_eq!(stake(&d, &w, "POL", "GER", false), ["POL-POMORZE"]);
    assert!(stake(&d, &w, "GER", "POL", false).is_empty());
    let mut s = d.relations_setup().unwrap();
    let (pol, ger) = (index(&w, "POL"), index(&w, "GER"));
    for o in s.owner_1925.iter_mut().filter(|o| **o == ger) {
        *o = pol;
    }
    assert!(
        bf_sim::relations::states_at_stake(&s, &w, None, (pol, ger), false, 1).is_empty(),
        "the holder was not there in 1925"
    );
}

/// The AI acts, with every threshold of IA13 opened (the test is of the motive): Poland demands
/// Pomorze back from Germany, the player; off, nothing.
#[test]
fn poland_demands_its_land_back() {
    let run = |rules: &str| -> Option<Vec<String>> {
        let mut d = data(rules);
        let sh = d.shadow.as_mut().unwrap();
        sh.hostility_min = -1000;
        sh.power_ratio = 0;
        sh.threat_max = u32::MAX;
        sh.value_weight = 1_000_000;
        sh.cooldown_months = 1;
        let mut w = d.new_world();
        hand(&d, &mut w, "POL-POMORZE", "GER");
        let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
        s.submit(GameCommand::ChoosePlayer { tag: "GER".into() });
        s.sim.run_until(Date::new(1925, 3, 1));
        let w = s.world();
        let (pol, ger) = (index(w, "POL"), index(w, "GER"));
        w.war
            .conflicts
            .crises
            .iter()
            .find(|k| k.by == pol && k.target == ger)
            .and_then(|k| {
                k.demand.clauses.iter().find_map(|c| match &c.kind {
                    ClauseKind::CedeStates { states } => Some(states.clone()),
                    _ => None,
                })
            })
    };
    assert_eq!(run(BASE), None);
    assert_eq!(
        run(&format!("{BASE},ai_land_demands")),
        Some(vec!["POL-POMORZE".to_owned()])
    );
}
