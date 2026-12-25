//! The levels of mobilization (`Switches::mobilization_levels`, off): how much of its reserve a
//! country calls up, and how much of its economy a war may take, by the size of the war. Off, every
//! war calls up the whole reserve and may take `AiBudgetRule::war_cap` of GDP. Design in
//! `docs/war.pt-BR.md`, "Níveis de mobilização".
//!
//! - **0**, the army in service: no reservist, and the budget of peace;
//! - **1 to 3**: a share of the reserve and a ceiling of war spending each ([`LevelRule::levels`]);
//!   the last is the mobilization of before the levels.
//!
//! A country has an entry in [`LevelState`] while it is at war or mobilized, and
//! `CountryWar::mobilized` is then whether its level is above 0. What opens a war or a crisis only
//! says that the country mobilizes; the level comes the next week, from [`week`]: the least that
//! serves (a country without a player keeps it up to date every month, a player sets its own with
//! `GameCommand::SetMobilization`).

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

use super::budget::{BudgetSetup, at_war};
use super::catalogue::{Domain, Military};
use super::colonial::{Colonial, ColonialSetup};
use super::crisis::combat_power;
use super::state::{CountryWar, Formation, PeaceRules, men};
use crate::game::GameWorld;

/// `data/military/peace.ron`, `mobilization`. DESIGN VALUES (docs/war.pt-BR.md).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelRule {
    /// Each level above 0, from 1: the share of the reserve called up and the ceiling of war
    /// spending, per mille (of the called-up men and the reserve; of GDP).
    pub levels: Vec<Level>,
    /// The power of its side over the enemy's a level must reach to serve, per mille (IA13's
    /// `war_ratio`).
    pub ratio: u32,
    /// The highest level a crisis without a war calls for (FN12), and a colonial war.
    pub crisis_max: u8,
    pub colonial_max: u8,
    /// Months a lower level must have served before the country goes down one.
    pub slack_months: u8,
    /// The level from which the ministry of peace stops: the yearly class, the size in peace,
    /// the modernization and the new ships and aircraft.
    pub suspends_from: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Level {
    pub reserve: u32,
    pub war_cap: u32,
}

/// The highest level a command sets; the rules have as many.
pub const TOP: u8 = 3;

impl LevelRule {
    pub fn top(&self) -> u8 {
        self.levels.len().min(usize::from(u8::MAX)) as u8
    }

    fn at(&self, level: u8) -> Option<&Level> {
        self.levels.get(usize::from(level.checked_sub(1)?))
    }

    /// The share of the reserve level `level` calls up, per mille.
    pub fn reserve_share(&self, level: u8) -> u32 {
        self.at(level).map_or(0, |l| l.reserve.min(1000))
    }

    /// The ceiling of war spending of `level`, per mille of GDP; `None` at 0, which spends as in
    /// peace.
    pub fn war_cap(&self, level: u8) -> Option<u32> {
        self.at(level).map(|l| l.war_cap)
    }

    /// The men level `level` keeps called up, of `called` already up and `reserve` at home.
    pub fn target(&self, level: u8, called: u64, reserve: u64) -> u64 {
        let all = u128::from(called) + u128::from(reserve);
        (all * u128::from(self.reserve_share(level)) / 1000) as u64
    }

    /// The least level whose share covers what is already called up.
    fn covering(&self, called: u64, reserve: u64) -> u8 {
        (0..self.top())
            .find(|&l| called <= self.target(l, called, reserve))
            .unwrap_or(self.top())
    }
}

/// The level of a country, and the months in a row a lower one would have served.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountryLevel {
    pub country: u16,
    pub level: u8,
    pub slack: u8,
}

/// The countries at war or mobilized, sorted by country; empty with the switch off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelState {
    pub countries: Vec<CountryLevel>,
}

impl LevelState {
    pub fn is_empty(&self) -> bool {
        self.countries.is_empty()
    }

    fn find(&self, country: u16) -> Result<usize, usize> {
        self.countries.binary_search_by_key(&country, |x| x.country)
    }

    pub fn of(&self, country: u16) -> Option<u8> {
        self.find(country).ok().map(|i| self.countries[i].level)
    }

    pub fn set(&mut self, country: u16, level: u8) {
        let x = CountryLevel {
            country,
            level,
            slack: 0,
        };
        match self.find(country) {
            Ok(i) => self.countries[i] = x,
            Err(i) => self.countries.insert(i, x),
        }
    }
}

impl HashState for LevelState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.countries.len());
        for x in &self.countries {
            h.write_u16(x.country);
            h.write_u8(x.level);
            h.write_u8(x.slack);
        }
    }
}

/// The reservists of `c` under arms.
pub fn called_men(mil: &Military, c: &CountryWar) -> u64 {
    c.formations
        .iter()
        .filter(|f| f.called_up)
        .map(|f| men(mil, f))
        .sum::<i64>()
        .max(0) as u64
}

/// The share of its reserve `c` has called up, per mille (0 without a reserve).
pub fn called_share(mil: &Military, c: &CountryWar) -> u32 {
    let called = u128::from(called_men(mil, c));
    let all = called + u128::from(c.reserve);
    if all == 0 {
        return 0;
    }
    (called * 1000 / all) as u32
}

/// What the level's choice reads besides the world.
pub struct LevelSetup<'a> {
    pub rule: &'a LevelRule,
    pub mil: &'a Military,
    pub peace: &'a PeaceRules,
    pub cat: &'a crate::econ::Catalogue,
    /// The type the reservists report to.
    pub infantry: Option<u16>,
    pub colonial: Option<&'a ColonialSetup>,
    /// The relations' measures, for the great powers; `None`: no country is one.
    pub relations: Option<&'a BudgetSetup>,
    pub communities: Option<&'a crate::demography::communities::CommunityTable>,
}

/// The land power country `ci` would have (`crisis::combat_power`) with level `level`'s reserve
/// under arms and trained to the army's standard: the men still at home come with the equipment
/// the depot holds on the day of the call. The training of their first day would only pull the
/// average down, and a higher level would be expected to be weaker. The equipment bought
/// afterwards is not counted.
pub fn power_at(s: &LevelSetup, world: &GameWorld, ci: usize, level: u8) -> Fixed {
    let Some(c) = world.war.countries.get(ci) else {
        return Fixed::ZERO;
    };
    let called = called_men(s.mil, c);
    let target = s.rule.target(level, called, c.reserve);
    let standard = world.training.of(ci).unwrap_or(Fixed::ONE);
    let trained_to = |t: Fixed| standard.max(t).min(Fixed::ONE);
    let land = |f: &&Formation| {
        s.mil.types[f.unit as usize].domain == Domain::Land && f.elements.is_positive()
    };
    let (mut fire, mut elements, mut trained) = (Fixed::ZERO, Fixed::ZERO, Fixed::ZERO);
    for f in c.formations.iter().filter(land) {
        // A lower level sends the called-up men home with their share of everything.
        let keep = if f.called_up && target < called {
            Fixed::from_ratio(target as i64, called.max(1) as i64)
        } else {
            Fixed::ONE
        };
        fire += s.mil.land_fire(&f.equipment) * keep;
        elements += f.elements * keep;
        trained += trained_to(f.training) * f.elements * keep;
    }
    if let Some(inf) = s.infantry.filter(|_| target > called) {
        let spec = s.mil.spec(inf, 0);
        let mut n = target - called;
        if s.peace.call_up_by_kit {
            n = n.min(super::system::kit_men(&spec.equipment, &c.depot, spec.men));
        }
        if s.peace.call_up_from_all {
            n = n.min(super::system::men_left(
                s.mil,
                s.peace,
                world,
                ci,
                &c.formations,
            ));
        }
        let mut training = Fixed::from_ratio(i64::from(s.mil.rules.reserve.training), 1000);
        if s.peace.reserve_cohorts.is_some()
            && let Some(r) = world.war.reserve.of(ci as u16)
        {
            let (got, t) = super::reserve::call(&mut r.clone(), n);
            n = got;
            training = t;
        }
        let add = Fixed::from_ratio(n as i64, i64::from(spec.men.max(1)));
        let kit: Vec<(u16, Fixed)> = spec
            .equipment
            .iter()
            .map(|(g, per)| {
                let have = c
                    .depot
                    .iter()
                    .find(|(k, _)| k == g)
                    .map_or(Fixed::ZERO, |e| e.1);
                (*g, (*per * add).min(have))
            })
            .collect();
        fire += s.mil.land_fire(&kit);
        elements += add;
        trained += trained_to(training) * add;
    }
    if elements.is_positive() {
        fire * (trained / elements)
    } else {
        Fixed::ZERO
    }
}

/// The least level, up to `top`, at which `ci` with its `allies` reaches [`LevelRule::ratio`] of
/// the power of `foes`; `top` when none does.
fn by_ratio(
    s: &LevelSetup,
    world: &GameWorld,
    ci: usize,
    allies: &[u16],
    foes: &[u16],
    top: u8,
) -> u8 {
    let sum = |side: &[u16]| -> i128 {
        side.iter()
            .filter(|&&c| usize::from(c) != ci)
            .map(|&c| i128::from(combat_power(s.mil, &world.war, usize::from(c)).raw().max(0)))
            .sum()
    };
    let (beside, against) = (sum(allies), sum(foes));
    (0..top)
        .find(|&l| {
            let mine = beside + i128::from(power_at(s, world, ci, l).raw().max(0));
            mine * 1000 >= against * i128::from(s.rule.ratio)
        })
        .unwrap_or(top)
}

/// The least level, up to `colonial_max`, at which the expedition the unit asks for fits in the
/// share of the army that may sail (`ColonialRules::expedition_cap`).
fn for_expedition(
    s: &LevelSetup,
    k: &ColonialSetup,
    world: &GameWorld,
    ci: usize,
    c: &Colonial,
) -> u8 {
    let top = s.rule.colonial_max.min(s.rule.top());
    let Some(cw) = world.war.countries.get(ci) else {
        return top;
    };
    let want = super::colonial::expedition_wanted(&k.rules, world, c);
    let called = called_men(s.mil, cw);
    let land: i64 = cw
        .formations
        .iter()
        .filter(|f| s.mil.types[f.unit as usize].domain == Domain::Land && !f.called_up)
        .map(|f| men(s.mil, f))
        .sum();
    (0..top)
        .find(|&l| {
            let army = land.max(0) as u64 + s.rule.target(l, called, cw.reserve);
            u128::from(army) * u128::from(k.rules.expedition_cap) / 1000 >= u128::from(want)
        })
        .unwrap_or(top)
}

/// Whether an enemy holds land of the metropole of `ci`.
fn invaded(world: &GameWorld, ci: usize) -> bool {
    let me = ci as u16;
    world.econ.regions.iter().enumerate().any(|(ri, r)| {
        r.market == me && !r.colony && world.war.fighting.controller(ri as u32, me) != me
    })
}

/// The level the wars of `ci`, or without one its crises, call for: the highest of what each asks.
/// `great`: the great powers.
pub fn suggested(s: &LevelSetup, world: &GameWorld, ci: usize, great: &[u16]) -> u8 {
    let me = ci as u16;
    let top = s.rule.top();
    if !at_war(world, ci) {
        let max = s.rule.crisis_max.min(top);
        let crises = world.war.conflicts.crises.iter();
        return crises
            .filter_map(|k| match (k.by == me, k.target == me) {
                (true, _) => Some(k.target),
                (_, true) => Some(k.by),
                _ => None,
            })
            .map(|foe| by_ratio(s, world, ci, &[], &[foe], max))
            .max()
            .unwrap_or(max);
    }
    if invaded(world, ci) {
        return top;
    }
    let mut level = 0;
    for w in &world.war.conflicts.wars {
        let (mine, foes) = if w.side_a.contains(&me) {
            (&w.side_a, &w.side_b)
        } else if w.side_b.contains(&me) {
            (&w.side_b, &w.side_a)
        } else {
            continue;
        };
        let unit = world
            .war
            .colonial
            .iter()
            .find(|c| c.war == w.id && !c.peace);
        let asks = match (s.colonial, unit) {
            // The new country has all it has under arms.
            (_, Some(c)) if c.colony == me => top,
            (Some(k), Some(c)) if c.owner == me && k.civil_of(c).is_none() => {
                if c.by_land {
                    by_ratio(s, world, ci, mine, foes, s.rule.colonial_max.min(top))
                } else {
                    for_expedition(s, k, world, ci, c)
                }
            }
            _ if foes.iter().any(|f| great.contains(f)) => top,
            _ => by_ratio(s, world, ci, mine, foes, top),
        };
        level = level.max(asks);
    }
    level
}

/// A month of a country without a player that stands at `x` while its wars ask for `asks`: up a
/// level a month (at once to the last when `rush`), down one after `slack_months` of asking less.
fn month(rule: &LevelRule, x: &mut CountryLevel, asks: u8, rush: bool) {
    if asks > x.level {
        x.level = if rush { asks } else { x.level + 1 };
        x.slack = 0;
    } else if asks < x.level {
        x.slack += 1;
        if x.slack >= rule.slack_months {
            x.level -= 1;
            x.slack = 0;
        }
    } else {
        x.slack = 0;
    }
}

/// The levels this week. A country mobilized by a war or a crisis since last week opens at the
/// level it calls for, the player's too, and never under what it already has called up (a save
/// from before the levels); `new_month`: the countries without a player review theirs. A country at
/// peace and not mobilized leaves.
pub fn week(s: &LevelSetup, world: &GameWorld, year: i32, new_month: bool) -> LevelState {
    let player = world
        .countries
        .iter()
        .position(|(id, _)| Some(id) == world.player);
    // Measured once, and only when a level is chosen this week.
    let mut great: Option<Vec<u16>> = None;
    let mut out = LevelState::default();
    for (ci, cw) in world.war.countries.iter().enumerate() {
        let c = ci as u16;
        let war = at_war(world, ci);
        if !war && !cw.mobilized {
            continue;
        }
        let had = world.mobilization.find(c).ok();
        let mut x = had.map_or(
            CountryLevel {
                country: c,
                level: 0,
                slack: 0,
            },
            |i| world.mobilization.countries[i],
        );
        let opens = had.is_none() || (cw.mobilized && x.level == 0);
        if opens || (new_month && Some(ci) != player) {
            // A player that calls up its reserve in peace, by the old command, calls it all.
            let asks = if !war && Some(ci) == player {
                s.rule.top()
            } else {
                let great = great.get_or_insert_with(|| great_powers(s, world, year));
                suggested(s, world, ci, great)
            };
            if opens {
                let up = called_men(s.mil, cw);
                x.level = asks.max(s.rule.covering(up, cw.reserve));
                x.slack = 0;
            } else {
                month(s.rule, &mut x, asks, war && invaded(world, ci));
            }
        }
        if war || x.level > 0 {
            out.countries.push(x);
        }
    }
    out
}

fn great_powers(s: &LevelSetup, world: &GameWorld, year: i32) -> Vec<u16> {
    let Some(b) = s.relations.filter(|_| !world.war.conflicts.wars.is_empty()) else {
        return Vec::new();
    };
    crate::relations::measure(&b.relations, s.cat, world, s.communities, year)
        .countries
        .iter()
        .filter(|c| c.great_power)
        .map(|c| c.country)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule() -> LevelRule {
        let level = |reserve, war_cap| Level { reserve, war_cap };
        LevelRule {
            levels: vec![level(100, 150), level(400, 250), level(1000, 500)],
            ratio: 2000,
            crisis_max: 2,
            colonial_max: 2,
            slack_months: 6,
            suspends_from: 2,
        }
    }

    #[test]
    fn a_level_calls_its_share_and_the_last_calls_all() {
        let r = rule();
        assert_eq!(r.target(0, 300, 700), 0);
        assert_eq!(r.target(1, 0, 1000), 100);
        assert_eq!(r.target(2, 300, 700), 400);
        assert_eq!(r.target(3, 300, 700), 1000);
        assert_eq!((r.war_cap(0), r.war_cap(3)), (None, Some(500)));
        // A save from before the levels, with the whole reserve up, opens at the last.
        assert_eq!(r.covering(0, 0), 0);
        assert_eq!(r.covering(0, 1000), 0);
        assert_eq!(r.covering(100, 900), 1);
        assert_eq!(r.covering(101, 899), 2);
        assert_eq!(r.covering(1000, 0), 3);
    }

    #[test]
    fn up_a_level_a_month_and_down_after_the_slack() {
        let r = rule();
        let mut x = CountryLevel {
            country: 0,
            level: 0,
            slack: 0,
        };
        month(&r, &mut x, 3, false);
        assert_eq!(x.level, 1);
        month(&r, &mut x, 3, true);
        assert_eq!(x.level, 3);
        for _ in 0..5 {
            month(&r, &mut x, 1, false);
        }
        assert_eq!((x.level, x.slack), (3, 5));
        // A month that asks for the level again starts the count over.
        month(&r, &mut x, 3, false);
        for _ in 0..6 {
            month(&r, &mut x, 0, false);
        }
        assert_eq!((x.level, x.slack), (2, 0));
    }

    #[test]
    fn the_state_stays_sorted() {
        let mut s = LevelState::default();
        for (c, l) in [(5, 1), (2, 3), (9, 0), (2, 2)] {
            s.set(c, l);
        }
        let seen: Vec<_> = s.countries.iter().map(|x| (x.country, x.level)).collect();
        assert_eq!(seen, [(2, 2), (5, 1), (9, 0)]);
        assert_eq!((s.of(9), s.of(3)), (Some(0), None));
    }
}
