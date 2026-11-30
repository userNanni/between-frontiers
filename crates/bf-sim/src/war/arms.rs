//! The treaty caps by type of arms in force (switch `arms_by_type`; the owner's AL1–AL4, AL6 and
//! AL7; `docs/war.pt-BR.md`, "Limites de armas por tipo nos tratados").
//!
//! - **AL2:** a cap by type is in the treaty's unit (tanks, aircraft, submarines, guns); the
//!   catalogue's elements are converted by [`ArmsRules::per_element`] (`data/military/arms.ron`).
//! - **AL3:** the breach is the forces in service above the cap. Honouring is the default: an
//!   order of the player that would pass a cap is cut to it ([`cut_orders`]) unless the player
//!   confirmed, in two steps, that the country goes past it (`GameCommand::AllowArmsBreach`).
//! - **AL4:** each month a country above a cap breaks the clause ([`breaches`]): both reputations
//!   by the clause's value, a cause to the other signatories, who may suspend what they gave.
//! - **AL6:** the player may denounce the caps of an agreement (`GameCommand::DenounceArms`): the
//!   caps fall at once, a breach of the whole clause.
//! - **AL7:** the AI honours the caps (`ai_orders`), until the AI phase decides by the account.

use std::sync::Arc;

use laplace_schelling::Fixed;
use laplace_schelling::Weekday;
use laplace_schelling::hash::{HashState, StateHasher};
use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use serde::{Deserialize, Serialize};

use super::ai_orders::{caps, category};
use super::catalogue::Military;
use super::state::CountryWar;
use crate::game::GameWorld;
use crate::treaty::{ArmsCategory, BreachCause, ClauseKind};

/// `data/military/arms.ron`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArmsRules {
    /// The treaty's units in one element of the catalogue, by category by type (AL2).
    pub per_element: Vec<(ArmsCategory, u32)>,
    /// The value of a month above a cap, per mille of the breaker's GDP of last year: what the
    /// harmed parties lose by it (AL4).
    pub breach_per_mille: u32,
}

impl ArmsRules {
    /// The treaty's units in one element of `cat`; 1 when the data does not say.
    pub fn units(&self, cat: ArmsCategory) -> i64 {
        self.per_element
            .iter()
            .find(|(c, _)| *c == cat)
            .map_or(1, |(_, n)| i64::from((*n).max(1)))
    }

    /// A cap by type in the treaty's unit, as whole elements (rounded down).
    pub fn cap_elements(&self, cat: ArmsCategory, max: u32) -> i64 {
        i64::from(max) / self.units(cat)
    }

    /// The caps of `caps` with those by type in elements, for the orders.
    pub fn in_elements(&self, caps: &[(ArmsCategory, u32)]) -> Vec<(ArmsCategory, u32)> {
        caps.iter()
            .map(|&(c, m)| {
                if c.by_type() {
                    (
                        c,
                        self.cap_elements(c, m).clamp(0, i64::from(u32::MAX)) as u32,
                    )
                } else {
                    (c, m)
                }
            })
            .collect()
    }
}

/// What the players did with the caps: the categories in which their country goes past them
/// (AL3), and the denunciations the week's step still has to price (AL6). Empty while nobody
/// did anything.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArmsState {
    /// (country, category), sorted.
    pub allowed: Vec<(u16, ArmsCategory)>,
    /// (agreement, clause, country): caps denounced this week, their breach still to record.
    pub denounced: Vec<(u32, u16, u16)>,
}

impl ArmsState {
    pub fn is_empty(&self) -> bool {
        self.allowed.is_empty() && self.denounced.is_empty()
    }

    pub fn allows(&self, country: u16, cat: ArmsCategory) -> bool {
        self.allowed.binary_search(&(country, cat)).is_ok()
    }

    pub fn allow(&mut self, country: u16, cat: ArmsCategory) {
        if let Err(i) = self.allowed.binary_search(&(country, cat)) {
            self.allowed.insert(i, (country, cat));
        }
    }
}

impl HashState for ArmsState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.allowed.len());
        for (c, k) in &self.allowed {
            h.write_u16(*c);
            h.write_u8(*k as u8);
        }
        h.write_len(self.denounced.len());
        for (a, i, c) in &self.denounced {
            h.write_u32(*a);
            h.write_u16(*i);
            h.write_u16(*c);
        }
    }
}

/// What country `c` holds of a category by type, in the treaty's unit.
pub fn held(rules: &ArmsRules, mil: &Military, c: &CountryWar, cat: ArmsCategory) -> i64 {
    super::ai_orders::holdings(mil, c, cat).to_int_floor() * rules.units(cat)
}

/// The player's orders cut to the caps by type its country did not confirm passing (AL3): the
/// elements in service and those still to come of each capped category stay within the cap,
/// the orders served in the order they were placed.
pub fn cut_orders(
    rules: &ArmsRules,
    mil: &Military,
    world: &GameWorld,
    ci: usize,
    tag: &str,
    c: &mut CountryWar,
) {
    for (cat, max) in caps(world, tag).into_iter().filter(|(k, _)| k.by_type()) {
        if world.arms.allows(ci as u16, cat) {
            continue;
        }
        let mut room =
            rules.cap_elements(cat, max) - super::ai_orders::holdings(mil, c, cat).to_int_floor();
        for o in &mut c.queue {
            let Some(ty) = mil.unit(&o.unit) else {
                continue;
            };
            let t = &mil.types[ty as usize];
            if category(&t.key, t.domain) != Some(cat) {
                continue;
            }
            let left = (o.ordered - o.delivered).max(Fixed::ZERO);
            let keep = left.min(Fixed::from_int(room.max(0)));
            o.ordered = o.delivered + keep;
            room -= keep.to_int_floor();
        }
    }
}

/// The month's breaches of the caps by type (AL4): (agreement, clause, breaker, value) for each
/// clause whose cap a party's forces pass, once a month.
pub fn breaches(
    rules: &ArmsRules,
    mil: &Military,
    world: &GameWorld,
) -> Vec<(u32, usize, String, Fixed)> {
    let mut out = Vec::new();
    for a in &world.treaties.agreements {
        for (i, cl) in a.kept.iter().enumerate() {
            let ClauseKind::ArmsLimit { caps } = &cl.kind else {
                continue;
            };
            let mut over: Vec<&str> = Vec::new();
            for cap in caps.iter().filter(|x| x.category.by_type()) {
                let Some(ci) = world.countries.iter().position(|(_, s)| s.tag == cap.party) else {
                    continue;
                };
                let Some(c) = world.war.countries.get(ci) else {
                    continue;
                };
                if held(rules, mil, c, cap.category) > i64::from(cap.max)
                    && !over.contains(&cap.party.as_str())
                {
                    over.push(&cap.party);
                }
            }
            for tag in over {
                let ci = world
                    .countries
                    .iter()
                    .position(|(_, s)| s.tag == tag)
                    .unwrap_or(0);
                let gdp = world
                    .econ
                    .markets
                    .get(ci)
                    .map_or(Fixed::ZERO, |m| m.gdp_last_year);
                let value = gdp.mul_ratio(i64::from(rules.breach_per_mille), 1000);
                out.push((a.id, i, tag.to_owned(), value));
            }
        }
    }
    out
}

/// `tag` denounces the caps it gives in agreement `agreement` (AL6, `GameCommand::DenounceArms`):
/// they fall at once; the week's step prices the breach of each clause ([`ArmsWeek`]).
pub fn denounce(world: &mut GameWorld, tag: &str, agreement: u32) {
    let Some(ci) = world.countries.iter().position(|(_, s)| s.tag == tag) else {
        return;
    };
    let Some(a) = world
        .treaties
        .agreements
        .iter_mut()
        .find(|a| a.id == agreement)
    else {
        return;
    };
    for (i, c) in a.kept.iter_mut().enumerate() {
        if let ClauseKind::ArmsLimit { caps } = &mut c.kind
            && caps.iter().any(|x| x.party == tag && x.category.by_type())
        {
            caps.retain(|x| !(x.party == tag && x.category.by_type()));
            world.arms.denounced.push((agreement, i as u16, ci as u16));
        }
    }
}

/// The caps by type each week (`Switches::arms_by_type`): the denunciations priced, a breach of
/// the whole clause worth a year of months above the cap; and, the first week of each month, the
/// test of the forces against the caps.
pub struct ArmsWeek {
    pub rules: Arc<ArmsRules>,
    pub military: Arc<Military>,
}

impl System<GameWorld> for ArmsWeek {
    type Changes = Vec<(u32, usize, String, Fixed, BreachCause)>;

    fn name(&self) -> &'static str {
        "arms_week"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Weekly(Weekday::Monday)
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .read(super::state::WAR)
            .write(crate::treaty_system::TREATIES)
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        let gdp = |ci: usize| {
            world
                .econ
                .markets
                .get(ci)
                .map_or(Fixed::ZERO, |m| m.gdp_last_year)
        };
        let mut out: Self::Changes = world
            .arms
            .denounced
            .iter()
            .filter_map(|&(a, i, ci)| {
                let tag = world.countries.iter().nth(usize::from(ci))?.1.tag.clone();
                let value = gdp(usize::from(ci))
                    .mul_ratio(i64::from(self.rules.breach_per_mille) * 12, 1000);
                Some((a, usize::from(i), tag, value, BreachCause::Denounced))
            })
            .collect();
        if ctx.date.day <= 7 {
            out.extend(
                breaches(&self.rules, &self.military, world)
                    .into_iter()
                    .map(|(a, i, t, v)| (a, i, t, v, BreachCause::TestFailed)),
            );
        }
        out
    }

    fn apply(&self, ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        world.arms.denounced.clear();
        for (agreement, clause, by, value, cause) in changes {
            world
                .treaties
                .record_breach(agreement, clause, &by, value, ctx.date, cause);
        }
    }
}
