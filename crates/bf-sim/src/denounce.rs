//! FN16, the AI leaves a defence it would not honour (switch `ai_denounce`, with `ai_alliance`;
//! docs/ai.pt-BR.md, "Denunciar ou quebrar pela conta"): each January a country without a player
//! weighs every security pact in which it promises defence. The cost of keeping it is IA4's cost
//! of entering, against the partner's main enemy, by the chance of the call (that enemy's
//! hostility to the partner, per mille). The price of leaving is IA4's price of betraying: the
//! reputation lost. When the cost passes the price (IA4's account says it would not honour), it
//! leaves:
//! - **with notice** (`notice_years` above zero) it denounces: the pact ends when the notice
//!   runs out, without a breach;
//! - **without** it breaks the pact now: a breach of every clause it gives, valued at its forces'
//!   cost for a year (the clause's value in IA4's account), on its security reputation.
//!
//! Only pacts of security clauses alone (defence, border guarantee, non-aggression,
//! consultation): leaving one never drops a base, a debt or a border with it.

use std::collections::BTreeSet;
use std::sync::Arc;

use laplace_schelling::Fixed;
use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};

use crate::alliance::{AllianceSetup, main_enemies};
use crate::game::GameWorld;
use crate::treaty::{Agreement, ClauseKind};

/// A pact to leave: `tag` leaves agreement `agreement`; `value`: the breach's when it has no
/// notice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exit {
    pub agreement: u32,
    pub tag: String,
    pub against: String,
    pub notice: bool,
    pub value: Fixed,
}

/// Whether the agreement holds security clauses alone.
fn security_only(a: &Agreement) -> bool {
    a.kept.iter().all(|c| {
        matches!(
            c.kind,
            ClauseKind::Defence
                | ClauseKind::BorderGuarantee
                | ClauseKind::NonAggression
                | ClauseKind::Consultation
        )
    })
}

/// Whether `t` has given its foreign policy to another (a subject).
fn subject(world: &GameWorld, t: &str) -> bool {
    world.treaties.agreements.iter().any(|ag| {
        ag.kept
            .iter()
            .any(|c| matches!(c.kind, ClauseKind::ForeignPolicy) && ag.side(&c.giver).contains(&t))
    })
}

/// Whether `tag` already denounced agreement `a` with notice in `year`: its term ends within
/// the notice.
fn denounced(a: &Agreement, year: i32) -> bool {
    let end = (year - a.signed + i32::from(a.notice_years)).max(0);
    a.term_years.is_some_and(|t| i32::from(t) <= end)
}

/// This January's exits, from the relations' measures.
pub fn exits(
    setup: &AllianceSetup,
    world: &GameWorld,
    rel: &crate::relations::Relations,
    year: i32,
) -> Vec<Exit> {
    let n = world.countries.len();
    let enemy = main_enemies(rel, n, setup.rules.hostility_min, &Default::default());
    let player = world
        .countries
        .iter()
        .position(|(id, _)| Some(id) == world.player)
        .map(|i| i as u16);
    let ix = |t: &str| {
        world
            .countries
            .iter()
            .position(|(_, c)| c.tag == t)
            .map(|i| i as u16)
    };
    let tag = |i: u16| {
        world
            .countries
            .iter()
            .nth(usize::from(i))
            .map(|(_, c)| c.tag.clone())
            .unwrap_or_default()
    };
    let mil = &setup.shadow.military;
    let power = |i: u16| crate::war::crisis::combat_power(mil, &world.war, usize::from(i));
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for a in world
        .treaties
        .agreements
        .iter()
        .filter(|a| security_only(a))
    {
        if a.notice_years > 0 && denounced(a, year) {
            continue;
        }
        for c in a
            .kept
            .iter()
            .filter(|c| matches!(c.kind, ClauseKind::Defence | ClauseKind::BorderGuarantee))
        {
            for g in a.side(&c.giver) {
                let Some(gi) = ix(g) else { continue };
                if Some(gi) == player || subject(world, g) || seen.contains(&(a.id, gi)) {
                    continue;
                }
                for r in a.side(&c.receiver).into_iter().filter(|r| *r != g) {
                    let Some(ri) = ix(r) else { continue };
                    let Some(e) = enemy[usize::from(ri)] else {
                        continue;
                    };
                    if e == gi || world.war.conflicts.at_war(gi, e) {
                        continue;
                    }
                    let chance = rel.pair(ri, e).map_or(0, |p| p.hostility).clamp(0, 1000);
                    let foe = power(e).mul_ratio(i64::from(chance), 1000);
                    if !foe.is_positive() {
                        continue;
                    }
                    let own = power(gi) + power(ri);
                    if crate::war::third::would_honour(&setup.honour, mil, world, gi, own, foe) {
                        continue;
                    }
                    seen.insert((a.id, gi));
                    out.push(Exit {
                        agreement: a.id,
                        tag: g.to_owned(),
                        against: tag(e),
                        notice: a.notice_years > 0,
                        value: crate::war::third::forces_cost_year(world, gi),
                    });
                    break;
                }
            }
        }
    }
    out
}

/// The January step (`Switches::ai_denounce`).
pub struct AiDenounce {
    pub setup: Arc<AllianceSetup>,
}

impl System<GameWorld> for AiDenounce {
    type Changes = Vec<Exit>;

    fn name(&self) -> &'static str {
        "ai_denounce"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 6 }
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .read(crate::polity::POLITY)
            .read(crate::demography::DEMOGRAPHY)
            .read(crate::war::state::WAR)
            .read(crate::treaty_system::TREATIES)
            .write(crate::treaty_system::TREATIES)
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        if ctx.date.month != 1 {
            return Vec::new();
        }
        let s = &*self.setup.shadow;
        let rel = crate::relations::measure(
            &s.relations,
            &s.cat,
            world,
            s.table.as_deref(),
            ctx.date.year,
        );
        exits(&self.setup, world, &rel, ctx.date.year)
    }

    fn apply(&self, ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        for x in changes {
            crate::treaty_table::denounce_valued(world, x.agreement, &x.tag, ctx.date, x.value);
        }
    }
}
