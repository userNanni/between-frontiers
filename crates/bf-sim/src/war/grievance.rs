//! The neutral harmed by a blockade (switch `blockade_grievance`, the owner's NB1; `docs/ai.pt-BR.md`,
//! "O neutro prejudicado pelo bloqueio"): the United States of 1915–17. Each month a country at
//! peace whose trade with a blockaded country is cut (`SeaWar::cut`, the pairs whose every sea
//! route passes a zone the blockader holds) accumulates a grievance against the blockader, by the
//! share of its trade the cut takes: `gain` a month at a whole share. Without a cut against it
//! the grievance falls by `decay` of itself a month. The grievance enters the relations as its
//! own term (`relations.ron`, `weights.grievance`), so the hostility grows; going to war over it
//! is the AI's crisis (IA13), not an automatic war.
//!
//! MF5b (switch `merchant_grievance`): the submarines that raid an enemy's trade (MF5) sink the
//! neutrals' merchant ships too. Each month a raiding task force on station, its raid under way,
//! sinks `per_sub` tonnes for each submarine it holds, spread over the neutrals whose trade with
//! the enemy it cuts by their share of that trade; every thousand tonnes a neutral loses adds
//! `per_kilotonne` to its grievance against the raider.

use laplace_schelling::hash::{HashState, StateHasher};
use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use serde::{Deserialize, Serialize};

use super::catalogue::Military;
use crate::game::GameWorld;

/// `data/diplomacy/relations.ron`, `grievance`. DESIGN VALUES, per mille.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrievanceRules {
    /// Grievance a month when the cut takes the whole of the neutral's trade.
    pub gain: u32,
    /// Share of the grievance lost a month without a cut, at least one.
    pub decay: u32,
    /// MF5b (`Switches::merchant_grievance`): the merchant ships sunk; `None` with the switch
    /// off.
    #[serde(default)]
    pub sunk: Option<SunkRules>,
}

/// MF5b: the neutrals' merchant ships the raiders sink. DESIGN VALUES.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SunkRules {
    /// Tonnes sunk a month by each raiding submarine, over every flag trading with the enemy.
    pub per_sub: u32,
    /// Grievance (0 to 1000) for each thousand tonnes of a neutral's ships sunk.
    pub per_kilotonne: u32,
}

/// One neutral's grievance against one blockader, 0 to 1000.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grievance {
    pub neutral: u16,
    pub against: u16,
    pub value: u16,
}

/// The grievances, sorted by (neutral, against); empty with the switch off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrievanceState {
    pub pairs: Vec<Grievance>,
}

impl GrievanceState {
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }

    /// The grievance of `neutral` against `against`, 0 to 1000.
    pub fn of(&self, neutral: u16, against: u16) -> u16 {
        self.pairs
            .binary_search_by_key(&(neutral, against), |g| (g.neutral, g.against))
            .map_or(0, |i| self.pairs[i].value)
    }
}

impl HashState for GrievanceState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.pairs.len());
        for g in &self.pairs {
            h.write_u16(g.neutral);
            h.write_u16(g.against);
            h.write_u16(g.value);
        }
    }
}

/// The share of `p`'s trade (last year's flows, both ways) that goes to each partner, per mille
/// of its whole trade.
fn trade_share(world: &GameWorld, p: usize, q: usize) -> u32 {
    let t = &world.econ.trade;
    let k = usize::from(t.n);
    if p >= k || q >= k {
        return 0;
    }
    let at = |x: usize, y: usize| {
        t.last_year
            .get(x * k + y)
            .map_or(0, |v| i128::from(v.raw().max(0)))
    };
    let pair = at(p, q) + at(q, p);
    let all: i128 = (0..k)
        .filter(|&y| y != p)
        .map(|y| at(p, y) + at(y, p))
        .sum();
    if all <= 0 {
        return 0;
    }
    (pair * 1000 / all).clamp(0, 1000) as u32
}

fn at_war(world: &GameWorld, c: u16) -> bool {
    world
        .war
        .conflicts
        .wars
        .iter()
        .any(|w| w.side_a.contains(&c) || w.side_b.contains(&c))
}

/// MF5b: the submarines of each raid under way, by (raider, enemy): every task force raiding on
/// station, at war with the enemy, its raid cutting (`SeaWar::blockades`), with its share of the
/// raider's submarines.
pub fn raiders(mil: &Military, world: &GameWorld) -> std::collections::BTreeMap<(u16, u16), u64> {
    let mut out = std::collections::BTreeMap::new();
    for t in &world.war.fleet_missions {
        let super::sea::FleetMission::AttackTrade { zone, enemy } = t.mission else {
            continue;
        };
        if t.at != Some(zone)
            || t.sailing.is_some()
            || world
                .war
                .sea
                .blockades
                .binary_search(&(t.country, enemy))
                .is_err()
        {
            continue;
        }
        let Some(c) = world.war.countries.get(usize::from(t.country)) else {
            continue;
        };
        let subs: u64 = c
            .formations
            .iter()
            .filter(|f| mil.types[f.unit as usize].submerged)
            .filter_map(|f| {
                let key = &mil.types[f.unit as usize].key;
                let per = t.share.iter().find(|(k, _)| k == key)?.1;
                Some(f.elements.to_int_trunc().max(0) as u64 * u64::from(per) / 1000)
            })
            .sum();
        if subs > 0 {
            *out.entry((t.country, enemy)).or_default() += subs;
        }
    }
    out
}

/// MF5b: the tonnes of each neutral's ships sunk this month, by (neutral, raider).
pub fn sunk(
    r: &SunkRules,
    mil: &Military,
    world: &GameWorld,
) -> std::collections::BTreeMap<(u16, u16), u64> {
    let mut out = std::collections::BTreeMap::new();
    for ((raider, enemy), subs) in raiders(mil, world) {
        let tonnes = subs * u64::from(r.per_sub);
        for &(x, y) in &world.war.sea.cut {
            let neutral = match (x == enemy, y == enemy) {
                (true, false) => y,
                (false, true) => x,
                _ => continue,
            };
            if at_war(world, neutral) || neutral == raider {
                continue;
            }
            // The neutral's share of the enemy's trade.
            let share = trade_share(world, usize::from(enemy), usize::from(neutral));
            let t = tonnes * u64::from(share) / 1000;
            if t > 0 {
                *out.entry((neutral, raider)).or_default() += t;
            }
        }
    }
    out
}

/// This month's grievances: the old ones decayed, the new cuts added.
pub fn month(rules: &GrievanceRules, world: &GameWorld) -> GrievanceState {
    month_with(rules, None, world)
}

/// [`month`]; with the military (MF5b), the neutrals' ships sunk add to the grievance.
pub fn month_with(
    rules: &GrievanceRules,
    mil: Option<&Military>,
    world: &GameWorld,
) -> GrievanceState {
    use std::collections::BTreeMap;
    // The share of each neutral's trade each blockader cuts this month.
    let mut cut: BTreeMap<(u16, u16), u32> = BTreeMap::new();
    for &(x, y) in &world.war.sea.cut {
        for (blockaded, partner) in [(x, y), (y, x)] {
            if at_war(world, partner) {
                continue;
            }
            for &(by, _) in world
                .war
                .sea
                .blockades
                .iter()
                .filter(|(by, b)| *b == blockaded && *by != partner)
            {
                let s = trade_share(world, usize::from(partner), usize::from(blockaded));
                let e = cut.entry((partner, by)).or_default();
                *e = (*e + s).min(1000);
            }
        }
    }
    let mut out: BTreeMap<(u16, u16), u32> = world
        .grievance
        .pairs
        .iter()
        .map(|g| ((g.neutral, g.against), u32::from(g.value)))
        .collect();
    for (k, v) in out.iter_mut() {
        if !cut.contains_key(k) {
            *v = v.saturating_sub((*v * rules.decay / 1000).max(1));
        }
    }
    // MF5b: the ships sunk, by the tonnage.
    let sinking = match (&rules.sunk, mil) {
        (Some(r), Some(mil)) => sunk(r, mil, world)
            .into_iter()
            .map(|(k, t)| (k, (t * u64::from(r.per_kilotonne) / 1000).min(1000) as u32))
            .collect(),
        _ => std::collections::BTreeMap::new(),
    };
    for (k, s) in cut {
        let e = out.entry(k).or_default();
        *e = (*e + s * rules.gain / 1000).min(1000);
    }
    for (k, s) in sinking {
        let e = out.entry(k).or_default();
        *e = (*e + s).min(1000);
    }
    GrievanceState {
        pairs: out
            .into_iter()
            .filter(|(_, v)| *v > 0)
            .map(|((neutral, against), v)| Grievance {
                neutral,
                against,
                value: v as u16,
            })
            .collect(),
    }
}

/// The monthly step (`Switches::blockade_grievance`).
pub struct GrievanceMonth {
    pub rules: GrievanceRules,
    /// MF5b: the military, to count the raiders' submarines; `None` without the ships sunk.
    pub mil: Option<std::sync::Arc<Military>>,
}

impl System<GameWorld> for GrievanceMonth {
    type Changes = Option<GrievanceState>;

    fn name(&self) -> &'static str {
        "blockade_grievance"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 8 }
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .read(super::state::WAR)
            .write(super::state::WAR)
    }

    fn compute(&self, _ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        let next = month_with(&self.rules, self.mil.as_deref(), world);
        (next != world.grievance).then_some(next)
    }

    fn apply(&self, _ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        if let Some(g) = changes {
            world.grievance = g;
        }
    }
}
