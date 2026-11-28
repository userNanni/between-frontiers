//! Resettlement of the population in a colonial war (GC7, the owner's recommended answer of
//! 2026-11-19, accepted 2026-11-28; switch `resettlement`, off). The metropole moves the rural
//! people of a state it holds into guarded villages, as the Briggs plan did in Malaya (1950–52,
//! some 500,000 people in "new villages") and the regroupement in Algeria (some 2 million). A rare
//! decision of the player, in the Agendas, with its human costs on the screen.
//!
//! - **The order** (`GameCommand::Resettle`): a state of a colonial war's unit that the player's
//!   country owns and controls. It is kept in `WarState::resettled`; the weekly step of the
//!   colonial war carries it out, so it does nothing with the switch off.
//! - **The pace:** the rural people (peasants and farm labourers) at the order, times `share`,
//!   over `weeks`.
//! - **What it does:** the movement recruits `recruit_cut` less from the people moved: they are
//!   out of the guerrilla's reach.
//! - **What it costs:**
//!   - money: `cost_years` of the GDP per head of the owner for each person moved, from the
//!     treasury to the savers (the builders and the people paid);
//!   - lives: `deaths_per_mille` a year of the people moved die of the camps' hunger and disease;
//!   - support: the new country's support, the mobilization of the rest, rises by `resentment`
//!     times the share of the unit's people moved.
//!
//! Every number of `ResettleRules` is a DESIGN VALUE: the cases (Malaya, Algeria, Kenya) give the
//! people moved, not the rates.

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

use crate::econ::prof;
use crate::game::GameWorld;

/// `resettle` in the `colonial` rules of `data/military/war.ron`. Per mille unless named.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResettleRules {
    /// Of the state's rural people at the order, the share moved.
    pub share: u32,
    /// Weeks to move them.
    pub weeks: u32,
    /// Of the movement's recruits among the people moved, the share it loses.
    pub recruit_cut: u32,
    /// Money for each person moved, in thousandths of a year of the owner's GDP per head.
    pub cost_years: u32,
    /// Of the people moved, those who die in a year.
    pub deaths_per_mille: u32,
    /// The new country's support added at the whole unit moved.
    pub resentment: u32,
}

/// A resettlement under way or done.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resettlement {
    /// The colonial war (`Colonial::war`) and the region.
    pub war: u32,
    pub region: u32,
    /// The people to move, those moved so far, those dead among them, and the money spent.
    pub target: u64,
    pub moved: u64,
    pub dead: u64,
    pub spent: Fixed,
    /// Deaths waiting to make a whole person.
    pub owed: Fixed,
}

impl HashState for Resettlement {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_u32(self.war);
        h.write_u32(self.region);
        h.write_u64(self.target);
        h.write_u64(self.moved);
        h.write_u64(self.dead);
        self.spent.hash_state(h);
        self.owed.hash_state(h);
    }
}

/// The rural people of a region: peasants and farm labourers.
pub fn rural(world: &GameWorld, region: u32) -> u64 {
    world.econ.regions.get(region as usize).map_or(0, |r| {
        (r.pops[prof::PEASANT].size + r.pops[prof::FARM_LABORER].size).max(0) as u64
    })
}

/// The order of `tag` to resettle `region`: the colonial war whose unit holds it, if `tag` owns
/// and controls it and it is not already ordered.
pub fn order(world: &mut GameWorld, tag: &str, region: u32) {
    let Some(owner) = world.countries.iter().position(|(_, c)| c.tag == tag) else {
        return;
    };
    let owner = owner as u16;
    let Some(reg) = world.econ.regions.get(region as usize) else {
        return;
    };
    if reg.market != owner || world.war.fighting.controller(region, reg.market) != owner {
        return;
    }
    let Some(war) = world
        .war
        .colonial
        .iter()
        .find(|c| !c.peace && c.owner == owner && c.regions.contains(&region))
        .map(|c| c.war)
    else {
        return;
    };
    if world.war.resettled.iter().any(|r| r.region == region) {
        return;
    }
    world.war.resettled.push(Resettlement {
        war,
        region,
        target: 0,
        moved: 0,
        dead: 0,
        spent: Fixed::ZERO,
        owed: Fixed::ZERO,
    });
}

/// A week of the resettlements of war `war`: people moved, money paid, deaths.
pub fn week(r: &ResettleRules, world: &mut GameWorld, war: u32, owner: u16) {
    let weeks = u64::from(r.weeks.max(1));
    let mut list = std::mem::take(&mut world.war.resettled);
    for x in list.iter_mut().filter(|x| x.war == war) {
        if x.target == 0 && x.moved == 0 {
            x.target = rural(world, x.region) * u64::from(r.share) / 1000;
        }
        let step = x.target.div_ceil(weeks).min(x.target - x.moved);
        x.moved += step;
        // The money: the owner's GDP per head times `cost_years`, for each person moved.
        let m = owner as usize;
        let people: i64 = world
            .econ
            .regions
            .iter()
            .filter(|g| g.market == owner)
            .map(|g| g.population())
            .sum();
        if step > 0
            && people > 0
            && let Some(mk) = world.econ.markets.get_mut(m)
        {
            let cost = mk.gdp_last_year.mul_ratio(step as i64, people)
                * Fixed::from_ratio(i64::from(r.cost_years), 1000);
            mk.treasury -= cost;
            mk.pool += cost;
            x.spent += cost;
        }
        // The deaths of the week among the people moved.
        x.owed += Fixed::from_ratio(
            (x.moved - x.dead.min(x.moved)) as i64 * i64::from(r.deaths_per_mille),
            1000 * 52,
        );
        let n = x.owed.to_int_trunc().max(0);
        if n > 0 {
            x.owed -= Fixed::from_int(n);
            x.dead += n as u64;
            super::occupation::kill_civilians(world, x.region, n as u64);
        }
    }
    world.war.resettled = list;
}

/// Of the unit's people, the share moved (per mille), for the recruitment and the support.
pub fn moved_share(world: &GameWorld, war: u32, regions: &[u32]) -> u32 {
    let all: i64 = regions
        .iter()
        .map(|&ri| world.econ.regions[ri as usize].population().max(0))
        .sum();
    let moved: u64 = world
        .war
        .resettled
        .iter()
        .filter(|x| x.war == war)
        .map(|x| x.moved.saturating_sub(x.dead))
        .sum();
    if all <= 0 {
        return 0;
    }
    (u128::from(moved) * 1000 / all as u128).min(1000) as u32
}
