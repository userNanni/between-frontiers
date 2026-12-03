//! H3 (switch `history_pressure`): an open historical entry multiplies the margin of the
//! movements it pushes; the deviation (moving the entry's conditions away) lowers the factor.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use bf_sim::history_entries::EntryState;
use bf_sim::history_pressure::month;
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
