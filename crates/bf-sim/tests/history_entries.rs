//! H2 (switch `history_entries`): the historical entries of `data/history/entries.ron` open in
//! their window, record their milestones and close; they write nothing else.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use bf_sim::history_entries::month;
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

/// Puts `law` in force in `tag`, as the politics would.
fn enact(d: &GameData, w: &mut GameWorld, tag: &str, law: &str) {
    let p = d.politics.as_ref().unwrap();
    let l = p.law(law).unwrap();
    let g = usize::from(p.laws[l].group);
    let c = index(w, tag);
    w.politics.laws[c][g] = Some(l as u16);
}

#[test]
fn off_nothing_is_followed() {
    assert!(data("").rules().history_entries.is_none());
    assert!(data("history_entries").rules().history_entries.is_some());
}

/// Italy's fascist regime (window 1925–1930, no condition): open from the first month, a
/// milestone the month its law is in force, closed with failure two years after the window if
/// a milestone never came. Germany's entry does not open before its window.
#[test]
fn an_entry_opens_marks_and_closes() {
    let d = data("history_entries");
    let setup = d.rules().history_entries.unwrap();
    let mut w = d.new_world();
    let file: bf_sim::history_entries::EntriesFile = ron::from_str(
        &std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/history/entries.ron"),
        )
        .unwrap(),
    )
    .unwrap();
    let at = |key: &str| file.entries.iter().position(|e| e.key == key).unwrap();
    let (ita, ger) = (at("fascist_regime"), at("revisionist_rise"));

    w.history_entries = month(&setup, &w, Date::new(1925, 1, 8));
    let e = &w.history_entries.entries[ita];
    assert_eq!(e.opened, Some((1925, 1, 8)));
    assert_eq!(e.closed, None);
    assert!(w.history_entries.entries[ger].opened.is_none());

    enact(&d, &mut w, "ITA", "state_unions");
    w.history_entries = month(&setup, &w, Date::new(1925, 11, 8));
    let e = &w.history_entries.entries[ita];
    assert_eq!(e.milestones[0], Some((1925, 11, 8)));
    assert!(e.milestones[1..].iter().all(Option::is_none), "{e:?}");

    w.history_entries = month(&setup, &w, Date::new(1933, 1, 8));
    assert_eq!(
        w.history_entries.entries[ita].closed,
        Some(((1933, 1, 8), false))
    );
    // A closed entry keeps its record.
    enact(&d, &mut w, "ITA", "no_free_elections");
    w.history_entries = month(&setup, &w, Date::new(1933, 2, 8));
    assert_eq!(w.history_entries.entries[ita].milestones[3], None);
}

/// Every milestone has a reference date and a page source (HR12), checked at load; the file
/// loads without the switch as well.
#[test]
fn every_milestone_has_a_source() {
    let file: bf_sim::history_entries::EntriesFile = ron::from_str(
        &std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/history/entries.ron"),
        )
        .unwrap(),
    )
    .unwrap();
    assert!(file.entries.len() >= 8);
    for e in &file.entries {
        for m in &e.milestones {
            assert!(!m.source.is_empty(), "{} {}", e.key, m.key);
            assert!(bf_sim::history_entries::parse_date(&m.reference_date).is_some());
        }
    }
    assert!(data("").history_entries.is_some());
}
