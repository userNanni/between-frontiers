//! The AI's economic pressure (switch `ai_economic_pressure`, the owner's EP1;
//! `docs/ai.pt-BR.md`, "Tarifa e embargo como arma"). Each quarter a country without a player
//! measures the relations and, against each partner:
//!
//! - **the tariff:** the surcharge it adds to every good from the partner (CT2,
//!   `TariffTable::partners`) goes toward the step its hostility reaches (`steps`: hostility and
//!   points), one step a quarter, up or down. Only against a partner it depends little on: the
//!   partner sells it at most `dependence_max` of its imports (last year's flows). A preference
//!   (a negative entry) is left alone, and the agreements in force still cap the tariff
//!   (`trade::tariff_by`): the AI breaks no clause for it.
//! - **the embargo** (CT6): only at war with the partner or with a crisis open between them;
//!   lifted when neither holds.
//! - **never against a supplier without a substitute:** a partner that is, in some building
//!   group, the only seller the country leans toward above `substitute_min` of its favourite
//!   (`TradeState::pref`). Without the preferences (trade by pair off), only the dependence holds.
//!
//! The player's country keeps out of it, unless its folders are delegated
//! (`Switches::folder_delegation`): then the trade folder moves the surcharges by the same rule,
//! with its reasons kept, and offers the embargoes for the player to sign (`crate::delegation`).
//!
//! Nothing new is saved for the AI: the tables and the embargoes are the memory.

use std::sync::Arc;

use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use serde::{Deserialize, Serialize};

use crate::delegation::Motive;
use crate::game::GameWorld;

/// `data/diplomacy/relations.ron`, `pressure`. DESIGN VALUES.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PressureRules {
    /// (hostility from which, surcharge in thousandths of points), increasing.
    pub steps: Vec<(i32, u16)>,
    /// The most of the country's imports the partner may sell for a tariff or an embargo, per
    /// mille.
    pub dependence_max: u32,
    /// A seller above this share of the favourite (65,535ths) counts as a substitute.
    pub substitute_min: u16,
}

/// What the system reads.
pub struct PressureSetup {
    pub rules: PressureRules,
    pub relations: crate::relations::RelationsSetup,
    pub cat: Arc<crate::econ::Catalogue>,
    pub table: Option<Arc<crate::demography::communities::CommunityTable>>,
    /// The player's country has its trade folder (`Switches::folder_delegation`).
    pub folders: bool,
}

/// A quarter's changes: the AI's, and the player's folder's with their reasons.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Quarter {
    pub ai: Vec<Move>,
    pub folder: Option<(usize, Vec<(Move, Motive)>)>,
}

/// One change: (country, partner, new surcharge or `None`, embargo on or off).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Move {
    Tariff(u16, u16, Option<i16>),
    Embargo(u16, u16, bool),
}

/// The share of `a`'s imports that `b` sells it, last year, per mille.
pub fn dependence(world: &GameWorld, a: usize, b: usize) -> u32 {
    let t = &world.econ.trade;
    let k = usize::from(t.n);
    if a >= k || b >= k {
        return 0;
    }
    let bought = |s: usize| {
        t.last_year
            .get(s * k + a)
            .map_or(0, |v| i128::from(v.raw().max(0)))
    };
    let all: i128 = (0..k).filter(|&s| s != a).map(bought).sum();
    if all <= 0 {
        return 0;
    }
    (bought(b) * 1000 / all).clamp(0, 1000) as u32
}

/// Whether `b` is, in some building group, the only seller `a` leans toward above `min`.
pub fn without_substitute(world: &GameWorld, a: usize, b: usize, min: u16) -> bool {
    let groups = crate::economy::BUILDING_GROUPS.len();
    let pref = &world.econ.trade.pref;
    (0..groups).any(|g| {
        pref.get(a * groups + g).is_some_and(|row| {
            let mut strong = row.iter().filter(|(_, w)| *w >= min);
            matches!((strong.next(), strong.next()), (Some((s, _)), None) if usize::from(*s) == b)
        })
    })
}

/// The clash between the two, the war first.
fn war_or_crisis(world: &GameWorld, a: u16, b: u16) -> Option<Motive> {
    let c = &world.war.conflicts;
    let war = c.wars.iter().any(|w| {
        (w.side_a.contains(&a) && w.side_b.contains(&b))
            || (w.side_a.contains(&b) && w.side_b.contains(&a))
    });
    let crisis = || {
        c.crises
            .iter()
            .any(|k| (k.by == a && k.target == b) || (k.by == b && k.target == a))
    };
    if war {
        Some(Motive::War)
    } else {
        crisis().then_some(Motive::Crisis)
    }
}

/// This quarter's moves of the countries without a player, from the relations' measures.
pub fn moves(
    rules: &PressureRules,
    world: &GameWorld,
    rel: &crate::relations::Relations,
) -> Vec<Move> {
    let player = crate::delegation::player(world);
    (0..world.countries.len())
        .filter(|&a| Some(a) != player)
        .flat_map(|a| moves_of(rules, world, rel, a))
        .map(|(m, _)| m)
        .collect()
}

/// This quarter's moves of country `a`, each with its reason.
pub fn moves_of(
    rules: &PressureRules,
    world: &GameWorld,
    rel: &crate::relations::Relations,
    a: usize,
) -> Vec<(Move, Motive)> {
    let mut out = Vec::new();
    for b in (0..world.countries.len()).filter(|&b| b != a) {
        let (ai, bi) = (a as u16, b as u16);
        let hostility = rel.pair(ai, bi).map_or(0, |p| p.hostility);
        let sold = dependence(world, a, b);
        // What keeps the country from pressing this partner, if anything.
        let held = if sold > rules.dependence_max {
            Some(Motive::Dependence(sold as u16))
        } else {
            without_substitute(world, a, b, rules.substitute_min).then_some(Motive::NoSubstitute)
        };
        let free = held.is_none();
        // The tariff: one step a quarter toward the step the hostility reaches.
        let now = world.tariffs.countries.get(a).map_or(0, |t| t.points(bi));
        if now >= 0 {
            let want = if free {
                rules
                    .steps
                    .iter()
                    .filter(|(h, _)| hostility >= *h)
                    .map(|(_, p)| *p as i16)
                    .max()
                    .unwrap_or(0)
            } else {
                0
            };
            let levels: Vec<i16> = std::iter::once(0)
                .chain(rules.steps.iter().map(|(_, p)| *p as i16))
                .collect();
            let below = levels
                .iter()
                .copied()
                .filter(|&l| l < now)
                .max()
                .unwrap_or(0);
            let above = levels.iter().copied().filter(|&l| l > now).min();
            let next = if want > now {
                above.unwrap_or(want).min(want)
            } else if want < now {
                below.max(want)
            } else {
                now
            };
            if next != now {
                let h = hostility.clamp(0, 1000) as u16;
                let motive = if next > now {
                    Motive::Hostility(h)
                } else {
                    held.unwrap_or(Motive::Calmer(h))
                };
                out.push((Move::Tariff(ai, bi, (next != 0).then_some(next)), motive));
            }
        }
        // The embargo: only at war or in a crisis, and never against a supplier without a
        // substitute.
        let on = world.tariffs.embargoes.binary_search(&(ai, bi)).is_ok();
        let clash = war_or_crisis(world, ai, bi);
        let want = free && clash.is_some();
        if on != want {
            let motive = if want { clash } else { held };
            out.push((Move::Embargo(ai, bi, want), motive.unwrap_or(Motive::Peace)));
        }
    }
    out
}

/// The quarterly step (`Switches::ai_economic_pressure`).
pub struct AiPressure {
    pub setup: Arc<PressureSetup>,
}

impl System<GameWorld> for AiPressure {
    type Changes = Quarter;

    fn name(&self) -> &'static str {
        "ai_economic_pressure"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 9 }
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .write(crate::econ::week::ECON)
            .read(crate::polity::POLITY)
            .read(crate::demography::DEMOGRAPHY)
            .read(crate::war::state::WAR)
            .read(crate::treaty_system::TREATIES)
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        if ctx.date.month % 3 != 1 {
            return Quarter::default();
        }
        let s = &*self.setup;
        let rel = crate::relations::measure(
            &s.relations,
            &s.cat,
            world,
            s.table.as_deref(),
            ctx.date.year,
        );
        Quarter {
            ai: moves(&s.rules, world, &rel),
            folder: crate::delegation::player(world)
                .filter(|_| s.folders)
                .map(|ci| (ci, moves_of(&s.rules, world, &rel, ci))),
        }
    }

    fn apply(&self, ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        for m in changes.ai {
            match m {
                Move::Tariff(a, b, v) => world.tariffs.table_mut(usize::from(a)).set_partner(b, v),
                Move::Embargo(a, b, on) => world.tariffs.set_embargo(a, b, on),
            }
        }
        if let Some((ci, moves)) = changes.folder {
            crate::delegation::trade_quarter(world, ci, &moves, ctx.date);
        }
    }
}
