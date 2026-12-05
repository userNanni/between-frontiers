//! The historical entries of the player's country (H2, `history_entries`,
//! `docs/history-rails.pt-BR.md`, "Entradas históricas"), for the Agendas: each entry's window
//! and state, and each milestone with the day it came in the run and its reference date. Read
//! once a month from `GameWorld::history_entries` and `data/history/entries.ron`; `None` with
//! the switch off. With H3 (`history_pressure`), also what the open entries add to the margin of
//! each of the country's movements (`GameWorld::history_pressure`). With H5
//! (`history_war_push`), the popular pressure of the war milestones not reached yet on the AI's
//! demands (IA13) and war entries (FN11), with the player's country first. With H6
//! (`history_agendas`), the agendas of wave 1, whether each holds now and whom it aims at.

use std::sync::OnceLock;

use bf_sim::agendas::{AgendasSetup, Text};
use bf_sim::game::GameWorld;
use bf_sim::history_entries::{Day, EntriesFile};
use bf_sim::history_pressure::PressureSetup;
use bf_sim::politics::Politics;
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
    /// H3: the movements history pushes (`movement-<key>`) and the factor on their margin, a
    /// fraction from 0 to 1 (1: the margin counts twice); empty with `history_pressure` off or
    /// nothing pushed.
    pub pressure: Vec<(String, f64)>,
    /// H5: the popular pressure of an open entry's war milestone, the pairs with the player's
    /// country first; empty with `history_war_push` off (or what it needs) or nothing pushed.
    pub war_push: Vec<WarPush>,
    /// H6: the agendas of wave 1, the player's first, then those aimed at the player; empty with
    /// `history_agendas` off.
    pub agendas: Vec<AgendaLine>,
    /// H7: the historical characters, the player's first; empty with `characters` off.
    pub characters: Vec<crate::characters_view::CharacterLine>,
    /// H8: the starting rule `historical_pressure` and the switches of H2 to H7 it puts on,
    /// each with whether it is on; filled by the caller from the rules.
    pub rule: StartingRule,
}

/// H8: the starting rule "historical pressure" (`historical_pressure`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StartingRule {
    pub on: bool,
    /// The switches of `Switches::HISTORICAL_PRESSURE` that are on.
    pub parts: Vec<&'static str>,
}

impl StartingRule {
    /// The rule and its parts as `switches` has them.
    pub fn of(switches: &bf_sim::game::Switches) -> Self {
        let parts = bf_sim::game::Switches::HISTORICAL_PRESSURE
            .iter()
            .copied()
            .filter(|&name| match name {
                "casus_belli" => switches.casus_belli,
                "characters" => switches.characters,
                "history_agendas" => switches.history_agendas,
                "history_entries" => switches.history_entries,
                "history_pressure" => switches.history_pressure,
                "history_war_push" => switches.history_war_push,
                _ => false,
            })
            .collect();
        Self {
            on: switches.historical_pressure,
            parts,
        }
    }
}

/// One agenda (H6): the AI adds its weight, by name, to the actions that serve it.
#[derive(Clone, Debug, PartialEq)]
pub struct AgendaLine {
    pub tag: String,
    pub name: Text,
    pub summary: Text,
    /// Whether its condition holds now.
    pub active: bool,
    /// Per mille on the AI's value of a demand and gain of a war (negative: held back).
    pub weight: i32,
    pub against: Vec<String>,
    /// Whether it adds to the drive to rearm (IA15).
    pub rearm: bool,
}

/// One pair the popular pressure pushes to war (H5).
#[derive(Clone, Debug, PartialEq)]
pub struct WarPush {
    pub by: String,
    pub against: String,
    /// What it adds to the AI's value of a demand and gain of a war entry against `against`,
    /// a fraction from 0 to 1 (per mille in the sim).
    pub share: f64,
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

/// The entries of country `tag`; `None` with the switch off (no state) and no agendas, or
/// without the file.
pub fn read(
    world: &GameWorld,
    politics: Option<&Politics>,
    push: Option<&PressureSetup>,
    agendas: Option<&AgendasSetup>,
    tag: &str,
    date: Date,
) -> Option<HistoryView> {
    read_with(shared()?, world, politics, push, agendas, tag, date)
}

/// [`read`] with the entries given.
pub fn read_with(
    file: &EntriesFile,
    world: &GameWorld,
    politics: Option<&Politics>,
    push: Option<&PressureSetup>,
    agendas: Option<&AgendasSetup>,
    tag: &str,
    date: Date,
) -> Option<HistoryView> {
    let state = &world.history_entries;
    // The agendas (H6) and the characters (H7) stand without the entries; the war push (H5)
    // needs them.
    if state.is_empty() && agendas.is_none() && world.characters.is_empty() {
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
    let pressure = match (
        politics,
        world.countries.iter().position(|(_, c)| c.tag == tag),
    ) {
        (Some(p), Some(c)) if !world.history_pressure.is_empty() => p
            .movements
            .iter()
            .enumerate()
            .filter_map(|(k, m)| {
                let f = world.history_pressure.factor(c, k);
                (f > 0).then(|| (m.key.clone(), f64::from(f) / 1000.0))
            })
            .collect(),
        _ => Vec::new(),
    };
    Some(HistoryView {
        month: (date.year, date.month),
        tag: tag.to_owned(),
        entries,
        pressure,
        war_push: push.map_or_else(Vec::new, |p| war_push(p, world, tag, date)),
        agendas: agendas.map_or_else(Vec::new, |a| agenda_lines(a, world, tag)),
        characters: crate::characters_view::read(world, tag),
        rule: StartingRule::default(),
    })
}

/// H5: the pairs `war_push` gives on the first of the month (the day the AI's crisis weighs
/// it), those with `tag` first.
fn war_push(setup: &PressureSetup, world: &GameWorld, tag: &str, date: Date) -> Vec<WarPush> {
    let name = |i: u16| {
        world
            .countries
            .iter()
            .nth(usize::from(i))
            .map(|(_, c)| c.tag.clone())
    };
    let mut out: Vec<WarPush> =
        bf_sim::history_pressure::war_push(setup, world, Date::new(date.year, date.month, 1))
            .into_iter()
            .filter_map(|((by, against), v)| {
                Some(WarPush {
                    by: name(by)?,
                    against: name(against)?,
                    share: f64::from(v) / 1000.0,
                })
            })
            .collect();
    out.sort_by_key(|p| p.by != tag && p.against != tag);
    out
}

/// H6: every agenda with its state now, the player's first, then those aimed at the player.
fn agenda_lines(setup: &AgendasSetup, world: &GameWorld, tag: &str) -> Vec<AgendaLine> {
    let name = |i: u16| {
        world
            .countries
            .iter()
            .nth(usize::from(i))
            .map_or_else(String::new, |(_, c)| c.tag.clone())
    };
    let mut out: Vec<AgendaLine> = setup
        .agendas
        .iter()
        .zip(setup.active(world))
        .map(|(a, active)| AgendaLine {
            tag: name(a.country),
            name: a.name.clone(),
            summary: a.summary.clone(),
            active,
            weight: a.weight,
            against: a.against.iter().map(|&t| name(t)).collect(),
            rearm: a.rearm,
        })
        .collect();
    out.sort_by_key(|a| {
        if a.tag == tag {
            0
        } else if a.against.iter().any(|t| t == tag) {
            1
        } else {
            2
        }
    });
    out
}
