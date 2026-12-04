//! The historical entries of the player's country (H2, `history_entries`,
//! `docs/history-rails.pt-BR.md`, "Entradas históricas"), for the Agendas: each entry's window
//! and state, and each milestone with the day it came in the run and its reference date. Read
//! once a month from `GameWorld::history_entries` and `data/history/entries.ron`; `None` with
//! the switch off.

use std::sync::OnceLock;

use bf_sim::game::GameWorld;
use bf_sim::history_entries::{Day, EntriesFile};
use laplace_schelling::calendar::Date;

/// One milestone of an entry.
#[derive(Clone, Debug, PartialEq)]
pub struct Milestone {
    /// `history-milestone-<key>`.
    pub key: String,
    /// The day it came in the run.
    pub reached: Option<Day>,
    /// The day it came in history (`YYYY-MM-DD`) and the act.
    pub reference: Option<Date>,
    pub source: String,
}

/// One entry of the player's country.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// `history-entry-<key>`.
    pub key: String,
    pub window: (i32, i32),
    pub opened: Option<Day>,
    /// The day it closed and whether every milestone came.
    pub closed: Option<(Day, bool)>,
    /// While open, the first month of the run of months its condition failed.
    pub failing_since: Option<Day>,
    pub exit_years: u8,
    pub milestones: Vec<Milestone>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HistoryView {
    pub month: (i32, u8),
    pub tag: String,
    pub entries: Vec<Entry>,
}

/// The entries of the game's `data/` folder, read on first use; `None` when the file is missing
/// or does not parse.
fn shared() -> Option<&'static EntriesFile> {
    static FILE: OnceLock<Option<EntriesFile>> = OnceLock::new();
    FILE.get_or_init(|| {
        let path = crate::paths::Paths::discover()
            .data
            .join("history/entries.ron");
        let text = std::fs::read_to_string(path).ok()?;
        ron::from_str(&text).ok()
    })
    .as_ref()
}

/// The entries of country `tag`; `None` with the switch off (no state) or without the file.
pub fn read(world: &GameWorld, tag: &str, date: Date) -> Option<HistoryView> {
    read_with(shared()?, world, tag, date)
}

/// [`read`] with the entries given.
pub fn read_with(
    file: &EntriesFile,
    world: &GameWorld,
    tag: &str,
    date: Date,
) -> Option<HistoryView> {
    let state = &world.history_entries;
    if state.is_empty() {
        return None;
    }
    let entries = file
        .entries
        .iter()
        .zip(&state.entries)
        .filter(|(d, _)| d.country == tag)
        .map(|(d, s)| Entry {
            key: d.key.clone(),
            window: d.window,
            opened: s.opened,
            closed: s.closed,
            failing_since: s.failing_since,
            exit_years: d.exit_years,
            milestones: d
                .milestones
                .iter()
                .enumerate()
                .map(|(i, m)| Milestone {
                    key: m.key.clone(),
                    reached: s.milestones.get(i).copied().flatten(),
                    reference: bf_sim::history_entries::parse_date(&m.reference_date),
                    source: m.source.clone(),
                })
                .collect(),
        })
        .collect();
    Some(HistoryView {
        month: (date.year, date.month),
        tag: tag.to_owned(),
        entries,
    })
}
