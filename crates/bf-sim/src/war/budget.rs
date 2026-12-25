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
//! - with `Switches::mobilization_levels`, at war the ceiling is the level's (`war::levels`), and
//!   the target never falls under the one of peace;
//! - **at war**: `war_cap` times the war's support over `support_full`, at least the floor (the threat no longer counts);
//!   it rises at most `war_step` a month, and the deficit cap rises to `war_deficit`.
//!
//! - **the peace pace** (switch `peace_budget_pace`): the peace budget is worked out in a week's
//!   money instead of shares of GDP to three decimals, where a month of `peace_step` (0.0004)
//!   rounds to zero and nothing rises, and each plan moves the three months it stands for;
//! - **the gap** (switch `peace_budget_gap`, with the pace): far from its target the budget
//!   rises faster, by `gap_share` of the gap a month, and what goes beyond `peace_step` is paid by
//!   taxes and debt (`war::rearm`).
//!
//! - **the rival** (switch `rival_race`): the threat is at least what the largest hostile rival
//!   amounts to (`relations::CountryMeasures::race`), whole at `threat_full`.
//!
//! The threat is read once a quarter (the measures are most of the cost; the peace budget moves
//! half a point a year); the countries at war plan every month.
//!
//! The target becomes the player's own levers (D3: the military share of the goods budget, then
//! the purchases over the rule's; D5 at war: the deficit cap), so the money comes from where the
//! player's would: the budget rule, the debt rule, the central bank. Credit limits it by the
//! rules already there: the debt and rate brakes of `deficit_room`, austerity with the treasury
//! in the red, the ceilings of the levers. The levers are the memory; only the gap saves
//! something new, what taxes and debt pay (`GameWorld::rearmament`).
//!
//! **The player's defence folder** (`Switches::folder_delegation`, `crate::delegation`): the same
//! plan moves the military share of the player's purchases while the lever is the folder's. The
//! purchases and the deficit cap stay as they are, the rule's or the player's, and no surtax is
//! raised: those levers belong to the treasury.
//!
//! Every number of `AiBudgetRule` is a DESIGN VALUE. The war cap and the war's pace are checked
//! against Harrison (1998, table 1-8, p. 34, and p. 9) and Broadberry and Harrison (2005, table
//! 5, p. 27), quoted in `data/military/peace.ron`.

use laplace_schelling::Fixed;
use serde::{Deserialize, Serialize};

use super::catalogue::Military;
use super::state::PeaceRules;
use crate::delegation::{self, Lever, Motive};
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
    /// The share of the gap up it closes in a month, when that is more than `peace_step` gives
    /// (per mille; switch `peace_budget_gap`).
    #[serde(default)]
    pub gap_share: u32,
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
    /// Per mille of the own power (`relations::CountryMeasures::threat`), or what its largest
    /// hostile rival amounts to (`effective_threat`).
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
    /// What taxes and debt pay of it (`Switches::peace_budget_gap`).
    pub fund: super::rearm::Fund,
}

/// The threat the budget answers: the hostile power against the own, or with `rival_race` (GV2)
/// the largest hostile rival, whichever is more. The threat alone weighs an enemy by its size and
/// the hostility at once, so a power the size of its rival hardly arms.
fn effective_threat(
    rule: &AiBudgetRule,
    peace: &PeaceRules,
    c: &crate::relations::CountryMeasures,
) -> u32 {
    if !peace.rival_race {
        return c.threat;
    }
    let race = u64::from(c.race.min(1000)) * u64::from(rule.threat_full) / 1000;
    c.threat.max(race as u32)
}

/// Why the defence folder moves the military share, for the player.
fn motive(p: &Plan) -> Motive {
    match p.bound {
        Bound::Threat | Bound::PeaceCeiling => {
            Motive::Threat(p.threat.min(u32::from(u16::MAX)) as u16)
        }
        Bound::NoForces => Motive::NoForces,
        Bound::Support | Bound::WarCeiling => {
            Motive::WarSupport(p.support.unwrap_or(0).clamp(0, 1000) as u16)
        }
    }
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

/// The months a peace plan stands for: the system plans in peace once a quarter.
const PEACE_PLAN_MONTHS: i128 = 3;

/// This plan's budget in peace, in a week's money, from what the levers give `now` toward
/// `target`: up by at most the plan's months of `peace_step`, down by `cut_share` of the gap a
/// month, compounded, and at least the pace up.
fn peace_budget(rule: &AiBudgetRule, gdp_week: Fixed, now: Fixed, target: Fixed) -> Fixed {
    let (gdp, now, target) = (
        i128::from(gdp_week.raw()),
        i128::from(now.raw()),
        i128::from(target.raw()),
    );
    let up = gdp * i128::from(rule.peace_step) * PEACE_PLAN_MONTHS / 12_000;
    let next = if target >= now {
        target.min(now + up)
    } else {
        let whole = 1000i128.pow(PEACE_PLAN_MONTHS as u32);
        let kept = i128::from(1000 - rule.cut_share.min(1000)).pow(PEACE_PLAN_MONTHS as u32);
        let down = (now - target) * (whole - kept) / whole;
        target.max(now - down.max(up))
    };
    Fixed::from_raw(next as i64)
}

/// This plan's budget in peace if it closes `gap_share` of the gap up a month, compounded.
fn gap_budget(rule: &AiBudgetRule, now: Fixed, target: Fixed) -> Fixed {
    let gap = i128::from((target - now).max(Fixed::ZERO).raw());
    let whole = 1000i128.pow(PEACE_PLAN_MONTHS as u32);
    let left = i128::from(1000 - rule.gap_share.min(1000)).pow(PEACE_PLAN_MONTHS as u32);
    now + Fixed::from_raw((gap * (whole - left) / whole) as i64)
}

/// `want` over `base`, per mille, to the nearest.
fn nearest_mille(want: Fixed, base: Fixed) -> i64 {
    let (want, base) = (i128::from(want.raw()), i128::from(base.raw()));
    if base <= 0 {
        return 0;
    }
    ((want * 1000 + base / 2) / base).clamp(0, i128::from(i64::MAX)) as i64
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
    plan_within(rule, mil, peace, cat, world, ci, threat, combat, Free::ALL)
}

/// The levers a plan may move; the others stay as the country has them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Free {
    /// The military share: the defence folder's.
    share: bool,
    /// The deficit cap: the treasury folder's. At war it opens to `war_deficit` (with the levels
    /// of mobilization, the player's from level 1); in peace it is the rule's.
    cap: bool,
    /// The fund of a fast rearmament in peace (`rearm::pay`), which raises taxes and debt. Never
    /// for the player's country: the income tax is in no folder yet.
    fund: bool,
    /// The purchases over the rule's: the treasury folder's.
    purchases: bool,
}

impl Free {
    const ALL: Self = Self {
        share: true,
        cap: true,
        fund: true,
        purchases: true,
    };

    /// What the folders of the player's country `ci` still hold; `None` when they hold none of
    /// the three.
    fn of(world: &GameWorld, folders: bool, ci: usize) -> Option<Self> {
        let free = |l| delegation::ai_moves(world, folders, ci, l);
        let f = Self {
            share: free(Lever::MilitaryShare),
            cap: free(Lever::DeficitCap),
            fund: false,
            purchases: free(Lever::Purchases),
        };
        (f.share || f.cap || f.purchases).then_some(f)
    }
}

/// [`plan`], moving only the levers of `free`.
#[allow(clippy::too_many_arguments)]
fn plan_within(
    rule: &AiBudgetRule,
    mil: &Military,
    peace: &PeaceRules,
    cat: &Catalogue,
    world: &GameWorld,
    ci: usize,
    threat: u32,
    combat: bool,
    free: Free,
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
    let peace_bound = if threat >= rule.threat_full {
        Bound::PeaceCeiling
    } else {
        Bound::Threat
    };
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
            let level = peace
                .mobilization
                .as_ref()
                .zip(world.mobilization.of(ci as u16));
            // At the level of the army in service, no ceiling of war: the budget of peace.
            let cap = level.map_or(rule.war_cap, |(r, l)| r.war_cap(l).unwrap_or(0));
            let t = milli(i64::from(cap)) * f;
            let bound = if s < rule.support_full {
                Bound::Support
            } else {
                Bound::WarCeiling
            };
            if level.is_some() && peace_target > t {
                (peace_target, peace_bound)
            } else {
                // At war the threat no longer counts: the war's support does. At least the floor.
                (t.max(floor), bound)
            }
        }
        None if peace.no_army_no_orders && cw.without_forces() => (Fixed::ZERO, Bound::NoForces),
        None => (peace_target, peace_bound),
    };
    let room_now = crate::econ::public::military_room(m, cat);
    let now = share(room_now, gdp_week);
    // `peace_budget_gap`: what taxes and debt pay, and the deficit cap that carries the debt.
    let mut fund = world.rearmament.of(ci as u16);
    // The player's treasury folder waits for a level of mobilization above the army in service,
    // which has no war spending to carry.
    let opens = war
        && (free.fund
            || peace.mobilization.is_none()
            || world.mobilization.of(ci as u16).is_some_and(|l| l > 0));
    let mut deficit_cap = if free.cap {
        opens.then_some(rule.war_deficit)
    } else {
        m.levers.deficit_cap
    };
    // `peace_budget_pace`: the step in a week's money.
    let exact = (peace.budget_pace && !war).then(|| {
        let target = if bound == Bound::NoForces {
            Fixed::ZERO
        } else {
            let above = i128::from(gdp_week.raw())
                * i128::from(rule.peace_cap)
                * i128::from(threat.min(rule.threat_full))
                / (1000 * i128::from(rule.threat_full.max(1)));
            upkeep + Fixed::from_raw(above as i64)
        };
        let step = if m.levers.military.is_none() {
            target
        } else {
            let basic = peace_budget(rule, gdp_week, room_now, target);
            if peace.budget_gap && free.fund {
                // Only up: a budget over its target falls at the pace, and the fund with it.
                let fast = if target > room_now {
                    gap_budget(rule, room_now, target).max(basic)
                } else {
                    basic
                };
                let paid =
                    super::rearm::pay(rule, m, gdp_week, threat, fund, (room_now, basic, fast));
                fund = paid.fund;
                deficit_cap = paid.deficit_cap;
                paid.budget
            } else {
                basic
            }
        };
        (step, step != target)
    });
    // Up: a year's `peace_step` over twelve months in peace, `war_step` a month at war. Down:
    // `cut_share` of the gap a month, at least the peace pace. The first month the AI fixes the
    // levers (`military` still the rule's) it goes straight to the target: the rule's ceiling is
    // no budget anyone chose.
    let step = if let Some((step, _)) = exact {
        share(step, gdp_week)
    } else if m.levers.military.is_none() {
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
    levers.deficit_cap = deficit_cap;
    let mut probe = levers;
    if free.purchases {
        probe.purchases = None;
    }
    levers.purchases = probe.purchases;
    let base = crate::econ::public::goods_budget_with(m, &probe).max(Fixed::ZERO);
    let want = exact.map_or_else(|| step * gdp_week, |(step, _)| step);
    // The levers go to the nearest thousandth in the exact path: rounding down each plan would
    // lose part of every step.
    let mille = |want: Fixed, base: Fixed| {
        if exact.is_some() {
            nearest_mille(want, base)
        } else {
            ((want / base) * 1000).to_int_floor()
        }
    };
    let (lo, hi) = MILITARY_MILLE;
    let max_share = i64::from(hi);
    if !free.share {
        // The player's share stays, and the purchases at the rule's.
    } else if base <= Fixed::ZERO {
        levers.military = Some(hi);
    } else {
        let needed = mille(want, base).max(i64::from(lo));
        if needed <= max_share {
            levers.military = Some(needed as u16);
        } else if !free.purchases {
            levers.military = Some(hi);
        } else {
            levers.military = Some(hi);
            let p = mille(want, base.mul_ratio(max_share, 1000));
            levers.purchases = Some(p.clamp(1000, i64::from(PURCHASES_MILLE.1)) as u16);
        }
    }
    let room = crate::econ::public::goods_budget_with(m, &levers)
        .max(Fixed::ZERO)
        .mul_ratio(i64::from(levers.military.unwrap_or(0)), 1000);
    let reach = share(room, gdp_week);
    // A thousandth of the step short is rounding, not credit.
    let credit = match exact {
        Some((step, _)) => room + base / 1000 + step / 1000 < step,
        None => reach + step / 1000 < step,
    };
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
        pace: exact.map_or(step != target, |(_, short)| short),
        credit,
        levers,
        fund,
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
    /// The player's country has its folders (`Switches::folder_delegation`).
    pub folders: bool,
}

impl AiBudget {
    /// The plan of the player's defence and treasury folders, over the levers they still hold, in
    /// one step as in every country: the treasury's deficit cap, the defence's share within it,
    /// and the treasury's purchases when the share is not enough. With the quarter's measures
    /// `rel`, or without them only at war, whose target does not read the threat.
    fn folder_plan(
        &self,
        world: &GameWorld,
        rel: Option<&crate::relations::Relations>,
    ) -> Option<Plan> {
        let ci = delegation::player(world)?;
        let free = Free::of(world, self.folders, ci)?;
        let threat = match rel {
            Some(rel) => {
                let c = rel
                    .countries
                    .iter()
                    .find(|c| usize::from(c.country) == ci)?;
                effective_threat(&self.setup.rule, &self.peace, c)
            }
            // With the levels of mobilization the threat counts at war: it waits for the measures.
            None if at_war(world, ci) && self.peace.mobilization.is_none() => 0,
            None => return None,
        };
        plan_within(
            &self.setup.rule,
            &self.mil,
            &self.peace,
            &self.cat,
            world,
            ci,
            threat,
            self.combat,
            free,
        )
    }

    /// The plans of every country without a player, and of the player's folders.
    pub fn plans(&self, world: &GameWorld, year: i32) -> Vec<Plan> {
        let rel = crate::relations::measure(
            &self.setup.relations,
            &self.cat,
            world,
            self.communities.as_deref(),
            year,
        );
        let mut plans = plans_from(
            &self.setup.rule,
            &self.mil,
            &self.peace,
            &self.cat,
            self.combat,
            world,
            &rel,
            true,
        );
        plans.extend(self.folder_plan(world, Some(&rel)));
        plans
    }
}

impl AiBudget {
    /// The plans of the countries at war without a player, and of the player's folders at war,
    /// without the relations' measures.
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
            .chain(self.folder_plan(world, None))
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
            let ci = usize::from(c.country);
            let threat = effective_threat(rule, peace, c);
            plan(rule, mil, peace, cat, world, ci, threat, combat)
        })
        .collect()
}

impl laplace_schelling::schedule::System<GameWorld> for AiBudget {
    /// By country; for the player's folders, also why.
    type Changes = Vec<(usize, Levers, super::rearm::Fund, Option<Motive>)>;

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
            // `relations::measure` reads the alliances and the breaches.
            .read(crate::treaty_system::TREATIES)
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
        } else if self.peace.mobilization.is_some() {
            // With the levels of mobilization the budget at war is at least the one of peace,
            // which reads the threat: the measures every month of a war.
            if world.war.conflicts.wars.is_empty() {
                Vec::new()
            } else {
                let mut plans = self.plans(world, ctx.date.year);
                plans.retain(|p| p.at_war);
                plans
            }
        } else {
            self.plans_at_war(world)
        };
        let own = delegation::player(world);
        plans
            .into_iter()
            .filter(|p| {
                p.levers != world.levers.of(usize::from(p.country))
                    || p.fund != world.rearmament.of(p.country)
            })
            .map(|p| {
                let ci = usize::from(p.country);
                let why = (Some(ci) == own).then(|| motive(&p));
                (ci, p.levers, p.fund, why)
            })
            .collect()
    }

    fn apply(
        &self,
        ctx: &laplace_schelling::schedule::TickCtx,
        changes: Self::Changes,
        world: &mut GameWorld,
    ) {
        for (ci, l, fund, why) in changes {
            if let Some(why) = why {
                // Unfixed, the share is the basket's.
                let of = |x: Option<u16>| {
                    x.map_or(
                        crate::econ::public::military_weight(&self.cat) as i32,
                        i32::from,
                    )
                };
                let old = world.levers.of(ci);
                let moved = (of(old.military), of(l.military));
                delegation::military_moved(world, ci, moved, why, ctx.date);
                // At the rule: its deficit, and its purchases.
                let rule =
                    (crate::econ::money::DEFICIT_TARGET * Fixed::from_int(1000)).to_int_round();
                let of = |x: Option<u16>, rule: i32| x.map_or(rule, i32::from);
                let cap = (
                    of(old.deficit_cap, rule as i32),
                    of(l.deficit_cap, rule as i32),
                );
                let war = if at_war(world, ci) {
                    Motive::WarTime
                } else {
                    Motive::Peace
                };
                delegation::treasury_moved(world, ci, Lever::DeficitCap, cap, war, ctx.date);
                let goods = (of(old.purchases, 1000), of(l.purchases, 1000));
                delegation::treasury_moved(world, ci, Lever::Purchases, goods, why, ctx.date);
            }
            world.rearmament.set(ci as u16, fund);
            world.levers.set(&mut world.econ.markets, ci, |x| {
                x.military = l.military;
                x.purchases = l.purchases;
                x.deficit_cap = l.deficit_cap;
            });
        }
        // The year's taxes, over the rates the yearly rule set two days ago. A country a player
        // took over goes back to the rule's.
        if ctx.date.month == 1 && !world.rearmament.is_empty() {
            let player = world
                .countries
                .iter()
                .position(|(id, _)| Some(id) == world.player);
            for (c, fund) in std::mem::take(&mut world.rearmament.countries) {
                let ci = usize::from(c);
                if let Some(m) = world
                    .econ
                    .markets
                    .get_mut(ci)
                    .filter(|_| Some(ci) != player)
                {
                    world
                        .rearmament
                        .set(c, super::rearm::january(m, ctx.date.year, fund));
                }
            }
        }
    }
}
