//! IA16 (switch `ai_alliance`): each January two countries without a player whose main enemy is
//! the same sign a mutual defence when both would honour it by IA4's account.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use bf_sim::treaty::ClauseKind;
use laplace_schelling::Date;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn data(rules: &str) -> GameData {
    GameData::load_with(&root(), rules).unwrap_or_else(|e| panic!("{e}"))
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

/// The mutual defences in force, as "A+B".
fn defences(w: &GameWorld) -> Vec<String> {
    w.treaties
        .agreements
        .iter()
        .filter(|a| a.key.starts_with("agreement-"))
        .filter(|a| a.kept.iter().any(|c| matches!(c.kind, ClauseKind::Defence)))
        .map(|a| {
            format!(
                "{}+{} ({})",
                a.side_a.join(","),
                a.side_b.join(","),
                a.signed
            )
        })
        .collect()
}

#[test]
fn off_there_is_no_system_and_it_needs_the_war() {
    assert!(data("war,crisis,forces").rules().ai_alliance.is_none());
    assert!(data("ai_alliance").rules().ai_alliance.is_none());
    assert!(
        data("war,crisis,forces,ai_alliance")
            .rules()
            .ai_alliance
            .is_some()
    );
}

/// In January 1925 the countries with a common main enemy that would honour sign; off, none.
#[test]
fn a_common_enemy_makes_an_alliance() {
    let signed = |rules: &str| {
        let d = data(rules);
        let mut s = session(&d);
        s.sim.run_until(Date::new(1925, 2, 1));
        defences(s.world())
    };
    let off = signed("war,crisis,forces");
    let on = signed("war,crisis,forces,ai_alliance");
    println!("alliances signed in January 1925: off {off:?}; on {on:?}");
    assert!(off.is_empty());
    assert!(!on.is_empty());
}

/// A century with the switch: the alliances signed, by decade, with each pair's main enemy.
/// `BF_AI_RULES` adds rules.
#[test]
#[ignore]
fn a_century_of_alliances() {
    let extra = std::env::var("BF_AI_RULES").unwrap_or_default();
    let rules = format!("war,crisis,forces,ai_alliance{extra}");
    println!("rules: {rules}");
    let d = data(&rules);
    let setup = d.rules().ai_alliance.unwrap();
    let mut s = session(&d);
    let years: i32 = std::env::var("BF_YEARS")
        .ok()
        .and_then(|y| y.parse().ok())
        .unwrap_or(100);
    let mut wars = 0u32;
    for y in 1925..1925 + years {
        // The pacts as the system will see them in January.
        s.sim.run_until(Date::new(y, 1, 5));
        {
            let w = s.world();
            let sh = &setup.shadow;
            let rel = bf_sim::relations::measure(&sh.relations, &sh.cat, w, sh.table.as_deref(), y);
            let tag = |i: u16| {
                w.countries
                    .iter()
                    .nth(usize::from(i))
                    .unwrap()
                    .1
                    .tag
                    .clone()
            };
            for (a, b, e) in bf_sim::alliance::pacts(&setup, w, &rel) {
                println!("  {y} {} + {} against {}", tag(a), tag(b), tag(e));
            }
        }
        s.sim.run_until(Date::new(y + 1, 1, 1));
        let w = s.world();
        let n = w.war.conflicts.wars.len() as u32;
        if n > 0 && n != wars {
            for x in &w.war.conflicts.wars {
                let tags = |v: &Vec<u16>| {
                    v.iter()
                        .map(|&i| {
                            w.countries
                                .iter()
                                .nth(usize::from(i))
                                .unwrap()
                                .1
                                .tag
                                .clone()
                        })
                        .collect::<Vec<_>>()
                };
                println!(
                    "  {y} war {:?} against {:?}",
                    tags(&x.side_a),
                    tags(&x.side_b)
                );
            }
        }
        wars = n;
    }
    let w = s.world();
    let all = defences(w);
    println!("in force at the end: {} {:?}", all.len(), all);
    let ended = w
        .treaties
        .ended
        .iter()
        .filter(|a| a.key.starts_with("agreement-"))
        .count();
    println!("ended: {ended}");
}
