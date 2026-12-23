//! AE1a, the army of a country born during the campaign (switch `founding_army`;
//! docs/war.pt-BR.md, "O exército do país novo (AE1a)"). Two steps, neither at once:
//! - **Inheritance:** a colony that leaves by agreement takes its share, by people, of the
//!   metropole's colonial land troops, with their equipment. A colony that leaves by revolt has the
//!   forces of its war (`war::colonial::birth_forces`).
//! - **Growth:** the size in peace it moves toward is the median share under arms of the countries
//!   with an army and the same military law. The men come in January, a class at a time, and the
//!   budget caps them as anyone's. They arrive untrained and without equipment.

use laplace_schelling::{Date, Fixed};
use serde::{Deserialize, Serialize};

use super::catalogue::{Domain, Military};
use super::state::{CountryWar, Formation, men};
use crate::borders::op::Operation;
use crate::game::GameWorld;

/// `founding` in `data/military/peace.ron`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoundingRule {
    /// The `conscription` effect from which each group of military laws starts, ascending.
    pub laws: Vec<i32>,
    /// The least countries whose median a group gives; under it, the median of every army.
    /// DESIGN VALUE.
    pub least: usize,
    /// The months under arms of a volunteer: without conscription, twelve of them over these is
    /// the part of the goal that joins in a January.
    pub volunteer_months: u32,
}

/// The shares of the men of service age under arms, by group of military laws, of the countries
/// with an army that were there before the campaign: ascending.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shares {
    by_law: Vec<Vec<Fixed>>,
    all: Vec<Fixed>,
}

/// The land army in peace: the one a January sizes.
pub(crate) fn standing(mil: &Military, f: &Formation) -> bool {
    mil.types[f.unit as usize].domain == Domain::Land && !f.called_up && !f.raised && !f.colonial
}

/// Whether country `ci` was born, or born again, during the campaign.
pub fn born(world: &GameWorld, ci: usize) -> bool {
    let Some((_, me)) = world.countries.iter().nth(ci) else {
        return false;
    };
    world.borders.changes.iter().any(|c| {
        c.born.map(usize::from) == Some(ci)
            || matches!(&c.op, Operation::Dissolve { heirs, .. }
                if heirs.iter().any(|h| h.tag == me.tag))
    })
}

fn median(sorted: &[Fixed]) -> Option<Fixed> {
    let n = sorted.len();
    match n {
        0 => None,
        _ if n % 2 == 1 => Some(sorted[n / 2]),
        _ => Some((sorted[n / 2 - 1] + sorted[n / 2]) / 2),
    }
}

impl Shares {
    /// `armies`: the law's effect and the share under arms of each country with an army.
    pub fn of(rule: &FoundingRule, armies: impl Iterator<Item = (i32, Fixed)>) -> Self {
        let mut s = Self {
            by_law: vec![Vec::new(); rule.laws.len()],
            all: Vec::new(),
        };
        for (law, share) in armies {
            if let Some(g) = group(rule, law) {
                s.by_law[g].push(share);
            }
            s.all.push(share);
        }
        s.by_law.iter_mut().for_each(|v| v.sort_unstable());
        s.all.sort_unstable();
        s
    }

    /// The goal of a new country under `law`, and the countries it comes from: its group's, or
    /// with fewer than `rule.least` of them, everyone's. `None` in a world without armies.
    pub fn goal(&self, rule: &FoundingRule, law: i32) -> Option<(Fixed, usize)> {
        let mine = group(rule, law)
            .map(|g| &self.by_law[g])
            .filter(|v| v.len() >= rule.least.max(1))
            .unwrap_or(&self.all);
        median(mine).map(|m| (m, mine.len()))
    }
}

fn group(rule: &FoundingRule, law: i32) -> Option<usize> {
    rule.laws.iter().rposition(|&from| law >= from)
}

/// The men a January brings in without conscription: a year's part of the `goal`, at least one
/// while there is a goal.
pub(crate) fn volunteers(rule: &FoundingRule, goal: Fixed) -> Fixed {
    goal.mul_ratio(12, i64::from(rule.volunteer_months.max(12)))
}

/// The colonies that left by agreement in the week before `date`: (new country, metropole).
fn left_in_peace(world: &GameWorld, date: Date) -> Vec<(usize, usize)> {
    use crate::borders::independence::How;
    let today = date.to_days();
    let week = |d: Date| (today - 7..today).contains(&d.to_days());
    world
        .borders
        .changes
        .iter()
        .rev()
        .take_while(|c| c.date.to_days() >= today - 7)
        .filter(|c| week(c.date))
        .filter_map(|c| {
            let ci = usize::from(c.born?);
            let tag = &world.countries.iter().nth(ci)?.1.tag;
            let history = &world.independence.history;
            let r = history.iter().rev().find(|r| r.unit == *tag)?;
            (r.how != How::Revolt).then_some((ci, usize::from(r.owner)))
        })
        .collect()
}

/// The inheritance of the colonies that left in the week before `date`: out of the metropole's
/// colonial land formations, men and equipment alike, their part of the people it ruled in the
/// colonies.
pub(crate) fn inherit(mil: &Military, world: &GameWorld, date: Date, countries: &mut [CountryWar]) {
    let mut left = left_in_peace(world, date);
    left.sort_unstable();
    left.dedup();
    let people = |of: usize, colony: bool| -> i64 {
        let regions = world.econ.regions.iter();
        regions
            .filter(|r| usize::from(r.market) == of && (r.colony || !colony))
            .map(|r| r.population())
            .sum()
    };
    for (k, &(ci, owner)) in left.iter().enumerate() {
        if ci == owner || countries.len() <= ci.max(owner) || !countries[ci].formations.is_empty() {
            continue;
        }
        // Those that leave the same week share with the ones still to be served.
        let mine = people(ci, false);
        let rest = left[k..].iter().filter(|x| x.1 == owner);
        let all = people(owner, true) + rest.map(|x| people(x.0, false)).sum::<i64>();
        if mine <= 0 || all <= 0 {
            continue;
        }
        let part = Fixed::from_ratio(mine, all);
        let mut gone = Vec::new();
        for f in countries[owner].formations.iter_mut().filter(|f| {
            f.colonial && !f.called_up && mil.types[f.unit as usize].domain == Domain::Land
        }) {
            let mut mine = f.clone();
            mine.elements = f.elements * part;
            if men(mil, &mine) <= 0 {
                continue;
            }
            f.elements -= mine.elements;
            for (have, take) in f.equipment.iter_mut().zip(&mut mine.equipment) {
                take.1 = have.1 * part;
                have.1 -= take.1;
            }
            // From now on the army in peace of its own country.
            mine.colonial = false;
            mine.raised = false;
            gone.push(mine);
        }
        countries[owner]
            .formations
            .retain(|f| f.elements.is_positive());
        countries[ci].formations = gone;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule() -> FoundingRule {
        FoundingRule {
            laws: vec![0, 300, 800],
            least: 3,
            volunteer_months: 84,
        }
    }

    fn mille(n: i64) -> Fixed {
        Fixed::from_ratio(n, 1000)
    }

    #[test]
    fn the_goal_is_the_median_of_the_same_law() {
        let r = rule();
        let armies = [
            (20, 10),
            (20, 30),
            (120, 20),
            (300, 50),
            (300, 90),
            (400, 60),
            (300, 70),
            (800, 100),
        ];
        let s = Shares::of(&r, armies.iter().map(|&(l, n)| (l, mille(n))));
        assert_eq!(s.goal(&r, 20), Some((mille(20), 3)));
        // Four: the middle two.
        assert_eq!(s.goal(&r, 300), Some(((mille(60) + mille(70)) / 2, 4)));
        // One army under universal service: too few, so everyone's median.
        assert_eq!(s.goal(&r, 800), Some(((mille(50) + mille(60)) / 2, 8)));
        assert_eq!(Shares::of(&r, std::iter::empty()).goal(&r, 20), None);
    }

    #[test]
    fn volunteers_join_a_seventh_a_year() {
        assert_eq!(
            volunteers(&rule(), Fixed::from_int(7000)),
            Fixed::from_int(1000)
        );
    }
}
