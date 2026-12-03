//! IA13, the AI's crises and wars (switch `ai_crisis`, off; docs/ai.pt-BR.md): an AI country makes
//! the demand the shadow would make, for a territorial claim whose states `claims.ron` names; the
//! target answers as the AI does (W3); refused, the demander declares or backs down.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use laplace_schelling::Date;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn regions_of(w: &GameWorld, tag: &str) -> usize {
    let m = w.countries.iter().position(|(_, c)| c.tag == tag).unwrap();
    w.econ
        .regions
        .iter()
        .filter(|r| usize::from(r.market) == m)
        .count()
}

/// Germany claims the Saar (1925–1935, the League's commission) and, the shadow says, demands
/// it; the Saar yields, and its state passes to Germany. Off, the Saar keeps it.
#[test]
fn the_ai_demands_a_claim_and_the_target_yields() {
    let run = |rules: &str| -> usize {
        let d = data(rules);
        let mut s = Session::new(
            d.new_world(),
            1925,
            Date::new(1925, 1, 1),
            2,
            Some(d.rules()),
        );
        s.sim.run_until(Date::new(1936, 1, 1));
        regions_of(s.world(), "SAA")
    };
    let start = regions_of(&data("war,crisis,forces").new_world(), "SAA");
    assert!(start > 0);
    let off = run("war,crisis,forces");
    let on = run("war,crisis,forces,ai_crisis");
    println!("the Saar's regions: start {start}, off {off}, on {on}");
    assert_eq!(off, start, "off, nobody demands");
    assert_eq!(on, 0, "on, Germany demands the Saar and it yields");
}

/// The century with the AI acting, for the PR: by decade, the crises the AI opened, the wars
/// declared, and the pairs; with `BF_AI_RULES` added (e.g. `forces_1925_quality,forces_1925_standard`).
/// Run in the slot: `bf-cargo test --release -p bf-sim --test ai_crisis -- --ignored century --nocapture`.
#[test]
#[ignore = "long: a century, run in the slot"]
fn a_century_of_ai_crises() {
    let extra = std::env::var("BF_AI_RULES").unwrap_or_default();
    let rules = if extra.is_empty() {
        "war,crisis,forces,ai_crisis".to_owned()
    } else {
        format!("war,crisis,forces,ai_crisis,{extra}")
    };
    let d = data(&rules);
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    let mut seen_crises = std::collections::BTreeSet::new();
    let mut seen_ids = 0u32;
    let mut seen_wars = std::collections::BTreeSet::new();
    let mut by_decade: std::collections::BTreeMap<i32, (u32, u32)> = Default::default();
    let mut lines = Vec::new();
    let tag = |w: &GameWorld, c: u16| {
        w.countries
            .iter()
            .nth(usize::from(c))
            .map(|(_, x)| x.tag.clone())
            .unwrap_or_default()
    };
    let mut day = Date::new(1925, 1, 1).to_days();
    while Date::from_days(day) < Date::new(2026, 1, 1) {
        day += 7;
        s.sim.run_until(Date::from_days(day));
        let w = s.world();
        let year = Date::from_days(day).year;
        let e = by_decade.entry(year / 10 * 10).or_default();
        // Every crisis opened counts, also one the target accepted in the same week (its id).
        let next = w.war.conflicts.next_id;
        for id in seen_ids..next {
            if !w.war.conflicts.crises.iter().any(|k| k.id == id) {
                e.0 += 1;
                lines.push(format!(
                    "{year} crisis {id} opened and closed within the week"
                ));
            }
        }
        seen_ids = next;
        for k in &w.war.conflicts.crises {
            if seen_crises.insert(k.id) {
                e.0 += 1;
                lines.push(format!(
                    "{year} crisis {} -> {}",
                    tag(w, k.by),
                    tag(w, k.target)
                ));
            }
        }
        for war in &w.war.conflicts.wars {
            if seen_wars.insert(war.id) {
                e.1 += 1;
                lines.push(format!(
                    "{year} war {:?} against {:?}",
                    war.side_a.iter().map(|c| tag(w, *c)).collect::<Vec<_>>(),
                    war.side_b.iter().map(|c| tag(w, *c)).collect::<Vec<_>>()
                ));
            }
        }
    }
    println!("rules: {rules}");
    println!("by decade: crises opened / wars declared");
    for (d, (c, w)) in &by_decade {
        println!("  {d}s: {c} / {w}");
    }
    for l in &lines {
        println!("  {l}");
    }
}
