//! The training of the armies of 1925 improves by the class (GV3; `docs/war.pt-BR.md`, "O treino
//! melhora por classe"; switch `training_by_class`, with `forces_1925_quality`).
//!
//! Each army has a standard: the training its land formations reach and hold. It starts at the
//! training the army has and moves each January toward a ceiling, a class at a time:
//!
//! - **the ceiling** is what the recruits' schooling allows: the career men train in full, the
//!   conscripts up to their literacy over [`TRAINED_LITERACY`]; an army of volunteers is all
//!   career;
//! - **the class**: only the men who enter in the year are trained anew, twelve months over the
//!   months of service of the army;
//! - **the pace** is today's military budget per soldier over the reference of 1925, at most one:
//!   without rounds, fuel and exercises the new class ends as the old one was.
//!
//! The budget per soldier is measured in infantry kits a year at the country's own prices, so
//! that it needs neither exchange rates nor a deflator.

use laplace_schelling::{Fixed, HashState, StateHasher};
use serde::{Deserialize, Serialize};

use super::catalogue::{Domain, Military};
use super::forces::{TRAINED_LITERACY, TRAINING_FLOOR};
use super::state::{CountryWar, men};
use crate::demography::education::WHOLE;
use crate::econ::Catalogue;
use crate::game::GameWorld;

const MILLION: i128 = 1_000_000;

/// `data/military/peace.ron`, `training`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrainingRule {
    /// Officers and long-service sergeants of an army of conscripts, per mille of it.
    pub career_mille: u32,
    /// Months a man serves, by the `conscription` effect in force: (least effect, months), the
    /// highest reached applies; the reserve by cohort's months when it keeps them.
    pub months: Vec<(i32, u16)>,
    /// The `conscription` effect up to which the army is of volunteers: all career.
    pub volunteer_law: i32,
    /// The countries whose median budget per soldier in the first week is the reference.
    pub reference: Vec<String>,
}

impl TrainingRule {
    pub fn validate(&self) -> Result<(), String> {
        if self.career_mille > 1000 {
            return Err("training.career_mille is per mille of the army".into());
        }
        if !self.months.windows(2).all(|w| w[0].0 < w[1].0)
            || self.months.first().is_none_or(|m| m.0 != 0)
            || self.months.iter().any(|m| m.1 == 0)
        {
            return Err("training.months must start at 0, ascend and be positive".into());
        }
        Ok(())
    }

    fn months(&self, law: i32) -> u16 {
        self.months
            .iter()
            .rev()
            .find(|(least, _)| law >= *least)
            .or(self.months.first())
            .map_or(12, |m| m.1)
    }

    /// The training, per million, the recruits' `literacy` (per million) allows under `law`.
    pub fn ceiling(&self, law: i32, literacy: u32) -> u32 {
        if law <= self.volunteer_law {
            return MILLION as u32;
        }
        let career = i128::from(self.career_mille.min(1000));
        let full = i128::from(TRAINED_LITERACY.0) * MILLION / i128::from(TRAINED_LITERACY.1);
        let floor = i128::from(TRAINING_FLOOR.0) * MILLION / i128::from(TRAINING_FLOOR.1);
        let drafted = (i128::from(literacy) * MILLION / full).clamp(floor, MILLION);
        ((career * MILLION + (1000 - career) * drafted) / 1000) as u32
    }
}

/// The standards of the armies; empty with the switch off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Standards {
    /// The reference budget per soldier, in millionths of an infantry kit a year.
    pub reference: u64,
    /// By market index: the training each army reaches and holds, per million.
    pub countries: Vec<u32>,
}

impl Standards {
    pub fn is_empty(&self) -> bool {
        self.countries.is_empty()
    }

    pub fn of(&self, country: usize) -> Option<Fixed> {
        self.countries.get(country).map(|&s| fixed(s))
    }
}

impl HashState for Standards {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_u64(self.reference);
        h.write_len(self.countries.len());
        for s in &self.countries {
            h.write_u32(*s);
        }
    }
}

fn fixed(per_million: u32) -> Fixed {
    Fixed::from_ratio(i64::from(per_million), MILLION as i64)
}

/// One January of a standard: the class that enters, `months` of service, brings the training
/// the ceiling and the budget (`pace`, per million) allow.
pub fn next(standard: u32, ceiling: u32, months: u16, pace: u32) -> u32 {
    let (s, top) = (i128::from(standard), i128::from(ceiling));
    let new = if top > s {
        s + (top - s) * i128::from(pace.min(MILLION as u32)) / MILLION
    } else {
        // Recruits worse than the army need no budget to dilute it.
        top
    };
    (s + (new - s) * 12 / i128::from(months.max(12))) as u32
}

/// The mean training of the land formations in service, per million; `None` without an army.
fn trained(mil: &Military, c: &CountryWar) -> Option<u32> {
    let (mut sum, mut all) = (0i128, 0i128);
    for f in &c.formations {
        if mil.types[f.unit as usize].domain == Domain::Land && !f.called_up && !f.raised {
            sum += i128::from(f.elements.raw()) * i128::from(f.training.raw());
            all += i128::from(f.elements.raw());
        }
    }
    let one = i128::from(Fixed::ONE.raw());
    (all > 0).then(|| (sum * MILLION / (all * one)).clamp(0, MILLION) as u32)
}

/// The literacy of the men the army recruits, those of 20 to 24 in the metropole, per million:
/// by cohort where the schooling is kept so, the people's otherwise.
fn recruits_literacy(world: &GameWorld, country: usize) -> u32 {
    const RECRUITS: usize = 4;
    let (mut read, mut all) = (0i128, 0i128);
    for (ri, r) in world.econ.regions.iter().enumerate() {
        if usize::from(r.market) != country || r.colony {
            continue;
        }
        let ages = world.demography.ages.get(ri);
        let n = ages.map_or(r.population(), |a| a[RECRUITS]).max(0);
        let share = match (world.education.regions.get(ri), ages) {
            (Some(s), Some(a)) => {
                i128::from(s.literacy_of(a, RECRUITS..=RECRUITS)) * MILLION / i128::from(WHOLE)
            }
            _ => i128::from(r.literacy.raw()) * MILLION / i128::from(Fixed::ONE.raw()),
        };
        read += i128::from(n) * share;
        all += i128::from(n);
    }
    if all > 0 {
        (read / all).clamp(0, MILLION) as u32
    } else {
        0
    }
}

/// The military budget of a year per man under arms, in millionths of an infantry kit at the
/// country's prices; `None` without men or without prices.
fn budget_per_soldier(
    mil: &Military,
    cat: &Catalogue,
    infantry: u16,
    world: &GameWorld,
    country: usize,
    c: &CountryWar,
) -> Option<u64> {
    let m = world.econ.markets.get(country)?;
    let spec = mil.spec(infantry, 0);
    let kit: i128 = spec
        .equipment
        .iter()
        .map(|(g, q)| i128::from((*q * m.price[usize::from(*g)]).raw()))
        .sum();
    let men: i64 = c.formations.iter().map(|f| men(mil, f)).sum();
    if kit <= 0 || men <= 0 {
        return None;
    }
    let year = i128::from(crate::econ::public::military_room(m, cat).raw()) * 52;
    let per = year * i128::from(spec.men) * MILLION / (i128::from(men) * kit);
    Some(per.clamp(0, i128::from(u64::MAX)) as u64)
}

/// What the week's step reads besides the world.
pub struct Setup<'a> {
    pub rule: &'a TrainingRule,
    pub mil: &'a Military,
    pub cat: &'a Catalogue,
    pub infantry: u16,
    /// The `conscription` effect in force in a country.
    pub law: &'a dyn Fn(usize) -> i32,
}

/// The standards of this week: made the first time, moved each January.
pub fn week(s: &Setup, world: &GameWorld, new_year: bool) -> Standards {
    let mut out = world.training.clone();
    let countries = world.countries.len().max(world.war.countries.len());
    let empty = CountryWar::default();
    let army = |ci: usize| world.war.countries.get(ci).unwrap_or(&empty);
    let budget = |ci: usize| budget_per_soldier(s.mil, s.cat, s.infantry, world, ci, army(ci));
    let ceiling = |ci: usize| s.rule.ceiling((s.law)(ci), recruits_literacy(world, ci));
    if out.reference == 0 {
        let of = |named: bool| {
            let mut v: Vec<u64> = world
                .countries
                .iter()
                .enumerate()
                .filter(|(_, (_, c))| !named || s.rule.reference.contains(&c.tag))
                .filter_map(|(ci, _)| budget(ci))
                .collect();
            v.sort_unstable();
            v.get(v.len() / 2).copied()
        };
        out.reference = of(true).or_else(|| of(false)).unwrap_or(0).max(1);
    }
    let known = out.countries.len();
    for ci in 0..countries {
        let had = trained(s.mil, army(ci));
        if ci >= known {
            out.countries.push(had.unwrap_or_else(|| ceiling(ci)));
            continue;
        }
        if !new_year {
            continue;
        }
        out.countries[ci] = match had {
            // Without an army there is no old class: the first one starts at the ceiling.
            None => ceiling(ci),
            Some(_) => {
                let law = (s.law)(ci);
                let months = world
                    .war
                    .reserve
                    .of(ci as u16)
                    .map(|r| r.serving_months)
                    .filter(|&m| m > 0)
                    .unwrap_or_else(|| s.rule.months(law));
                let pace = budget(ci).map_or(0, |b| {
                    (u128::from(b) * MILLION as u128 / u128::from(out.reference))
                        .min(MILLION as u128) as u32
                });
                next(out.countries[ci], ceiling(ci), months, pace)
            }
        };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule() -> TrainingRule {
        TrainingRule {
            career_mille: 150,
            months: vec![(0, 84), (300, 12), (800, 24)],
            volunteer_law: 20,
            reference: vec!["FRA".into()],
        }
    }

    #[test]
    fn the_ceiling_is_the_recruits_schooling() {
        let r = rule();
        assert_eq!(
            r.ceiling(20, 100_000),
            1_000_000,
            "volunteers are career men"
        );
        assert_eq!(r.ceiling(800, 900_000), 1_000_000);
        assert_eq!(r.ceiling(800, 450_000), 575_000);
        assert_eq!(r.ceiling(800, 0), 405_000, "the floor of 1925");
    }

    #[test]
    fn a_class_a_year_moves_the_standard() {
        // Two years of service: half the distance a year with the reference's budget.
        assert_eq!(next(400_000, 1_000_000, 24, 1_000_000), 700_000);
        // Half the budget, half of that.
        assert_eq!(next(400_000, 1_000_000, 24, 500_000), 550_000);
        // No budget, no improvement.
        assert_eq!(next(400_000, 1_000_000, 24, 0), 400_000);
        // Less than a year of service is still one class a year; never past the ceiling.
        assert_eq!(next(400_000, 600_000, 6, 2_000_000), 600_000);
        // Worse recruits dilute the army whatever the budget.
        assert_eq!(next(1_000_000, 600_000, 24, 0), 800_000);
    }

    #[test]
    fn the_rule_is_checked() {
        assert!(rule().validate().is_ok());
        let mut r = rule();
        r.months[0].0 = 1;
        assert!(r.validate().is_err());
        let mut r = rule();
        r.career_mille = 1001;
        assert!(r.validate().is_err());
    }
}
