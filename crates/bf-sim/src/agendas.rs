//! H6, the historical agendas of wave 1 (switch `history_agendas`; `docs/history-rails.pt-BR.md`,
//! "IA estratégica" and HR14): each agenda belongs to one country of 1925 and holds while its
//! condition holds, measured each time the AI decides; when the condition goes, the agenda goes.
//! An agenda never picks an action. It adds a named term (`agenda`) to the value of the actions
//! that serve its goal:
//! - **IA13**, the value of a demand on a country it is `against`;
//! - **FN11**, the gain of entering a war against such a country;
//! - **IA15**, the drive to rearm, with `rearm`;
//! - **IA16**, the hostility by which the main enemy is chosen, toward a country it is `against`.
//!
//! The weight may be negative (a restraint, the American Good Neighbour). The agendas and their
//! weights are DESIGN VALUES; a dated milestone would follow HR12 (none here). Nothing is kept in
//! the save: the condition is the memory.

use std::collections::BTreeMap;

use laplace_schelling::Fixed;
use serde::Deserialize;

use crate::econ::catalogue::Catalogue;
use crate::game::GameWorld;
use crate::history_entries::{Condition, Reading, Resolved};
use crate::politics::Politics;

/// A text in the two languages of the game.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Text {
    pub pt: String,
    pub en: String,
}

/// A condition of an agenda: those of the historical entries, and the dependence on imports.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub enum AgendaCondition {
    Law(String),
    NotLaw(String),
    Movement(String, u16),
    Unemployment(u16),
    LegitimacyAtMost(u16),
    /// The share of the market's demand for the good met by imports last week, per mille, at
    /// least this.
    Dependence(String, u16),
}

/// `data/history/agendas.ron`: one agenda.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgendaDef {
    pub key: String,
    /// Tag of 1925.
    pub country: String,
    pub name: Text,
    pub summary: Text,
    /// All must hold; empty: always.
    pub when: Vec<AgendaCondition>,
    /// Per mille, added to the value (negative: held back).
    pub weight: i32,
    /// Tags of 1925 its demands, wars and enmity aim at.
    #[serde(default)]
    pub against: Vec<String>,
    /// Whether it adds its weight to the drive to rearm (IA15).
    #[serde(default)]
    pub rearm: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgendasFile {
    pub agendas: Vec<AgendaDef>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cond {
    Entry(Resolved),
    Dependence(u16, u16),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Agenda {
    pub key: String,
    pub country: u16,
    pub name: Text,
    pub summary: Text,
    when: Vec<Cond>,
    /// The conditions as the file writes them, one for each of `when`, for a screen.
    pub conditions: Vec<AgendaCondition>,
    pub weight: i32,
    pub against: Vec<u16>,
    pub rearm: bool,
}

/// The agendas resolved against the catalogues and the countries, for the AI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgendasSetup {
    pub agendas: Vec<Agenda>,
}

impl AgendasFile {
    /// Checks every key and resolves it (countries in scenario order).
    pub fn resolve(
        &self,
        p: &Politics,
        cat: &Catalogue,
        tags: &[&str],
    ) -> Result<AgendasSetup, String> {
        let mut agendas = Vec::new();
        for a in &self.agendas {
            let at = |m: &str| format!("history/agendas.ron, {}: {m}", a.key);
            let tag = |t: &str| {
                tags.iter()
                    .position(|x| *x == t)
                    .map(|i| i as u16)
                    .ok_or_else(|| at(&format!("unknown country {t}")))
            };
            let mut when = Vec::new();
            for c in &a.when {
                let entry = |c: Condition| {
                    crate::history_entries::resolve_condition(p, &c)
                        .map(Cond::Entry)
                        .map_err(|m| at(&m))
                };
                when.push(match c {
                    AgendaCondition::Law(k) => entry(Condition::Law(k.clone()))?,
                    AgendaCondition::NotLaw(k) => entry(Condition::NotLaw(k.clone()))?,
                    AgendaCondition::Movement(k, v) => entry(Condition::Movement(k.clone(), *v))?,
                    AgendaCondition::Unemployment(v) => entry(Condition::Unemployment(*v))?,
                    AgendaCondition::LegitimacyAtMost(v) => entry(Condition::LegitimacyAtMost(*v))?,
                    AgendaCondition::Dependence(g, v) => Cond::Dependence(
                        cat.good(g)
                            .ok_or_else(|| at(&format!("unknown good {g}")))?,
                        *v,
                    ),
                });
            }
            if a.name.pt.trim().is_empty() || a.name.en.trim().is_empty() {
                return Err(at("a name in both languages"));
            }
            agendas.push(Agenda {
                key: a.key.clone(),
                country: tag(&a.country)?,
                name: a.name.clone(),
                summary: a.summary.clone(),
                when,
                conditions: a.when.clone(),
                weight: a.weight,
                against: a.against.iter().map(|t| tag(t)).collect::<Result<_, _>>()?,
                rearm: a.rearm,
            });
        }
        Ok(AgendasSetup { agendas })
    }
}

/// The share of `c`'s demand for good `g` met by imports last week, per mille.
pub fn dependence(world: &GameWorld, c: usize, g: u16) -> u32 {
    let Some(m) = world.econ.markets.get(c) else {
        return 0;
    };
    let (Some(&imp), Some(&dem)) = (
        m.net_import.get(usize::from(g)),
        m.demand.get(usize::from(g)),
    ) else {
        return 0;
    };
    if !dem.is_positive() || !imp.is_positive() {
        return 0;
    }
    (imp.mul_ratio(1000, 1) / dem).to_int_floor().clamp(0, 1000) as u32
}

/// The unemployment of `c` alone, as `econ::gold::unemployment` measures it.
pub(crate) fn unemployment_of(world: &GameWorld, c: usize) -> Fixed {
    let (mut idle, mut force) = (0i128, 0i128);
    for r in world
        .econ
        .regions
        .iter()
        .filter(|r| usize::from(r.market) == c)
    {
        for p in &r.pops {
            let f = i128::from(crate::econ::workers(p.size));
            force += f;
            idle += (f - i128::from(p.employed.max(0))).max(0);
        }
    }
    if force > 0 {
        Fixed::from_raw((idle * 1000 / force) as i64)
    } else {
        Fixed::ZERO
    }
}

impl Agenda {
    /// Whether it makes tension with the countries it is against (`crate::agenda_tension`): it
    /// rearms against them.
    pub fn makes_tension(&self) -> bool {
        self.rearm && self.weight > 0
    }

    /// Each condition measured now, in the order of `conditions`, for a screen; as
    /// [`AgendasSetup::active`] measures them.
    pub fn readings(&self, world: &GameWorld) -> Vec<Reading> {
        let c = usize::from(self.country);
        self.when
            .iter()
            .map(|w| match *w {
                Cond::Entry(r) => crate::history_entries::read_resolved(r, world, c),
                Cond::Dependence(g, at) => {
                    let now = dependence(world, c, g);
                    Reading {
                        holds: now >= u32::from(at),
                        now: Some(i64::from(now)),
                    }
                }
            })
            .collect()
    }
}

impl AgendasSetup {
    /// The agendas without those whose weight the hostility already holds
    /// (`Switches::agenda_tension`): for who adds the agendas' weight to the hostility.
    pub fn without_tension(&self) -> Self {
        Self {
            agendas: self
                .agendas
                .iter()
                .filter(|a| !a.makes_tension())
                .cloned()
                .collect(),
        }
    }

    /// Whether each agenda holds now.
    pub fn active(&self, world: &GameWorld) -> Vec<bool> {
        let mut idle: BTreeMap<usize, Fixed> = BTreeMap::new();
        self.agendas
            .iter()
            .map(|a| {
                let c = usize::from(a.country);
                if c >= world.econ.markets.len() {
                    return false;
                }
                a.when.iter().all(|w| match *w {
                    Cond::Entry(r) => {
                        let needs = matches!(r, Resolved::Unemployment(_));
                        let u = if needs {
                            *idle.entry(c).or_insert_with(|| unemployment_of(world, c))
                        } else {
                            Fixed::ZERO
                        };
                        crate::history_entries::holds(r, world, c, u)
                    }
                    Cond::Dependence(g, at) => dependence(world, c, g) >= u32::from(at),
                })
            })
            .collect()
    }

    /// The term of every pair (country, target) the agendas that hold aim at, summed.
    pub fn pairs(&self, active: &[bool]) -> BTreeMap<(u16, u16), i32> {
        let mut out = BTreeMap::new();
        for (a, &on) in self.agendas.iter().zip(active) {
            if !on {
                continue;
            }
            for &t in &a.against {
                *out.entry((a.country, t)).or_insert(0) += a.weight;
            }
        }
        out
    }

    /// The drive to rearm the agendas that hold add to `c` (IA15), 0 to 1000.
    pub fn rearm(&self, active: &[bool], c: u16) -> u32 {
        self.agendas
            .iter()
            .zip(active)
            .filter(|(a, on)| **on && a.rearm && a.country == c)
            .map(|(a, _)| i64::from(a.weight))
            .sum::<i64>()
            .clamp(0, 1000) as u32
    }

    /// The drive to rearm of `c` now (IA15), measuring only its own agendas.
    pub fn rearm_of(&self, world: &GameWorld, c: u16) -> u32 {
        if !self.agendas.iter().any(|a| a.rearm && a.country == c) {
            return 0;
        }
        self.rearm(&self.active(world), c)
    }
}

/// `term` added to a value in per mille, never below zero.
pub fn with_term(value: u64, term: i32) -> u64 {
    (i64::try_from(value).unwrap_or(i64::MAX) + i64::from(term)).max(0) as u64
}
