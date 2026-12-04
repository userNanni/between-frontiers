//! H5 (switch `history_war_push`): an open entry's war milestone not reached yet adds its
//! historical pressure, by name, to the AI's value of a demand on the target (IA13) and to the
//! gain of entering a war against it (FN11). Off, or without the switches it needs, no term.

use std::path::PathBuf;
use std::sync::Arc;

use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use bf_sim::history_entries::{EntriesFile, EntryState};
use bf_sim::history_pressure::{PressureRule, PressureSetup, war_push};
use laplace_schelling::Date;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

const AI: &str = "war,crisis,negotiation,ai_peace,ai_crisis,ai_join_war";
const HISTORY: &str = "casus_belli,history_entries,history_pressure";

#[test]
fn off_or_without_what_it_needs_no_term() {
    let push = |r: &str| {
        let rules = data(r).rules();
        (
            rules.ai_crisis.expect("ai_crisis").push.is_some(),
            rules.ai_join.expect("ai_join").push.is_some(),
        )
    };
    assert_eq!(push(&format!("{AI},{HISTORY}")), (false, false));
    assert_eq!(
        push(&format!(
            "{AI},casus_belli,history_entries,history_war_push"
        )),
        (false, false)
    );
    assert_eq!(
        push(&format!("{AI},{HISTORY},history_war_push")),
        (true, true)
    );
}

/// Japan's war milestone against China (written here: the data has none without a page
/// source), in an entry without an entry condition: the whole weight inside the window, none
/// once reached, fading after the window, none closed.
#[test]
fn the_push_of_a_war_milestone() {
    let d = data(&format!("{AI},{HISTORY},history_war_push"));
    let file: EntriesFile = ron::from_str(
        r#"(entries: [(
            key: "continental_war",
            country: "JAP",
            window: (1931, 1937),
            enter: [],
            exit_years: 3,
            milestones: [
                (key: "war_in_china", when: [Law("universal_service")], reference_date: "1937-07-07", source: "test", casus_belli: Some("CHN")),
            ],
        )])"#,
    )
    .unwrap();
    let mut w = d.new_world();
    let tags: Vec<String> = w.countries.iter().map(|(_, c)| c.tag.clone()).collect();
    let tags: Vec<&str> = tags.iter().map(String::as_str).collect();
    let p = d.politics.as_ref().unwrap();
    let setup = PressureSetup::new(
        PressureRule { weight: 500 },
        Arc::new(file.resolve(p, &tags).unwrap()),
        p,
    );
    let (jap, chn) = (index(&w, "JAP"), index(&w, "CHN"));
    w.history_entries.entries = vec![EntryState {
        milestones: vec![None],
        ..EntryState::default()
    }];
    let at = Date::new(1935, 1, 1);
    assert!(war_push(&setup, &w, at).is_empty());
    w.history_entries.entries[0].opened = Some((1931, 9, 1));
    assert_eq!(
        war_push(&setup, &w, at).into_iter().collect::<Vec<_>>(),
        vec![((jap, chn), 500)]
    );
    // A year after the window: half the fade of two years.
    assert_eq!(
        war_push(&setup, &w, Date::new(1938, 12, 1)).get(&(jap, chn)),
        Some(&250)
    );
    w.history_entries.entries[0].milestones[0] = Some((1937, 7, 7));
    assert!(war_push(&setup, &w, at).is_empty());
    w.history_entries.entries[0].milestones[0] = None;
    w.history_entries.entries[0].closed = Some(((1936, 1, 1), false));
    assert!(war_push(&setup, &w, at).is_empty());
}
