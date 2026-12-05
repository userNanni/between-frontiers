//! The historical entries in the Agendas (H2): the reading takes the player's country's entries
//! of `data/history/entries.ron`, in their order, with the state of the run beside them; with the
//! switch off there is nothing to read; every entry and milestone has its name in both locales.

use bf_sim::history_entries::{EntriesFile, EntriesState, EntryState};
use laplace_schelling::calendar::Date;

mod common;
use common::layout::root;

fn file() -> EntriesFile {
    let text = std::fs::read_to_string(root().join("data/history/entries.ron")).expect("entries");
    ron::from_str(&text).expect("entries parse")
}

#[test]
fn the_players_entries_read_with_their_state() {
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let mut world = data.new_world();
    let f = file();
    let date = Date::new(1930, 1, 1);
    assert!(bf_client::history_view::read_with(&f, &world, None, "ITA", date).is_none());
    let ita = f
        .entries
        .iter()
        .position(|e| e.country == "ITA")
        .expect("ITA");
    world.history_entries = EntriesState {
        entries: f
            .entries
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let mut s = EntryState {
                    milestones: vec![None; e.milestones.len()],
                    ..EntryState::default()
                };
                if i == ita {
                    s.opened = Some((1925, 2, 1));
                    s.milestones[0] = Some((1926, 4, 1));
                }
                s
            })
            .collect(),
    };
    let v =
        bf_client::history_view::read_with(&f, &world, None, "ITA", date).expect("ITA's entries");
    assert_eq!(
        v.entries.len(),
        f.entries.iter().filter(|e| e.country == "ITA").count()
    );
    let e = &v.entries[0];
    assert_eq!(e.key, f.entries[ita].key);
    assert_eq!(e.opened, Some((1925, 2, 1)));
    assert_eq!(e.milestones[0].reached, Some((1926, 4, 1)));
    assert!(e.milestones[1..].iter().all(|m| m.reached.is_none()));
    assert!(e.milestones.iter().all(|m| m.reference.is_some()));
}

#[test]
fn every_entry_and_milestone_has_a_name() {
    let f = file();
    for locale in ["pt-BR", "en"] {
        let dir = root().join("assets/i18n").join(locale);
        let text = std::fs::read_to_string(dir.join("history-entries.ftl")).expect("ftl");
        for e in &f.entries {
            let key = format!("history-entry-{} =", e.key);
            assert!(text.contains(&key), "{locale}: {key}");
            for m in &e.milestones {
                let key = format!("history-milestone-{} =", m.key);
                assert!(text.contains(&key), "{locale}: {key}");
            }
        }
    }
}

#[test]
fn the_pressure_reads_the_players_movements_pushed() {
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let p = data.politics.as_ref().expect("politics");
    let mut world = data.new_world();
    let f = file();
    world.history_entries = EntriesState {
        entries: f
            .entries
            .iter()
            .map(|e| EntryState {
                milestones: vec![None; e.milestones.len()],
                ..EntryState::default()
            })
            .collect(),
    };
    let ita = world
        .countries
        .iter()
        .position(|(_, c)| c.tag == "ITA")
        .expect("ITA");
    let mut factors = vec![vec![0u16; p.movements.len()]; world.countries.len()];
    factors[ita][1] = 500;
    factors[ita + 1][0] = 1000;
    world.history_pressure.factors = factors;
    let date = Date::new(1928, 6, 1);
    let v = bf_client::history_view::read_with(&f, &world, Some(p), "ITA", date).expect("view");
    assert_eq!(v.pressure, vec![(p.movements[1].key.clone(), 0.5)]);
    let off = bf_client::history_view::read_with(&f, &world, None, "ITA", date).expect("view");
    assert!(off.pressure.is_empty());
}
