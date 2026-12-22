//! OB1b, the conscripts' pay (`Switches::conscript_payroll`, off): the treasury pays a conscript
//! a small sum in money and keeps him in kind, and a reservist called up the same sum with an
//! allowance to his family. Volunteers, the cadre, the navy, the air force and the colonial troops
//! earn the soldier's wage as before. Design in `docs/war.pt-BR.md`, "O soldo do conscrito
//! (OB1b)".
//!
//! Nothing is saved: the conscripts under arms are read from the law of each class
//! (`PoliticsState::changes` keeps every change of law with its date), so a new law reaches the
//! payroll a class at a time.

use std::sync::Arc;

use laplace_schelling::{Date, Fixed};
use serde::{Deserialize, Serialize};

use super::catalogue::{Domain, Military};
use super::state::{BudgetCap, PeaceRules, men};
use super::system::{conscripts_of, men_of_service_age};
use crate::econ::{WAGE_WEIGHT, WORKER_SHARE, prof, workers};
use crate::game::GameWorld;
use crate::politics::{Politics, Scope};

/// `data/military/peace.ron`, `conscript_pay`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConscriptPayRule {
    /// (GDP per head, dollars of 2011; pay in money, per mille of the soldier's wage), rising;
    /// linear in between and flat outside.
    pub curve: Vec<(u32, u32)>,
    /// What the state gives the family of a reservist called up, per mille of the same wage.
    pub family_mille: u32,
    /// The `conscription` effect up to which a law drafts nobody: the share of a class a volunteer
    /// army enlists.
    pub volunteer_law: i32,
    /// QP1 (`Switches::career_cadre`): the least share of the land army in peace, per mille, that
    /// is of career (officers and long-service sergeants) and earns the soldier's wage, however
    /// many the law takes. 0 with the switch off.
    #[serde(default)]
    pub cadre_mille: u32,
}

impl ConscriptPayRule {
    /// Of `land_men`, those serving their term: what the law took, less the career cadre.
    pub fn conscripts(&self, land_men: i64, drafted: i64, months: u16) -> i64 {
        conscripts_of(land_men, drafted, months).min(self.most_conscripts(land_men))
    }

    /// The most of `land_men` the career cadre leaves to the conscripts.
    fn most_conscripts(&self, land_men: i64) -> i64 {
        land_men.max(0) * i64::from(1000 - self.cadre_mille.min(1000)) / 1000
    }

    /// The pay at `gdp_per_head`, per mille of the soldier's wage.
    pub fn mille(&self, gdp_per_head: Fixed) -> u32 {
        let x = gdp_per_head;
        let (Some(first), Some(last)) = (self.curve.first(), self.curve.last()) else {
            return 1000;
        };
        if x <= Fixed::from_int(i64::from(first.0)) {
            return first.1;
        }
        for w in self.curve.windows(2) {
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            if x <= Fixed::from_int(i64::from(x1)) {
                let step = (x - Fixed::from_int(i64::from(x0)))
                    .mul_ratio(i64::from(y1) - i64::from(y0), i64::from(x1) - i64::from(x0));
                return (i64::from(y0) + step.to_int_round()).max(0) as u32;
            }
        }
        last.1
    }

    /// The first thing wrong in the file, if any.
    pub fn check(&self) -> Option<&'static str> {
        let up = |w: &[(u32, u32)]| w[0].0 < w[1].0 && w[0].1 <= w[1].1;
        if self.curve.is_empty() || !self.curve.windows(2).all(up) {
            Some("conscript_pay.curve must rise")
        } else if self.curve.iter().any(|p| p.1 > 1000) || self.family_mille > 1000 {
            Some("conscript_pay is per mille of the soldier's wage")
        } else if self.cadre_mille > 1000 {
            Some("conscript_pay.cadre_mille is per mille of the army")
        } else {
            None
        }
    }
}

/// What the economy's week reads (`econ::week::Week::conscripts`).
#[derive(Clone)]
pub struct ConscriptPay {
    pub mil: Arc<Military>,
    pub peace: Arc<PeaceRules>,
    pub politics: Option<Arc<Politics>>,
}

/// The soldiers of a region: their pay over the soldier's wage, and the share of the group (the
/// men and their households) the army keeps in kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoldierPay {
    pub pay: Fixed,
    pub kept: Fixed,
}

impl SoldierPay {
    /// Every soldier on the soldier's wage, buying his own food.
    pub const FULL: Self = Self {
        pay: Fixed::ONE,
        kept: Fixed::ZERO,
    };
}

/// The conscripts' pay in country `ci`, by last year's GDP per head (the whole country's, as the
/// schooling reads it); the curve's floor in the first year, which has no last year.
pub(crate) fn pay_mille(rule: &ConscriptPayRule, world: &GameWorld, ci: usize) -> u32 {
    let people: i64 = world
        .econ
        .regions
        .iter()
        .filter(|r| usize::from(r.market) == ci)
        .map(|r| r.population())
        .sum();
    let gdp = world
        .econ
        .markets
        .get(ci)
        .map_or(Fixed::ZERO, |m| m.gdp_last_year);
    rule.mille(if people > 0 {
        gdp / people
    } else {
        Fixed::ZERO
    })
}

/// The share of a class drafted in the metropole of `ci`, per mille, averaged over the last `months`:
/// those under arms were taken by the law of the day they joined, not by today's.
pub fn law_of_serving(
    rule: &ConscriptPayRule,
    world: &GameWorld,
    politics: Option<&Politics>,
    ci: usize,
    date: Date,
    months: u16,
) -> i32 {
    let (Some(p), Some(e)) = (politics, crate::politics::effect_index("conscription")) else {
        return 0;
    };
    let Some(mut laws) = world.politics.laws.get(ci).cloned() else {
        return 0;
    };
    let effect = |laws: &[Option<u16>]| match p.effects(laws, Scope::Metropole)[e] {
        x if x > rule.volunteer_law => i64::from(x),
        _ => 0,
    };
    let window = (i64::from(months) * 365 / 12).max(1);
    let (mut law, mut sum, mut left) = (effect(&laws), 0i64, window);
    let mine = |r: &&crate::polity::LawChangeRecord| usize::from(r.country) == ci;
    for r in world.politics.changes.iter().rev().filter(mine) {
        let ago = (date.to_days() - r.date.to_days()).clamp(0, window);
        // Since the change (`left` days of the window are not counted yet).
        let days = (ago - (window - left)).max(0);
        sum += law * days;
        left -= days;
        if left == 0 {
            break;
        }
        if let Some(slot) = laws.get_mut(usize::from(p.laws[usize::from(r.to)].group)) {
            *slot = Some(r.from);
            law = effect(&laws);
        }
    }
    sum += law * left;
    (sum / window) as i32
}

/// The months a conscript serves in country `ci`: the reserve's, or a year without it.
fn months_of(world: &GameWorld, ci: usize) -> u16 {
    match world.war.reserve.of(ci as u16).map(|r| r.serving_months) {
        Some(m) if m > 0 => m,
        _ => 12,
    }
}

/// The class the law took of each year still under arms in `ci`, of `of_age` men of service age.
pub(crate) fn drafted(
    rule: &ConscriptPayRule,
    world: &GameWorld,
    mil: &Military,
    politics: Option<&Politics>,
    ci: usize,
    date: Date,
    of_age: u64,
) -> i64 {
    let (young, old) = mil.rules.service_age;
    let class = of_age as i64 / i64::from(old.saturating_sub(young).max(1));
    let law = law_of_serving(rule, world, politics, ci, date, months_of(world, ci));
    class * i64::from(law.max(0)) / 1000
}

/// The men of `ci` by how they are paid, the colonial troops of its colonies left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Paid {
    all: i64,
    /// Serving their term.
    conscripts: i64,
    /// Reservists called up.
    called: i64,
}

fn paid(
    rule: &ConscriptPayRule,
    mil: &Military,
    politics: Option<&Politics>,
    world: &GameWorld,
    ci: usize,
    date: Date,
) -> Option<Paid> {
    let c = world.war.countries.get(ci)?;
    let colonies = world
        .econ
        .regions
        .iter()
        .any(|r| usize::from(r.market) == ci && r.colony);
    // As `place_soldiers` puts them: the colonial troops of a country without colonies are home.
    let (mut all, mut land, mut called) = (0i64, 0i64, 0i64);
    for f in c.formations.iter().filter(|f| !(f.colonial && colonies)) {
        let n = men(mil, f);
        all += n;
        if f.called_up {
            called += n;
        } else if mil.types[f.unit as usize].domain == Domain::Land && !f.raised && !f.colonial {
            land += n;
        }
    }
    if all <= 0 {
        return None;
    }
    let of_age = men_of_service_age(&mil.rules, world, ci);
    let drafted = drafted(rule, world, mil, politics, ci, date, of_age);
    Some(Paid {
        all,
        conscripts: rule.conscripts(land, drafted, months_of(world, ci)),
        called,
    })
}

/// The pay of the soldiers of `ci`: of the metropole, and of its colonies.
pub(crate) fn soldier_pay(
    mil: &Military,
    peace: &PeaceRules,
    politics: Option<&Politics>,
    world: &GameWorld,
    ci: usize,
    date: Date,
) -> SoldierPay {
    let Some(rule) = peace.conscript_pay.as_ref() else {
        return SoldierPay::FULL;
    };
    match paid(rule, mil, politics, world, ci, date) {
        Some(p) => share(
            rule,
            pay_mille(rule, world, ci),
            p.all,
            p.conscripts,
            p.called,
        ),
        None => SoldierPay::FULL,
    }
}

/// OB1b on screen: the conscripts and the reservists called up, and what each is paid, per mille
/// of the soldier's wage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConscriptReading {
    pub conscripts: i64,
    pub called: i64,
    pub pay_mille: u32,
    /// What the family of a reservist gets on top.
    pub family_mille: u32,
}

/// OB1b (`Switches::conscript_payroll`) for country `ci`; `None` with the switch off or without
/// men in the metropole. For the screen; the tick does not call it.
pub fn conscript_reading(
    world: &GameWorld,
    mil: &Military,
    peace: &PeaceRules,
    politics: Option<&Politics>,
    ci: usize,
    date: Date,
) -> Option<ConscriptReading> {
    let rule = peace.conscript_pay.as_ref()?;
    let p = paid(rule, mil, politics, world, ci, date)?;
    let mille = pay_mille(rule, world, ci);
    Some(ConscriptReading {
        conscripts: p.conscripts,
        called: p.called,
        pay_mille: mille,
        family_mille: with_family(rule, mille) - mille,
    })
}

/// The pay and the family's allowance, never above the soldier's wage.
fn with_family(rule: &ConscriptPayRule, mille: u32) -> u32 {
    (mille + rule.family_mille).min(1000)
}

/// `all` men, of whom `conscripts` serve their term and `called` are reservists.
fn share(
    rule: &ConscriptPayRule,
    mille: u32,
    all: i64,
    conscripts: i64,
    called: i64,
) -> SoldierPay {
    let family = i64::from(with_family(rule, mille));
    let mille = i64::from(mille);
    let paid = (all - conscripts - called) * 1000 + conscripts * mille + called * family;
    SoldierPay {
        pay: Fixed::from_ratio(paid, all * 1000),
        // A conscript lives in barracks and has no household of his own; the reservist's family
        // stays at home and lives on the allowance.
        kept: Fixed::from_ratio(conscripts, all) + Fixed::from_ratio(called, all) * WORKER_SHARE,
    }
}

/// Every market's [`soldier_pay`], for the week.
pub(crate) fn week(k: &ConscriptPay, world: &GameWorld, date: Date) -> Vec<SoldierPay> {
    (0..world.econ.markets.len())
        .map(|ci| soldier_pay(&k.mil, &k.peace, k.politics.as_deref(), world, ci, date))
        .collect()
}

/// What the budget's cap reads with the switch on: the pay of the curve in place of the file's,
/// the state's workers of `ci` in soldiers' wages, so that last week's payroll over them is what
/// the treasury pays a volunteer, and the men drafted a year. `None` off.
pub(crate) fn cap_reads(
    cap: &BudgetCap,
    mil: &Military,
    peace: &PeaceRules,
    politics: Option<&Politics>,
    world: &GameWorld,
    ci: usize,
    date: Date,
) -> Option<(BudgetCap, i64, i64)> {
    let rule = peace.conscript_pay.as_ref()?;
    let pay = soldier_pay(mil, peace, politics, world, ci, date).pay;
    let weighed: Fixed = world
        .econ
        .regions
        .iter()
        .filter(|r| usize::from(r.market) == ci)
        .map(|r| {
            let of = |pi: usize| WAGE_WEIGHT[pi] * workers(r.pops[pi].size);
            let soldiers = of(prof::SOLDIER) * if r.colony { Fixed::ONE } else { pay };
            of(prof::CIVIL_SERVANT) + of(prof::CLERGY) + soldiers
        })
        .sum();
    let cap = BudgetCap {
        conscript_pay_mille: pay_mille(rule, world, ci),
        ..cap.clone()
    };
    let of_age = men_of_service_age(&mil.rules, world, ci);
    let drafted = drafted(rule, world, mil, politics, ci, date, of_age);
    let workers = (weighed / WAGE_WEIGHT[prof::SOLDIER]).to_int_round();
    Some((cap, workers, drafted))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule() -> ConscriptPayRule {
        ConscriptPayRule {
            curve: vec![
                (5000, 20),
                (10_000, 35),
                (20_000, 62),
                (35_000, 98),
                (50_000, 130),
            ],
            family_mille: 300,
            volunteer_law: 20,
            cadre_mille: 0,
        }
    }

    #[test]
    fn the_cadre_is_a_floor_and_no_more() {
        let with = ConscriptPayRule {
            cadre_mille: 150,
            ..rule()
        };
        // The law takes more than the army holds: the cadre stays of career.
        assert_eq!(rule().conscripts(1000, 5000, 12), 1000);
        assert_eq!(with.conscripts(1000, 5000, 12), 850);
        // It takes fewer: the others were volunteers already, and nothing changes.
        assert_eq!(rule().conscripts(1000, 500, 12), 500);
        assert_eq!(with.conscripts(1000, 500, 12), 500);
        // Two classes at once count too, and an empty army has no cadre.
        assert_eq!(with.conscripts(1000, 500, 24), 850);
        assert_eq!(with.conscripts(0, 500, 24), 0);
        assert_eq!(with.check(), None);
    }

    #[test]
    fn the_pay_follows_the_income_between_a_floor_and_a_ceiling() {
        let at = |x: i64| rule().mille(Fixed::from_int(x));
        assert_eq!([at(0), at(5000), at(10_000)], [20, 20, 35]);
        assert_eq!([at(15_000), at(20_000), at(35_000)], [49, 62, 98]);
        assert_eq!([at(50_000), at(90_000)], [130, 130]);
        assert!((1..90).all(|k| at(k * 1000) >= at((k - 1) * 1000)));
        assert_eq!(rule().check(), None);
    }

    #[test]
    fn each_man_is_paid_by_how_he_joined() {
        // Volunteers only: as before.
        assert_eq!(share(&rule(), 35, 1000, 0, 0), SoldierPay::FULL);
        // Conscripts only: the small pay, all of them kept.
        let s = share(&rule(), 35, 1000, 1000, 0);
        assert_eq!((s.pay, s.kept), (Fixed::from_ratio(35, 1000), Fixed::ONE));
        // Half volunteers, half reservists: the family's allowance on top, the man alone kept.
        let s = share(&rule(), 35, 1000, 0, 500);
        assert_eq!(s.pay, Fixed::from_ratio(500_000 + 500 * 335, 1_000_000));
        assert_eq!(s.kept, WORKER_SHARE / 2);
    }
}
