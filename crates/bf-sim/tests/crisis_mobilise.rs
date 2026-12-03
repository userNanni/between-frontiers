//! FN12 (switch `crisis_mobilise`, with `ai_crisis`): in a crisis, the parties without a player
//! mobilize while the demander's reachable power is near the threshold of war (`mobilise_at` per
//! mille of `war_ratio`), and demobilize at no war when no crisis keeps them.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use bf_sim::treaty::Proposal;
use bf_sim::war::{Crisis, Stage};
use laplace_schelling::Date;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

const BASE: &str = "war,crisis,forces,negotiation,ai_peace,ai_crisis";

#[test]
fn off_nobody_mobilises_in_a_crisis() {
    let at = |r: &str| data(r).rules().ai_crisis.map(|s| s.rules.mobilise_at);
    assert_eq!(at(BASE), Some(0));
    assert_eq!(at(&format!("{BASE},crisis_mobilise")), Some(900));
    // The shadow's rules keep it off: it only records.
    assert_eq!(
        data("war,crisis,forces,shadow_ai,crisis_mobilise")
            .rules()
            .shadow
            .map(|s| s.rules.mobilise_at),
        Some(0)
    );
}

fn crisis(by: u16, target: u16, stage: Stage) -> Crisis {
    Crisis {
        id: 0,
        by,
        target,
        demand: Proposal {
            side_a: Vec::new(),
            side_b: Vec::new(),
            clauses: Vec::new(),
            term_years: None,
            notice_years: 0,
        },
        weeks_left: 4,
        stage,
        casus_belli: false,
    }
}

/// Italy demands of Yugoslavia: near the threshold both mobilize, the player's country never;
/// far from it, nobody; once the crisis is gone they demobilize, but not a country at war.
#[test]
fn who_mobilises_and_who_stands_down() {
    let d = data(BASE);
    let mut w = d.new_world();
    let (ita, yug, gre) = (index(&w, "ITA"), index(&w, "YUG"), index(&w, "GRE"));
    w.war
        .conflicts
        .crises
        .push(crisis(ita, yug, Stage::Waiting));
    let near = bf_sim::shadow::mobilise(&w, None, |_, _| true);
    assert_eq!(near, vec![(ita.min(yug), true), (ita.max(yug), true)]);
    assert_eq!(
        bf_sim::shadow::mobilise(&w, Some(yug), |_, _| true),
        vec![(ita, true)]
    );
    assert!(bf_sim::shadow::mobilise(&w, None, |_, _| false).is_empty());
    // Accepted, it no longer keeps them.
    w.war.conflicts.crises[0].stage = Stage::Accepted;
    assert!(bf_sim::shadow::mobilise(&w, None, |_, _| true).is_empty());
    // The crisis gone, the two mobilized: they stand down; Greece, at war, stays.
    w.war.conflicts.crises.clear();
    for c in [ita, yug, gre] {
        w.war.countries[usize::from(c)].mobilized = true;
    }
    let tur = index(&w, "TUR");
    w.war.conflicts.wars.push(bf_sim::war::WarOn {
        id: 0,
        side_a: vec![gre],
        side_b: vec![tur],
        crisis: u32::MAX,
        demand: crisis(gre, tur, Stage::Refused).demand,
        since: (1925, 1, 1),
    });
    let mut want = vec![(ita, false), (yug, false)];
    want.sort();
    assert_eq!(bf_sim::shadow::mobilise(&w, None, |_, _| true), want);
}

/// The conference, 1925 to `BF_YEARS` (20) later, with and without the switch: each crisis with
/// its parties, the weeks each was mobilized while the crisis ran, and how it ended.
#[test]
#[ignore = "long: two runs of twenty years, run in the slot"]
fn crises_with_mobilisation() {
    let years: i32 = std::env::var("BF_YEARS")
        .ok()
        .and_then(|y| y.parse().ok())
        .unwrap_or(20);
    let extra = std::env::var("BF_AI_RULES").unwrap_or_default();
    for on in [false, true] {
        let mut rules = BASE.to_owned();
        if on {
            rules += ",crisis_mobilise";
        }
        if !extra.is_empty() {
            rules += ",";
            rules += &extra;
        }
        println!("== rules: {rules}");
        let d = data(&rules);
        let mut s = Session::new(
            d.new_world(),
            1925,
            Date::new(1925, 1, 1),
            2,
            Some(d.rules()),
        );
        let tag = |w: &GameWorld, c: u16| {
            w.countries
                .iter()
                .nth(usize::from(c))
                .map(|(_, x)| x.tag.clone())
                .unwrap_or_default()
        };
        // id -> (line, weeks the demander and the target were mobilized while it ran)
        let mut seen: std::collections::BTreeMap<u32, (String, u32, u32)> = Default::default();
        let mut wars = std::collections::BTreeSet::new();
        let mut lines = Vec::new();
        let mut day = Date::new(1925, 1, 1).to_days();
        let end = Date::new(1925 + years, 1, 1);
        while Date::from_days(day) < end {
            day += 7;
            s.sim.run_until(Date::from_days(day));
            let w = s.world();
            let date = Date::from_days(day);
            for k in &w.war.conflicts.crises {
                let e = seen.entry(k.id).or_insert_with(|| {
                    (
                        format!(
                            "{}-{:02} crisis {} {} -> {}",
                            date.year,
                            date.month,
                            k.id,
                            tag(w, k.by),
                            tag(w, k.target)
                        ),
                        0,
                        0,
                    )
                });
                e.1 += u32::from(w.war.countries[usize::from(k.by)].mobilized);
                e.2 += u32::from(w.war.countries[usize::from(k.target)].mobilized);
            }
            for war in &w.war.conflicts.wars {
                if wars.insert(war.id) {
                    lines.push(format!(
                        "{}-{:02} war {:?} against {:?}",
                        date.year,
                        date.month,
                        war.side_a.iter().map(|c| tag(w, *c)).collect::<Vec<_>>(),
                        war.side_b.iter().map(|c| tag(w, *c)).collect::<Vec<_>>()
                    ));
                }
            }
        }
        for (l, a, b) in seen.values() {
            println!("  {l}: weeks mobilized while it ran, demander {a}, target {b}");
        }
        for l in &lines {
            println!("  {l}");
        }
        let w = s.world();
        let at_peace_mobilized: Vec<String> = w
            .war
            .countries
            .iter()
            .enumerate()
            .filter(|(i, c)| c.mobilized && !bf_sim::war::budget::at_war(w, *i))
            .map(|(i, _)| tag(w, i as u16))
            .collect();
        println!("  at the end, mobilized at peace: {at_peace_mobilized:?}");
    }
}

/// The player holds the Saar; Germany (the AI) demands it in 1925 and the player lets the
/// deadline run. Week by week to 1926: the weeks Germany was mobilized while its crisis waited,
/// and after it; off, none.
#[test]
fn germany_mobilises_while_the_saar_waits() {
    let run = |rules: &str| -> (u32, u32, u32, bool) {
        let d = data(rules);
        let mut s = Session::new(
            d.new_world(),
            1925,
            Date::new(1925, 1, 1),
            2,
            Some(d.rules()),
        );
        s.submit(bf_sim::game::GameCommand::ChoosePlayer { tag: "SAA".into() });
        let ger = index(s.world(), "GER") as usize;
        let (mut crisis_weeks, mut during, mut after) = (0, 0, 0);
        let mut seen = false;
        let mut day = Date::new(1925, 1, 1).to_days();
        while Date::from_days(day) < Date::new(1926, 1, 1) {
            day += 7;
            s.sim.run_until(Date::from_days(day));
            let w = s.world();
            let open = w
                .war
                .conflicts
                .crises
                .iter()
                .any(|k| usize::from(k.by) == ger);
            let mob = w.war.countries[ger].mobilized;
            if open {
                seen = true;
                crisis_weeks += 1;
                during += u32::from(mob);
            } else if seen && !bf_sim::war::budget::at_war(w, ger) {
                after += u32::from(mob);
            }
        }
        let war = !s.world().war.conflicts.wars.is_empty();
        println!(
            "{rules}: crisis weeks {crisis_weeks}, Germany mobilized {during} of them, {after} weeks after at peace; war {war}"
        );
        (crisis_weeks, during, after, war)
    };
    let off = run(BASE);
    let on = run(&format!("{BASE},crisis_mobilise"));
    assert!(off.0 > 0, "Germany demands the Saar");
    assert_eq!(off.1, 0);
    assert!(on.1 > 0, "on, Germany mobilizes while the crisis waits");
    assert_eq!(on.2, 0, "and stands down when it ends at peace");
}
