//! The memory of war (switch `war_memory`, the owner's FN8; `docs/war.pt-BR.md`, "A memória da
//! guerra (FN8)"): what a country's people remember of a war against another, its dead and the
//! land the enemy held. Gradual by cohort, as in life: the people who lived the war keep it and
//! take it with them when they die; those born after do not bring it (no part handed down in this
//! first version). So the memory falls each month by the share of the country's people who died
//! that month, the death rate the demography measures.
//!
//! - While a country is at war, its memory against the leader of the other side is at least what
//!   the war has done to it so far: its dead of the war per million of its people (whole at
//!   `killed_full`) and the share of its people under the enemy (whole at all of them).
//! - The memory enters the relations as its own term (`relations.ron`, `weights.memory`): the
//!   hostility of the pair grows with the larger memory of either against the other.
//! - The memory of occupation feeds revisionism: the year's lost territory the politics reads
//!   (`polity`, `lost_territory`) is at least the country's largest memory of occupation.

use std::collections::BTreeMap;

use laplace_schelling::hash::{HashState, StateHasher};
use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use serde::{Deserialize, Serialize};

use crate::game::GameWorld;

/// A whole memory, in the state's unit (per million).
pub const WHOLE: u32 = 1_000_000;

/// `data/diplomacy/relations.ron`, `war_memory`. DESIGN VALUE.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryRules {
    /// The dead of a war per million of the country's people that give a whole memory of
    /// losses.
    pub killed_full: u32,
}

/// What `country` remembers of its wars against `against`, each per million of a whole memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Memory {
    pub country: u16,
    pub against: u16,
    /// Of its dead.
    pub losses: u32,
    /// Of its people under the enemy.
    pub occupation: u32,
}

impl Memory {
    /// The memory as one term, 0 to 1000: the larger of its two parts.
    pub fn term(&self) -> i32 {
        (self.losses.max(self.occupation) / 1000) as i32
    }
}

/// The memories, sorted by (country, against); empty with the switch off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WarMemory {
    pub pairs: Vec<Memory>,
}

impl WarMemory {
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }

    /// The memory of `country` against `against`.
    pub fn of(&self, country: u16, against: u16) -> Option<&Memory> {
        self.pairs
            .binary_search_by_key(&(country, against), |m| (m.country, m.against))
            .ok()
            .map(|i| &self.pairs[i])
    }

    /// The hostility term of a pair, 0 to 1000: the larger memory of either against the other.
    pub fn term(&self, a: u16, b: u16) -> i32 {
        self.of(a, b)
            .map_or(0, Memory::term)
            .max(self.of(b, a).map_or(0, Memory::term))
    }

    /// `country`'s largest memory of occupation, per mille of a whole one.
    pub fn occupation(&self, country: u16) -> i32 {
        self.pairs
            .iter()
            .filter(|m| m.country == country)
            .map(|m| (m.occupation / 1000) as i32)
            .max()
            .unwrap_or(0)
    }
}

impl HashState for WarMemory {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.pairs.len());
        for m in &self.pairs {
            h.write_u16(m.country);
            h.write_u16(m.against);
            h.write_u32(m.losses);
            h.write_u32(m.occupation);
        }
    }
}

/// Each market's deaths last month per million of its people: the regions' yearly death rates
/// (`demography::Vital::deaths`, per thousand) weighted by their people, over twelve.
pub fn deaths_per_million(world: &GameWorld) -> Vec<u32> {
    let n = world.econ.markets.len();
    let mut dead = vec![0i128; n];
    let mut people = vec![0i128; n];
    for (ri, r) in world.econ.regions.iter().enumerate() {
        let m = usize::from(r.market);
        let Some(v) = world.demography.vital.get(ri) else {
            continue;
        };
        if m >= n {
            continue;
        }
        let p = i128::from(r.population().max(0));
        // deaths per thousand a year (Fixed, raw per million) × people.
        dead[m] += i128::from(v.deaths.raw().max(0)) * p;
        people[m] += p;
    }
    dead.iter()
        .zip(&people)
        .map(|(&d, &p)| {
            if p > 0 {
                // raw per thousand × 1000 (Fixed) → per million a year: d / p; a month: / 12.
                (d / p / 12).clamp(0, i128::from(WHOLE)) as u32
            } else {
                0
            }
        })
        .collect()
}

/// The enemy whose war `c` remembers: the leader of the other side of its first war.
fn enemy(world: &GameWorld, c: u16) -> Option<u16> {
    world.war.conflicts.wars.iter().find_map(|w| {
        if w.side_a.contains(&c) {
            w.side_b.first().copied()
        } else if w.side_b.contains(&c) {
            w.side_a.first().copied()
        } else {
            None
        }
    })
}

/// A month: the memories fall by the month's deaths, then the wars under way leave theirs.
pub fn month(rules: &MemoryRules, world: &GameWorld) -> WarMemory {
    let deaths = deaths_per_million(world);
    let mut out: BTreeMap<(u16, u16), (u32, u32)> = BTreeMap::new();
    for m in &world.war_memory.pairs {
        let d = u64::from(deaths.get(usize::from(m.country)).copied().unwrap_or(0));
        let fall = |v: u32| (u64::from(v) - u64::from(v) * d / u64::from(WHOLE)) as u32;
        out.insert((m.country, m.against), (fall(m.losses), fall(m.occupation)));
    }
    for (c, i) in &world.war.record.inputs {
        let Some(against) = enemy(world, *c) else {
            continue;
        };
        let losses = (u128::from(i.killed_per_million) * u128::from(WHOLE)
            / u128::from(rules.killed_full.max(1)))
        .min(u128::from(WHOLE)) as u32;
        let occupation = (i64::from(i.occupied.clamp(0, 1000)) * 1000) as u32;
        let e = out.entry((*c, against)).or_default();
        e.0 = e.0.max(losses);
        e.1 = e.1.max(occupation);
    }
    WarMemory {
        pairs: out
            .into_iter()
            .filter(|(_, (l, o))| *l > 0 || *o > 0)
            .map(|((country, against), (losses, occupation))| Memory {
                country,
                against,
                losses,
                occupation,
            })
            .collect(),
    }
}

/// The monthly step (`Switches::war_memory`).
pub struct MemoryMonth {
    pub rules: MemoryRules,
}

impl System<GameWorld> for MemoryMonth {
    type Changes = Option<WarMemory>;

    fn name(&self) -> &'static str {
        "war_memory"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 8 }
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .read(crate::demography::DEMOGRAPHY)
            .read(super::state::WAR)
            .write(super::state::WAR)
    }

    fn compute(&self, _ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        let next = month(&self.rules, world);
        (next != world.war_memory).then_some(next)
    }

    fn apply(&self, _ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        if let Some(m) = changes {
            world.war_memory = m;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_term_is_the_larger_memory_of_either() {
        let w = WarMemory {
            pairs: vec![
                Memory {
                    country: 1,
                    against: 2,
                    losses: 300_000,
                    occupation: 600_000,
                },
                Memory {
                    country: 2,
                    against: 1,
                    losses: 100_000,
                    occupation: 0,
                },
            ],
        };
        assert_eq!(w.term(1, 2), 600);
        assert_eq!(w.term(2, 1), 600);
        assert_eq!(w.term(1, 3), 0);
        assert_eq!(w.occupation(1), 600);
        assert_eq!(w.occupation(2), 0);
    }
}
