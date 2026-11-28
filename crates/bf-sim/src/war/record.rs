//! What the war screen reads and the simulation would not otherwise keep: the numbers behind each
//! term of the war support of the last week (the killed of this war per million, the basic needs
//! lost, the people under the enemy), and the reconstruction of the regions the war wrecked (the
//! plant levels destroyed, by building, and how many have come back). Empty in peace and out of
//! the hash then.

use std::collections::BTreeMap;

use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

use crate::game::GameWorld;

/// The levels of one building a region lost to the war.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LostLevels {
    /// The building (`Catalogue::buildings`).
    pub kind: u16,
    /// Levels destroyed so far.
    pub destroyed: u32,
    /// The region's levels of the building just after the last of them was destroyed: what is
    /// above it has come back.
    pub low: i64,
}

/// The reconstruction of one wrecked region.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rebuild {
    pub region: u32,
    /// By building, sorted.
    pub lost: Vec<LostLevels>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WarRecord {
    /// (country, what its war support read last week), sorted by country: the countries at war.
    pub inputs: Vec<(u16, super::support::Inputs)>,
    /// The wrecked regions not yet rebuilt, sorted by region.
    pub rebuild: Vec<Rebuild>,
}

impl WarRecord {
    pub fn is_empty(&self) -> bool {
        self.inputs.is_empty() && self.rebuild.is_empty()
    }

    /// What country `c`'s war support read last week.
    pub fn inputs_of(&self, c: u16) -> Option<&super::support::Inputs> {
        self.inputs
            .binary_search_by_key(&c, |x| x.0)
            .ok()
            .map(|i| &self.inputs[i].1)
    }

    /// The reconstruction of `region`, if the war wrecked it.
    pub fn rebuild_of(&self, region: u32) -> Option<&Rebuild> {
        self.rebuild
            .binary_search_by_key(&region, |x| x.region)
            .ok()
            .map(|i| &self.rebuild[i])
    }

    /// Records one level of `kind` destroyed in `region`, with `left` levels of it after.
    pub fn destroyed(&mut self, region: u32, kind: u16, left: i64) {
        let i = match self.rebuild.binary_search_by_key(&region, |x| x.region) {
            Ok(i) => i,
            Err(i) => {
                self.rebuild.insert(
                    i,
                    Rebuild {
                        region,
                        lost: Vec::new(),
                    },
                );
                i
            }
        };
        let lost = &mut self.rebuild[i].lost;
        match lost.binary_search_by_key(&kind, |x| x.kind) {
            Ok(j) => {
                // Levels rebuilt before this blow count as back: only what is still missing
                // stays destroyed.
                let x = &mut lost[j];
                let back = (left + 1 - x.low).clamp(0, i64::from(x.destroyed)) as u32;
                x.destroyed = x.destroyed - back + 1;
                x.low = left;
            }
            Err(j) => lost.insert(
                j,
                LostLevels {
                    kind,
                    destroyed: 1,
                    low: left,
                },
            ),
        }
    }

    /// Drops what has come back whole: a building whose levels are back above the destroyed, and
    /// a region with nothing left to rebuild.
    pub fn prune(&mut self, world_levels: impl Fn(u32, u16) -> i64) {
        for r in &mut self.rebuild {
            let region = r.region;
            r.lost
                .retain(|x| world_levels(region, x.kind) - x.low < i64::from(x.destroyed));
        }
        self.rebuild.retain(|r| !r.lost.is_empty());
    }
}

/// The levels of `kind` in `region` now.
pub fn levels(world: &GameWorld, region: u32, kind: u16) -> i64 {
    world.econ.regions.get(region as usize).map_or(0, |r| {
        r.plants
            .iter()
            .filter(|p| p.kind == kind)
            .map(|p| p.levels)
            .sum()
    })
}

/// Of the levels of `x` destroyed, those that have come back.
pub fn back(world: &GameWorld, region: u32, x: &LostLevels) -> u32 {
    (levels(world, region, x.kind) - x.low).clamp(0, i64::from(x.destroyed)) as u32
}

/// The levels destroyed and rebuilt of every wrecked region, summed by building: for the screen.
pub fn by_building(world: &GameWorld, r: &WarRecord) -> BTreeMap<u16, (u32, u32)> {
    let mut out: BTreeMap<u16, (u32, u32)> = BTreeMap::new();
    for reg in &r.rebuild {
        for x in &reg.lost {
            let e = out.entry(x.kind).or_default();
            e.0 += x.destroyed;
            e.1 += back(world, reg.region, x);
        }
    }
    out
}

impl HashState for WarRecord {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.inputs.len());
        for (c, i) in &self.inputs {
            h.write_u16(*c);
            h.write_i64(i64::from(i.start));
            h.write_u64(i.killed_per_million);
            h.write_u32(i.weeks);
            h.write_i64(i64::from(i.deprivation));
            h.write_i64(i64::from(i.occupied));
            i.momentum.hash_state(h);
        }
        h.write_len(self.rebuild.len());
        for r in &self.rebuild {
            h.write_u32(r.region);
            h.write_len(r.lost.len());
            for x in &r.lost {
                h.write_u16(x.kind);
                h.write_u32(x.destroyed);
                h.write_i64(x.low);
            }
        }
    }
}
