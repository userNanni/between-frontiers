//! The AI's military budget by the threat (switch `ai_budget`, the owner's IA5;
//! `docs/ai.pt-BR.md`, "Orçamento militar pela ameaça"). Without it the military ceiling is a fixed
//! share of the state's goods budget, and so it grows with the state over the century (5 to 7 % of
//! GDP in peace against 1 to 3 % in the 1930s, 8 to 13 % in 2000). With it, a country without a
//! player fixes its military goods as a share of GDP:
//!
//! - **the floor**: what its forces consume and what makes good their equipment (`needs_of`), at
//!   this week's prices. It comes from the 1925 forces (`forces.ron`, the COW men under arms) and
//!   their catalogue upkeep;
//! - **in peace**: the floor plus `peace_cap` times the threat (`relations::measure`, the hostile
//!   power that reaches it over its own), whole at `threat_full`; it rises at most `peace_step` a
//!   year and falls by `cut_share` of the gap a month (demobilization is fast, rearmament slow);
//! - **in peace, without forces** (switch `no_army_no_orders`): zero, at the same pace down, until
//!   a formation exists or is ordered;
//! - **at war**: `war_cap` times the war's support over `support_full`, at least the floor (the threat no longer counts);
//!   it rises at most `war_step` a month, and the deficit cap rises to `war_deficit`.
//!
//! The threat is read once a quarter (the measures are most of the cost; the peace budget moves
//! half a point a year); the countries at war plan every month.
//!
//! The target becomes the player's own levers (D3: the military share of the goods budget, then
//! the purchases over the rule's; D5 at war: the deficit cap), so the money comes from where the
//! player's would: the budget rule, the debt rule, the central bank. Credit limits it by the
//! rules already there: the debt and rate brakes of `deficit_room`, austerity with the treasury
//! in the red, the ceilings of the levers. The levers are the memory: nothing new is saved.
//!
//! Every number of `AiBudgetRule` is a DESIGN VALUE. The war cap and the war's pace are checked
//! against Harrison (1998, table 1-8, p. 34, and p. 9) and Broadberry and Harrison (2005, table
//! 5, p. 27), quoted in `data/military/peace.ron`.

use laplace_schelling::Fixed;
use serde::{Deserialize, Serialize};

use super::catalogue::Military;
use super::state::PeaceRules;
use crate::econ::Catalogue;
use crate::econ::levers::{Levers, MILITARY_MILLE, PURCHASES_MILLE};
use crate::game::GameWorld;

/// `data/military/peace.ron`, `ai_budget`. Per mille of GDP unless named otherwise.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiBudgetRule {
    /// In peace, the most above the floor, reached at a threat of `threat_full` (per mille of the
    /// own power).
    pub peace_cap: u32,
    pub threat_full: u32,
    /// How fast the peace budget rises, a year, and the share of the gap down it falls in a
    /// month (per mille of the gap).
    pub peace_step: u32,
    pub cut_share: u32,
    /// At war, the most, reached at a support of `support_full` (per mille), and how fast it
    /// rises in a month.
    pub war_cap: u32,
    pub support_full: i32,
    pub war_step: u32,
    /// The deficit cap at war (lever D5, at most `levers::DEFICIT_CAP_MILLE`).
    pub war_deficit: u16,
}

/// What the system reads: the rule and the relations' measures.
#[derive(Clone, Debug)]
pub struct BudgetSetup {
    pub rule: AiBudgetRule,
    pub relations: crate::relations::RelationsSetup,
}

/// Why the target is where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bound {
    /// The threat, below the peace ceiling.
    Threat,
    /// The peace ceiling: the threat is at or above `threat_full`.
    PeaceCeiling,
    /// No forces and none ordered (AE1 A, `Switches::no_army_no_orders`): nothing to pay for.
    NoForces,
    /// At war, the support below `support_full`.
    Support,
    /// At war, the war ceiling.
    WarCeiling,
}

/// One country's military budget this month: the target, what limits it, and the levers that
/// carry it.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub country: u16,
    pub at_war: bool,
    /// Per mille of the own power (`relations::CountryMeasures::threat`).
    pub threat: u32,
    /// The war's support, per mille, at war.
    pub support: Option<i32>,
    /// Shares of GDP a year: the floor, what the levers gave last month, the target, this
    /// month's step toward it, and what the new levers reach.
    pub floor: Fixed,
    pub now: Fixed,
    pub target: Fixed,
    pub step: Fixed,
    pub reach: Fixed,
    pub bound: Bound,
    /// The step is short of the target: rearming takes years, a war's economy months.
    pub pace: bool,
    /// Credit holds the budget below the step: the levers at their ceiling, the debt or rate
    /// brakes of the deficit, or austerity with the treasury in the red.
    pub credit: bool,
    /// The levers that carry it (only `military`, `purchases` and `deficit_cap` change).
    pub levers: Levers,
}

/// Whether `ci` is at war.
pub fn at_war(world: &GameWorld, ci: usize) -> bool {
    let c = ci as u16;
    world
        .war
        .conflicts
        .wars
        .iter()
        .any(|w| w.side_a.contains(&c) || w.side_b.contains(&c))
}

/// Military goods over GDP a year that the weekly sum `x` is.
fn share(x: Fixed, gdp_week: Fixed) -> Fixed {
    if gdp_week <= Fixed::ZERO {
        return Fixed::ZERO;
    }
    (x / gdp_week).max(Fixed::ZERO)
}

fn milli(v: i64) -> Fixed {
    Fixed::from_ratio(v, 1000)
}

/// Country `ci`'s military budget this month, with threat `threat` (per mille of its power).
/// `combat`: the war on land is on (`Switches::war`), and the forces at war order the
/// ammunition of combat. `None` for a country without forces or GDP.
#[allow(clippy::too_many_arguments)]
pub fn plan(
    rule: &AiBudgetRule,
    mil: &Military,
    peace: &PeaceRules,
    cat: &Catalogue,
    world: &GameWorld,
    ci: usize,
    threat: u32,
    combat: bool,
) -> Option<Plan> {
    let m = world.econ.markets.get(ci)?;
    let cw = world.war.countries.get(ci)?;
    let gdp_week = m.gdp_last_year / 52;
    if gdp_week <= Fixed::ZERO {
        return None;
    }
    let war = at_war(world, ci);
    let (needs, _) = super::system::needs_of(mil, peace, cw, combat && war, Some((world, ci)));
    let upkeep: Fixed = needs.iter().map(|(g, q)| *q * m.price[*g as usize]).sum();
    let floor = share(upkeep, gdp_week);
    let tf = Fixed::from_ratio(
        i64::from(threat.min(rule.threat_full)),
        i64::from(rule.threat_full.max(1)),
    );
    let peace_target = floor + milli(i64::from(rule.peace_cap)) * tf;
    let support = war.then(|| {
        world
            .war
            .fighting
            .support_of(ci as u16)
            .map_or(1000, |s| s.value)
    });
    let (target, bound) = match support {
        Some(s) => {
            let f = Fixed::from_ratio(
                i64::from(s.clamp(0, rule.support_full)),
                i64::from(rule.support_full.max(1)),
            );
            let t = milli(i64::from(rule.war_cap)) * f;
            let bound = if s < rule.support_full {
                Bound::Support
            } else {
                Bound::WarCeiling
            };
            // At war the threat no longer counts: the war's support does. At least the floor.
            (t.max(floor), bound)
        }
        None if peace.no_army_no_orders && cw.without_forces() => (Fixed::ZERO, Bound::NoForces),
        None => (
            peace_target,
            if threat >= rule.threat_full {
                Bound::PeaceCeiling
            } else {
                Bound::Threat
            },
        ),
    };
    let now = share(crate::econ::public::military_room(m, cat), gdp_week);
    // Up: a year's `peace_step` over twelve months in peace, `war_step` a month at war. Down:
    // `cut_share` of the gap a month, at least the peace pace. The first month the AI fixes the
    // levers (`military` still the rule's) it goes straight to the target: the rule's ceiling is
    // no budget anyone chose.
    let step = if m.levers.military.is_none() {
        target
    } else if target >= now {
        let up = if war {
            milli(i64::from(rule.war_step))
        } else {
            milli(i64::from(rule.peace_step)) / 12
        };
        now + (target - now).min(up)
    } else {
        let down = ((now - target).mul_ratio(i64::from(rule.cut_share), 1000))
            .max(milli(i64::from(rule.peace_step)) / 12);
        now - (now - target).min(down)
    };
    // The levers. The budget at the rule's purchases, with the deficit cap of war or peace.
    let mut levers = m.levers;
    levers.deficit_cap = war.then_some(rule.war_deficit);
    let mut probe = levers;
    probe.purchases = None;
    let base = crate::econ::public::goods_budget_with(m, &probe).max(Fixed::ZERO);
    let want = step * gdp_week;
    let (lo, hi) = MILITARY_MILLE;
    let max_share = i64::from(hi);
    if base <= Fixed::ZERO {
        levers.military = Some(hi);
        levers.purchases = None;
    } else {
        let needed = ((want / base) * 1000).to_int_floor().max(i64::from(lo));
        if needed <= max_share {
            levers.military = Some(needed as u16);
            levers.purchases = None;
        } else {
            levers.military = Some(hi);
            let p = ((want / base.mul_ratio(max_share, 1000)) * 1000).to_int_floor();
            levers.purchases = Some(p.clamp(1000, i64::from(PURCHASES_MILLE.1)) as u16);
        }
    }
    let room = crate::econ::public::goods_budget_with(m, &levers)
        .max(Fixed::ZERO)
        .mul_ratio(i64::from(levers.military.unwrap_or(0)), 1000);
    let reach = share(room, gdp_week);
    // A thousandth of the step short is rounding, not credit.
    let credit = reach + step / 1000 < step;
    Some(Plan {
        country: ci as u16,
        at_war: war,
        threat,
        support,
        floor,
        now,
        target,
        step,
        reach,
        bound,
        pace: step != target,
        credit,
        levers,
    })
}

/// The monthly step (`Switches::ai_budget`): every country without a player fixes its levers by
/// its plan. The measures of the relations are read once for the month.
pub struct AiBudget {
    pub setup: std::sync::Arc<BudgetSetup>,
    pub mil: std::sync::Arc<Military>,
    pub peace: std::sync::Arc<PeaceRules>,
    pub cat: std::sync::Arc<Catalogue>,
    pub communities: Option<std::sync::Arc<crate::demography::communities::CommunityTable>>,
    pub combat: bool,
}

impl AiBudget {
    /// The plans of every country without a player.
    pub fn plans(&self, world: &GameWorld, year: i32) -> Vec<Plan> {
        let rel = crate::relations::measure(
            &self.setup.relations,
            &self.cat,
            world,
            self.communities.as_deref(),
            year,
        );
        plans_from(
            &self.setup.rule,
            &self.mil,
            &self.peace,
            &self.cat,
            self.combat,
            world,
            &rel,
            true,
        )
    }
}

impl AiBudget {
    /// The plans of the countries at war without a player, without the relations' measures.
    pub fn plans_at_war(&self, world: &GameWorld) -> Vec<Plan> {
        let player = world
            .countries
            .iter()
            .position(|(id, _)| Some(id) == world.player);
        (0..world.countries.len())
            .filter(|&ci| Some(ci) != player && at_war(world, ci))
            .filter_map(|ci| {
                plan(
                    &self.setup.rule,
                    &self.mil,
                    &self.peace,
                    &self.cat,
                    world,
                    ci,
                    0,
                    self.combat,
                )
            })
            .collect()
    }
}

/// The plans of every country, from the month's relations' measures (the tick, and the country
/// panel). `skip_player`: leave out the player's country, whose levers are its own.
#[allow(clippy::too_many_arguments)]
pub fn plans_from(
    rule: &AiBudgetRule,
    mil: &Military,
    peace: &PeaceRules,
    cat: &Catalogue,
    combat: bool,
    world: &GameWorld,
    rel: &crate::relations::Relations,
    skip_player: bool,
) -> Vec<Plan> {
    let player = world
        .countries
        .iter()
        .position(|(id, _)| Some(id) == world.player)
        .filter(|_| skip_player);
    rel.countries
        .iter()
        .filter(|c| Some(usize::from(c.country)) != player)
        .filter_map(|c| {
            plan(
                rule,
                mil,
                peace,
                cat,
                world,
                usize::from(c.country),
                c.threat,
                combat,
            )
        })
        .collect()
}

impl laplace_schelling::schedule::System<GameWorld> for AiBudget {
    type Changes = Vec<(usize, Levers)>;

    fn name(&self) -> &'static str {
        "ai_budget"
    }

    fn cadence(&self) -> laplace_schelling::schedule::Cadence {
        laplace_schelling::schedule::Cadence::Monthly { day: 3 }
    }

    fn access(&self) -> laplace_schelling::schedule::Access {
        laplace_schelling::schedule::Access::new()
            .read(super::state::WAR)
            .read(crate::demography::DEMOGRAPHY)
            .read(crate::polity::POLITY)
            .write(crate::econ::week::ECON)
    }

    fn compute(
        &self,
        ctx: &laplace_schelling::schedule::TickCtx,
        world: &GameWorld,
    ) -> Self::Changes {
        // The relations' measures (most of the cost) once a quarter: the peace budget moves half
        // a point a year. In the other months only the countries at war plan, whose target
        // reads the war's support and not the threat.
        let plans = if ctx.date.month % 3 == 1 {
            self.plans(world, ctx.date.year)
        } else {
            self.plans_at_war(world)
        };
        plans
            .into_iter()
            .filter(|p| p.levers != world.levers.of(usize::from(p.country)))
            .map(|p| (usize::from(p.country), p.levers))
            .collect()
    }

    fn apply(
        &self,
        _ctx: &laplace_schelling::schedule::TickCtx,
        changes: Self::Changes,
        world: &mut GameWorld,
    ) {
        for (ci, l) in changes {
            world.levers.set(&mut world.econ.markets, ci, |x| {
                x.military = l.military;
                x.purchases = l.purchases;
                x.deficit_cap = l.deficit_cap;
            });
        }
    }
}
