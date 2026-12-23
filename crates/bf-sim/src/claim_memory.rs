//! What a claim leaves behind when it ends (RV1 and RV2, `docs/claims.pt-BR.md`,
//! `docs/relations.pt-BR.md`, "Reivindicações"; switch `claim_fades`).
//!
//! While a claim weighs, its part of the pair's hostility is whole. When it stops weighing the
//! part does not vanish that month: it falls by a share of itself a month, `handed` once the
//! target no longer holds the land (half in about two years) and `renounced` while it still does,
//! after a treaty that recognises the border or the date the claim was closed (half in about 17
//! years). Only the hostility fades: the casus belli, the fronts and the demands end with the
//! claim. A claim that weighs again is whole again.

use std::sync::Arc;

use laplace_schelling::{Access, Cadence, HashState, StateHasher, System, TickCtx};
use serde::{Deserialize, Serialize};

use crate::game::GameWorld;
use crate::relations::ClaimLand;

/// A whole memory: the claim weighs.
pub const WHOLE: u32 = 1_000_000;
/// Under this (one per mille of a whole term) nothing is left.
const FORGOTTEN: u32 = WHOLE / 1000;

/// `claim_fades` of `data/diplomacy/relations.ron`: the share of the memory lost a month, per
/// million.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FadeRules {
    pub handed: u32,
    pub renounced: u32,
}

#[derive(Clone, Debug)]
pub struct ClaimMemorySetup {
    pub rules: FadeRules,
    /// (claimant, holder, from, until), as `RelationsSetup::claims`.
    pub claims: Vec<(u16, u16, i32, Option<i32>)>,
    pub claim_land: Arc<ClaimLand>,
}

/// (claimant, holder, memory up to [`WHOLE`]), sorted, each pair once; empty with the switch off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimMemory {
    pub pairs: Vec<(u16, u16, u32)>,
}

impl ClaimMemory {
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }

    /// The memory of the claim of `a` on `b`, per mille.
    pub fn of(&self, a: u16, b: u16) -> i32 {
        self.pairs
            .binary_search_by_key(&(a, b), |&(x, y, _)| (x, y))
            .map_or(0, |i| (self.pairs[i].2 / (WHOLE / 1000)) as i32)
    }
}

impl HashState for ClaimMemory {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.pairs.len());
        for &(a, b, v) in &self.pairs {
            h.write_u16(a);
            h.write_u16(b);
            h.write_u32(v);
        }
    }
}

/// `v` after a month at `rate` per million.
pub fn faded(v: u32, rate: u32) -> u32 {
    let left = u64::from(v) * u64::from(WHOLE.saturating_sub(rate)) / u64::from(WHOLE);
    if left < u64::from(FORGOTTEN) {
        0
    } else {
        left as u32
    }
}

/// The memories of the month: whole where a claim weighs, faded where it no longer does. A claim
/// that ended before it was ever kept leaves none (a save from before the switch).
pub fn month(setup: &ClaimMemorySetup, world: &GameWorld, year: i32) -> ClaimMemory {
    let mut pairs: Vec<(u16, u16, u32)> = setup
        .claims
        .iter()
        .filter(|&&(a, b, from, until)| {
            from <= year && until.is_none_or(|u| year <= u) && setup.claim_land.weighs(world, a, b)
        })
        .map(|&(a, b, _, _)| (a, b, WHOLE))
        .collect();
    let open: std::collections::BTreeSet<(u16, u16)> =
        pairs.iter().map(|&(a, b, _)| (a, b)).collect();
    for &(a, b, v) in &world.claim_memory.pairs {
        if open.contains(&(a, b)) {
            continue;
        }
        let rate = if setup.claim_land.held(world, a, b) {
            setup.rules.renounced
        } else {
            setup.rules.handed
        };
        let v = faded(v, rate);
        if v > 0 {
            pairs.push((a, b, v));
        }
    }
    pairs.sort_unstable();
    pairs.dedup_by_key(|p| (p.0, p.1));
    ClaimMemory { pairs }
}

/// The monthly step (`Switches::claim_fades`).
pub struct ClaimMemoryMonth {
    pub setup: Arc<ClaimMemorySetup>,
}

impl System<GameWorld> for ClaimMemoryMonth {
    type Changes = ClaimMemory;

    fn name(&self) -> &'static str {
        "claim_memory"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 1 }
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .read(crate::treaty_system::TREATIES)
            .write(crate::war::state::WAR)
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        month(&self.setup, world, ctx.date.year)
    }

    fn apply(&self, _ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        world.claim_memory = changes;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Months until `v` is at most half at `rate`.
    fn half_life(rate: u32) -> u32 {
        let (mut v, mut months) = (WHOLE, 0);
        while v > WHOLE / 2 {
            v = faded(v, rate);
            months += 1;
        }
        months
    }

    #[test]
    fn the_rates_of_the_data_halve_in_two_and_in_seventeen_years() {
        assert_eq!(half_life(30_000), 23);
        assert!((203..=206).contains(&half_life(3_392)));
    }

    #[test]
    fn what_is_left_ends_at_zero() {
        assert_eq!(faded(FORGOTTEN, 30_000), 0);
        assert!(faded(WHOLE, 30_000) == 970_000);
    }
}
