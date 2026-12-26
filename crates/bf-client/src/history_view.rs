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

use bf_sim::agendas::{AgendaCondition, AgendasSetup, Text};
use bf_sim::game::GameWorld;
use bf_sim::history_entries::{AFTER_WINDOW_YEARS, Condition, Day, EntriesFile, Reading};
use bf_sim::history_pressure::PressureSetup;
use bf_sim::politics::Politics;
use laplace_schelling::calendar::Date;

/// One condition of an entry, a milestone or an agenda, measured now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConditionLine {
    /// The condition with its catalogue key and threshold.
    pub what: AgendaCondition,
    pub reading: Reading,
}

impl ConditionLine {
    /// The threshold, per mille, and whether it is a ceiling; `None` for a law.
    pub fn limit(&self) -> Option<(u16, bool)> {
        match self.what {
            AgendaCondition::Law(_) | AgendaCondition::NotLaw(_) => None,
            AgendaCondition::Movement(_, at)
            | AgendaCondition::Unemployment(at)
            | AgendaCondition::Dependence(_, at) => Some((at, false)),
            AgendaCondition::LegitimacyAtMost(at) => Some((at, true)),
        }
    }
}

/// The conditions of an entry or a milestone measured in `country`; empty without the politics.
fn condition_lines(
    p: Option<&Politics>,
    conditions: &[Condition],
    world: &GameWorld,
    country: Option<usize>,
) -> Vec<ConditionLine> {
    let (Some(p), Some(country)) = (p, country) else {
        return Vec::new();
    };
    conditions
        .iter()
        .filter_map(|c| {
            Some(ConditionLine {
                what: match c {
                    Condition::Law(k) => AgendaCondition::Law(k.clone()),
                    Condition::NotLaw(k) => AgendaCondition::NotLaw(k.clone()),
                    Condition::Movement(k, at) => AgendaCondition::Movement(k.clone(), *at),
                    Condition::Unemployment(at) => AgendaCondition::Unemployment(*at),
                    Condition::LegitimacyAtMost(at) => AgendaCondition::LegitimacyAtMost(*at),
                },
                reading: bf_sim::history_entries::reading(p, c, world, country)?,
            })
        })
        .collect()
}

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
    /// What must hold for it to come; empty without the politics.
    pub when: Vec<ConditionLine>,
}

impl Milestone {
    /// Months from the date in history to the day in the run, or to `month` while it has not
    /// come; negative: the run is ahead.
    pub fn months_late(&self, month: (i32, u8)) -> Option<i32> {
        let at = self.reached.map_or(month, |(y, m, _)| (y, m));
        let r = self.reference?;
        Some((at.0 - r.year) * 12 + i32::from(at.1) - i32::from(r.month))
    }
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
    /// What must hold for it to open and to stay open; empty: nothing, or no politics to read.
    pub enter: Vec<ConditionLine>,
}

impl Entry {
    /// The month it closes unfinished if nothing changes: the condition failing for
    /// `exit_years` in a row, or the years after the window's end.
    pub fn closes(&self) -> (i32, u8) {
        closes(self.window, self.exit_years, self.failing_since)
    }
}

fn closes(window: (i32, i32), exit_years: u8, failing_since: Option<Day>) -> (i32, u8) {
    let end = (window.1 + AFTER_WINDOW_YEARS + 1, 1);
    failing_since.map_or(end, |(y, m, _)| end.min((y + i32::from(exit_years), m)))
}

/// The keys of entry `entry` and of its milestone `milestone`, by index, and the month the
/// entry closes if nothing changes; `None` without the file.
pub fn milestone_of(
    world: &GameWorld,
    entry: usize,
    milestone: usize,
) -> Option<(String, String, (i32, u8))> {
    let def = shared()?.entries.get(entry)?;
    let state = world.history_entries.entries.get(entry)?;
    Some((
        def.key.clone(),
        def.milestones.get(milestone)?.key.clone(),
        closes(def.window, def.exit_years, state.failing_since),
    ))
}

/// What one open entry pushes (`bf_sim::history_pressure::sources`), as fractions from 0 to 1.
#[derive(Clone, Debug, PartialEq)]
pub struct SourceLine {
    /// `history-entry-<key>` and its country.
    pub entry: String,
    pub tag: String,
    /// How close its conditions are, and what the window leaves of the push.
    pub proximity: f64,
    pub window: f64,
    /// What it adds to each movement's margin and to each war's value.
    pub add: f64,
    /// `movement-<key>`.
    pub movements: Vec<String>,
    /// The war milestones not reached yet (`history-milestone-<key>`) and their targets.
    pub wars: Vec<(String, String)>,
    /// The day the entry opened in the run.
    pub opened: Option<Day>,
}

/// Months an [`Alert`] stays on screen.
pub const ALERT_MONTHS: i32 = 12;
/// How much a popular pressure grows, per mille, before it is told of again.
const GROWTH: i64 = 100;

/// What another country came to have against the player's, told once in the overview.
#[derive(Clone, Debug, PartialEq)]
pub struct Alert {
    pub by: String,
    pub what: AlertKind,
    /// What it adds now to the AI's value of a war against the player, a fraction.
    pub share: f64,
    pub since: (i32, u8),
}

#[derive(Clone, Debug, PartialEq)]
pub enum AlertKind {
    /// Its agenda, by name, came to hold (H6).
    Agenda(Text),
    /// Its people came to demand the war (H5).
    Push,
    /// The demand grew since it was last told of.
    PushGrew,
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
    /// The open entries behind `pressure` and `war_push`, of every country; filled by the
    /// caller ([`sources`]), empty with `history_pressure` off.
    pub sources: Vec<SourceLine>,
    /// H6: the agendas of wave 1, the player's first, then those aimed at the player; empty with
    /// `history_agendas` off.
    pub agendas: Vec<AgendaLine>,
    /// H7: the historical characters, the player's first; empty with `characters` off.
    pub characters: Vec<crate::characters_view::CharacterLine>,
    /// H8: the starting rule `historical_pressure` and the switches of H2 to H7 it puts on,
    /// each with whether it is on; filled by the caller from the rules.
    pub rule: StartingRule,
    /// What came to stand against the player's country in the last [`ALERT_MONTHS`]; filled by
    /// [`HistoryView::follow`].
    pub alerts: Vec<Alert>,
    /// Each country whose people demand war on the player's, and the pressure last told of.
    pub told: Vec<(String, f64)>,
}

impl HistoryView {
    /// The agendas that hold now and push `by` against `tag` (one that holds back is no threat).
    pub fn agendas_against<'a>(&'a self, tag: &'a str) -> impl Iterator<Item = &'a AgendaLine> {
        self.agendas
            .iter()
            .filter(move |a| a.presses() && a.tag != tag && a.against.iter().any(|t| t == tag))
    }

    /// The popular pressures for war against `tag`.
    pub fn pushes_against<'a>(&'a self, tag: &'a str) -> impl Iterator<Item = &'a WarPush> {
        self.war_push
            .iter()
            .filter(move |p| p.against == tag && p.share > 0.0)
    }

    /// Fills `alerts` from the reading of an earlier month, `last`. Without one (a campaign just
    /// opened) what already stands is no news, but for a pressure whose entry opened in the last
    /// [`ALERT_MONTHS`]: the save keeps that day, and keeps none for an agenda.
    pub fn follow(&mut self, last: Option<&HistoryView>) {
        let last = last.filter(|l| l.tag == self.tag && l.month < self.month);
        let recent = |m: (i32, u8)| months(m, self.month) < ALERT_MONTHS;
        let kept = |by: &str, same: &dyn Fn(&AlertKind) -> bool| {
            last.and_then(|l| {
                l.alerts
                    .iter()
                    .find(|a| a.by == by && same(&a.what) && recent(a.since))
            })
        };
        let mut alerts = Vec::new();
        for a in self.agendas_against(&self.tag) {
            let held = last.is_none_or(|l| {
                l.agendas_against(&l.tag)
                    .any(|b| b.tag == a.tag && b.name == a.name)
            });
            let what = AlertKind::Agenda(a.name.clone());
            let since = if held {
                kept(&a.tag, &|k| *k == what).map(|k| k.since)
            } else {
                Some(self.month)
            };
            if let Some(since) = since {
                alerts.push(Alert {
                    by: a.tag.clone(),
                    what,
                    share: f64::from(a.weight) / 1000.0,
                    since,
                });
            }
        }
        let mut told = Vec::new();
        for p in self.pushes_against(&self.tag) {
            let before = last.and_then(|l| l.told.iter().find(|(by, _)| *by == p.by));
            let (news, level) = match before {
                Some((_, t)) if ((p.share - t) * 1000.0).round() as i64 >= GROWTH => {
                    (Some((AlertKind::PushGrew, self.month)), p.share)
                }
                Some((_, t)) => (
                    kept(&p.by, &|k| !matches!(k, AlertKind::Agenda(_)))
                        .map(|k| (k.what.clone(), k.since)),
                    *t,
                ),
                None if last.is_some() => (Some((AlertKind::Push, self.month)), p.share),
                None => (
                    self.opened(p)
                        .filter(|&m| recent(m))
                        .map(|m| (AlertKind::Push, m)),
                    p.share,
                ),
            };
            told.push((p.by.clone(), level));
            if let Some((what, since)) = news {
                alerts.push(Alert {
                    by: p.by.clone(),
                    what,
                    share: p.share,
                    since,
                });
            }
        }
        self.alerts = alerts;
        self.told = told;
    }

    /// The month the last entry behind a pressure opened.
    fn opened(&self, p: &WarPush) -> Option<(i32, u8)> {
        self.sources
            .iter()
            .filter(|s| s.tag == p.by && s.add > 0.0)
            .filter(|s| s.wars.iter().any(|(_, t)| *t == p.against))
            .filter_map(|s| s.opened.map(|(y, m, _)| (y, m)))
            .max()
    }
}

/// Whole months from `from` to `to`.
fn months(from: (i32, u8), to: (i32, u8)) -> i32 {
    (to.0 - from.0) * 12 + i32::from(to.1) - i32::from(from.1)
}

/// H8: the starting rule "historical pressure" (`historical_pressure`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StartingRule {
    pub on: bool,
    /// The switches of `Switches::HISTORICAL_PRESSURE` that are on.
    pub parts: Vec<&'static str>,
    /// `Switches::historical_lives`: no character dies before the day of their death in history.
    pub lives: bool,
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
            lives: switches.historical_lives,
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
    /// What must hold, measured now.
    pub conditions: Vec<ConditionLine>,
}

impl AgendaLine {
    /// Whether it holds now and pushes toward its targets.
    pub fn presses(&self) -> bool {
        self.active && self.weight > 0
    }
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
    let country = world.countries.iter().position(|(_, c)| c.tag == tag);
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
                    when: condition_lines(politics, &m.when, world, country),
                })
                .collect(),
            enter: condition_lines(politics, &d.enter, world, country),
        })
        .collect();
    let pressure = match (politics, country) {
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
        sources: Vec::new(),
        agendas: agendas.map_or_else(Vec::new, |a| agenda_lines(a, world, tag)),
        characters: crate::characters_view::read(world, tag),
        rule: StartingRule::default(),
        alerts: Vec::new(),
        told: Vec::new(),
    })
}

/// The open entries and what each pushes this month, by name: where `HistoryView::pressure` and
/// `HistoryView::war_push` come from.
pub fn sources(
    setup: &PressureSetup,
    politics: &Politics,
    world: &GameWorld,
    date: Date,
) -> Vec<SourceLine> {
    shared().map_or_else(Vec::new, |f| sources_with(f, setup, politics, world, date))
}

/// [`sources`] with the entries given.
pub fn sources_with(
    file: &EntriesFile,
    setup: &PressureSetup,
    politics: &Politics,
    world: &GameWorld,
    date: Date,
) -> Vec<SourceLine> {
    let tags: Vec<&str> = world
        .countries
        .iter()
        .map(|(_, c)| c.tag.as_str())
        .collect();
    let name = |i: u16| tags.get(usize::from(i)).map(|t| (*t).to_owned());
    bf_sim::history_pressure::sources(setup, world, Date::new(date.year, date.month, 1))
        .into_iter()
        .filter_map(|s| {
            let def = file.entries.get(s.entry)?;
            Some(SourceLine {
                opened: world
                    .history_entries
                    .entries
                    .get(s.entry)
                    .and_then(|e| e.opened),
                entry: def.key.clone(),
                tag: name(s.country)?,
                proximity: s.proximity as f64 / 1000.0,
                window: s.window as f64 / 1000.0,
                add: s.add as f64 / 1000.0,
                movements: s
                    .movements
                    .iter()
                    .filter_map(|&k| Some(politics.movements.get(usize::from(k))?.key.clone()))
                    .collect(),
                wars: s
                    .wars
                    .iter()
                    .filter_map(|&(m, t)| Some((def.milestones.get(m)?.key.clone(), name(t)?)))
                    .collect(),
            })
        })
        .collect()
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
            conditions: a
                .conditions
                .iter()
                .cloned()
                .zip(a.readings(world))
                .map(|(what, reading)| ConditionLine { what, reading })
                .collect(),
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
