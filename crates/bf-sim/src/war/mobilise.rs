//! The AI's conscription, service and military research follow its military budget (switch
//! `ai_mobilise`, the owner's IA15; `docs/ai.pt-BR.md`, "Conscrição, serviço e pesquisa pela
//! ameaça"). Each January a country without a player reads how far its military budget stands
//! above the floor of its forces (`war::budget`, IA5), as a share of the peace ceiling: the
//! **drive**, 0 to 1000, and 1000 at war. The budget itself moves half a point of GDP a year at
//! most, so the drive lags the threat by years (Germany's budget of 1933 is its drive of 1935).
//!
//! - **The law:** in a country of at least `min_population`, above `law_up`, the government asks for the next stronger law of the
//!   `conscription` group when the interest groups that count do not block it (backing at least
//!   `up_backing`); below `law_down`, in peace, the next weaker one when they back it (at least
//!   `down_backing`). One step at a time, and not within the politics' cooldown of the group.
//! - **The service:** with the reserve by cohort, the months of service go from those of the law
//!   (or the country's figure of 1925 under its law of 1925) toward `months_full` by the drive,
//!   at most `months_step` a year, both ways. A volunteer army keeps no service.
//! - **The research:** at or above `research_up`, the new science goes to the cheapest open
//!   military technology (the research focus); below it, a military focus is let go.
//!
//! The player's country keeps out of it. With its folders on (`Switches::folder_delegation`), its
//! defence folder moves the months of service while the lever is the folder's, and offers the law
//! for the player to sign; the research focus stays the player's.
//!
//! It reads only the levers the budget fixed: without `ai_budget` the drive is not measured and
//! nothing moves. Nothing new is saved: the law, the months and the focus are the memory.
//!
//! With `law_by_years` (MB1, off) one January is not enough for a law: the drive has to stay
//! above `law_up`, or below the rule's own `low`, for some Januaries in a row. The world saves the
//! count ([`DriveYears`], `GameWorld::drive_years`).

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

use super::budget::{AiBudgetRule, at_war, plan};
use super::catalogue::Military;
use super::state::PeaceRules;
use crate::delegation::{self, Lever, Motive, RareAct};
use crate::econ::Catalogue;
use crate::game::GameWorld;
use crate::politics::Politics;
use crate::research::{Stage, TechTree};

/// `data/military/peace.ron`, `ai_mobilise`. DESIGN VALUES, per mille unless named otherwise.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobiliseRule {
    /// The drive above which the AI asks for a stronger conscription law, and below which (in
    /// peace) a weaker one.
    pub law_up: u32,
    pub law_down: u32,
    /// The least backing of the interest groups (−1000 to 1000) for each step.
    pub up_backing: i32,
    pub down_backing: i32,
    /// The months of service at a full drive, and the most they move in a year.
    pub months_full: u16,
    pub months_step: u16,
    /// The drive at which the new science goes to military technology.
    pub research_up: u32,
    /// The least population for a conscription law of its own: a microstate's army does not
    /// change what threatens it.
    pub min_population: i64,
    /// The first January read: the budget goes straight to its target in its first month, and
    /// that is no drive.
    pub first_year: i32,
    /// FN21 (`Switches::revisionist_drive`): the drive added per mille of support of the
    /// `revisionism` movement, per mille (2000: a quarter of its people behind it adds 500).
    #[serde(default)]
    pub revisionism_weight: u32,
}

/// MB1 (`Switches::law_by_years`), `data/military/peace.ron`, `law_by_years`: a conscription law
/// answers a threat that lasts, not one January's reading. DESIGN VALUES.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LawYearsRule {
    /// The Januaries in a row above `MobiliseRule::law_up` before the AI asks for a stronger law,
    /// and the least years since the group's last change (never under the politics' rest).
    pub up_years: i16,
    /// The Januaries in a row below `low`, in peace, before it takes back a step: never under
    /// the law the country started with, which no threat of the game brought. Also the least years
    /// since the group's last change, as `up_years`.
    pub down_years: i16,
    /// The drive under which the threat counts as low, per mille; in place of `law_down`.
    pub low: u32,
    /// The least backing for the weaker law; in place of `down_backing`.
    pub down_backing: i32,
}

/// The Januaries in a row each country's drive has been high (positive) or low (negative), by
/// country; empty with `law_by_years` off. A January between the two starts the count again.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DriveYears {
    pub run: Vec<i16>,
}

impl DriveYears {
    pub fn is_empty(&self) -> bool {
        self.run.is_empty()
    }

    pub fn of(&self, ci: usize) -> i16 {
        self.run.get(ci).copied().unwrap_or(0)
    }
}

impl HashState for DriveYears {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.run.len());
        for x in &self.run {
            h.write_i64(i64::from(*x));
        }
    }
}

/// The count after a January with drive `d`.
pub fn next_run(before: i16, d: u32, high: u32, low: u32, war: bool) -> i16 {
    if d > high {
        before.max(0).saturating_add(1)
    } else if d < low && !war {
        before.min(0).saturating_sub(1)
    } else {
        0
    }
}

/// What the system reads.
#[derive(Clone, Debug)]
pub struct MobiliseSetup {
    pub rule: MobiliseRule,
    /// MB1 (`Switches::law_by_years`); `None` with the switch off.
    pub law_years: Option<LawYearsRule>,
    /// `Switches::military_focus_in_time`.
    pub focus_in_time: bool,
    /// The player's country has its defence folder (`Switches::folder_delegation`).
    pub folders: bool,
    pub budget: AiBudgetRule,
    /// FN21 (`Switches::revisionist_drive`): the index of the `revisionism` movement in the
    /// politics; `None` with the switch off.
    pub revisionism: Option<usize>,
    /// H6 (`Switches::history_agendas`): the agendas whose `rearm` adds to the drive; `None`
    /// with the switch off.
    pub agendas: Option<std::sync::Arc<crate::agendas::AgendasSetup>>,
}

impl MobiliseSetup {
    /// The drive of `ci` ([`drive`]), with FN21's revisionism on top, at most 1000.
    pub fn drive(
        &self,
        mil: &Military,
        peace: &PeaceRules,
        cat: &Catalogue,
        world: &GameWorld,
        ci: usize,
        combat: bool,
    ) -> Option<u32> {
        let d = drive(&self.budget, mil, peace, cat, world, ci, combat)?;
        Some(
            d.saturating_add(self.revisionist(world, ci))
                .saturating_add(self.agenda(world, ci))
                .min(1000),
        )
    }

    /// H6: the drive the agendas that hold add in `ci`; 0 with the switch off.
    pub fn agenda(&self, world: &GameWorld, ci: usize) -> u32 {
        self.agendas
            .as_deref()
            .map_or(0, |g| g.rearm_of(world, ci as u16))
    }

    /// FN21: the drive the revisionist movement adds in `ci`; 0 with the switch off.
    pub fn revisionist(&self, world: &GameWorld, ci: usize) -> u32 {
        let Some(k) = self.revisionism else {
            return 0;
        };
        let support = world
            .politics
            .movements
            .get(ci)
            .and_then(|m| m.get(k))
            .map_or(0, |m| u64::from(m.support));
        (support * u64::from(self.rule.revisionism_weight) / 1000).min(1000) as u32
    }
}

/// One country's year: its drive and what it asks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Step {
    pub country: u16,
    pub drive: u32,
    /// The conscription law to ask for.
    pub law: Option<u16>,
    /// The new months of service.
    pub months: Option<u16>,
    /// The months go to those of the law, with nothing over them.
    pub by_law: bool,
    /// The new research focus (`Some(None)`: let it go).
    pub focus: Option<Option<u16>>,
}

/// The drive of country `ci`: its military budget over the floor, as a share of the peace
/// ceiling (per mille); 1000 at war. `None` while the budget is the rule's (no `ai_budget`).
pub fn drive(
    budget: &AiBudgetRule,
    mil: &Military,
    peace: &PeaceRules,
    cat: &Catalogue,
    world: &GameWorld,
    ci: usize,
    combat: bool,
) -> Option<u32> {
    let m = world.econ.markets.get(ci)?;
    m.levers.military?;
    if at_war(world, ci) {
        return Some(1000);
    }
    let p = plan(budget, mil, peace, cat, world, ci, 0, combat)?;
    let cap = Fixed::from_ratio(i64::from(budget.peace_cap.max(1)), 1000);
    let d = ((p.now - p.floor).max(Fixed::ZERO) / cap * 1000).to_int_floor();
    Some(d.clamp(0, 1000) as u32)
}

/// The place in its group of the law `ci` started with; `None` when it never changed it.
fn first_law(p: &Politics, world: &GameWorld, ci: usize, g: usize) -> Option<usize> {
    let laws = &p.groups[g].laws;
    world
        .politics
        .changes
        .iter()
        .find(|r| usize::from(r.country) == ci && usize::from(p.laws[usize::from(r.to)].group) == g)
        .and_then(|r| laws.iter().position(|&l| l == r.from))
}

/// The conscription law to ask for in `ci` with drive `d`.
#[allow(clippy::too_many_arguments)]
fn law_step(
    rule: &MobiliseRule,
    p: &Politics,
    world: &GameWorld,
    ci: usize,
    d: u32,
    war: bool,
    year: i32,
    // MB1: the rule and this January's count.
    years: Option<(LawYearsRule, i16)>,
) -> Option<u16> {
    let people: i64 = world
        .econ
        .regions
        .iter()
        .filter(|r| usize::from(r.market) == ci)
        .map(|r| r.population())
        .sum();
    if people < rule.min_population {
        return None;
    }
    let g = p.groups.iter().position(|g| g.key == "conscription")?;
    let s = &world.politics;
    let now = s.law_in_force(ci, g)?;
    let at = p.groups[g].laws.iter().position(|&l| l == now)?;
    let laws = &p.groups[g].laws;
    let (up, down, down_backing) = match years {
        Some((y, run)) => (
            run >= y.up_years,
            run <= y.down_years.saturating_neg() && at > first_law(p, world, ci, g).unwrap_or(at),
            y.down_backing,
        ),
        None => (
            d > rule.law_up,
            d < rule.law_down && !war,
            rule.down_backing,
        ),
    };
    // MB1: the count of years goes on after a step, so the next one waits as long again.
    let (next, least, wait) = if up {
        let wait = years.map_or(0, |(y, _)| y.up_years);
        (laws.get(at + 1).copied()?, rule.up_backing, wait)
    } else if down {
        let wait = years.map_or(0, |(y, _)| y.down_years);
        (laws.get(at.checked_sub(1)?).copied()?, down_backing, wait)
    } else {
        return None;
    };
    let rest = crate::polity::COOLDOWN_YEARS.max(i32::from(wait));
    let resting = s.changes.iter().any(|r| {
        usize::from(r.country) == ci
            && usize::from(p.laws[usize::from(r.to)].group) == g
            && year - r.date.year < rest
    });
    if resting {
        return None;
    }
    (crate::polity::backing(p, s, ci, usize::from(next)) >= least).then_some(next)
}

/// The cheapest military technology `c` can start to understand; with `in_time`
/// (`Switches::military_focus_in_time`), only among those `year` no longer charges for being ahead
/// of history.
fn military_focus(
    tree: &TechTree,
    world: &GameWorld,
    c: usize,
    in_time: Option<i32>,
) -> Option<u16> {
    let field = crate::research::FIELDS
        .iter()
        .position(|f| *f == "military")? as u8;
    let stages = world.research.stage.get(c)?;
    (0..tree.techs.len())
        .filter(|&t| {
            let tech = &tree.techs[t];
            tech.field == field
                && !tech.programme_only
                && stages[t] == Stage::Unknown
                && in_time.is_none_or(|year| year >= tech.science_from())
                && tech
                    .requires
                    .iter()
                    .all(|&r| stages[usize::from(r)] >= Stage::Science)
        })
        .min_by_key(|&t| (tree.techs[t].cost, t))
        .map(|t| t as u16)
}

/// The January step (`Switches::ai_mobilise`).
pub struct AiMobilise {
    pub setup: std::sync::Arc<MobiliseSetup>,
    pub mil: std::sync::Arc<Military>,
    pub peace: std::sync::Arc<PeaceRules>,
    pub cat: std::sync::Arc<Catalogue>,
    pub politics: Option<std::sync::Arc<Politics>>,
    pub tree: Option<std::sync::Arc<TechTree>>,
    pub combat: bool,
}

impl AiMobilise {
    /// The steps of every country without a player this year, and with the folders on those of
    /// the player's defence and research folders.
    pub fn steps(&self, world: &GameWorld, year: i32) -> Vec<Step> {
        let rule = &self.setup.rule;
        let player = world
            .countries
            .iter()
            .position(|(id, _)| Some(id) == world.player);
        let military = self.tree.as_deref().and_then(|tree| {
            let f = crate::research::FIELDS
                .iter()
                .position(|f| *f == "military")? as u8;
            Some((tree, f))
        });
        (0..world.countries.len())
            .filter(|&ci| Some(ci) != player || self.setup.folders)
            .filter_map(|ci| {
                let d =
                    self.setup
                        .drive(&self.mil, &self.peace, &self.cat, world, ci, self.combat)?;
                let war = at_war(world, ci);
                let law = self.politics.as_deref().and_then(|p| {
                    let years = self.setup.law_years.map(|y| {
                        let before = world.drive_years.of(ci);
                        (y, next_run(before, d, rule.law_up, y.low, war))
                    });
                    law_step(rule, p, world, ci, d, war, year, years)
                });
                let months = self.months(world, ci, d).filter(|_| {
                    delegation::ai_moves(world, self.setup.folders, ci, Lever::ServiceMonths)
                });
                let focus = military.filter(|_| {
                    delegation::ai_moves(world, self.setup.folders, ci, Lever::ResearchFocus)
                });
                let focus = focus.and_then(|(tree, field)| {
                    let now = world.research.focus.get(ci).copied().flatten();
                    let held = now.is_some_and(|t| {
                        tree.techs
                            .get(usize::from(t))
                            .is_some_and(|x| x.field == field)
                    });
                    let want = if d >= rule.research_up {
                        if self.setup.focus_in_time {
                            // Nothing in time: a military focus is let go, and the new science
                            // goes back to the cheapest of any field.
                            military_focus(tree, world, ci, Some(year)).or(now.filter(|_| !held))
                        } else {
                            military_focus(tree, world, ci, None).or(now.filter(|_| held))
                        }
                    } else if held {
                        None
                    } else {
                        now
                    };
                    (want != now).then_some(want)
                });
                let s = Step {
                    country: ci as u16,
                    drive: d,
                    law,
                    months: months.map(|(m, _)| m),
                    by_law: months.is_some_and(|(_, by_law)| by_law),
                    focus,
                };
                (s.law.is_some() || s.months.is_some() || s.focus.is_some()).then_some(s)
            })
            .collect()
    }

    /// MB1: every country's count after this January, the player's too, so that it holds when
    /// the player leaves the country. Empty with `law_by_years` off.
    fn runs(&self, world: &GameWorld) -> DriveYears {
        let Some(y) = self.setup.law_years else {
            return DriveYears::default();
        };
        let run = (0..world.countries.len())
            .map(|ci| {
                self.setup
                    .drive(&self.mil, &self.peace, &self.cat, world, ci, self.combat)
                    .map_or(0, |d| {
                        let before = world.drive_years.of(ci);
                        next_run(before, d, self.setup.rule.law_up, y.low, at_war(world, ci))
                    })
            })
            .collect();
        DriveYears { run }
    }

    /// The new months of service of `ci` with drive `d`, with the reserve by cohort, and whether
    /// they go to the law's own.
    fn months(&self, world: &GameWorld, ci: usize, d: u32) -> Option<(u16, bool)> {
        let rule = &self.setup.rule;
        let rr = self.peace.reserve_cohorts.as_ref()?;
        let r = world.war.reserve.of(ci as u16)?;
        let cw = world.war.countries.get(ci)?;
        let law = self.conscription(world, ci);
        let by_law = rr
            .law_months
            .iter()
            .filter(|(least, _)| law >= *least)
            .map(|(_, m)| *m)
            .max()
            .unwrap_or(0);
        let tag = &world.countries.iter().nth(ci)?.1.tag;
        // The country's figure of 1925 holds under its law of 1925; a new law sets its own.
        let base = if law == cw.law_then {
            rr.months_1925(tag, law)
        } else {
            by_law
        };
        if base == 0 {
            return (r.service_months != 0).then_some((0, true));
        }
        let full = rule.months_full.max(base);
        let target = base + ((u32::from(full - base) * d.min(1000)) / 1000) as u16;
        let now = if r.service_months == 0 {
            base
        } else {
            r.service_months
        };
        let next = if target > now {
            now + (target - now).min(rule.months_step)
        } else {
            now - (now - target).min(rule.months_step)
        };
        let next = next.clamp(rr.min_months, rr.max_months);
        (next != r.service_months).then_some((next, target == base))
    }

    fn conscription(&self, world: &GameWorld, ci: usize) -> i32 {
        let (Some(p), Some(e)) = (
            self.politics.as_deref(),
            crate::politics::effect_index("conscription"),
        ) else {
            return 0;
        };
        if world.politics.laws.is_empty() {
            return 0;
        }
        crate::polity::effects_in_force(p, &world.politics, ci, crate::politics::Scope::Metropole)
            [e]
    }
}

impl laplace_schelling::schedule::System<GameWorld> for AiMobilise {
    /// The steps, and MB1's counts (empty with `law_by_years` off).
    type Changes = (Vec<Step>, DriveYears);

    fn name(&self) -> &'static str {
        "ai_mobilise"
    }

    fn cadence(&self) -> laplace_schelling::schedule::Cadence {
        laplace_schelling::schedule::Cadence::Monthly { day: 5 }
    }

    fn access(&self) -> laplace_schelling::schedule::Access {
        let a = laplace_schelling::schedule::Access::new()
            .read(crate::econ::week::ECON)
            .read(super::state::WAR)
            .write(super::state::WAR)
            .read(crate::polity::POLITY)
            .write(crate::polity::POLITY)
            .read(crate::research_system::RESEARCH)
            .write(crate::research_system::RESEARCH);
        // The folders' state goes with the economy's.
        if self.setup.folders {
            a.write(crate::econ::week::ECON)
        } else {
            a
        }
    }

    fn compute(
        &self,
        ctx: &laplace_schelling::schedule::TickCtx,
        world: &GameWorld,
    ) -> Self::Changes {
        if ctx.date.month != 1 || ctx.date.year < self.setup.rule.first_year {
            return Default::default();
        }
        (self.steps(world, ctx.date.year), self.runs(world))
    }

    fn apply(
        &self,
        ctx: &laplace_schelling::schedule::TickCtx,
        changes: Self::Changes,
        world: &mut GameWorld,
    ) {
        let (steps, runs) = changes;
        if !runs.is_empty() {
            world.drive_years = runs;
        }
        let folder = delegation::player(world).filter(|_| self.setup.folders);
        let mut offers = Vec::new();
        for s in steps {
            let own = folder.filter(|&ci| ci == usize::from(s.country));
            let motive = match own {
                Some(ci) if at_war(world, ci) => Motive::WarTime,
                _ => Motive::Drive(s.drive.min(1000) as u16),
            };
            if let Some(law) = s.law {
                if own.is_some() {
                    offers.push((RareAct::ConscriptionLaw { law }, motive));
                } else {
                    world.politics.request(s.country, law);
                }
            }
            if let Some(m) = s.months
                && let Ok(i) = world
                    .war
                    .reserve
                    .countries
                    .binary_search_by_key(&s.country, |c| c.country)
            {
                if let Some(ci) = own {
                    let why = if s.by_law { Motive::ServiceLaw } else { motive };
                    let from = world.war.reserve.countries[i].service_months;
                    delegation::service_moved(world, ci, (from, m), why, ctx.date);
                }
                world.war.reserve.countries[i].service_months = m;
            }
            if let Some(f) = s.focus
                && let Some(now) = world.research.focus.get(usize::from(s.country)).copied()
            {
                if let Some(ci) = own {
                    let why = if f.is_none() && s.drive >= self.setup.rule.research_up {
                        Motive::NothingInTime
                    } else {
                        motive
                    };
                    delegation::focus_moved(world, ci, (now, f), why, ctx.date);
                }
                world.research.focus[usize::from(s.country)] = f;
            }
        }
        if let Some(ci) = folder
            && ctx.date.month == 1
            && ctx.date.year >= self.setup.rule.first_year
        {
            delegation::conscription_january(world, ci, &offers, ctx.date);
        }
    }
}
