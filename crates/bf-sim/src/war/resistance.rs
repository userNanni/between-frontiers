//! The resistance in occupied land as a political movement (switch `occupation_resistance`, the
//! owner's FN7; `docs/war.pt-BR.md`, "A resistência na terra ocupada (FN7)"). Gradual, as in
//! life: the hostility of the people (`Occupied::resistance`) is the cause; the share of them
//! who back the resistance follows it a little each week, and only a part of those take up arms,
//! recruited a little each week.
//!
//! - The support closes `growth` per mille of its gap to the hostility a week while below it,
//!   and `fade` per mille of the gap while above it (the hostility fell under a full garrison).
//! - The armed: the region's men of service age × `armed_share` × the support, the colonial
//!   war's share; the gap to them closes `recruit_week` per mille a week, as the colonial war's
//!   irregulars do.
//! - The garrison the region needs grows by `per_armed` men for each armed fighter, on top of
//!   the need by the hostility (Quinlivan).
//! - The ambush: the occupier's garrison there loses `ambush` per mille of the armed a week; the
//!   fighters lose as many times that as the colonial war's exchange, which rises with the
//!   cover (the garrison there over `hostile` per thousand people). The occupier's casualties
//!   come off its land army and into its war losses; the fighters' dead are the region's people.
//!
//! The colonial numbers (`armed_share`, `recruit_week`, `ambush`, `exchange_base`,
//! `exchange_per_cover`, `hostile`) are copied from `war.ron`'s `colonial` at load.

use std::collections::BTreeMap;

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

use super::catalogue::Military;
use super::fight::Fighting;
use super::support::OccupationRules;
use crate::game::GameWorld;

/// `occupation.movement` in `data/military/war.ron`. Per mille unless named otherwise.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResistanceRules {
    /// Of the gap between the support and the hostility, the share the support closes a week
    /// while below it. DESIGN VALUE.
    pub growth: u32,
    /// The same while above it. DESIGN VALUE.
    pub fade: u32,
    /// Garrison men the region needs for each armed fighter, per mille. DESIGN VALUE.
    pub per_armed: u32,
    /// The colonial war's numbers, copied at load (`colonial` in `war.ron`).
    #[serde(skip)]
    pub armed_share: u32,
    #[serde(skip)]
    pub recruit_week: u32,
    #[serde(skip)]
    pub ambush: u32,
    #[serde(skip)]
    pub exchange_base: u32,
    #[serde(skip)]
    pub exchange_per_cover: u32,
    #[serde(skip)]
    pub hostile: u32,
}

/// The resistance of one occupied region.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resistance {
    pub region: u32,
    /// The occupier.
    pub by: u16,
    /// Per mille of the region's people who back the resistance.
    pub support: i32,
    /// Its armed fighters.
    pub armed: u64,
    /// This week: the occupier's casualties to the ambush, and the fighters'.
    pub ambushed: u64,
    pub lost: u64,
    /// The occupier's casualties owed, in thousandths of a man: a few armed ambush less than a
    /// man a week, and it adds up.
    pub owed: u64,
}

/// The resistance of every occupied region, sorted by region; empty with the switch off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResistanceState {
    pub regions: Vec<Resistance>,
}

impl ResistanceState {
    pub fn is_empty(&self) -> bool {
        self.regions.is_empty()
    }

    /// The resistance of `region` against `by`.
    pub fn of(&self, region: u32, by: u16) -> Option<&Resistance> {
        self.regions
            .binary_search_by_key(&region, |x| x.region)
            .ok()
            .map(|i| &self.regions[i])
            .filter(|x| x.by == by)
    }
}

impl HashState for ResistanceState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.regions.len());
        for x in &self.regions {
            h.write_u32(x.region);
            h.write_u16(x.by);
            h.write_i64(i64::from(x.support));
            h.write_u64(x.armed);
            h.write_u64(x.ambushed);
            h.write_u64(x.lost);
            h.write_u64(x.owed);
        }
    }
}

/// The garrison men `region`, held by `by`, needs for its armed fighters (none with the
/// switch off).
pub fn extra_need(r: &OccupationRules, world: &GameWorld, region: u32, by: u16) -> u64 {
    let Some(m) = r.movement.as_ref() else {
        return 0;
    };
    world
        .occupation_resistance
        .of(region, by)
        .map_or(0, |x| x.armed * u64::from(m.per_armed) / 1000)
}

/// What a week of resistance does: the new state, the occupier's casualties
/// (country, men, share of its land men) and the fighters killed by region.
#[derive(Clone, Debug, Default)]
pub struct ResistanceWeek {
    pub state: ResistanceState,
    pub ambushed: Vec<(u16, u64, Fixed)>,
    pub killed: Vec<(u32, u64)>,
}

/// A week of resistance in every occupied region, after the week's occupation
/// (`occupation::occupation_week` has moved the hostility and the garrison share).
/// `land_men(c)` gives the land men of `c`.
pub fn week(
    r: &OccupationRules,
    m: &ResistanceRules,
    mil: &Military,
    world: &GameWorld,
    f: &Fighting,
    land_men: impl Fn(u16) -> u64,
) -> ResistanceWeek {
    let mut out = ResistanceWeek::default();
    let mut ambushed: BTreeMap<u16, u64> = BTreeMap::new();
    for o in &f.occupied {
        let before = world.occupation_resistance.of(o.region, o.by);
        let (support, armed, owed) = before.map_or((0, 0, 0), |x| (x.support, x.armed, x.owed));
        // The support follows the hostility, a share of the gap a week (at least one).
        let gap = i64::from(o.resistance.clamp(0, 1000)) - i64::from(support);
        let rate = i64::from(if gap > 0 { m.growth } else { m.fade });
        let step = gap * rate / 1000;
        let step = if step == 0 { gap.signum() } else { step };
        let support = (i64::from(support) + step).clamp(0, 1000) as i32;
        // The armed: a share of the men of service age, by the support; recruited a little
        // a week, discharged at once when fewer are wanted.
        let of_age = world.demography.ages.get(o.region as usize).map_or(0, |a| {
            super::calc::mobilizable(&mil.rules, &super::system::bands(a), 1000, 0).of_age
        });
        let target = (u128::from(of_age) * u128::from(m.armed_share) * support.max(0) as u128
            / 1_000_000) as u64;
        let mut armed = if target > armed {
            armed + ((target - armed) * u64::from(m.recruit_week)).div_ceil(1000)
        } else {
            target
        };
        // The ambush on the garrison there.
        let people = world.econ.regions[o.region as usize].population().max(0);
        let need = super::occupation::garrison_need(r, people, o.resistance)
            + armed * u64::from(m.per_armed) / 1000;
        let here = need * o.garrison.clamp(0, 1000) as u64 / 1000;
        let due = armed * u64::from(m.ambush) + owed;
        let theirs = (due / 1000).min(here);
        let owed = if theirs < here { due % 1000 } else { 0 };
        let full = (people as u64 * u64::from(m.hostile) / 1000).max(1);
        let exchange = u64::from(m.exchange_base) + u64::from(m.exchange_per_cover) * here / full;
        let lost = (theirs * exchange / 1000).min(armed);
        armed -= lost;
        if theirs > 0 {
            *ambushed.entry(o.by).or_default() += theirs;
        }
        let killed = (lost as i64 * super::fight::KILLED_PER_MILLE / 1000).max(0) as u64;
        if killed > 0 {
            out.killed.push((o.region, killed));
        }
        if support > 0 || armed > 0 || owed > 0 {
            out.state.regions.push(Resistance {
                region: o.region,
                by: o.by,
                support,
                armed,
                ambushed: theirs,
                lost,
                owed,
            });
        }
    }
    out.ambushed = ambushed
        .into_iter()
        .map(|(c, men)| {
            let land = land_men(c);
            let share = if land > 0 {
                Fixed::from_ratio(men.min(land) as i64, land as i64)
            } else {
                Fixed::ZERO
            };
            (c, men, share)
        })
        .collect();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_state_finds_a_region_by_its_occupier() {
        let s = ResistanceState {
            regions: vec![Resistance {
                region: 4,
                by: 2,
                support: 100,
                armed: 50,
                ambushed: 0,
                lost: 0,
                owed: 0,
            }],
        };
        assert_eq!(s.of(4, 2).map(|x| x.armed), Some(50));
        assert!(s.of(4, 3).is_none());
        assert!(s.of(5, 2).is_none());
    }
}
