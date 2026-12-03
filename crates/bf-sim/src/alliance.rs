//! The AI's alliances against a common enemy (switch `ai_alliance`, the owner's IA16;
//! `docs/ai.pt-BR.md`, "Aliança contra o mesmo inimigo"). Each January the relations are
//! measured; each country's **main enemy** is the one it is most hostile to, at least
//! `hostility_min`. Two countries without a player with the same main enemy, neither a subject
//! that gave its foreign policy away, neither at war with the other nor already bound to defend
//! the other, sign a mutual defence when both would honour it: the account that decides whether a call is honoured (IA4,
//! `third::would_honour`), with the enemy's combat power against the two of them together. Each
//! country signs at most one new alliance a year, the most hostile pair first.
//!
//! The agreement goes through the treaties' table and is closed as signed (`treaty_table::
//! sign_now`): the record and the duties are the table's. A proposal to the player is left for
//! later. Nothing new is saved: the agreements are the memory.

use std::collections::BTreeSet;
use std::sync::Arc;

use laplace_schelling::Fixed;
use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use serde::{Deserialize, Serialize};

use crate::game::GameWorld;
use crate::shadow::ShadowSetup;
use crate::treaty::{Clause, ClauseCatalogue, ClauseKind, Proposal, Side};

/// `data/diplomacy/shadow.ron`, `alliance`. DESIGN VALUES.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AllianceRules {
    /// The hostility (relations.ron's scale, 0 to 1000) from which a country is a main enemy.
    pub hostility_min: i32,
    /// The agreement's term and notice, years.
    pub term_years: u16,
    pub notice_years: u16,
}

/// What the system reads: the shadow's setup (relations, crisis rules and forces), the honour
/// rules and the clause catalogue.
pub struct AllianceSetup {
    pub shadow: Arc<ShadowSetup>,
    pub rules: AllianceRules,
    pub honour: crate::war::crisis::HonourRules,
    pub clauses: Arc<ClauseCatalogue>,
}

/// An alliance to sign: (a, b, their main enemy).
pub type Pact = (u16, u16, u16);

/// Each country's main enemy: the most hostile pair at or above `min`, ties by the lower index.
pub fn main_enemies(rel: &crate::relations::Relations, n: usize, min: i32) -> Vec<Option<u16>> {
    let mut best: Vec<Option<(i32, u16)>> = vec![None; n];
    for p in rel.pairs.iter().filter(|p| p.hostility >= min) {
        for (x, y) in [(p.a, p.b), (p.b, p.a)] {
            let Some(slot) = best.get_mut(usize::from(x)) else {
                continue;
            };
            let better = match slot {
                None => true,
                Some((h, e)) => p.hostility > *h || (p.hostility == *h && y < *e),
            };
            if better {
                *slot = Some((p.hostility, y));
            }
        }
    }
    best.into_iter().map(|b| b.map(|(_, e)| e)).collect()
}

/// Whether `a` and `b` already promise each other defence in an agreement in force.
fn bound(world: &GameWorld, a: &str, b: &str) -> bool {
    world.treaties.agreements.iter().any(|ag| {
        ag.kept.iter().any(|c| {
            matches!(c.kind, ClauseKind::Defence)
                && ((ag.side(&c.giver).contains(&a) && ag.side(&c.receiver).contains(&b))
                    || (ag.side(&c.giver).contains(&b) && ag.side(&c.receiver).contains(&a)))
        })
    })
}

/// Whether `t` has given its foreign policy to another (a subject: the Raj, a protectorate).
fn subject(world: &GameWorld, t: &str) -> bool {
    world.treaties.agreements.iter().any(|ag| {
        ag.kept
            .iter()
            .any(|c| matches!(c.kind, ClauseKind::ForeignPolicy) && ag.side(&c.giver).contains(&t))
    })
}

fn at_war_with(world: &GameWorld, a: u16, b: u16) -> bool {
    world.war.conflicts.wars.iter().any(|w| {
        (w.side_a.contains(&a) && w.side_b.contains(&b))
            || (w.side_a.contains(&b) && w.side_b.contains(&a))
    })
}

/// The alliances to sign this year, from the relations' measures.
pub fn pacts(
    setup: &AllianceSetup,
    world: &GameWorld,
    rel: &crate::relations::Relations,
) -> Vec<Pact> {
    let n = world.countries.len();
    let player = world
        .countries
        .iter()
        .position(|(id, _)| Some(id) == world.player)
        .map(|i| i as u16);
    let enemy = main_enemies(rel, n, setup.rules.hostility_min);
    let tag = |i: u16| {
        world
            .countries
            .iter()
            .nth(usize::from(i))
            .map(|(_, c)| c.tag.as_str())
    };
    let mil = &setup.shadow.military;
    let power = |i: u16| crate::war::crisis::combat_power(mil, &world.war, usize::from(i));
    let hostility = |a: u16, b: u16| rel.pair(a, b).map_or(0, |p| p.hostility);
    // The candidate pairs, the most hostile to their enemy first.
    let mut cands: Vec<(i32, u16, u16, u16)> = Vec::new();
    for a in 0..n as u16 {
        let Some(e) = enemy[usize::from(a)] else {
            continue;
        };
        for b in a + 1..n as u16 {
            if enemy[usize::from(b)] != Some(e) || Some(a) == player || Some(b) == player {
                continue;
            }
            if b == e || a == e || at_war_with(world, a, b) {
                continue;
            }
            let (Some(ta), Some(tb)) = (tag(a), tag(b)) else {
                continue;
            };
            if bound(world, ta, tb) || subject(world, ta) || subject(world, tb) {
                continue;
            }
            cands.push((-(hostility(a, e) + hostility(b, e)), a, b, e));
        }
    }
    cands.sort();
    let mut taken = BTreeSet::new();
    let mut out = Vec::new();
    for (_, a, b, e) in cands {
        if taken.contains(&a) || taken.contains(&b) {
            continue;
        }
        let own = power(a) + power(b);
        let foe = power(e);
        if foe <= Fixed::ZERO {
            continue;
        }
        let honours =
            |x: u16| crate::war::third::would_honour(&setup.honour, mil, world, x, own, foe);
        if honours(a) && honours(b) {
            taken.insert(a);
            taken.insert(b);
            out.push((a, b, e));
        }
    }
    out
}

/// The mutual defence of `a` and `b`.
pub fn proposal(rules: &AllianceRules, a: &str, b: &str) -> Proposal {
    Proposal {
        side_a: vec![a.to_owned()],
        side_b: vec![b.to_owned()],
        clauses: vec![Clause {
            kind: ClauseKind::Defence,
            giver: Side::All,
            receiver: Side::All,
            until: None,
            note: None,
        }],
        term_years: Some(rules.term_years),
        notice_years: rules.notice_years,
    }
}

/// The January step (`Switches::ai_alliance`).
pub struct AiAlliance {
    pub setup: Arc<AllianceSetup>,
}

impl System<GameWorld> for AiAlliance {
    type Changes = Vec<Pact>;

    fn name(&self) -> &'static str {
        "ai_alliance"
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
            .write(crate::econ::week::ECON)
            .write(crate::borders::op::BORDERS)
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
        pacts(&self.setup, world, &rel)
    }

    fn apply(&self, ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        for (a, b, _) in changes {
            let tag = |i: u16| {
                world
                    .countries
                    .iter()
                    .nth(usize::from(i))
                    .map(|(_, c)| c.tag.clone())
            };
            let (Some(ta), Some(tb)) = (tag(a), tag(b)) else {
                continue;
            };
            let p = proposal(&self.setup.rules, &ta, &tb);
            if let Some(id) = world.treaties.table.propose(&ta, &tb, p, ctx.date) {
                crate::treaty_table::sign_now(world, &self.setup.clauses, id, ctx.date);
            }
        }
    }
}
