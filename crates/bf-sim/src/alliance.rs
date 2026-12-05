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
//! sign_now`): the record and the duties are the table's. Nothing new is saved: the agreements
//! are the memory.
//!
//! FN15 (switch `ai_agreements`): two more agreements, and the player asked at the table.
//! - **Guarantee:** a pair with the same main enemy where only the stronger would honour a
//!   mutual defence: the stronger guarantees the weaker's borders (`BorderGuarantee`, one way;
//!   Britain and France to Poland, 1939).
//! - **Non-aggression:** two countries hostile to each other (at least `hostility_min`), each
//!   with its main enemy elsewhere, promise not to attack each other (the Soviet-Polish pact of
//!   1932; the German-Soviet pact of 1939): each keeps its hands free against its main enemy.
//! - **The player:** a pair with the player is proposed to the player at the table (an
//!   alliance the AI would honour, a guarantee the AI gives or asks for, a non-aggression), who
//!   answers there; the AI side's account alone decides it proposes.

use std::collections::{BTreeMap, BTreeSet};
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
    /// FN15 (`Switches::ai_agreements`): guarantees, non-aggression and the player asked.
    pub more: bool,
    /// FN15: the player is asked only with the negotiation table (`Switches::negotiation`), where
    /// it answers; without it, a deal with the player is not proposed (the AI's choices stay the
    /// same).
    pub ask_player: bool,
    pub rules: AllianceRules,
    pub honour: crate::war::crisis::HonourRules,
    pub clauses: Arc<ClauseCatalogue>,
    /// H6 (`Switches::history_agendas`): the agendas, whose term adds to the hostility by which
    /// the main enemy is chosen; `None` with the switch off.
    pub agendas: Option<Arc<crate::agendas::AgendasSetup>>,
}

/// An alliance to sign: (a, b, their main enemy).
pub type Pact = (u16, u16, u16);

/// Each country's main enemy: the most hostile pair at or above `min`, ties by the lower index.
/// `agenda` (H6): a term added to the hostility of (country, other), by the country's agendas.
pub fn main_enemies(
    rel: &crate::relations::Relations,
    n: usize,
    min: i32,
    agenda: &BTreeMap<(u16, u16), i32>,
) -> Vec<Option<u16>> {
    let mut best: Vec<Option<(i32, u16)>> = vec![None; n];
    for p in &rel.pairs {
        for (x, y) in [(p.a, p.b), (p.b, p.a)] {
            let hx = p.hostility + agenda.get(&(x, y)).copied().unwrap_or(0);
            if hx < min {
                continue;
            }
            let Some(slot) = best.get_mut(usize::from(x)) else {
                continue;
            };
            let better = match slot {
                None => true,
                Some((h, e)) => hx > *h || (hx == *h && y < *e),
            };
            if better {
                *slot = Some((hx, y));
            }
        }
    }
    best.into_iter().map(|b| b.map(|(_, e)| e)).collect()
}

/// H6: the agendas' terms toward each (country, other), empty with the switch off.
fn agenda_terms(setup: &AllianceSetup, world: &GameWorld) -> BTreeMap<(u16, u16), i32> {
    setup
        .agendas
        .as_deref()
        .map(|g| g.pairs(&g.active(world)))
        .unwrap_or_default()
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
    let enemy = main_enemies(
        rel,
        n,
        setup.rules.hostility_min,
        &agenda_terms(setup, world),
    );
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

/// FN15: an agreement the AI makes, by kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DealKind {
    /// Mutual defence (IA16).
    Alliance,
    /// `a` guarantees `b`'s borders.
    Guarantee,
    /// Mutual non-aggression.
    NonAggression,
}

/// FN15: an agreement to make: `a` proposes to `b`; `to_player`: `b` is the player and
/// answers at the table (else it is signed at once).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deal {
    pub a: u16,
    pub b: u16,
    pub kind: DealKind,
    pub to_player: bool,
}

/// Whether `a` and `b` already promise each other not to attack.
fn non_aggression(world: &GameWorld, a: &str, b: &str) -> bool {
    world.treaties.agreements.iter().any(|ag| {
        ag.kept.iter().any(|c| {
            matches!(c.kind, ClauseKind::NonAggression)
                && ag.side(&c.giver).contains(&a)
                && ag.side(&c.receiver).contains(&b)
        })
    })
}

/// Whether `a` already guarantees `b`'s borders, or defends it.
fn guarantees(world: &GameWorld, a: &str, b: &str) -> bool {
    world.treaties.agreements.iter().any(|ag| {
        ag.kept.iter().any(|c| {
            matches!(c.kind, ClauseKind::BorderGuarantee | ClauseKind::Defence)
                && ag.side(&c.giver).contains(&a)
                && ag.side(&c.receiver).contains(&b)
        })
    })
}

/// FN15: this year's agreements: IA16's alliances, the guarantees where only the stronger would
/// honour, the non-aggression pacts between hostile countries with other main enemies, and the
/// pairs with the player proposed to the player. Each country makes at most one a year.
pub fn deals(
    setup: &AllianceSetup,
    world: &GameWorld,
    rel: &crate::relations::Relations,
) -> Vec<Deal> {
    let n = world.countries.len();
    let player = world
        .countries
        .iter()
        .position(|(id, _)| Some(id) == world.player)
        .map(|i| i as u16);
    let min = setup.rules.hostility_min;
    let enemy = main_enemies(rel, n, min, &agenda_terms(setup, world));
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
    let free = |a: u16, b: u16| -> Option<(&str, &str)> {
        let (ta, tb) = (tag(a)?, tag(b)?);
        (!at_war_with(world, a, b) && !subject(world, ta) && !subject(world, tb))
            .then_some((ta, tb))
    };
    let mut taken = BTreeSet::new();
    let mut out = Vec::new();
    // Against a common enemy: alliance, or guarantee by the stronger.
    let mut cands: Vec<(i32, u16, u16, u16)> = Vec::new();
    for a in 0..n as u16 {
        let Some(e) = enemy[usize::from(a)] else {
            continue;
        };
        for b in a + 1..n as u16 {
            if enemy[usize::from(b)] != Some(e) || b == e || a == e {
                continue;
            }
            if Some(a) == player && Some(b) == player {
                continue;
            }
            let Some((ta, tb)) = free(a, b) else {
                continue;
            };
            if bound(world, ta, tb) {
                continue;
            }
            cands.push((-(hostility(a, e) + hostility(b, e)), a, b, e));
        }
    }
    cands.sort();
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
        let (strong, weak) = if power(a) >= power(b) { (a, b) } else { (b, a) };
        let deal = match player {
            // With the player: the AI's side decides; the player answers.
            Some(p) if p == a || p == b => {
                let ai = if p == a { b } else { a };
                if honours(ai) {
                    Some(Deal {
                        a: ai,
                        b: p,
                        kind: DealKind::Alliance,
                        to_player: true,
                    })
                } else if ai == weak {
                    // It asks the player's guarantee: the player gives it.
                    Some(Deal {
                        a: p,
                        b: ai,
                        kind: DealKind::Guarantee,
                        to_player: true,
                    })
                } else {
                    None
                }
            }
            _ if honours(a) && honours(b) => Some(Deal {
                a,
                b,
                kind: DealKind::Alliance,
                to_player: false,
            }),
            _ if honours(strong) => {
                let (ts, tw) = (tag(strong).unwrap_or(""), tag(weak).unwrap_or(""));
                (!guarantees(world, ts, tw)).then_some(Deal {
                    a: strong,
                    b: weak,
                    kind: DealKind::Guarantee,
                    to_player: false,
                })
            }
            _ => None,
        };
        if let Some(d) = deal {
            taken.insert(a);
            taken.insert(b);
            out.push(d);
        }
    }
    // Non-aggression: hostile, each with its main enemy elsewhere; the most hostile first.
    let mut pairs: Vec<(i32, u16, u16)> = rel
        .pairs
        .iter()
        .filter(|p| p.hostility >= min)
        .filter(|p| {
            let (ea, eb) = (enemy[usize::from(p.a)], enemy[usize::from(p.b)]);
            ea.is_some_and(|e| e != p.b) && eb.is_some_and(|e| e != p.a)
        })
        .map(|p| (-p.hostility, p.a.min(p.b), p.a.max(p.b)))
        .collect();
    pairs.sort();
    for (_, a, b) in pairs {
        if taken.contains(&a) || taken.contains(&b) {
            continue;
        }
        let Some((ta, tb)) = free(a, b) else {
            continue;
        };
        if non_aggression(world, ta, tb) || bound(world, ta, tb) {
            continue;
        }
        let (a, b, to_player) = match player {
            Some(p) if p == a => (b, a, true),
            Some(p) if p == b => (a, b, true),
            _ => (a, b, false),
        };
        taken.insert(a);
        taken.insert(b);
        out.push(Deal {
            a,
            b,
            kind: DealKind::NonAggression,
            to_player,
        });
    }
    out
}

/// FN15: the agreement of a deal between `a` and `b`.
pub fn deal_proposal(rules: &AllianceRules, kind: DealKind, a: &str, b: &str) -> Proposal {
    let mut p = proposal(rules, a, b);
    match kind {
        DealKind::Alliance => {}
        DealKind::Guarantee => {
            p.clauses[0].kind = ClauseKind::BorderGuarantee;
            p.clauses[0].giver = Side::Senior;
            p.clauses[0].receiver = Side::Junior;
        }
        DealKind::NonAggression => p.clauses[0].kind = ClauseKind::NonAggression,
    }
    p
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

fn player_ix(world: &GameWorld) -> Option<u16> {
    world
        .countries
        .iter()
        .position(|(id, _)| Some(id) == world.player)
        .map(|i| i as u16)
}

/// The January step (`Switches::ai_alliance`).
pub struct AiAlliance {
    pub setup: Arc<AllianceSetup>,
}

impl System<GameWorld> for AiAlliance {
    type Changes = Vec<Deal>;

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
        if self.setup.more {
            deals(&self.setup, world, &rel)
        } else {
            pacts(&self.setup, world, &rel)
                .into_iter()
                .map(|(a, b, _)| Deal {
                    a,
                    b,
                    kind: DealKind::Alliance,
                    to_player: false,
                })
                .collect()
        }
    }

    fn apply(&self, ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        for Deal {
            a,
            b,
            kind,
            to_player,
        } in changes
        {
            let tag = |i: u16| {
                world
                    .countries
                    .iter()
                    .nth(usize::from(i))
                    .map(|(_, c)| c.tag.clone())
            };
            // Without the table the player could not answer: no proposal to it.
            if to_player && !self.setup.ask_player {
                continue;
            }
            let (Some(ta), Some(tb)) = (tag(a), tag(b)) else {
                continue;
            };
            let p = deal_proposal(&self.setup.rules, kind, &ta, &tb);
            // FN15: the player answers at the table; a proposal from the player's side (a
            // guarantee the AI asks of it) goes to the player too.
            let (from, to) =
                if to_player && kind == DealKind::Guarantee && Some(a) == player_ix(world) {
                    (tb.clone(), ta.clone())
                } else {
                    (ta.clone(), tb.clone())
                };
            if let Some(id) = world.treaties.table.propose(&from, &to, p, ctx.date)
                && !to_player
            {
                crate::treaty_table::sign_now(world, &self.setup.clauses, id, ctx.date);
            }
        }
    }
}
