//! H3 (switch `history_pressure`): an open historical entry multiplies the margin of the
//! movements it pushes; the deviation (moving the entry's conditions away) lowers the factor.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use bf_sim::history_entries::EntryState;
use bf_sim::history_pressure::{month, sources, war_push};
use laplace_schelling::Date;

fn data(rules: &str) -> GameData {
    GameData::load_with(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."),
        rules,
    )
    .unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

/// Everyone in `tag` employed (`true`) or nobody (`false`).
fn employ(w: &mut GameWorld, tag: &str, all: bool) {
    let c = index(w, tag);
    for r in w
        .econ
        .regions
        .iter_mut()
        .filter(|r| usize::from(r.market) == c)
    {
        for p in &mut r.pops {
            p.employed = if all { i64::MAX } else { 0 };
        }
    }
}

#[test]
fn off_no_factor() {
    assert!(data("history_entries").rules().history_pressure.is_none());
    let d = data("history_entries,history_pressure");
    assert!(d.rules().history_pressure.is_some());
    assert!(d.new_world().history_pressure.is_empty());
}

/// Germany's revisionist rise, open in 1932 with unemployment at its threshold: the movements
/// it lists get the entry's weight; with everyone employed the proximity, and the factor, fall
/// to zero; closed, nothing.
#[test]
fn the_deviation_lowers_the_factor() {
    let d = data("history_entries,history_pressure");
    let setup = d.rules().history_pressure.unwrap();
    let p = d.politics.as_ref().unwrap();
    let revisionism = p.movement("revisionism").unwrap();
    let file: bf_sim::history_entries::EntriesFile = ron::from_str(
        &std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/history/entries.ron"),
        )
        .unwrap(),
    )
    .unwrap();
    let ger_entry = file
        .entries
        .iter()
        .position(|e| e.key == "revisionist_rise")
        .unwrap();
    let mut w = d.new_world();
    let ger = index(&w, "GER");
    w.history_entries.entries = vec![EntryState::default(); file.entries.len()];
    w.history_entries.entries[ger_entry].opened = Some((1930, 1, 8));
    w.history_entries.entries[ger_entry].milestones =
        vec![None; file.entries[ger_entry].milestones.len()];
    let at = Date::new(1932, 6, 8);
    employ(&mut w, "GER", false);
    let full = month(&setup, &w, at).factor(ger, revisionism);
    assert_eq!(full, 500);
    employ(&mut w, "GER", true);
    assert_eq!(month(&setup, &w, at).factor(ger, revisionism), 0);
    employ(&mut w, "GER", false);
    w.history_entries.entries[ger_entry].closed = Some(((1933, 1, 8), false));
    assert_eq!(month(&setup, &w, at).factor(ger, revisionism), 0);
}

/// What a screen shows as the source of each push adds up to the push itself, movement by
/// movement and pair by pair, inside the window and while it fades.
#[test]
fn the_sources_add_up_to_the_push() {
    let d = data("history_entries,history_pressure");
    let p = d.politics.as_ref().unwrap();
    let mut w = d.new_world();
    let tags: Vec<String> = w.countries.iter().map(|(_, c)| c.tag.clone()).collect();
    let tags: Vec<&str> = tags.iter().map(String::as_str).collect();
    // Two entries of one country, both pushing the revisionists, one with a war milestone.
    let file: bf_sim::history_entries::EntriesFile = ron::from_str(
        r#"(entries: [
            (key: "a", country: "GER", window: (1928, 1933), enter: [Unemployment(150)], exit_years: 3,
             movements: ["revisionism"],
             milestones: [
                (key: "m", when: [Law("political_police")], reference_date: "1933-02-28", source: "test", casus_belli: Some("POL")),
             ]),
            (key: "b", country: "GER", window: (1930, 1938), enter: [], exit_years: 3,
             movements: ["revisionism"],
             milestones: [
                (key: "n", when: [Law("universal_service")], reference_date: "1935-03-16", source: "test"),
             ]),
        ])"#,
    )
    .unwrap();
    let setup = bf_sim::history_pressure::PressureSetup::new(
        bf_sim::history_pressure::PressureRule { weight: 300 },
        std::sync::Arc::new(file.resolve(p, &tags).unwrap()),
        p,
    );
    let ger = index(&w, "GER");
    w.history_entries.entries = vec![
        EntryState {
            opened: Some((1930, 1, 8)),
            milestones: vec![None],
            ..EntryState::default()
        };
        2
    ];
    employ(&mut w, "GER", false);
    for at in [Date::new(1932, 6, 8), Date::new(1934, 6, 8)] {
        let parts = sources(&setup, &w, at);
        assert_eq!(parts.len(), 2);
        let whole = month(&setup, &w, at);
        for k in 0..p.movements.len() {
            let sum: i64 = parts
                .iter()
                .filter(|s| s.movements.contains(&(k as u16)))
                .map(|s| s.add)
                .sum();
            assert_eq!(i64::from(whole.factor(ger, k)), sum.min(1000), "{at:?} {k}");
        }
        let wars = war_push(&setup, &w, at);
        assert_eq!(wars.len(), 1);
        for ((by, to), v) in wars {
            let sum: i64 = parts
                .iter()
                .filter(|s| s.country == by && s.wars.iter().any(|&(_, t)| t == to))
                .map(|s| s.add)
                .sum();
            assert_eq!(i64::from(v), sum);
        }
    }
    // A closed entry is no source.
    w.history_entries.entries[0].closed = Some(((1933, 1, 8), false));
    assert_eq!(sources(&setup, &w, Date::new(1933, 6, 8)).len(), 1);
}
