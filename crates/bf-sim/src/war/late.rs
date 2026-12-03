//! N11, the late deaths of the fallout (switch `fallout_deaths`): the people of a region with
//! fallout (N8, `NuclearState::fallout`) take a dose each year, and the dose commits some of
//! them to a cancer that kills them years later. Gradual as in life: each January the year's
//! dose adds to a stock of **committed deaths** by region, and the stock comes out as deaths at
//! a share a year (leukaemia within a few years, solid tumours a decade and more after). The
//! screen shows the stock. The numbers are in `data/military/rules.ron` (`nuclear.late`).
//! Design in `docs/war.pt-BR.md`, "Mortes tardias pela precipitação (N11)".

use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

use crate::game::GameWorld;

/// The rule of the late deaths (`NuclearRule::late`); `None` while the switch is off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LateRule {
    /// The dose a person takes in a year, in microsieverts, per mille of the region's fallout.
    pub dose: u32,
    /// The deaths by cancer per thousand people per sievert of dose.
    pub risk: u32,
    /// The share of the committed stock that dies each year, per mille.
    pub release: u32,
}

/// The committed deaths by region and the late dead by country.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LateDeaths {
    /// (region, people committed to a death by the fallout and not dead yet), sorted.
    pub committed: Vec<(u32, u64)>,
    /// (country, the late dead of the fallout so far), sorted; apart from the dead of the
    /// strikes (`NuclearState::dead`).
    pub dead: Vec<(u16, u64)>,
}

impl LateDeaths {
    pub fn is_empty(&self) -> bool {
        self.committed.is_empty() && self.dead.is_empty()
    }

    /// The deaths `region` is committed to.
    pub fn committed_of(&self, region: u32) -> u64 {
        self.committed
            .binary_search_by_key(&region, |(r, _)| *r)
            .map_or(0, |i| self.committed[i].1)
    }

    /// The late dead of `country`.
    pub fn dead_of(&self, country: u16) -> u64 {
        self.dead
            .binary_search_by_key(&country, |(c, _)| *c)
            .map_or(0, |i| self.dead[i].1)
    }

    fn set_committed(&mut self, region: u32, n: u64) {
        match self.committed.binary_search_by_key(&region, |(r, _)| *r) {
            Ok(i) if n == 0 => {
                self.committed.remove(i);
            }
            Ok(i) => self.committed[i].1 = n,
            Err(i) if n > 0 => self.committed.insert(i, (region, n)),
            Err(_) => {}
        }
    }

    fn add_dead(&mut self, country: u16, n: u64) {
        if n == 0 {
            return;
        }
        match self.dead.binary_search_by_key(&country, |(c, _)| *c) {
            Ok(i) => self.dead[i].1 += n,
            Err(i) => self.dead.insert(i, (country, n)),
        }
    }
}

impl HashState for LateDeaths {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.committed.len());
        for (r, n) in &self.committed {
            h.write_u32(*r);
            h.write_u64(*n);
        }
        h.write_len(self.dead.len());
        for (c, n) in &self.dead {
            h.write_u16(*c);
            h.write_u64(*n);
        }
    }
}

/// The people of a region of `population` with `fallout` per mille that the year's dose commits
/// to a late death: population × fallout × dose (µSv per ‰) × risk (per thousand per Sv).
pub fn committed_by(rule: &LateRule, population: i64, fallout: u32) -> u64 {
    let n = i128::from(population.max(0))
        * i128::from(fallout)
        * i128::from(rule.dose)
        * i128::from(rule.risk)
        / 1_000_000_000;
    u64::try_from(n).unwrap_or(u64::MAX)
}

/// Of a stock of `committed`, those who die this year: `release` per mille of it, at least one
/// while any is left (the stock empties).
pub fn released(rule: &LateRule, committed: u64) -> u64 {
    if committed == 0 {
        return 0;
    }
    let n = u128::from(committed) * u128::from(rule.release.min(1000)) / 1000;
    (n as u64).clamp(1, committed)
}

/// N11, a year passes (in January, before the fallout decays): the committed of each region die
/// at their share, counted for its owner; then the fallout left adds the year's committed.
pub fn year(rule: &LateRule, world: &mut GameWorld) {
    // The deaths of the stock.
    let stock = world.war.late.committed.clone();
    for (ri, n) in stock {
        let dead = released(rule, n);
        let Some(r) = world.econ.regions.get(ri as usize) else {
            world.war.late.set_committed(ri, 0);
            continue;
        };
        let owner = r.market;
        let dead = dead.min(r.population().max(0) as u64);
        super::occupation::kill_civilians(world, ri, dead);
        let late = &mut world.war.late;
        late.add_dead(owner, dead);
        late.set_committed(ri, n - dead.min(n));
    }
    // The year's dose of the fallout left.
    let fallout = world.war.nuclear.fallout.clone();
    for (ri, f) in fallout {
        let Some(r) = world.econ.regions.get(ri as usize) else {
            continue;
        };
        let add = committed_by(rule, r.population(), f);
        if add > 0 {
            let late = &mut world.war.late;
            let n = late.committed_of(ri).saturating_add(add);
            late.set_committed(ri, n);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULE: LateRule = LateRule {
        dose: 100,
        risk: 50,
        release: 100,
    };

    /// A million people at 100 ‰ of fallout: 100 × 100 µSv = 10 mSv a year, 50 per thousand
    /// per Sv → 0.0005 of them, 500 committed.
    #[test]
    fn the_dose_commits_by_population_and_fallout() {
        assert_eq!(committed_by(&RULE, 1_000_000, 100), 500);
        assert_eq!(committed_by(&RULE, 1_000_000, 0), 0);
        assert_eq!(committed_by(&RULE, 0, 900), 0);
        // Far from the extremes of i64: no overflow at a billion people and the cap.
        assert!(committed_by(&RULE, i64::MAX / 2, 1000) > 0);
    }

    /// The stock comes out at its share a year, and empties.
    #[test]
    fn the_stock_dies_over_years() {
        let mut n = 500u64;
        let mut years = 0;
        let first = released(&RULE, n);
        assert_eq!(first, 50);
        while n > 0 {
            n -= released(&RULE, n);
            years += 1;
        }
        assert!(years > 10, "{years}");
        assert_eq!(released(&RULE, u64::MAX), u64::MAX / 10);
    }
}
