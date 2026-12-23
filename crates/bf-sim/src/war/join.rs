//! FN11, entering a war under way without a duty (switch `ai_join_war`, the owner's FN11 of
//! 2026-12-03; `docs/ai.pt-BR.md`, "Entrar na guerra em curso"). The opportunist entry (Italy in
//! June 1940, the Soviet Union in August 1945): each month a country without a player, at no war,
//! weighs every war under way. It enters on the winning side when the losing side holds what it
//! wants: the account of honouring a call (IA4) with the gain of its stake in place of the
//! clause's value, under the thresholds of IA13 (`data/diplomacy/shadow.ron`):
//!
//! - **the stake**: the IA13 motives against a member of the losing side (an open claim, its land
//!   of 1925 held by the other, its people in the other's metropole), at least `stake_min`;
//! - **the winning side**: the side whose combat power is the larger now;
//! - **the ratio**: the winning side with it (its own power by the reach) over the losing side, at
//!   least `power_ratio`;
//! - **the account**: the stake × `value_weight` / 1000 covers the cost, its forces a year over
//!   GDP times `war_years` over the ratio (IA13's cost);
//! - **no breach**: not against a party it promised non-aggression.
//!
//! The best war by gain over cost; one entry a month for each country. What it gains at the peace
//! is the war's demand: the joiner's own stake at the table waits for the peace between
//! coalitions (FN9).

use std::sync::Arc;

use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};

use super::third::CallSide;
use crate::game::GameWorld;
use crate::relations::Relations;
use crate::shadow::ShadowSetup;
use crate::treaty::DutyKind;

/// One entry: `party` enters war `war` on `side`, for `stake` against `against`, at `ratio`
/// (per mille) and expected `cost` (per mille of GDP over the war).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub war: u32,
    pub party: u16,
    pub side: CallSide,
    pub against: u16,
    pub stake: u32,
    pub ratio: u32,
    pub cost: u32,
    /// H5: the popular pressure (`history_war_push`) added to the gain: an open entry's war
    /// milestone against `against`.
    pub push: u32,
    /// H6: the term of its agendas against `against` (`history_agendas`), added to the gain.
    pub agenda: i32,
}

fn tag(world: &GameWorld, c: u16) -> String {
    world
        .countries
        .iter()
        .nth(usize::from(c))
        .map(|(_, x)| x.tag.clone())
        .unwrap_or_default()
}

/// The entries of the month (`year`): every country without a player and at no war, its best.
pub fn entries(s: &ShadowSetup, rel: &Relations, world: &GameWorld, year: i32) -> Vec<Entry> {
    let r = &s.rules;
    let wars = &world.war.conflicts.wars;
    if wars.is_empty() {
        return Vec::new();
    }
    let player = world
        .countries
        .iter()
        .position(|(id, _)| Some(id) == world.player)
        .map(|i| i as u16);
    let power = |c: u16| -> i128 {
        i128::from(
            super::crisis::combat_power(&s.military, &world.war, usize::from(c))
                .raw()
                .max(0),
        )
    };
    let cinc = |c: u16| {
        rel.countries
            .iter()
            .find(|x| x.country == c)
            .map_or(0, |x| x.cinc)
    };
    let great = |c: u16| cinc(c) >= s.relations.rules.great_power;
    let reach = |a: u16, b: u16| -> i128 {
        if rel.near.contains(&(a.min(b), a.max(b))) || (great(a) && great(b)) {
            1000
        } else {
            i128::from(s.relations.rules.reach_far)
        }
    };
    let stake = |a: u16, b: u16| -> u32 {
        let (taken, abroad) = rel.stakes.get(&(a, b)).copied().unwrap_or((0, 0));
        let claim = s.relations.claims.iter().any(|&(x, y, from, until)| {
            x == a && y == b && from <= year && until.is_none_or(|u| year <= u)
        }) && s.relations.claim_land.weighs(world, a, b);
        let v = if claim {
            r.claim_share.max(taken).max(abroad)
        } else {
            taken.max(abroad).min(1000)
        };
        if v >= r.stake_min { v } else { 0 }
    };
    // H5: the popular pressure of the war milestones, once a month.
    let pushes = s
        .push
        .as_deref()
        .map(|p| {
            crate::history_pressure::war_push(p, world, laplace_schelling::Date::new(year, 1, 1))
        })
        .unwrap_or_default();
    // H6: the agendas that hold, once a month.
    let agendas = s
        .agendas
        .as_deref()
        .map(|g| g.pairs(&g.active(world)))
        .unwrap_or_default();
    let mut out = Vec::new();
    for c in 0..world.countries.len() as u16 {
        if Some(c) == player || super::budget::at_war(world, usize::from(c)) || power(c) == 0 {
            continue;
        }
        let tc = tag(world, c);
        let gdp = world.econ.markets[usize::from(c)].gdp_last_year;
        // Its forces a year over GDP; none before the forces' first week ordered (no account).
        let forces = super::third::forces_cost_year(world, c);
        if !gdp.is_positive() || !forces.is_positive() {
            continue;
        }
        let per_year = (forces.mul_ratio(1000, 1) / gdp).to_int_floor().max(0) as u64;
        let mut best: Option<(i64, Entry)> = None;
        for w in wars {
            for (lose, win, side) in [
                (&w.side_a, &w.side_b, CallSide::Defender),
                (&w.side_b, &w.side_a, CallSide::Attacker),
            ] {
                let (pl, pw): (i128, i128) = (
                    lose.iter().map(|&x| power(x)).sum(),
                    win.iter().map(|&x| power(x)).sum(),
                );
                if pw <= pl {
                    continue;
                }
                // The stake: the largest against a member of the losing side.
                let Some((against, st)) = lose
                    .iter()
                    .map(|&e| (e, stake(c, e)))
                    .filter(|x| x.1 > 0)
                    .max_by_key(|x| (x.1, std::cmp::Reverse(x.0)))
                else {
                    continue;
                };
                // No entry against a party promised non-aggression.
                if lose.iter().any(|&e| {
                    world
                        .treaties
                        .duties(&tc, &tag(world, e))
                        .iter()
                        .any(|d| d.party == tc && d.kind == DutyKind::NotAttack)
                }) {
                    continue;
                }
                // N-IA: no entry against a side whose nuclear escalation passes the most.
                if crate::shadow::escalation_bars(r, &s.military, world, c, lose) {
                    continue;
                }
                let mine = pw + power(c) * reach(c, against) / 1000;
                let ratio = (mine * 1000 / pl.max(1)).min(1_000_000) as u32;
                if ratio < r.power_ratio {
                    continue;
                }
                let cost = (per_year * u64::from(r.war_years) * 1000 / u64::from(ratio.max(1)))
                    .min(1_000_000) as u32;
                let push = pushes.get(&(c, against)).copied().unwrap_or(0);
                let agenda = agendas.get(&(c, against)).copied().unwrap_or(0);
                let gain = crate::agendas::with_term(
                    u64::from(st) * u64::from(r.value_weight) / 1000 + u64::from(push),
                    agenda,
                );
                if gain < u64::from(cost) {
                    continue;
                }
                let score = gain as i64 - i64::from(cost);
                if best.as_ref().is_none_or(|(x, _)| score > *x) {
                    best = Some((
                        score,
                        Entry {
                            war: w.id,
                            party: c,
                            side,
                            against,
                            stake: st,
                            ratio,
                            cost,
                            push,
                            agenda,
                        },
                    ));
                }
            }
        }
        if let Some((_, e)) = best {
            out.push(e);
        }
    }
    out
}

/// The monthly step (`Switches::ai_join_war`).
pub struct AiJoin {
    pub setup: Arc<ShadowSetup>,
}

impl System<GameWorld> for AiJoin {
    type Changes = Vec<Entry>;

    fn name(&self) -> &'static str {
        "ai_join_war"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 1 }
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .read(crate::polity::POLITY)
            .read(crate::demography::DEMOGRAPHY)
            .read(crate::treaty_system::TREATIES)
            .write(super::state::WAR)
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Vec<Entry> {
        if world.war.conflicts.wars.is_empty() {
            return Vec::new();
        }
        let s = &*self.setup;
        let rel = crate::relations::measure(
            &s.relations,
            &s.cat,
            world,
            s.table.as_deref(),
            ctx.date.year,
        );
        entries(s, &rel, world, ctx.date.year)
    }

    fn apply(&self, _ctx: &TickCtx, changes: Vec<Entry>, world: &mut GameWorld) {
        for e in changes {
            super::third::join(world, e.war, e.party, e.side);
        }
    }
}
