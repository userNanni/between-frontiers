//! Yearly systems: the change of production methods, schooling, and the statistics.

use std::sync::Arc;

use laplace_schelling::Fixed;
use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use rayon::prelude::*;

use super::catalogue::Catalogue;
use super::monthly::best_method_with_family;
use super::state::YearRecord;
use super::switching::{Switching, SwitchingState};
use super::tractor::{self, Moved};
use super::week::ECON;
use super::{Unlocks, fill, milli, plant_tfp};
use crate::game::GameWorld;

/// Share of a private plant's levels that wears out each year: capital lasts about sixty years,
/// and what the pool spends on new levels first replaces what wore out. Public buildings are
/// the state's to keep.
pub const DEPRECIATION: Fixed = milli(15);

/// Share of its 1925 distance to the leader a region's institutions can close, at full
/// literacy: the rest of the gap persists (conditional convergence).
const CLOSE_WITH_SCHOOLING: Fixed = milli(500);

/// A plant switches when another method earns this much more.
const SWITCH_MARGIN: Fixed = milli(1100);
/// The gain that marks a switch the government ordered (`econ::industry`): paid first.
const MANDATED: Fixed = Fixed::MAX;
/// The farms of the staple crops (`Switches::staple_farms_switch_if_sold`).
const STAPLE_FARMS: [&str; 3] = ["grain_farm", "maize_farm", "rice_paddy"];
/// Literacy speed with no schools, and the gain at full enrolment (the phase 1 speed is 1).
/// Without a school, few learn to read (adult
/// classes, a literate relative): India with a tenth of its children in school went from 10 to
/// 17 % literate between 1925 and 1950, Brazil with a third from 37 to 48 % (UNESCO 1957).
const SCHOOL_BASE: Fixed = milli(300);
const SCHOOL_GAIN: Fixed = milli(900);
/// Enrolment that mission schools reach in the colonies outside the Treasury, at full
/// `church_privilege` of the metropole's religion law (missions follow the flag), paid by the
/// churches, grants and fees. Sovereign countries' church schools are in their own coverage. British Africa (established church)
/// had 19 % of children in school in 1938, 95 % of them in missions; French Africa (separation)
/// 6 % (Frankema 2012).
pub const RELIGIOUS_SCHOOLS: Fixed = milli(400);

/// GT5: whether the families who work a level of `b` by `method` keep it up with their own work,
/// so that it asks for no goods and does not wear out: a farm worked by hand.
pub fn kept_by_family(b: &super::catalogue::Building, method: u8) -> bool {
    b.farm.is_some() && b.methods[usize::from(method)].family_hands() > 0
}

pub struct Yearly {
    pub cat: Arc<Catalogue>,
    pub tree: Option<Arc<crate::research::TechTree>>,
    /// `game::Switches::small_market_wage_floor`.
    pub wage_floor: bool,
    /// `Switches::foreign_contract`: the contracts and the hosts' laws act on the stakes.
    pub foreign_contract: bool,
    /// The reach of the mass media (`Switches::media`): its stocks move on 1 January.
    pub media: Option<Arc<crate::media::MediaRules>>,
    /// `Switches::fixed_methods`: the plants move to the method the government fixed.
    pub fixed_methods: bool,
    /// `Switches::construction_loop_fix`: the fund's committed money at base price.
    pub loop_fix: bool,
    /// `Switches::fear_keeps_money`.
    pub fear_keeps: bool,
    /// The peace dividend (`Switches::peace_dividend`, DP1): its taxes' part lowers the rates.
    pub dividend: Option<Arc<super::public::DividendRule>>,
    /// `Switches::own_input_fix`: a method short of its own output as input can be switched to.
    pub own_input: bool,
    /// `Switches::method_by_input_loss` (CG1 b).
    pub input_loss: bool,
    /// `Switches::gradual_switches`: [`MethodSwitches`] changes the methods month by month.
    pub gradual: bool,
    /// EW1 (A) (`Switches::wage_by_scarcity`): the methods read the state's dearer hands.
    pub scarcity: bool,
    /// EF1 (`Switches::last_plant_upkeep`, `econ::last_plant`): the fund pays for the year's wear
    /// of the country's last level of a kind.
    pub last_plant_upkeep: bool,
    /// OF1 (`Switches::farm_gap_closes`): farms' own productivity closes on the rest of the
    /// economy's as they take up machines and fertilizer.
    pub farm_gap: bool,
    /// TM1 (`Switches::switch_by_level`): see [`SwitchRule::by_level`].
    pub by_level: bool,
    /// TR1 (`Switches::family_hours_unpaid`): see [`SwitchRule::family_hours`].
    pub family_hours: bool,
    /// `Switches::switch_by_real_loss`: see [`SwitchRule::real_loss`].
    pub real_loss: bool,
    /// TR1 (`Switches::tractor_pace_by_gain`): see [`SwitchRule::tractor`].
    pub tractor: bool,
    /// `Switches::staple_farms_switch_if_sold`: see [`SwitchRule::if_sold`].
    pub if_sold: bool,
    /// ES1 (`Switches::taxes_climb_back`): see `public::yearly_taxes`.
    pub taxes_climb_back: bool,
    /// `Switches::taxes_come_down`: see `public::yearly_taxes`.
    pub taxes_come_down: bool,
    /// DT1 (`Switches::central_bank_by_cause`, `econ::bank`): the pairs of neighbouring states,
    /// which the region's door reads; `None` while it is off.
    pub bank_borders: Option<Arc<Vec<(u16, u16)>>>,
    /// GT5 (`Switches::hand_farms_last`): see [`kept_by_family`].
    pub hand_farms: bool,
}

pub struct YearlyChanges {
    methods: Vec<Vec<u8>>,
    /// Equipment the switches ordered, by market: (good, quantity).
    switches: Vec<Orders>,
    /// The levels that wait for it (`econ::switching`).
    started: Vec<Switching>,
    /// The levels that change on their own, and those of them that take up the tractor, by
    /// market (`econ::tractor`).
    moved: Vec<Moved>,
    crossed: Vec<i64>,
    literacy: Vec<Fixed>,
    tfp: Vec<Fixed>,
    records: Vec<YearRecord>,
    /// The year's series for the charts (`econ::series`); `None` on the first tick.
    series: Option<(
        Vec<super::series::YearSeries>,
        Vec<super::series::YearPrices>,
    )>,
}

impl System<GameWorld> for Yearly {
    type Changes = YearlyChanges;
    fn name(&self) -> &'static str {
        "economy-year"
    }
    fn cadence(&self) -> Cadence {
        Cadence::Yearly { month: 1, day: 1 }
    }
    fn access(&self) -> Access {
        Access::new()
            .read(ECON)
            .write(ECON)
            .write(crate::foreign_stakes::FOREIGN)
    }
    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> YearlyChanges {
        let cat = &*self.cat;
        let econ = &world.econ;
        let year = ctx.date.year;
        let switched = if self.gradual {
            // `MethodSwitches` does it month by month: the plants keep their methods here.
            Switched {
                methods: econ
                    .regions
                    .iter()
                    .map(|r| r.plants.iter().map(|p| p.method).collect())
                    .collect(),
                ..Switched::default()
            }
        } else {
            method_switches(
                &SwitchRule {
                    cat: Arc::clone(&self.cat),
                    tree: self.tree.clone(),
                    wage_floor: self.wage_floor,
                    fixed_methods: self.fixed_methods,
                    loop_fix: self.loop_fix,
                    fear_keeps: self.fear_keeps,
                    own_input: self.own_input,
                    input_loss: self.input_loss,
                    scarcity: self.scarcity,
                    by_level: self.by_level,
                    family_hours: self.family_hours,
                    real_loss: self.real_loss,
                    tractor: self.tractor,
                    if_sold: self.if_sold,
                },
                world,
                year,
                None,
            )
        };
        // Schooling: literacy closes part of its gap each year, faster where people are richer
        // and where schools reach more of the children.
        let school = cat.building("school");
        // With schooling by cohort (`demography::education`), literacy comes from it in the
        // demography's January; this rule runs only without it.
        let by_cohort = world.education.regions.len() == econ.regions.len();
        let literacy = econ
            .regions
            .iter()
            .map(|r| {
                if by_cohort {
                    return r.literacy;
                }
                let total = r.population().max(1);
                let comfort: Fixed = r
                    .pops
                    .iter()
                    .map(|p| p.satisfaction[1] * p.size)
                    .sum::<Fixed>()
                    / total;
                // Mass schooling, radio and television speed it up.
                let boost = world
                    .research
                    .effects
                    .get(r.market as usize)
                    .map_or(Fixed::ONE, |e| Fixed::ONE + e[2] * milli(300));
                // Schooling beyond what the education law asks for does not count.
                let laws = &world.econ.markets[r.market as usize].laws;
                let religious = if r.colony {
                    RELIGIOUS_SCHOOLS * laws.effects[0].church_privilege
                } else {
                    Fixed::ZERO
                };
                let schools =
                    (super::public::coverage(cat, r, school, super::public::PUPILS_PER_PERSON)
                        + religious)
                        .min(laws.of(r).enrolment_target)
                        .min(Fixed::ONE);
                let reach = if school.is_some() {
                    SCHOOL_BASE + schools * SCHOOL_GAIN
                } else {
                    Fixed::ONE
                };
                let speed = (milli(8) + comfort * milli(25)) * boost * reach;
                r.literacy + (Fixed::ONE - r.literacy) * speed
            })
            .collect();
        // Stand-in for research until phase 2: productivity grows faster where more people can
        // read, and regions behind the leader catch up in proportion to the gap (capped at 2×).
        let leader = econ
            .regions
            .iter()
            .map(|r| r.tfp)
            .max()
            .unwrap_or(Fixed::ONE);
        let leader_start = econ
            .regions
            .iter()
            .map(|r| r.tfp_start)
            .max()
            .unwrap_or(Fixed::ONE);
        let tfp = econ
            .regions
            .iter()
            .map(|r| {
                // With research, technology moves productivity by building group and only the
                // rest of the 1925 gap (institutions, schooling) closes here.
                let own = if world.research.is_empty() {
                    milli(4) + r.literacy * milli(14)
                } else {
                    Fixed::ZERO
                };
                // Convergence is conditional: a region closes in on the share of the leader its
                // institutions allow, which starts at its 1925 standing and rises with schooling
                // (`CLOSE_WITH_SCHOOLING` of the rest at full literacy).
                let standing = (r.tfp_start / leader_start.max(milli(1))).min(Fixed::ONE);
                let reach = standing
                    + (Fixed::ONE - standing) * CLOSE_WITH_SCHOOLING * r.literacy * r.literacy;
                let gap = ((leader * reach - r.tfp) / r.tfp.max(milli(1)))
                    .clamp(Fixed::ZERO, Fixed::from_int(2));
                let catch_up = gap * (milli(5) + r.literacy * milli(20));
                r.tfp * (Fixed::ONE + own + catch_up)
            })
            .collect();
        let mut records = Vec::new();
        for (mi, m) in econ.markets.iter().enumerate() {
            let regions: Vec<_> = econ
                .regions
                .iter()
                .filter(|r| r.market as usize == mi)
                .collect();
            let population: i64 = regions.iter().map(|r| r.population()).sum();
            if population == 0 {
                continue;
            }
            let literacy = regions
                .iter()
                .map(|r| r.literacy * r.population())
                .sum::<Fixed>()
                / population;
            let urban = regions
                .iter()
                .map(|r| r.urban_share() * r.population())
                .sum::<Fixed>()
                / population;
            let basic = regions
                .iter()
                .flat_map(|r| r.pops.iter())
                .map(|p| (p.satisfaction[0] + p.satisfaction[1]) * p.size)
                .sum::<Fixed>()
                / (population * 2);
            records.push(YearRecord {
                year: year - 1,
                market: mi as u16,
                population,
                gdp: m.gdp_running,
                literacy,
                urban,
                basic_needs: fill(basic, Fixed::ONE),
            });
        }
        let series = (ctx.tick > 0)
            .then(|| super::series::close_year(year - 1, &world.series, econ, &world.demography));
        YearlyChanges {
            methods: switched.methods,
            switches: switched.orders,
            started: switched.started,
            moved: switched.moved,
            crossed: switched.crossed,
            literacy,
            tfp,
            records,
            series,
        }
    }
    fn apply(&self, ctx: &TickCtx, changes: YearlyChanges, world: &mut GameWorld) {
        // With `Switches::upkeep_replaces_wear` the funds have made good their part by month
        // (`last_plant::mend`) and the rest is already in `Plant::wear`.
        let by_month = self.cat.replaced_wear.is_some();
        let wear = if by_month { Fixed::ZERO } else { DEPRECIATION };
        // The last levels the funds keep up this year (EF1), before the wear.
        let mut kept = if self.last_plant_upkeep && !by_month && ctx.tick > 0 {
            super::last_plant::upkeep(&self.cat, world, DEPRECIATION)
        } else {
            Vec::new()
        };
        if self.hand_farms {
            // What does not wear out is not mended.
            kept.retain(|u| {
                let b = &self.cat.buildings[usize::from(u.kind)];
                !world.econ.regions[u.region]
                    .plants
                    .iter()
                    .any(|p| p.kind == u.kind && p.levels > 0 && kept_by_family(b, p.method))
            });
        }
        super::last_plant::order(&mut world.econ, &kept);
        let econ = &mut world.econ;
        // Trade by pair: the year closes on the first of January.
        if ctx.tick > 0 {
            econ.trade.roll_year();
        }
        let foreign = &mut world.foreign;
        // The state's levels worn out this year: (region, kind, levels).
        let mut worn: Vec<(usize, u16, i64)> = Vec::new();
        for (((ri, r, methods), lit), tfp) in econ
            .regions
            .iter_mut()
            .enumerate()
            .zip(changes.methods)
            .map(|((ri, r), m)| (ri, r, m))
            .zip(changes.literacy)
            .zip(changes.tfp)
        {
            r.literacy = lit;
            // The first January has no year behind it: no prices seen yet, and the 1925 plants
            // were sized for the methods they start with.
            if ctx.tick > 0 {
                // Owners hold levels of a kind, whatever the method: the wear is shared over all
                // of the kind's plants here (one, unless it is changing method level by level).
                let mut of_kind: Vec<(u16, i64)> = Vec::new();
                if self.by_level || self.tractor {
                    for p in &r.plants {
                        match of_kind.last_mut() {
                            Some(e) if e.0 == p.kind => e.1 += p.levels,
                            _ => of_kind.push((p.kind, p.levels)),
                        }
                    }
                }
                for (p, m) in r.plants.iter_mut().zip(methods) {
                    p.method = m;
                    let b = &self.cat.buildings[p.kind as usize];
                    let lasts = self.hand_farms && kept_by_family(b, p.method);
                    if !b.public && !b.informal && !lasts {
                        p.wear += Fixed::from_int(p.levels) * wear;
                        if let Some(u) = kept.iter().find(|u| u.region == ri && u.kind == p.kind) {
                            p.wear -= DEPRECIATION * u.kept;
                        }
                        let gone = p.wear.to_int_floor().min(p.levels);
                        // The state's levels (`econ::industry`) wear out with the rest, in
                        // proportion; the treasury replaces them, as a public work.
                        let state = world.industry.state_level(ri, p.kind);
                        let all = of_kind.iter_mut().find(|e| e.0 == p.kind);
                        let before = all.as_ref().map_or(p.levels, |e| e.1);
                        let state_gone = if state > 0 && before > 0 {
                            (gone * state / before).min(state)
                        } else {
                            0
                        };
                        if state_gone > 0 {
                            worn.push((ri, p.kind, state_gone));
                        }
                        foreign.plant_shrank(ri as u32, p.kind, before, before - gone);
                        if let Some(e) = all {
                            e.1 -= gone;
                        }
                        p.levels -= gone;
                        p.wear -= Fixed::from_int(gone);
                    }
                }
                r.tfp = tfp;
                if self.farm_gap && r.farm_tfp > Fixed::ZERO && r.farm_tfp < Fixed::ONE {
                    r.farm_tfp = super::farms::closed(&self.cat, r);
                }
            }
        }
        if self.farm_gap {
            world.farms.read(&econ.regions);
        }
        // The state's worn levels leave its share, and the treasury asks for them again: they
        // queue as public works, paid as any (E4: only the cash limits them).
        for (ri, kind, n) in worn {
            world.industry.add_state_level(ri, kind, -n);
            let market = world.econ.regions[ri].market;
            for _ in 0..n {
                world.levers.requests.push(super::levers::WorkRequest {
                    market,
                    region: ri as u32,
                    kind,
                });
            }
        }
        // The contracts and the laws of the hosts, on the plants left after the wear.
        if self.foreign_contract {
            crate::foreign_stakes::january(world, &self.cat, ctx.date.year);
        }
        let before: Vec<Fixed> = match self.bank_borders {
            Some(_) => (world.econ.markets.iter())
                .map(|m| m.money.inflation_last_year)
                .collect(),
            None => Vec::new(),
        };
        let econ = &mut world.econ;
        if ctx.tick > 0 {
            world.switching.orders.extend(changes.started);
            tractor::change(&mut econ.regions, &changes.moved);
            world.tractors.spend(&changes.crossed);
            for (m, goods) in econ.markets.iter_mut().zip(changes.switches) {
                for (g, q) in goods {
                    m.construction[g as usize] += q;
                }
            }
        }
        // Last year's inflation and the central banks; taxes for the year ahead.
        for (mi, m) in econ.markets.iter_mut().enumerate() {
            super::money::yearly(m, ctx.date.year, self.bank_borders.is_some());
            super::public::yearly_taxes(
                m,
                ctx.date.year,
                self.taxes_climb_back,
                self.taxes_come_down,
            );
            if let Some(rule) = &self.dividend {
                let reference = world.dividend.get(mi).copied().unwrap_or(Fixed::ZERO);
                super::public::dividend_taxes(m, &self.cat, rule, reference);
            }
        }
        if let Some(borders) = &self.bank_borders {
            super::bank::january(world, borders, &before, ctx.date.year);
        }
        let econ = &mut world.econ;
        // The first January of the run has no full year behind it: keep the 1925 figures.
        if ctx.tick > 0 {
            econ.history.extend(changes.records);
            if let Some(series) = changes.series {
                world.series.close(series);
            }
            // The mass media (`media`): each market's stocks move by the year that closed.
            if let Some(rules) = &self.media {
                let n = econ.markets.len();
                let last = ctx.date.year - 1;
                let mut by: Vec<crate::media::MarketYear> = (0..n)
                    .map(|_| crate::media::MarketYear {
                        population: 0,
                        literacy: Fixed::ZERO,
                        gdp_per_head: Fixed::ZERO,
                        open: [false; 3],
                    })
                    .collect();
                for r in econ.history.iter().rev().take_while(|r| r.year == last) {
                    if let Some(m) = by.get_mut(usize::from(r.market)) {
                        m.population = r.population;
                        m.literacy = r.literacy;
                        m.gdp_per_head = if r.population > 0 {
                            r.gdp / r.population
                        } else {
                            Fixed::ZERO
                        };
                    }
                }
                for (mi, m) in by.iter_mut().enumerate() {
                    for k in 0..3 {
                        let t = usize::from(rules.sets[k].0);
                        m.open[k] = world
                            .research
                            .stage
                            .get(mi)
                            .and_then(|s| s.get(t))
                            .is_some_and(|s| *s >= crate::research::Stage::Industrial);
                    }
                }
                crate::media::year(rules, &mut world.media, &by);
            }
            for m in &mut econ.markets {
                m.gdp_last_year = m.gdp_running;
                m.gdp_running = Fixed::ZERO;
            }
        }
    }
}

/// Goods a market orders: (good, quantity).
type Orders = Vec<(u16, Fixed)>;

/// What the method switches read from their system: `Yearly` once a year for every plant, or
/// [`MethodSwitches`] each month for a twelfth of the regions (`Switches::gradual_switches`).
pub struct SwitchRule {
    pub cat: Arc<Catalogue>,
    pub tree: Option<Arc<crate::research::TechTree>>,
    pub wage_floor: bool,
    pub fixed_methods: bool,
    pub loop_fix: bool,
    /// `Switches::fear_keeps_money`: the investors' fear holds back the machines of a new method.
    pub fear_keeps: bool,
    /// `Switches::own_input_fix`.
    pub own_input: bool,
    /// `Switches::method_by_input_loss` (CG1 b).
    pub input_loss: bool,
    /// EW1 (A) (`Switches::wage_by_scarcity`): a plant weighs its methods at its state's wage
    /// (`econ::scarcity::relative`), not the country's.
    pub scarcity: bool,
    /// TM1 (`Switches::switch_by_level`): the fund pays the switch level by level, and a level
    /// changes when its equipment comes (`econ::switching`).
    pub by_level: bool,
    /// TR1 (`Switches::family_hours_unpaid`): a farm weighing a method counts no wage for the
    /// peasants it already has, on either side of the comparison.
    pub family_hours: bool,
    /// `Switches::switch_by_real_loss`: a plant that loses money weighs a new method against what
    /// it loses, not against zero ([`worth_switching`]).
    pub real_loss: bool,
    /// TR1 (`Switches::tractor_pace_by_gain`): the farms that take up the
    /// tractor change level by level, as far as the country's quota goes (`econ::tractor`).
    pub tractor: bool,
    /// `Switches::staple_farms_switch_if_sold`: grain, maize and rice farms change method only
    /// where the country sells what they grow ([`unsold`]).
    pub if_sold: bool,
}

/// What the switches decide: the methods the plants run next, the equipment ordered by market,
/// and the levels that wait for it (`Switches::switch_by_level`).
#[derive(Default)]
struct Switched {
    methods: Vec<Vec<u8>>,
    orders: Vec<Orders>,
    started: Vec<Switching>,
    /// Levels of the tractor's crops that change apart from the rest of their plant, and how many
    /// take up the tractor out of each market's quota (`econ::tractor`).
    moved: Vec<Moved>,
    crossed: Vec<i64>,
}

/// Whether a method that scores `new` (`monthly::method_score`) beats the one in use, `current`,
/// by [`SWITCH_MARGIN`]. A plant that loses money compares with zero, so it stays on its method
/// until another one earns; with `real_loss` (`Switches::switch_by_real_loss`) it moves as soon
/// as the other one cuts the loss by the same margin.
pub fn worth_switching(new: Fixed, current: Fixed, real_loss: bool) -> bool {
    if real_loss && current.is_negative() {
        return new > current - current * (SWITCH_MARGIN - Fixed::ONE);
    }
    new > current.max(Fixed::ZERO) * SWITCH_MARGIN
}

/// By market and kind, the staple farms ([`STAPLE_FARMS`]) whose country does not sell what they
/// can grow: the levels at work times the share of the harvest sold last week, under
/// `monthly::BUSY_UTILIZATION` of the levels built and being built. It is the bar a new level of
/// the same farm must clear, with the sales added.
pub fn unsold(cat: &Catalogue, econ: &super::Economy) -> Vec<Vec<bool>> {
    let none = vec![Fixed::ZERO; cat.buildings.len()];
    let mut used = vec![none.clone(); econ.markets.len()];
    let mut built = vec![none; econ.markets.len()];
    for r in &econ.regions {
        for p in &r.plants {
            let (mi, k) = (usize::from(r.market), usize::from(p.kind));
            let levels = Fixed::from_int(p.levels);
            used[mi][k] += levels * p.utilization;
            built[mi][k] += levels;
        }
    }
    let mut out = vec![vec![false; cat.buildings.len()]; econ.markets.len()];
    for (mi, m) in econ.markets.iter().enumerate() {
        for p in &m.queue {
            built[mi][usize::from(p.kind)] += Fixed::ONE;
        }
        for key in STAPLE_FARMS {
            let Some(k) = cat.building(key) else { continue };
            let crop = usize::from(cat.buildings[k].methods[0].outputs[0].0);
            out[mi][k] = built[mi][k] > Fixed::ZERO
                && used[mi][k] * m.sell_ratio[crop]
                    < built[mi][k] * super::monthly::BUSY_UTILIZATION;
        }
    }
    out
}

/// The methods the plants run next and the equipment the switches order, by market. `cohort`:
/// only the regions whose index is that month modulo 12 look at their methods (the others keep
/// theirs); `None`, all of them.
fn method_switches(
    rule: &SwitchRule,
    world: &GameWorld,
    year: i32,
    cohort: Option<usize>,
) -> Switched {
    let cat = &*rule.cat;
    let econ = &world.econ;
    let unlocks = Unlocks::new(cat, year, rule.tree.as_deref(), &world.research)
        .with_own_input(rule.own_input)
        .with_input_loss(rule.input_loss);
    let wages = super::monthly::market_wages(econ, rule.wage_floor);
    // EW1 (A): each state's wage over its country's average.
    let relative = rule
        .scarcity
        .then(|| super::scarcity::relative(econ, &super::scarcity::factors(cat, econ)));
    let national = super::local::national(
        cat,
        rule.tree.as_deref(),
        &world.research,
        econ.markets.len(),
    );
    let unsold = rule.if_sold.then(|| unsold(cat, econ));
    let methods = econ
        .regions
        .par_iter()
        .enumerate()
        .map(|(ri, r)| {
            let m = &econ.markets[r.market as usize];
            // Not this month's turn: the plants keep their methods.
            let turn = cohort.is_none_or(|c| usize::from(switch_month(ri)) - 1 == c);
            // Transport and power are judged at the state's price and supply.
            let view = super::local::View::last_week(cat, m, r, &national[r.market as usize])
                .with_split(cat, super::split::of(&world.split_goods, ri));
            let candidates: Vec<Option<(u8, Fixed)>> = r
                .plants
                .iter()
                .map(|p| {
                    if !turn {
                        return None;
                    }
                    let b = &cat.buildings[p.kind as usize];
                    let wage =
                        world
                            .farm_pay
                            .wage_for(b, usize::from(r.market), wages[r.market as usize]);
                    let wage = match &relative {
                        Some(rel) => wage * rel[ri],
                        None => wage,
                    };
                    let tfp = plant_tfp(r, m, b);
                    let now = &b.methods[p.method as usize];
                    let family = if rule.family_hours {
                        now.family_hands()
                    } else {
                        0
                    };
                    let current = now.profit_with_family(&view.price, tfp, wage, family);
                    // A method the government fixed (`econ::industry`, M1): the plant moves
                    // to it whatever it earns, ahead of the market's switches, or keeps its
                    // method while it cannot run the fixed one.
                    if let Some(fixed) = super::monthly::fixed_method(
                        cat,
                        world,
                        rule.fixed_methods,
                        p.kind as usize,
                        &unlocks,
                        r.market as usize,
                        &view.price,
                        &view.buy,
                        tfp,
                        wage,
                    ) {
                        return fixed
                            .filter(|&(mi, _)| mi != p.method)
                            .map(|(mi, _)| (mi, MANDATED));
                    }
                    // Nobody modernizes a farm whose harvest finds no buyer.
                    if unsold
                        .as_ref()
                        .is_some_and(|u| u[usize::from(r.market)][usize::from(p.kind)])
                    {
                        return None;
                    }
                    match best_method_with_family(
                        cat,
                        p.kind as usize,
                        &unlocks,
                        r.market as usize,
                        &view.price,
                        &view.buy,
                        tfp,
                        wage,
                        family,
                    ) {
                        Some((mi, profit))
                            if mi != p.method
                                && worth_switching(
                                    super::monthly::method_score(&b.methods[mi as usize], profit),
                                    super::monthly::method_score(now, current),
                                    rule.real_loss,
                                ) =>
                        {
                            Some((mi, profit - current))
                        }
                        _ => None,
                    }
                })
                .collect();
            let gains: Vec<Fixed> = candidates
                .iter()
                .map(|c| c.map_or(Fixed::ZERO, |(_, g)| g))
                .collect();
            let methods = power_at_hand(cat, r, m, &national[r.market as usize], candidates);
            (methods, gains)
        })
        .collect();
    let waiting = rule.by_level.then_some(&world.switching);
    let tractor = rule.tractor.then(|| {
        (
            tractor::Methods::new(cat, true),
            world.tractors.open(econ.markets.len()),
        )
    });
    paid_switches(
        cat,
        econ,
        methods,
        rule.loop_fix,
        rule.fear_keeps,
        waiting,
        tractor,
    )
}

/// `Switches::gradual_switches`: the month (1 to 12) on whose first day region `ri` looks at its
/// methods, its index modulo 12 ([`MethodSwitches`]).
pub fn switch_month(ri: usize) -> u8 {
    (ri % 12) as u8 + 1
}

/// `Switches::gradual_switches`: the switches of method run on the first of each month for the
/// regions whose index is the month (0 to 11) modulo 12, each paid from what the fund has free
/// that month, as firms renew their equipment at different times of the year; `Yearly` leaves
/// the methods alone. Not in the first year, whose plants were sized for the methods they
/// start with (no year of prices behind them).
pub struct MethodSwitches {
    pub rule: SwitchRule,
}

pub struct SwitchChanges(Switched);

impl System<GameWorld> for MethodSwitches {
    type Changes = Option<SwitchChanges>;
    fn name(&self) -> &'static str {
        "economy-method-switches"
    }
    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 1 }
    }
    fn access(&self) -> Access {
        Access::new().read(ECON).write(ECON)
    }
    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Option<SwitchChanges> {
        // The first year: `Yearly` keeps the 1925 methods until it closes a year.
        if world.econ.history.is_empty() {
            return None;
        }
        let cohort = usize::from(ctx.date.month).saturating_sub(1) % 12;
        Some(SwitchChanges(method_switches(
            &self.rule,
            world,
            ctx.date.year,
            Some(cohort),
        )))
    }
    fn apply(&self, _ctx: &TickCtx, changes: Option<SwitchChanges>, world: &mut GameWorld) {
        let Some(SwitchChanges(changes)) = changes else {
            return;
        };
        world.switching.orders.extend(changes.started);
        world.tractors.spend(&changes.crossed);
        let econ = &mut world.econ;
        for (r, methods) in econ.regions.iter_mut().zip(changes.methods) {
            for (p, m) in r.plants.iter_mut().zip(methods) {
                p.method = m;
            }
        }
        tractor::change(&mut econ.regions, &changes.moved);
        for (m, goods) in econ.markets.iter_mut().zip(changes.orders) {
            for (g, q) in goods {
                m.construction[g as usize] += q;
            }
        }
    }
}

/// A new method is new equipment: the switches the plants want (`wanted`: methods by region
/// and the gain per level of each switch) are paid by the country's investment pool, the most
/// profitable for the money first, as far as the pool goes. A switch costs the equipment part
/// (what is not building work) of the construction basket of a level of the new method; it
/// joins the market's construction orders like the machines of a new level.
fn paid_switches(
    cat: &Catalogue,
    econ: &super::Economy,
    wanted: Vec<(Vec<u8>, Vec<Fixed>)>,
    loop_fix: bool,
    fear_keeps: bool,
    // The switches under way when they go level by level.
    by_level: Option<&SwitchingState>,
    // The methods with a tractor and the levels each market may still put on one.
    tractor: Option<(tractor::Methods, Vec<i64>)>,
) -> Switched {
    let (tractors, mut open) = match tractor {
        Some((methods, open)) => (Some(methods), open),
        None => (None, Vec::new()),
    };
    // Whether the levels of a kind change one by one: all with TM1, the tractor's crops with TR1.
    let covered = |kind: u16| tractors.as_ref().is_some_and(|t| t.covers(kind));
    let mut crossed = vec![0; open.len()];
    let mut moved: Vec<Moved> = Vec::new();
    let mut budget: Vec<Fixed> = econ
        .markets
        .iter()
        .map(|m| {
            let free = m.pool - super::monthly::committed(cat, m, loop_fix);
            if fear_keeps {
                super::confidence::open_to_works(m.confidence.as_ref(), free)
            } else {
                free
            }
        })
        .collect();
    // The switches the government ordered (`econ::industry`) come out of the fund ahead of the
    // works it committed to: what they spend is taken from the market's switches and, through
    // the orders, from the new works of the months after.
    let mut ordered: Vec<Fixed> = econ.markets.iter().map(|m| m.pool).collect();
    // (gain per unit of cost, region, plant, cost)
    let mut offers: Vec<Vec<(Fixed, usize, usize, Fixed)>> = vec![Vec::new(); econ.markets.len()];
    for (ri, (r, (methods, gains))) in econ.regions.iter().zip(&wanted).enumerate() {
        for (i, p) in r.plants.iter().enumerate() {
            let new = methods[i];
            if new == p.method {
                continue;
            }
            let tfp = plant_tfp(
                r,
                &econ.markets[r.market as usize],
                &cat.buildings[p.kind as usize],
            );
            let level_cost = switch_cost(cat, p.kind as usize, new, tfp);
            // Level by level, those already waiting for their machines are out.
            let free = by_level.map_or(p.levels, |s| p.levels - s.waiting(ri, p.kind, p.method));
            if by_level.is_some() && free <= 0 {
                continue;
            }
            let cost = level_cost * free;
            let ratio = if gains[i] == MANDATED {
                Fixed::MAX
            } else if level_cost > Fixed::ZERO {
                gains[i] / level_cost
            } else {
                Fixed::MAX
            };
            offers[r.market as usize].push((ratio, ri, i, cost));
        }
    }
    let mut methods: Vec<Vec<u8>> = econ
        .regions
        .iter()
        .map(|r| r.plants.iter().map(|p| p.method).collect())
        .collect();
    let mut orders: Vec<Orders> = vec![Vec::new(); econ.markets.len()];
    let mut started: Vec<Switching> = Vec::new();
    for (mi, mut list) in offers.into_iter().enumerate() {
        list.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
        let m = &econ.markets[mi];
        for (ratio, ri, i, mut cost) in list {
            let r = &econ.regions[ri];
            let p = &r.plants[i];
            let new = wanted[ri].0[i];
            let tfp = plant_tfp(r, m, &cat.buildings[p.kind as usize]);
            let mut n = p.levels;
            let mandated = ratio == Fixed::MAX && wanted[ri].1[i] == MANDATED;
            let apart = covered(p.kind);
            // The government's order is not a farmer who copies another: no quota holds it.
            let crosses = !mandated
                && tractors
                    .as_ref()
                    .is_some_and(|t| t.crosses(p.kind, p.method, new));
            if by_level.is_some() || apart {
                // As many levels as the money pays.
                n -= by_level.map_or(0, |s| s.waiting(ri, p.kind, p.method));
                if crosses {
                    n = n.min(open[mi]);
                }
                let level = switch_cost(cat, p.kind as usize, new, tfp);
                let purse = if mandated { ordered[mi] } else { budget[mi] };
                if level > Fixed::ZERO {
                    n = n.min((purse / level).to_int_floor());
                }
                if n <= 0 {
                    continue;
                }
                cost = level * n;
            }
            if mandated {
                if cost > ordered[mi] {
                    continue;
                }
                ordered[mi] -= cost;
                budget[mi] = budget[mi].min(ordered[mi]);
            } else {
                if cost > budget[mi] {
                    continue;
                }
                budget[mi] -= cost;
            }
            if crosses {
                open[mi] -= n;
                crossed[mi] += n;
            }
            if by_level.is_some() {
                started.push(Switching {
                    region: ri as u32,
                    kind: p.kind,
                    from: p.method,
                    to: new,
                    levels: n,
                    done: 0,
                    left: Fixed::ONE,
                });
            } else if apart {
                moved.push(Moved {
                    region: ri as u32,
                    kind: p.kind,
                    from: p.method,
                    to: new,
                    levels: n,
                });
            } else {
                methods[ri][i] = new;
            }
            let bd = &cat.buildings[p.kind as usize];
            for &(g, share, work) in &bd.construction {
                if !work {
                    let money =
                        (super::monthly::method_capital(cat, p.kind as usize, new as usize, tfp)
                            * n)
                            .mul_ratio(share, 1000);
                    orders[mi].push((g, money / m.price[g as usize]));
                }
            }
        }
    }
    Switched {
        methods,
        orders,
        started,
        moved,
        crossed,
    }
}

/// What switching a level to `method` costs: the equipment share of its capital
/// (`monthly::level_capital`).
fn switch_cost(cat: &Catalogue, kind: usize, method: u8, tfp: Fixed) -> Fixed {
    let equipment: i64 = cat.buildings[kind]
        .construction
        .iter()
        .filter(|(_, _, work)| !work)
        .map(|(_, share, _)| *share)
        .sum();
    super::monthly::method_capital(cat, kind, method as usize, tfp).mul_ratio(equipment, 1000)
}

/// The methods the plants of `r` run next year, from the switches they want (`candidates`, new
/// method and gain). A switch that needs more of the state's own transport or power than the
/// state has to spare waits, the most profitable first: a mill is electrified when there is a
/// line to plug it into.
fn power_at_hand(
    cat: &Catalogue,
    r: &super::Region,
    m: &super::Market,
    national: &[bool],
    candidates: Vec<Option<(u8, Fixed)>>,
) -> Vec<u8> {
    let mut methods: Vec<u8> = r.plants.iter().map(|p| p.method).collect();
    let nl = cat.local.len();
    let scale = |p: &super::Plant| super::week::plant_run(cat, r, m, p).2;
    let use_of = |p: &super::Plant, method: u8, g: u16| -> Fixed {
        cat.buildings[p.kind as usize].methods[method as usize]
            .inputs
            .iter()
            .filter(|(gi, _)| *gi == g)
            .map(|(_, q)| *q)
            .sum::<Fixed>()
            * scale(p)
    };
    // What the state makes of each local good at full use, less what it used last week.
    let mut spare = vec![Fixed::ZERO; nl];
    for (li, &g) in cat.local.iter().enumerate() {
        if national.get(li).copied().unwrap_or(false) {
            spare[li] = Fixed::MAX;
            continue;
        }
        let made: Fixed = r
            .plants
            .iter()
            .map(|p| {
                let q: Fixed = cat.buildings[p.kind as usize].methods[p.method as usize]
                    .outputs
                    .iter()
                    .filter(|(gi, _)| *gi == g)
                    .map(|(_, q)| *q)
                    .sum();
                q * super::week::plant_capacity(cat, r, m, p)
            })
            .sum();
        let used = r.local.get(li).map_or(Fixed::ZERO, |l| l.demand);
        spare[li] = (made - used).max(Fixed::ZERO);
    }
    let mut wanted: Vec<(Fixed, usize, u8)> = candidates
        .iter()
        .enumerate()
        .filter_map(|(i, c)| c.map(|(mi, gain)| (gain, i, mi)))
        .collect();
    wanted.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for (_, i, mi) in wanted {
        let p = &r.plants[i];
        let extra: Vec<Fixed> = cat
            .local
            .iter()
            .map(|&g| use_of(p, mi, g) - use_of(p, p.method, g))
            .collect();
        if extra.iter().zip(&spare).all(|(e, s)| *e <= *s) {
            for (s, e) in spare.iter_mut().zip(&extra) {
                if *s != Fixed::MAX {
                    *s -= *e;
                }
            }
            methods[i] = mi;
        }
    }
    methods
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::econ::catalogue::{Building, Good, Method};
    use crate::econ::state::{LocalGood, empty_pops};
    use crate::econ::{Market, Plant, Region};

    fn good(key: &str, local: bool) -> Good {
        Good {
            key: key.into(),
            category: "energy".into(),
            base_price: Fixed::ONE,
            available_from: 1925,
            tradable: !local,
            local,
            split: false,
            national_with: None,
            stock: None,
        }
    }

    fn method(inputs: Vec<(u16, i64)>, outputs: Vec<(u16, i64)>) -> Method {
        let q = |v: Vec<(u16, i64)>| {
            v.into_iter()
                .map(|(g, n)| (g, Fixed::from_int(n)))
                .collect()
        };
        Method {
            available_from: 1925,
            inputs: q(inputs),
            outputs: q(outputs),
            ..Method::default()
        }
    }

    fn building(key: &str, methods: Vec<Method>) -> Building {
        Building {
            key: key.into(),
            group: "light_industry".into(),
            methods,
            ..Building::default()
        }
    }

    fn plant(kind: u16) -> Plant {
        Plant {
            kind,
            levels: 1,
            method: 0,
            staffing: Fixed::ONE,
            input_ratio: Fixed::ONE,
            utilization: Fixed::ONE,
            profit: Fixed::ZERO,
            losing_weeks: 0,
            wear: Fixed::ZERO,
        }
    }

    /// Goods: electricity (local), coal, cloth. A power plant makes 100 a week; two mills burn
    /// coal and could switch to an electric method that takes 50.
    fn world(used_last_week: i64) -> (Catalogue, Region) {
        let mill = || {
            vec![
                method(vec![(1, 10)], vec![(2, 10)]),
                method(vec![(0, 50)], vec![(2, 20)]),
            ]
        };
        let cat = Catalogue {
            goods: vec![
                good("electricity", true),
                good("coal", false),
                good("cloth", false),
            ],
            buildings: vec![
                building("power_plant", vec![method(vec![(1, 50)], vec![(0, 100)])]),
                building("mill_a", mill()),
                building("mill_b", mill()),
            ],
            local: vec![0],
            ..Catalogue::default()
        };
        let region = Region {
            market: 0,
            colony: false,
            pops: empty_pops(),
            plants: vec![plant(0), plant(1), plant(2)],
            literacy: Fixed::ZERO,
            deposits: Vec::new(),
            land: Vec::new(),
            frontier: Vec::new(),
            wild_km2: [0; 2],
            cleared_km2: [0; 2],
            pioneer_km2: Fixed::ZERO,
            subsistence: Fixed::ZERO,
            tfp: Fixed::ONE,
            tfp_start: Fixed::ONE,
            farm_tfp: Fixed::ZERO,
            farm_land: Fixed::ZERO,
            trade_tfp: [Fixed::ZERO; 2],
            state: 0,
            neighbours: Vec::new(),
            local: vec![LocalGood {
                price: Fixed::ONE,
                buy: Fixed::ONE,
                sell: Fixed::ONE,
                demand: Fixed::from_int(used_last_week),
            }],
        };
        (cat, region)
    }

    #[test]
    fn plants_electrify_only_as_far_as_the_state_has_power_to_spare() {
        // 70 to spare: room for one mill, the one that gains more.
        let (cat, r) = world(30);
        let wants = vec![
            None,
            Some((1, Fixed::from_int(5))),
            Some((1, Fixed::from_int(9))),
        ];
        let got = power_at_hand(&cat, &r, &Market::empty(3), &[false], wants.clone());
        assert_eq!(got, vec![0, 0, 1]);
        // With the grid across the country, the state's own plants do not limit anyone.
        let got = power_at_hand(&cat, &r, &Market::empty(3), &[true], wants.clone());
        assert_eq!(got, vec![0, 1, 1]);
        // Nothing to spare: both wait.
        let (cat, r) = world(100);
        let got = power_at_hand(&cat, &r, &Market::empty(3), &[false], wants);
        assert_eq!(got, vec![0, 0, 0]);
    }
}
