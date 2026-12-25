//! The 1925 economy built from the scenario: regions, pops, plants and markets.
//!
//! Plants are sized by a world input-output balance: each block (a country's metropole, or its
//! colonies) has a final demand at its 1925 income (households, the state, investment);
//! manufacturing and services meet their own block's demand, while farm and mine goods meet the
//! world's demand, shared among blocks by their land and deposits (farm goods feed their own
//! block first). That is what makes Malaya grow rubber for Detroit and Australia shear wool for
//! Yorkshire on day one.
//!
//! The spending is the simulation's own: a few rounds alternate between plants for a spending
//! and the spending those plants pay for by the weekly rules (wages, owners' payout, taxes,
//! savings, what households cannot spend), scaled so that the plants' value added, the state's
//! payroll and the peasants' food make the scenario's GDP. The block's productivity is the one
//! that staffs those plants with the workers it has. Pops, the pool and the treasury start at
//! those flows, so the first week buys what the plants make (docs/economy.pt-BR.md, "1925").

use laplace_schelling::Fixed;

use super::catalogue::Catalogue;
use super::prof::{self, P};
use super::state::{Economy, Market, Plant, Region, empty_pops};
use super::{WORKER_SHARE, milli, workers};
use crate::initial::{IndustryFile, PopulationFile};
use crate::resources::{DepositsFile, FARMS, LandFile, OrchardFile, RESOURCES, with_orchard};
use crate::scenario::{CountryDef, MapFile};

pub struct Inputs<'a> {
    pub countries: &'a [CountryDef],
    pub map: &'a MapFile,
    pub deposits: Option<&'a DepositsFile>,
    pub land: Option<&'a LandFile>,
    /// Orchards of temperate climate (`Switches::temperate_orchards`): `None` off.
    pub orchards: Option<&'a OrchardFile>,
    pub population: Option<&'a PopulationFile>,
    pub industry: Option<&'a IndustryFile>,
    /// The railway lines of 1925 (`Switches::rail_by_line`): `None` off.
    pub rail: Option<&'a RailLines>,
    /// The rural households' fuel gathered in 1925 (`Switches::household_biomass`): `None` off.
    pub biomass: Option<&'a super::biomass::BiomassRules>,
    /// `Switches::seed_state_budget`: the state's goods in the seed are those of the first
    /// week's budget rule, the deficit the debt rule allows included ([`start_deficit_share`]).
    pub state_deficit: bool,
    /// Farm productivity from the country's own farm workers (`Switches::farm_productivity_seed`).
    pub farm_seed: bool,
    /// The farms of 1925 hold the hands and the land of their state (`Switches::farm_by_land`):
    /// no peasants set aside by income, and `farm_seed`'s productivity.
    pub farm_by_land: bool,
    /// See [`first_levels`] (`Switches::first_levels_by_remainder`).
    pub first_levels_by_remainder: bool,
    /// The US farms with a tractor in 1925 (`Switches::tractor_pace_by_gain`,
    /// `econ::tractor`).
    pub us_tractors: bool,
    /// Industry and services of 1925 employ the census's shares (`Switches::trades_by_census`).
    pub trades_by_census: bool,
    /// The country's jobs without the states' roof (`Switches::jobs_beyond_town_room`).
    pub full_jobs: bool,
    /// The state's goods budget split as week 1 splits it (`Switches::seed_state_split`), by
    /// country (the scenario's order): each good's share of the budget by value. `None` off, or
    /// for a country without one: the basket's fixed weights.
    pub state_split: Option<&'a [Option<StateShares>]>,
    /// The fund and the works under way at the level the rules hold
    /// (`Switches::opening_at_rest`, `econ::opening`). `None` off.
    pub opening: Option<&'a super::opening::Opening>,
}

/// The deficit the debt rule lets a country of 1925 borrow for its purchases in the first week,
/// as a share of its weekly GDP: every country starts with the same debt and bond rate
/// (`money::Money::start`), so the share is the same for all, about 2.8 %.
fn start_deficit_share() -> f64 {
    // A large GDP keeps the fixed-point quotient exact to well under a thousandth.
    let gdp = Fixed::from_int(52_000_000_000);
    let room = super::money::deficit_room_of(
        gdp,
        &super::money::Money::start(gdp),
        &super::levers::Levers::default(),
    );
    room.to_f64_lossy() / 1_000_000_000.0
}

/// Each good's share of the state's goods budget, by value.
pub type StateShares = Vec<(u16, f64)>;

/// The country's split of the state's goods budget ([`Inputs::state_split`]); `None`: the
/// basket's fixed weights.
fn state_shares(split: Option<&[Option<StateShares>]>, ci: usize) -> Option<&[(u16, f64)]> {
    split.and_then(|s| s.get(ci)).and_then(Option::as_deref)
}

/// The railways by their lines in the setup: the good, the railway and the traditional
/// transport, and what each market's railways carried in a week (`RailLines::traffic`).
struct RailPlan<'a> {
    good: usize,
    rail: usize,
    trad: usize,
    traffic: &'a [f64],
}

/// What the railways of 1925 carried, by country (`data/economy/rail.ron`, with
/// `Switches::rail_by_line`): the railways are sized to it and the rest of the demand for
/// transport goes to traditional transport (`BuildingDef::traditional`), which burns no coal.
#[derive(Clone, Debug, Default)]
pub struct RailLines {
    /// By country (the scenario's order): the units of the good `transportation` its railways
    /// made in a week of 1925.
    pub traffic: Vec<f64>,
}

/// Deposit units of `deposits.ron` to the catalogue's good units.
fn deposit_factor(resource: &str) -> f64 {
    match resource {
        "coal" | "iron_ore" | "oil" | "natural_gas" => 1.0e6,
        "tungsten" => 1.5,
        "uranium" => 1179.0,
        _ => 1.0e3,
    }
}

fn land_per_level(farm: &str) -> f64 {
    crate::resources::land_per_level(farm) as f64
}

/// The first guess of a block's spending, before its own accounts replace it (`ROUNDS`): shares
/// of GDP for the state's purchases and for investment, and of household consumption by fifth.
const STATE_GOODS_SHARE: f64 = 0.026;
const INVESTMENT_SHARE: f64 = 0.10;
const CONSUMPTION_BY_FIFTH: [f64; 5] = [0.06, 0.10, 0.15, 0.22, 0.47];

fn fx(v: f64) -> Fixed {
    Fixed::from_f64_lossy(v)
}

/// Largest-remainder split of `total` by weights.
fn split(total: i64, weights: &[f64]) -> Vec<i64> {
    let sum: f64 = weights.iter().sum();
    if total <= 0 || sum <= 0.0 {
        return vec![0; weights.len()];
    }
    let raw: Vec<f64> = weights.iter().map(|w| total as f64 * w / sum).collect();
    let mut out: Vec<i64> = raw.iter().map(|r| r.floor() as i64).collect();
    let mut rest = total - out.iter().sum::<i64>();
    let mut order: Vec<usize> = (0..weights.len()).collect();
    order.sort_by(|&a, &b| {
        (raw[b] - raw[b].floor())
            .total_cmp(&(raw[a] - raw[a].floor()))
            .then(a.cmp(&b))
    });
    for i in order {
        if rest == 0 {
            break;
        }
        out[i] += 1;
        rest -= 1;
    }
    out
}

fn yearly_output(cat: &Catalogue, kind: usize, good: usize) -> f64 {
    cat.buildings[kind].methods[0]
        .outputs
        .iter()
        .find(|(g, _)| *g as usize == good)
        .map_or(0.0, |(_, q)| q.to_f64_lossy() * 52.0)
}

fn best_yearly_output(cat: &Catalogue, kind: usize) -> f64 {
    cat.buildings[kind]
        .methods
        .iter()
        .filter_map(|m| m.outputs.first().map(|(_, q)| q.to_f64_lossy() * 52.0))
        .fold(0.0, f64::max)
}

struct Block {
    market: usize,
    /// The colonies of `market`: no laboratories there, a colony does not research.
    colony: bool,
    regions: Vec<usize>,
    sizes: Vec<i64>,
    urban: Vec<f64>,
    population: u64,
    gdp_per_capita: f64,
    literacy: f64,
    /// Output per worker relative to the catalogue's 1925 baseline.
    tfp: f64,
    /// Farms' productivity relative to `tfp` (`Switches::farm_productivity_seed`); 1 off.
    farm: f64,
    /// Productivity of industry and of services relative to `tfp` (`Switches::trades_by_census`),
    /// by `sectors::sector_of`; 1 off.
    trades: [f64; 2],
    /// Workers of industry, mines included, and of services, the state's servants included, in
    /// the census of 1925; `None` with the switch off, or without a census.
    trades_target: Option<[f64; 2]>,
    /// What [`Block::hold_trades`] moved from `trades` to `tfp` so far, for `BF_SETUP_DEBUG`.
    trades_moved: f64,
    /// The state's servants, soldiers and clergy: services that no plant employs.
    state_workers: f64,
    /// Workers the farms may employ, and those they should.
    farm_cap: f64,
    farm_target: f64,
    agr: f64,
    market_farming: f64,
    /// Weekly final demand by good.
    final_demand: Vec<f64>,
    /// Farm and mine capacity in levels, by building; mines also their 1925 levels.
    capacity: Vec<f64>,
    mines_1925: Vec<f64>,
    /// Workers the 1925 plants may employ: outside subsistence farming and the state's
    /// service, and within what the states' towns hold.
    market_workers: f64,
    /// Staples the jobless grow for themselves, tonnes a week.
    in_kind: f64,
    /// The scenario's GDP, a week.
    target: f64,
    grain_price: f64,
    /// Household money the needs cannot absorb, a week, invested through the pool.
    invested: f64,
}

impl Block {
    /// Productivity of this building's plants in the block.
    fn tfp_of(&self, cat: &Catalogue, ki: usize) -> f64 {
        if cat.buildings[ki].farm.is_some() {
            self.tfp * self.farm
        } else {
            cat.buildings[ki]
                .sector
                .map_or(self.tfp, |s| self.tfp * self.trades[usize::from(s)])
        }
    }

    /// Takes the productivity of industry and of services a step toward the census's workers,
    /// given the plants the last balance asked for. The two share the jobs the farms leave.
    fn step_trades(&mut self, cat: &Catalogue, levels: &[f64]) {
        let Some(target) = self.trades_target else {
            return;
        };
        let (mut farms, mut mines, mut used) = (0.0, 0.0, [0.0f64; 2]);
        for (b, n) in cat.buildings.iter().zip(levels) {
            let hands = n * b.methods[0].workers as f64;
            match b.sector {
                Some(s) => used[usize::from(s)] += hands,
                None if b.farm.is_some() => farms += hands,
                None => mines += hands,
            }
        }
        // The servants keep their number, so they are in the services before both give way.
        let k = (self.market_workers + self.state_workers - farms) / (target[0] + target[1]);
        if k <= 0.0 {
            return;
        }
        let industry = (target[0] * k - mines).max(target[0] * k * 0.02);
        let services = (target[1] * k - self.state_workers).max(target[1] * k * 0.02);
        for (own, (used, want)) in self
            .trades
            .iter_mut()
            .zip(used.into_iter().zip([industry, services]))
        {
            if used > 0.0 && want > 0.0 {
                *own = (*own * (used / want).powf(FARM_STEP)).clamp(0.05, 20.0);
            }
        }
    }

    /// Keeps the two productivities around 1, by their geometric mean weighted by the census's
    /// hands: what they have in common goes to `tfp`, which every plant shares. Without it the
    /// loop has no way to tell a poor country from two poor sectors, and the mines, which follow
    /// `tfp` alone, take the difference. A farm with a productivity of its own (`own_farm`)
    /// keeps its output.
    fn hold_trades(&mut self, own_farm: bool) {
        let Some(hands) = self.trades_target else {
            return;
        };
        let mean = (hands[0] * self.trades[0].ln() + hands[1] * self.trades[1].ln())
            / (hands[0] + hands[1]);
        // No further than the bounds of `tfp`, so that no plant's output changes.
        let moved = (self.tfp * mean.exp()).clamp(0.2, 12.0) / self.tfp;
        self.tfp *= moved;
        self.trades_moved *= moved;
        for own in &mut self.trades {
            *own /= moved;
        }
        if own_farm {
            self.farm /= moved;
        }
    }

    /// Share of the people without a job who are peasants. GT2: only the land's part of the
    /// workers, the rest look for work in the towns; before it, all of them.
    fn left_on_land(&self) -> f64 {
        if self.market_farming >= 1.0 {
            self.agr
        } else {
            1.0
        }
    }

    /// Factor that takes the accounts of the solved plants to the scenario's GDP: plants' value
    /// added, the state's payroll and the peasants' food (eaten and sold) make up the GDP the
    /// market measures.
    fn scale(&self, a: &Accounts) -> f64 {
        let food = self.in_kind * (1.0 + PEASANT_SURPLUS) * self.grain_price;
        let plants = a.va + a.payroll;
        if plants > 0.0 {
            ((self.target - food) / plants).max(0.0)
        } else {
            0.0
        }
    }
}

/// A block's weekly accounts at base prices, from its plants: value added, the jobs and the
/// people of each profession, and where the money goes by the simulation's own rules (wages
/// by `labor_share` and `WAGE_WEIGHT`, half the profit to owners and half to the pool, the
/// state's pay, taxes by class, savings by profession).
#[derive(Default)]
struct Accounts {
    va: f64,
    workers: f64,
    people: [f64; P],
    /// Income after tax, and what is left to spend after saving, by profession.
    disposable: [f64; P],
    consumption: [f64; P],
    pool: f64,
    taxes: f64,
    payroll: f64,
    /// Services the jobless of the towns sell on their own ([`street_work`]).
    street: f64,
}

/// Grain smallholders sell, as a share of the staples they grow (`week::peasant_surplus`).
const PEASANT_SURPLUS: f64 = 0.16;

/// GT2: services sold in a week by `hands` the towns' plants do not employ. From the first month
/// they work on their own (`monthly::Labour`), at the block's productivity.
fn street_work(cat: &Catalogue, b: &Block, hands: f64) -> Option<(usize, f64)> {
    let ki = usize::from(cat.informal?);
    let m = cat.buildings[ki].methods.first()?;
    let &(g, q) = m.outputs.first()?;
    let levels = hands / m.workers.max(1) as f64;
    Some((
        usize::from(g),
        q.to_f64_lossy() * levels * b.tfp_of(cat, ki),
    ))
}

fn block_accounts(cat: &Catalogue, b: &Block, levels: &[f64]) -> Accounts {
    let f = |x: Fixed| x.to_f64_lossy();
    let mut a = Accounts::default();
    let mut wages = [0.0f64; P];
    let mut jobs = [0.0f64; P];
    for (ki, &n) in levels.iter().enumerate() {
        if n <= 0.0 {
            continue;
        }
        let bd = &cat.buildings[ki];
        let m = &bd.methods[0];
        let va = f(m.value_added(|g| cat.goods[g].base_price)) * b.tfp_of(cat, ki) * n;
        a.va += va;
        a.workers += m.workers as f64 * n;
        let bill = if bd.public || bd.informal {
            va.max(0.0)
        } else {
            va.max(0.0) * f(bd.labor_share)
        };
        let weight = f(m.job_weight);
        for (pi, nj) in &m.jobs {
            let pi = *pi as usize;
            jobs[pi] += *nj as f64 * n;
            if weight > 0.0 {
                wages[pi] += bill * f(super::WAGE_WEIGHT[pi]) * *nj as f64 / weight;
            }
        }
        let profit = va - bill;
        if profit > 0.0 {
            let owner = if bd.agriculture {
                prof::LANDOWNER
            } else {
                prof::CAPITALIST
            };
            let payout = profit * f(super::PAYOUT);
            wages[owner] += payout;
            a.pool += profit - payout;
        } else {
            a.pool += profit;
        }
    }
    wages[prof::PEASANT] += b.in_kind * PEASANT_SURPLUS * b.grain_price;
    let pop = b.population as f64;
    let share = f(WORKER_SHARE);
    for pi in 0..P {
        a.people[pi] = jobs[pi] / share;
    }
    for (pi, per_mille) in STATE_SHARE {
        a.people[pi] += pop * per_mille as f64 / 1000.0;
    }
    let others: f64 = (1..P).map(|pi| a.people[pi]).sum();
    let left = (pop - others - a.people[prof::PEASANT]).max(0.0);
    a.people[prof::PEASANT] = (pop - others).max(a.people[prof::PEASANT]);
    let town = left * (1.0 - b.left_on_land());
    if town > 0.0 {
        a.people[prof::PEASANT] -= town;
        a.people[prof::LABORER] += town;
        if let Some((g, sold)) = street_work(cat, b, town * share) {
            let va = sold * f(cat.goods[g].base_price);
            a.street = sold;
            a.va += va;
            wages[prof::LABORER] += va;
            jobs[prof::LABORER] += town * share;
        }
    }
    let rates = super::public::historical_rates(1925);
    let rate = |pi: usize| f(rates[super::public::CLASS_OF[pi]]);
    // The going wage the state pays its servants by (`monthly::market_wages`).
    let private = |pi: usize| {
        !matches!(
            pi,
            prof::CAPITALIST | prof::LANDOWNER | prof::CIVIL_SERVANT | prof::CLERGY | prof::SOLDIER
        )
    };
    let (pay, hands) = (0..P)
        .filter(|&pi| private(pi))
        .fold((0.0, 0.0), |acc, pi| {
            (acc.0 + wages[pi] * (1.0 - rate(pi)), acc.1 + jobs[pi])
        });
    let wage = if hands > 0.0 { pay / hands } else { 0.0 };
    for (pi, _) in STATE_SHARE {
        let p =
            wage * f(super::WAGE_WEIGHT[pi]) * f(super::public::PUBLIC_PAY) * a.people[pi] * share;
        wages[pi] += p;
        a.payroll += p;
    }
    for pi in 0..P {
        let tax = wages[pi] * rate(pi);
        a.taxes += tax;
        let disposable = wages[pi] - tax;
        let saved = disposable * f(super::SAVE_RATE[pi]);
        a.pool += saved;
        a.disposable[pi] = disposable;
        a.consumption[pi] = disposable - saved;
    }
    a
}

/// A block's weekly final demand when its accounts are scaled by `k`: households by
/// profession, the pool's upkeep, the state's goods and its schools and hospitals. `deficit`:
/// the share of its weekly GDP the state borrows for goods (`Switches::seed_state_budget`; 0
/// off). `state`: the split of the state's goods (`Switches::seed_state_split`; `None` off).
#[allow(clippy::too_many_arguments)]
fn spending(
    cat: &Catalogue,
    base: &[Fixed],
    base_f: &[f64],
    b: &Block,
    a: &Accounts,
    k: f64,
    gathered: Fixed,
    deficit: f64,
    state: Option<&[(u16, f64)]>,
) -> (Vec<f64>, f64) {
    let mut fd = vec![0.0f64; cat.goods.len()];
    // What households cannot place on their needs goes to the pool (`week::PopPlan::unplaced`).
    let mut invested = 0.0;
    let pop = (b.population as f64).max(1.0);
    for pi in 0..P {
        if a.people[pi] < 1.0 || a.consumption[pi] <= 0.0 {
            continue;
        }
        let plan = super::week::plan_pop_where(
            cat,
            base,
            1925,
            a.people[pi] as i64,
            fx(a.consumption[pi] * k),
            fx(b.in_kind * a.people[pi] / pop),
            super::migration::is_urban(pi),
            if super::migration::is_urban(pi) {
                Fixed::ZERO
            } else {
                gathered
            },
        );
        let mut placed = 0.0;
        for (g, q) in plan {
            fd[g as usize] += q.to_f64_lossy();
            placed += q.to_f64_lossy() * base_f[g as usize];
        }
        invested += (a.consumption[pi] * k - placed).max(0.0);
    }
    if let Some(g) = cat.grain {
        fd[g as usize] = (fd[g as usize] - b.in_kind * PEASANT_SURPLUS).max(0.0);
    }
    // What the street sells, the plants do not have to.
    if a.street > 0.0
        && let Some((g, _)) = street_work(cat, b, 0.0)
    {
        fd[g] = (fd[g] - a.street).max(0.0);
    }
    let services = public_services(cat, b, &mut fd);
    let services_value: f64 = services;
    for &(g, per_mille) in &cat.upkeep_basket {
        fd[g as usize] +=
            (a.pool * k + invested) * (per_mille as f64 / 1000.0) / base_f[g as usize];
    }
    // The first week's rule (`public::goods_budget`): revenue and the deficit the debt rule
    // allows, less payroll and public services; at least a share of the payroll.
    let borrowed = deficit * b.population as f64 * b.gdp_per_capita / 52.0;
    let goods = (a.payroll * k * super::public::GOODS_PER_PAYROLL.to_f64_lossy())
        .max((a.taxes - a.payroll) * k - services_value + borrowed);
    let households = fd.clone();
    match state {
        Some(state) => {
            for &(g, part) in state {
                if cat.goods[g as usize].available_from <= 1925 {
                    fd[g as usize] += goods * part / base_f[g as usize];
                }
            }
        }
        None => {
            for &(g, per_mille) in &cat.state_basket {
                if cat.goods[g as usize].available_from <= 1925 {
                    fd[g as usize] += goods * per_mille as f64 / 1000.0 / base_f[g as usize];
                }
            }
        }
    }
    if std::env::var_os("BF_SETUP_DEBUG").is_some() {
        for key in ["services", "finance"] {
            if let Some(g) = cat.good(key).map(usize::from) {
                eprintln!(
                    "spend market {} colony {} {key}: households+public+upkeep/wk {:.0}, state/wk {:.0}",
                    b.market,
                    b.colony,
                    households[g],
                    fd[g] - households[g],
                );
            }
        }
    }
    (fd, invested)
}

/// Research a block bought in a week of 1925, in lots: the firms' part on the economy outside
/// the farms, times how close to the frontier the block is (its income against the richest
/// in 1925, about the United States' $10,000 a head at 2011 prices: before the first month the
/// research state is not there to count technologies, `public::frontier`); the state's part
/// on its revenue (the goods it buys are two fifths of it).
/// `RESEARCH_OFF_FARM_1925` is design: total R&D was about 0.6 % of national income in the
/// United States of the late 1930s and a tenth of a percent in Britain (Bernal 1939,
/// `docs/research.pt-BR.md`), almost all of it industrial.
const RESEARCH_OFF_FARM_1925: f64 = 0.003;

fn research_1925(gdp_week: f64, agr: f64, gdp_per_capita: f64) -> f64 {
    let frontier = (gdp_per_capita / 10_000.0).clamp(0.05, 1.0);
    let state =
        gdp_week * STATE_GOODS_SHARE / 0.4 * super::public::STATE_RESEARCH_SHARE.to_f64_lossy();
    (gdp_week * (1.0 - agr) * RESEARCH_OFF_FARM_1925 * frontier + state) / 1000.0
}

/// Schools, hospitals and laboratories the state runs, added to `fd`: enrolment follows
/// literacy, hospital care income, research the economy outside the farms. Returns their value
/// at base prices.
fn public_services(cat: &Catalogue, b: &Block, fd: &mut [f64]) -> f64 {
    let mut value = 0.0;
    if let Some(g) = cat.research.filter(|_| !b.colony) {
        let q = research_1925(
            b.population as f64 * b.gdp_per_capita / 52.0,
            b.agr,
            b.gdp_per_capita,
        );
        fd[g as usize] += q;
        value += q * cat.goods[g as usize].base_price.to_f64_lossy();
    }
    for (key, per_person, cover) in [
        (
            "schooling",
            super::public::PUPILS_PER_PERSON,
            b.literacy.clamp(0.05, 0.95),
        ),
        (
            "hospital_care",
            super::public::CARE_PER_PERSON,
            (b.gdp_per_capita / 15_000.0).clamp(0.02, 0.5),
        ),
    ] {
        if let Some(g) = cat.good(key) {
            let q = b.population as f64 * per_person.to_f64_lossy() * cover / 52.0;
            fd[g as usize] += q;
            value += q * cat.goods[g as usize].base_price.to_f64_lossy();
        }
    }
    value
}

/// Share of the population the state employs, per mille (`monthly::STATE_SHARE`).
use super::monthly::STATE_SHARE;

/// (block, building, levels) a raw good is split into.
type Allocation = Vec<(usize, usize, f64)>;

/// Farms and mines, which keep their size; manufacturing and services give way if people lack.
fn is_raw(cat: &Catalogue, ki: usize) -> bool {
    cat.buildings[ki].farm.is_some() || cat.buildings[ki].resource.is_some()
}

/// A block's levels against its workforce.
#[derive(Clone, Copy)]
struct Fit {
    total_workers: i64,
    /// Those the block sets aside on the land.
    reserved: i64,
    need_raw: f64,
    need_other: f64,
    /// What is left of the levels that are neither farms nor mines.
    k_other: f64,
}

impl Fit {
    fn new(cat: &Catalogue, b: &Block, levels: &[f64], full_jobs: bool) -> Self {
        let total_workers: i64 = b.sizes.iter().map(|&s| workers(s)).sum();
        let reserved = (total_workers as f64 * b.agr * (1.0 - b.market_farming)) as i64;
        let room = (total_workers - reserved).max(0) as f64;
        let need_raw: f64 = levels
            .iter()
            .enumerate()
            .filter(|(ki, _)| is_raw(cat, *ki))
            .map(|(ki, n)| n * cat.buildings[ki].methods[0].workers as f64)
            .sum();
        let need_other: f64 = levels
            .iter()
            .enumerate()
            .filter(|(ki, _)| !is_raw(cat, *ki))
            .map(|(ki, n)| n * cat.buildings[ki].methods[0].workers as f64)
            .sum();
        let state = if full_jobs {
            total_workers as f64 * STATE_SHARE.iter().map(|s| s.1 as f64).sum::<f64>() / 1000.0
        } else {
            0.0
        };
        let left = (room * 0.95 - state - need_raw).max(0.0);
        let k_other = if need_other > left {
            left / need_other
        } else {
            1.0
        };
        Self {
            total_workers,
            reserved,
            need_raw,
            need_other,
            k_other,
        }
    }
}

/// FR1 (`Inputs::first_levels_by_remainder`): the levels of 1925, by building and block, of the
/// factories that [`by_remainder`] is about: those of a traded good, neither farm nor mine. `None`
/// for the others, which each block rounds on its own. `asked` has the levels of each block, by
/// building, in the order of `names` (tag, colony).
fn first_levels(
    cat: &Catalogue,
    names: &[(&str, bool)],
    asked: &[Vec<f64>],
) -> Vec<Option<Vec<i64>>> {
    (0..cat.buildings.len())
        .map(|ki| {
            let made = &cat.buildings[ki].methods[0].outputs;
            let traded =
                !made.is_empty() && made.iter().all(|(g, _)| cat.goods[*g as usize].tradable);
            if !traded || is_raw(cat, ki) || super::local::local_output(cat, ki).is_some() {
                return None;
            }
            by_remainder(names, |bi| asked[bi][ki])
        })
        .collect()
}

/// Where rounding block by block leaves less than half of the levels the world asks for, their
/// sum rounded and shared by largest remainder; a tie goes to the first tag, and to the metropole
/// before its colonies. The half has no source: it tells a good whose factories the rounding
/// loses from the rest, whose sum it keeps within a fifth or so.
fn by_remainder(names: &[(&str, bool)], asked: impl Fn(usize) -> f64) -> Option<Vec<i64>> {
    let mut order: Vec<usize> = (0..names.len()).collect();
    order.sort_by_key(|&bi| names[bi]);
    let share: Vec<f64> = order.iter().map(|&bi| asked(bi)).collect();
    let sum: f64 = share.iter().sum();
    let laid: f64 = share.iter().map(|n| n.round()).sum();
    if laid * 2.0 >= sum {
        return None;
    }
    let mut out = vec![0; names.len()];
    for (&bi, n) in order.iter().zip(split(sum.round() as i64, &share)) {
        out[bi] = n;
    }
    Some(out)
}

pub fn build(cat: &Catalogue, inp: &Inputs) -> Economy {
    let ng = cat.goods.len();
    let nb = cat.buildings.len();
    let country_index = |tag: &str| inp.countries.iter().position(|c| c.tag == tag);
    let land_of = |key: &str| {
        inp.land
            .and_then(|l| l.states.iter().find(|s| s.state == key))
    };
    let orchard_of = |key: &str| {
        inp.orchards
            .and_then(|o| o.states.iter().find(|s| s.0 == key))
            .map(|s| s.1)
    };
    let deposits_of = |key: &str| {
        inp.deposits
            .and_then(|d| d.states.iter().find(|s| s.state == key))
    };
    let pop_of = |key: &str| {
        inp.population
            .and_then(|p| p.states.iter().find(|s| s.state == key))
    };
    let base: Vec<Fixed> = cat.goods.iter().map(|g| g.base_price).collect();
    let base_f: Vec<f64> = base.iter().map(|p| p.to_f64_lossy()).collect();
    let mine_of = |res: usize| {
        cat.buildings
            .iter()
            .position(|b| b.resource == Some(res as u8))
    };
    let farm_of = |farm: usize| {
        cat.buildings
            .iter()
            .position(|b| b.farm == Some(farm as u8))
    };

    // 1. Regions in map order, with their deposits and land in levels.
    let mut regions: Vec<Region> = Vec::new();
    let mut keys: Vec<(String, f64)> = Vec::new();
    let mut region_of_state: std::collections::BTreeMap<u16, u32> =
        std::collections::BTreeMap::new();
    for s in &inp.map.states {
        let Some(ci) = country_index(&s.owner) else {
            continue;
        };
        let mut deposits = Vec::new();
        for dep in deposits_of(&s.key).map_or(&[][..], |d| &d.deposits[..]) {
            let Some(res) = RESOURCES.iter().position(|r| *r == dep.resource) else {
                continue;
            };
            let Some(kind) = mine_of(res) else { continue };
            let per_level = best_yearly_output(cat, kind);
            let ceiling = if per_level > 0.0 {
                (f64::from(dep.potential) * deposit_factor(&dep.resource) / per_level).ceil() as i64
            } else {
                0
            };
            deposits.push((res as u8, dep.discovered, ceiling.max(1)));
        }
        let mut land = Vec::new();
        let mut frontier = Vec::new();
        let mut wild_km2 = [0i64; 2];
        if let Some(l) = land_of(&s.key) {
            wild_km2 = [l.pasture_km2 as i64, l.forest_km2 as i64];
            for (farm, suit) in &with_orchard(&l.farms, orchard_of(&s.key)) {
                let Some(fi) = FARMS.iter().position(|f| f == farm) else {
                    continue;
                };
                let ceiling = match farm.as_str() {
                    "fishery" => {
                        if l.coast {
                            (40.0 * f64::from(*suit)).ceil()
                        } else {
                            0.0
                        }
                    }
                    "livestock_ranch" => {
                        f64::from(l.pasture_km2) * f64::from(*suit) / land_per_level(farm)
                    }
                    "forestry" => f64::from(l.forest_km2) * f64::from(*suit) / land_per_level(farm),
                    _ => f64::from(l.cropland_km2) * f64::from(*suit) / land_per_level(farm),
                } as i64;
                if ceiling > 0 {
                    land.push((fi as u8, ceiling));
                }
                // Pasture and forest suited to the crop can be cleared for it.
                if crate::resources::on_cropland(farm) {
                    let wild = f64::from(l.pasture_km2) + f64::from(l.forest_km2);
                    let more = (wild * f64::from(*suit) / land_per_level(farm)) as i64;
                    if more > 0 {
                        frontier.push((fi as u8, more));
                    }
                }
            }
        }
        regions.push(Region {
            market: ci as u16,
            colony: s.colony,
            pops: empty_pops(),
            plants: Vec::new(),
            literacy: Fixed::ZERO,
            deposits,
            land,
            frontier,
            wild_km2,
            cleared_km2: [0; 2],
            pioneer_km2: Fixed::ZERO,
            subsistence: Fixed::ZERO,
            tfp: Fixed::ONE,
            tfp_start: Fixed::ONE,
            farm_tfp: Fixed::ZERO,
            farm_land: Fixed::ZERO,
            trade_tfp: [Fixed::ZERO; 2],
            state: s.id,
            neighbours: Vec::new(),
            local: Vec::new(),
        });
        keys.push((s.key.clone(), f64::from(s.area_km2)));
        region_of_state.insert(s.id, regions.len() as u32 - 1);
    }
    // Land borders within one market: what a railway or a power line can cross.
    for s in &inp.map.states {
        let Some(&ri) = region_of_state.get(&s.id) else {
            continue;
        };
        let market = regions[ri as usize].market;
        let list: Vec<u32> = s
            .neighbours
            .iter()
            .filter_map(|n| region_of_state.get(n).copied())
            .filter(|&n| regions[n as usize].market == market)
            .collect();
        regions[ri as usize].neighbours = list;
    }

    // Staple food per 1,000 people per week, in tonnes.
    let staple = cat
        .needs
        .iter()
        .find(|n| n.key == "staple_food")
        .map_or(0.0, |n| n.per_capita.to_f64_lossy() / 1000.0);

    // The rural households' fuel gathered in 1925, by country (`econ::biomass`).
    let gathered_of = |ci: usize| {
        inp.biomass
            .and_then(|b| b.rural_1925.get(ci).copied())
            .unwrap_or(Fixed::ZERO)
    };
    // 2. Blocks: population, labour structure, final demand, capacity.
    let mut blocks: Vec<Block> = Vec::new();
    for (ci, def) in inp.countries.iter().enumerate() {
        let gathered = gathered_of(ci);
        for colony in [false, true] {
            let idx: Vec<usize> = (0..regions.len())
                .filter(|&i| regions[i].market as usize == ci && regions[i].colony == colony)
                .collect();
            if idx.is_empty() {
                continue;
            }
            let (population, gdppc, lit, urb) = if colony {
                match &def.colonies {
                    Some(c) => (
                        c.population,
                        f64::from(c.gdp_per_capita),
                        c.literacy.unwrap_or(0.1),
                        c.urbanization.unwrap_or(0.1),
                    ),
                    None => continue,
                }
            } else {
                (
                    def.population,
                    f64::from(def.gdp_per_capita),
                    def.literacy.unwrap_or(0.3),
                    def.urbanization.unwrap_or(0.2),
                )
            };
            let has_census = idx.iter().all(|&i| pop_of(&keys[i].0).is_some());
            let sizes: Vec<i64> = if has_census {
                idx.iter()
                    .map(|&i| pop_of(&keys[i].0).map_or(0, |p| p.population as i64))
                    .collect()
            } else {
                let w: Vec<f64> = idx
                    .iter()
                    .map(|&i| {
                        land_of(&keys[i].0).map_or(0.0, |l| f64::from(l.cropland_km2))
                            + keys[i].1 * 0.02
                            + 1.0
                    })
                    .collect();
                split(population as i64, &w)
            };
            let urban: Vec<f64> = idx
                .iter()
                .map(|&i| pop_of(&keys[i].0).map_or(f64::from(urb), |p| f64::from(p.urban)))
                .collect();
            let workforce = inp.population.and_then(|p| {
                p.workforce
                    .iter()
                    .find(|w| w.country == def.tag && w.colonies == colony)
            });
            let agr = workforce.map_or_else(
                || (0.85 - gdppc / 12_000.0).clamp(0.08, 0.85),
                |w| f64::from(w.agriculture),
            );
            // GT2: whoever works the land has a farm; nobody is set aside by income.
            let market_farming = if inp.farm_by_land {
                1.0
            } else {
                (gdppc / 6_000.0).clamp(0.2, 0.9)
            };

            let gdp_week = population as f64 * gdppc / 52.0;
            let mut final_demand = vec![0.0f64; ng];
            let in_kind = staple * population as f64 / 1000.0 * agr * (1.0 - market_farming);
            // Households in five income fifths: the poor buy staples, the rich the rest. Each
            // fifth splits into town and country by the census share, for rent and shelter.
            let town = f64::from(urb).clamp(0.0, 1.0);
            for share in CONSUMPTION_BY_FIFTH {
                for (urban, part) in [(true, town), (false, 1.0 - town)] {
                    let plan = super::week::plan_pop_where(
                        cat,
                        &base,
                        1925,
                        (population as f64 / 5.0 * part) as i64,
                        fx(gdp_week * 0.70 * share * part),
                        fx(in_kind / 5.0 * part),
                        urban,
                        if urban { Fixed::ZERO } else { gathered },
                    );
                    for (g, q) in plan {
                        final_demand[g as usize] += q.to_f64_lossy();
                    }
                }
            }
            // The state buys goods with 40% of its tax take; the rest pays its servants.
            match state_shares(inp.state_split, ci) {
                Some(state) => {
                    for &(g, part) in state {
                        if cat.goods[g as usize].available_from <= 1925 {
                            final_demand[g as usize] +=
                                gdp_week * STATE_GOODS_SHARE * part / base_f[g as usize];
                        }
                    }
                }
                None => {
                    for &(g, per_mille) in &cat.state_basket {
                        if cat.goods[g as usize].available_from <= 1925 {
                            final_demand[g as usize] +=
                                gdp_week * STATE_GOODS_SHARE * per_mille as f64
                                    / 1000.0
                                    / base_f[g as usize];
                        }
                    }
                }
            }
            // Schools and hospitals: enrolment follows literacy, hospital care income.
            for (key, per_person, cover) in [
                (
                    "schooling",
                    super::public::PUPILS_PER_PERSON,
                    f64::from(lit).clamp(0.05, 0.95),
                ),
                (
                    "hospital_care",
                    super::public::CARE_PER_PERSON,
                    (gdppc / 15_000.0).clamp(0.02, 0.5),
                ),
            ] {
                if let Some(g) = cat.good(key) {
                    final_demand[g as usize] +=
                        population as f64 * per_person.to_f64_lossy() * cover / 52.0;
                }
            }
            if let Some(g) = cat.research.filter(|_| !colony) {
                final_demand[g as usize] += research_1925(gdp_week, agr, gdppc);
            }
            for &(g, per_mille) in &cat.upkeep_basket {
                final_demand[g as usize] +=
                    gdp_week * INVESTMENT_SHARE * (per_mille as f64 / 1000.0) / base_f[g as usize];
            }
            let mut capacity = vec![0.0f64; nb];
            let mut mines_1925 = vec![0.0f64; nb];
            for &ri in &idx {
                for (farm, ceiling) in &regions[ri].land {
                    if let Some(ki) = farm_of(*farm as usize) {
                        capacity[ki] += *ceiling as f64;
                    }
                }
                for (res, discovered, ceiling) in &regions[ri].deposits {
                    if *discovered <= 1925
                        && let Some(ki) = mine_of(*res as usize)
                    {
                        // Ceilings count levels of the best method; 1925 mines use the first.
                        let first = cat.buildings[ki].methods[0]
                            .outputs
                            .first()
                            .map_or(0, |(g, _)| *g as usize);
                        let ratio =
                            best_yearly_output(cat, ki) / yearly_output(cat, ki, first).max(1.0);
                        capacity[ki] += *ceiling as f64 * ratio;
                    }
                }
                for dep in deposits_of(&keys[ri].0).map_or(&[][..], |d| &d.deposits[..]) {
                    if dep.discovered > 1925 || dep.output_1925 <= 0.0 {
                        continue;
                    }
                    let Some(res) = RESOURCES.iter().position(|x| *x == dep.resource) else {
                        continue;
                    };
                    let Some(ki) = mine_of(res) else { continue };
                    let first = cat.buildings[ki].methods[0]
                        .outputs
                        .first()
                        .map_or(0, |(g, _)| *g as usize);
                    let per_level = yearly_output(cat, ki, first).max(1.0);
                    mines_1925[ki] +=
                        f64::from(dep.output_1925) * deposit_factor(&dep.resource) / per_level;
                    let _ = gdppc;
                }
            }
            for ki in 0..nb {
                capacity[ki] = capacity[ki].max(mines_1925[ki]);
            }
            // The catalogue's methods make about $6,000 a worker. The GDP not grown by peasants
            // for themselves is made by the market's workers: that sets the gap.
            let grain_price = cat.good("grain").map_or(700.0, |g| base_f[g as usize]);
            let subsistence = staple / 1000.0 * 52.0 * agr * (1.0 - market_farming) * grain_price;
            let market_workers = WORKER_SHARE.to_f64_lossy() * (1.0 - agr * (1.0 - market_farming));
            let tfp = ((gdppc - subsistence).max(gdppc * 0.3) / (market_workers * 6_000.0))
                .clamp(0.35, 8.0);
            let total_workers = sizes.iter().map(|&s| workers(s)).sum::<i64>() as f64;
            let jobless = agr * (1.0 - market_farming);
            // The state's servants, soldiers and clergy are not on the plants' payrolls, and no
            // state fills more than `TOWN_ROOM` of its people with plant workers.
            let state_workers =
                total_workers * STATE_SHARE.iter().map(|s| s.1 as f64).sum::<f64>() / 1000.0;
            // The census share is of the people at work, subsistence farmers included.
            let occupied = 1.0 - (1.0 - WORKER_ROOM) * (1.0 - jobless);
            let farm_target = total_workers * (agr * occupied - jobless).max(agr * 0.02);
            let trades_target = workforce.filter(|_| inp.trades_by_census).map(|w| {
                [w.industry, w.services]
                    .map(|share| total_workers * occupied * f64::from(share).max(0.001))
            });
            blocks.push(Block {
                colony,
                market_workers: if inp.full_jobs {
                    total_workers * (1.0 - jobless) * WORKER_ROOM - state_workers
                } else {
                    (total_workers * (1.0 - jobless) * WORKER_ROOM)
                        .min(total_workers * TOWN_ROOM - state_workers)
                },
                farm: 1.0,
                trades: [1.0; 2],
                trades_target,
                trades_moved: 1.0,
                state_workers,
                farm_cap: if inp.farm_seed {
                    farm_target * FARM_HEADROOM
                } else {
                    total_workers * agr * market_farming
                },
                farm_target,
                // As `week::subsistence_food` grows it: nine tenths of a full ration.
                in_kind: staple * population as f64 / 1000.0 * jobless * 0.9,
                target: gdp_week,
                grain_price,
                invested: 0.0,
                tfp,
                market: ci,
                regions: idx,
                sizes,
                urban,
                population,
                gdp_per_capita: gdppc,
                literacy: f64::from(lit),
                agr,
                market_farming,
                final_demand,
                capacity,
                mines_1925,
            });
        }
    }

    // 3. Who makes each good: raw goods (farms, mines) world-wide by capacity; the rest locally,
    //    by the first plant whose first method has it as its main output.
    let raw_producers: Vec<Vec<usize>> = (0..ng)
        .map(|g| {
            cat.buildings
                .iter()
                .enumerate()
                .filter(|(_, b)| {
                    (b.farm.is_some() || b.resource.is_some())
                        && b.methods[0].outputs.iter().any(|(o, _)| *o as usize == g)
                })
                .map(|(k, _)| k)
                .collect()
        })
        .collect();
    let local_producer: Vec<Option<usize>> = (0..ng)
        .map(|g| {
            if !raw_producers[g].is_empty() {
                return None;
            }
            cat.buildings.iter().position(|b| {
                b.farm.is_none()
                    && b.resource.is_none()
                    && b.methods[0]
                        .outputs
                        .first()
                        .is_some_and(|(o, _)| *o as usize == g)
            })
        })
        .collect();

    // 4. World input-output balance, then the blocks' own accounts: what the simulation's
    //    rules pay out of the plants' value added is what the block spends, and its
    //    productivity is what makes its workers produce the scenario's GDP.
    // Railways by their lines (`Switches::rail_by_line`).
    let rail_plan = inp.rail.and_then(|r| {
        let good = cat.good("transportation")? as usize;
        Some(RailPlan {
            good,
            rail: local_producer[good]?,
            trad: cat.building("traditional_transport")?,
            traffic: &r.traffic,
        })
    });
    let rail = rail_plan.as_ref();
    let mut lv = solve_levels(cat, &blocks, &raw_producers, &local_producer, rail);
    let mut accounts: Vec<Accounts> = Vec::new();
    let rounds = if inp.farm_seed || inp.trades_by_census {
        FARM_ROUNDS
    } else {
        ROUNDS
    };
    for round in 0..rounds {
        accounts = blocks
            .iter()
            .enumerate()
            .map(|(bi, b)| block_accounts(cat, b, &lv[bi]))
            .collect();
        if round + 1 == rounds {
            break;
        }
        if let Some(o) = inp.opening {
            for a in &mut accounts {
                o.spend_savings(&mut a.consumption, &a.disposable);
            }
        }
        let deficit = if inp.state_deficit {
            start_deficit_share()
        } else {
            0.0
        };
        for ((b, a), levels) in blocks.iter_mut().zip(&accounts).zip(&lv) {
            if inp.farm_seed {
                let used: f64 = (0..nb)
                    .filter(|&ki| cat.buildings[ki].farm.is_some())
                    .map(|ki| levels[ki] * cat.buildings[ki].methods[0].workers as f64)
                    .sum();
                if used > 0.0 && b.farm_target > 0.0 {
                    let floor = if inp.farm_by_land { 0.02 } else { 0.1 };
                    b.farm = (b.farm * (used / b.farm_target).powf(FARM_STEP)).clamp(floor, 3.0);
                }
            }
            b.step_trades(cat, levels);
            // Workers the plants need against the market workers the block has: the same
            // value added from fewer or more hands is a higher or lower productivity.
            let room = b.market_workers;
            if a.workers > 0.0 && room > 0.0 {
                b.tfp = (b.tfp * a.workers / room).clamp(0.2, 12.0);
            }
            b.hold_trades(inp.farm_seed);
            (b.final_demand, b.invested) = spending(
                cat,
                &base,
                &base_f,
                b,
                a,
                b.scale(a),
                gathered_of(b.market),
                deficit,
                state_shares(inp.state_split, b.market),
            );
            if let Some(o) = inp.opening {
                let into = a.pool * b.scale(a) + b.invested;
                let gdp = b.target * 52.0;
                o.demand(
                    cat,
                    &base_f,
                    &mut b.final_demand,
                    b.market,
                    into,
                    gdp,
                    levels,
                );
            }
        }
        lv = solve_levels(cat, &blocks, &raw_producers, &local_producer, rail);
    }

    if std::env::var_os("BF_SETUP_DEBUG").is_some() {
        let mut demand: Vec<f64> = vec![0.0; ng];
        for (bi, b) in blocks.iter().enumerate() {
            for g in 0..ng {
                demand[g] += b.final_demand[g];
            }
            for (ki, n) in lv[bi].iter().enumerate() {
                for (g, q) in &cat.buildings[ki].methods[0].inputs {
                    demand[*g as usize] += n * q.to_f64_lossy() * b.tfp_of(cat, ki);
                }
            }
        }
        for key in [
            "natural_rubber",
            "cotton",
            "iron_ore",
            "coal",
            "steel",
            "lead_zinc_ore",
            "grain",
        ] {
            let Some(g) = cat.good(key) else { continue };
            let g = g as usize;
            let mut supply = 0.0;
            let mut cap = 0.0;
            for (bi, b) in blocks.iter().enumerate() {
                for (ki, n) in lv[bi].iter().enumerate() {
                    let per = yearly_output(cat, ki, g) / 52.0 * b.tfp_of(cat, ki);
                    supply += n * per;
                    cap += b.capacity[ki] * yearly_output(cat, ki, g) / 52.0;
                }
            }
            eprintln!(
                "solve {key}: demand/wk {:.0}, planned supply/wk {:.0}, capacity/wk {:.0}",
                demand[g], supply, cap
            );
        }
    }

    // 5. Fit each block into its workforce and lay the plants and people on its regions.
    let housing_kind = cat.building("urban_housing");
    let fits: Vec<Fit> = blocks
        .iter()
        .zip(&lv)
        .map(|(b, levels)| Fit::new(cat, b, levels, inp.full_jobs))
        .collect();
    let first = if inp.first_levels_by_remainder {
        let names: Vec<(&str, bool)> = blocks
            .iter()
            .map(|b| (inp.countries[b.market].tag.as_str(), b.colony))
            .collect();
        let asked: Vec<Vec<f64>> = lv
            .iter()
            .zip(&fits)
            .map(|(levels, fit)| levels.iter().map(|n| n * fit.k_other).collect())
            .collect();
        first_levels(cat, &names, &asked)
    } else {
        vec![None; nb]
    };
    for (bi, b) in blocks.iter().enumerate() {
        let Fit {
            total_workers,
            reserved,
            need_raw,
            need_other,
            k_other,
        } = fits[bi];
        let is_raw = |ki: usize| is_raw(cat, ki);
        if std::env::var_os("BF_SETUP_DEBUG").is_some() {
            eprintln!(
                "block {} colony {}: workers {:.1} M, reserved {:.1} M, raw need {:.1} M, other need {:.1} M, k_other {:.2}, tfp {:.2}, farm {:.3}, industry {:.3}, services {:.3}, moved {:.3}",
                inp.countries[b.market].tag,
                regions[b.regions[0]].colony,
                total_workers as f64 / 1e6,
                reserved as f64 / 1e6,
                need_raw / 1e6,
                need_other / 1e6,
                k_other,
                b.tfp,
                b.farm,
                b.trades[0],
                b.trades[1],
                b.trades_moved
            );
            // The block's demand for the goods made only at home (final, and its plants'
            // inputs) against what its plants make, before and after `k_other`.
            for key in [
                "services",
                "finance",
                "construction",
                "telecommunications",
                "timber",
            ] {
                let Some(g) = cat.good(key) else { continue };
                let g = g as usize;
                let mut inputs = 0.0;
                let (mut planned, mut placed) = (0.0, 0.0);
                for (ki, n) in lv[bi].iter().enumerate() {
                    for (gi, q) in &cat.buildings[ki].methods[0].inputs {
                        if *gi as usize == g {
                            inputs += n * q.to_f64_lossy() * b.tfp_of(cat, ki);
                        }
                    }
                    let made = n * yearly_output(cat, ki, g) / 52.0 * b.tfp_of(cat, ki);
                    planned += made;
                    placed += made * if is_raw(ki) { 1.0 } else { k_other };
                }
                let demand = b.final_demand[g] + inputs;
                eprintln!(
                    "block-good {} market {} colony {} {key}: demand/wk {demand:.0}, planned/wk {planned:.0}, after k_other/wk {placed:.0}, final/wk {:.0}, inputs/wk {inputs:.0}",
                    inp.countries[b.market].tag,
                    b.market,
                    regions[b.regions[0]].colony,
                    b.final_demand[g],
                );
            }
        }
        let urban_weight: Vec<f64> = b
            .sizes
            .iter()
            .zip(&b.urban)
            .map(|(s, u)| *s as f64 * u.max(0.02))
            .collect();
        // Transport and power go last, where the plants and people placed before them need
        // them: a railway is laid to the mine, not to the capital.
        // Farms and mines first, on their land; then the rest of the plants, in the towns but
        // only as far as each state has people for them; transport and power last.
        let local = |ki: usize| super::local::local_output(cat, ki).is_some();
        let order: Vec<usize> = (0..nb)
            .filter(|&ki| is_raw(ki) && !local(ki))
            .chain((0..nb).filter(|&ki| !is_raw(ki) && !local(ki)))
            .chain((0..nb).filter(|&ki| local(ki)))
            .collect();
        let people: i64 = b.sizes.iter().sum::<i64>().max(1);
        // GT2: each state's farms by the hands of its countryside, on the crops its land grows.
        let on_land = inp
            .farm_by_land
            .then(|| farms_by_hands(cat, b, &regions, &lv[bi]));
        let mut town: Option<Vec<f64>> = None;
        let mut electrified = false;
        for ki in order {
            // Before transport and power are laid: the share of the plants that ran on
            // electricity in 1925, as far as the country made it (`industry.ron`).
            if local(ki) && !electrified {
                electrified = true;
                let colony = regions[b.regions[0]].colony;
                let target = electricity_1925(inp, cat, &inp.countries[b.market].tag, b, colony);
                electrify(cat, b, &mut regions, target);
            }
            if !is_raw(ki) && !local(ki) && town.is_none() {
                let need: f64 = (0..nb)
                    .filter(|&k| !is_raw(k) && !local(k))
                    .map(|k| lv[bi][k] * k_other * cat.buildings[k].methods[0].workers as f64)
                    .sum::<f64>()
                    / WORKER_SHARE.to_f64_lossy();
                let room: Vec<f64> = b
                    .regions
                    .iter()
                    .zip(&b.sizes)
                    .map(|(&ri, &size)| {
                        let raw: i64 = regions[ri]
                            .plants
                            .iter()
                            .map(|p| cat.buildings[p.kind as usize].methods[0].workers * p.levels)
                            .sum();
                        (size as f64 * TOWN_ROOM - raw as f64 / WORKER_SHARE.to_f64_lossy())
                            .max(0.0)
                    })
                    .collect();
                town = Some(fill_by_weight(need, &urban_weight, &room));
            }
            let n = &lv[bi][ki];
            let k = if is_raw(ki) { 1.0 } else { k_other };
            let levels = first[ki]
                .as_ref()
                .map_or((n * k).round() as i64, |of| of[bi]);
            let bd = &cat.buildings[ki];
            let local_good = super::local::local_output(cat, ki).map(|li| cat.local[li] as usize);
            if levels <= 0 && (local_good.is_none() || n * k <= 0.0) {
                continue;
            }
            let w: Vec<f64> = b
                .regions
                .iter()
                .zip(&b.sizes)
                .zip(&urban_weight)
                .enumerate()
                .map(|(pos, ((&ri, &size), w))| {
                    if let Some(g) = local_good {
                        // Demand here: the plants' inputs and a share of the people's and
                        // the state's purchases by population.
                        let plants: f64 = regions[ri]
                            .plants
                            .iter()
                            .map(|p| {
                                cat.buildings[p.kind as usize].methods[p.method as usize]
                                    .inputs
                                    .iter()
                                    .filter(|(gi, _)| *gi as usize == g)
                                    .map(|(_, q)| q.to_f64_lossy())
                                    .sum::<f64>()
                                    * p.levels as f64
                                    * b.tfp_of(cat, p.kind as usize)
                            })
                            .sum();
                        let coast_ok =
                            bd.key != "port" || land_of(&keys[ri].0).is_some_and(|l| l.coast);
                        if coast_ok {
                            plants + b.final_demand[g] * size as f64 / people as f64
                        } else {
                            0.0
                        }
                    } else if let (Some(rows), Some(_)) = (&on_land, bd.farm) {
                        rows[pos][ki]
                    } else if let Some(farm) = bd.farm {
                        regions[ri]
                            .land
                            .iter()
                            .filter(|l| l.0 == farm)
                            .map(|l| l.1 as f64)
                            .sum()
                    } else if let Some(res) = bd.resource {
                        regions[ri]
                            .deposits
                            .iter()
                            .filter(|d| d.0 == res && d.1 <= 1925)
                            .map(|d| d.2 as f64)
                            .sum()
                    } else if bd.key == "port" && !land_of(&keys[ri].0).is_some_and(|l| l.coast) {
                        0.0
                    } else {
                        town.as_ref().map_or(*w, |t| t[pos])
                    }
                })
                .collect();
            // Farms and mines go to their land as far as the state has people to work them;
            // the land of an empty state waits for settlers.
            let w = if is_raw(ki) && !local(ki) {
                let per_level = bd.methods[0].workers.max(1) as f64;
                let room: Vec<f64> = b
                    .regions
                    .iter()
                    .zip(&b.sizes)
                    .zip(&w)
                    .map(|((&ri, &size), land)| {
                        let used: i64 = regions[ri]
                            .plants
                            .iter()
                            .map(|p| cat.buildings[p.kind as usize].methods[0].workers * p.levels)
                            .sum();
                        let hands =
                            size as f64 * TOWN_ROOM * WORKER_SHARE.to_f64_lossy() - used as f64;
                        let hands = (hands / per_level).max(0.0);
                        if on_land.is_some() && bd.farm.is_some() {
                            // The land follows the hands ([`share_land`]).
                            if *land > 0.0 { hands } else { 0.0 }
                        } else {
                            land.min(hands)
                        }
                    })
                    .collect();
                let placed = fill_by_weight(n * k, &w, &room);
                if placed.iter().sum::<f64>() > 0.0 {
                    placed
                } else {
                    w
                }
            } else {
                w
            };
            // Transport and power are rounded up state by state: rounded for the whole block,
            // most states with a little demand got no power plant at all and waited for a
            // neighbour's surplus.
            // Railways by their lines: the railway is laid as the balance sized it, and the
            // traditional transport takes what each state's demand leaves to it.
            let w: Vec<f64> = match rail {
                Some(rp) if ki == rp.trad => {
                    let per_rail =
                        yearly_output(cat, rp.rail, rp.good) / 52.0 * b.tfp_of(cat, rp.rail);
                    w.iter()
                        .zip(&b.regions)
                        .map(|(x, &ri)| {
                            let laid = regions[ri]
                                .plants
                                .iter()
                                .filter(|p| p.kind as usize == rp.rail)
                                .map(|p| p.levels as f64)
                                .sum::<f64>();
                            (x - laid * per_rail).max(0.0)
                        })
                        .collect()
                }
                _ => w,
            };
            let only_balance = rail.is_some_and(|rp| ki == rp.rail);
            let placed = if let Some(g) = local_good {
                let total: f64 = w.iter().sum();
                // As many levels as the demand laid so far asks for: the plants moved to
                // electric methods use more power than the balance planned for.
                let per_level = yearly_output(cat, ki, g) / 52.0 * b.tfp_of(cat, ki);
                let wanted = if per_level > 0.0 && !only_balance {
                    (n * k).max(total / per_level)
                } else {
                    n * k
                };
                w.iter()
                    .map(|x| {
                        if total > 0.0 {
                            (wanted * x / total - 1e-6).ceil().max(0.0) as i64
                        } else {
                            0
                        }
                    })
                    .collect()
            } else {
                split(levels, &w)
            };
            for (&ri, n) in b.regions.iter().zip(placed) {
                if n > 0 {
                    let p: &mut Plant = regions[ri].plant_mut(ki as u16);
                    p.levels += n;
                }
            }
        }
        // The only country whose share of 1925 was read in a source (TR1).
        let mut tractors = (inp.us_tractors
            && !regions[b.regions[0]].colony
            && inp.countries[b.market].tag == "USA")
            .then(super::tractor::Tractors1925::default);
        for (pos, &ri) in b.regions.iter().enumerate() {
            let r = &mut regions[ri];
            let size = b.sizes[pos];
            r.literacy = fx(b.literacy);
            r.tfp = fx(b.tfp);
            r.tfp_start = r.tfp;
            if inp.farm_seed {
                r.farm_tfp = fx(b.farm);
            }
            if inp.trades_by_census {
                r.trade_tfp = b.trades.map(fx);
            }
            let cropland = land_of(&keys[ri].0).map_or(0.0, |l| f64::from(l.cropland_km2));
            let per_head_ha = if size > 0 {
                cropland * 100.0 / size as f64
            } else {
                0.0
            };
            r.subsistence = fx(staple * (per_head_ha / 0.3).clamp(0.4, 1.0) * 0.9);
            let mut jobs = [0i64; P];
            for p in &r.plants {
                for (pi, n) in &cat.buildings[p.kind as usize].methods[p.method as usize].jobs {
                    jobs[*pi as usize] += *n * p.levels;
                }
            }
            let mut people: Vec<i64> = jobs
                .iter()
                .map(|w| (Fixed::from_int(*w) / WORKER_SHARE).to_int_floor())
                .collect();
            let used: i64 = people.iter().sum();
            let roof = if inp.full_jobs { 970 } else { 900 };
            if used > size * roof / 1000 && used > 0 {
                // More jobs than people here: thin every plant to fit.
                let k = Fixed::from_ratio(size * roof / 1000, used);
                for p in &mut r.plants {
                    p.levels = (Fixed::from_int(p.levels) * k).to_int_floor();
                }
                r.plants.retain(|p| p.levels > 0);
                jobs = [0; P];
                for p in &r.plants {
                    for (pi, n) in &cat.buildings[p.kind as usize].methods[p.method as usize].jobs {
                        jobs[*pi as usize] += *n * p.levels;
                    }
                }
                people = jobs
                    .iter()
                    .map(|w| (Fixed::from_int(*w) / WORKER_SHARE).to_int_floor())
                    .collect();
            }
            if let Some(tractors) = &mut tractors {
                tractors.place(cat, r);
                jobs = [0; P];
                for p in &r.plants {
                    for (pi, n) in &cat.buildings[p.kind as usize].methods[p.method as usize].jobs {
                        jobs[*pi as usize] += *n * p.levels;
                    }
                }
                people = jobs
                    .iter()
                    .map(|w| (Fixed::from_int(*w) / WORKER_SHARE).to_int_floor())
                    .collect();
            }
            for (pi, share) in STATE_SHARE {
                people[pi] += size * share / 1000;
            }
            let used: i64 = people.iter().sum();
            let left = (size - used).max(0);
            let town = (left as f64 * (1.0 - b.left_on_land())) as i64;
            people[prof::PEASANT] += left - town;
            people[prof::LABORER] += town;
            let a = &accounts[bi];
            let k = b.scale(a);
            for (pi, pop) in r.pops.iter_mut().enumerate() {
                pop.size = people[pi];
                pop.employed = workers(people[pi]).min(jobs[pi]);
                pop.satisfaction = [milli(800); 4];
                // What the block's accounts pay each person of the profession, after tax.
                let income = if a.people[pi] >= 1.0 {
                    a.disposable[pi] * k * pop.size as f64 / a.people[pi]
                } else {
                    0.0
                };
                pop.income = fx(income);
                pop.savings = fx(income * START_SAVINGS_WEEKS);
            }
            if inp.farm_by_land {
                share_land(cat, r, cropland);
            }
            // City housing for every town dweller (by profession), whatever the census said.
            if let Some(hk) = housing_kind {
                let per = super::migration::housing_per_level(cat, r, hk);
                if per > Fixed::ZERO {
                    let urban = Fixed::from_int(super::migration::urban_population(r));
                    let levels = (urban / per).to_int_floor() + 1;
                    r.plant_mut(hk as u16).levels = levels;
                }
            }
            for p in &mut r.plants {
                p.staffing = Fixed::ONE;
            }
        }
    }

    // 6. Markets and the money people start with.
    let mut markets = Vec::new();
    for ci in 0..inp.countries.len() {
        let target_gdp: f64 = blocks
            .iter()
            .filter(|b| b.market == ci)
            .map(|b| b.population as f64 * b.gdp_per_capita)
            .sum();
        // The pool starts where its upkeep spends what flows in, the treasury at its reserve:
        // both at the block accounts' rates, so the first week spends what the plants pay.
        let (mut inflow, mut taxes, mut payroll, mut services) = (0.0, 0.0, 0.0, 0.0);
        let mut scratch = vec![0.0; ng];
        for (b, a) in blocks.iter().zip(&accounts).filter(|(b, _)| b.market == ci) {
            let k = b.scale(a);
            inflow += a.pool * k + b.invested;
            taxes += a.taxes * k;
            payroll += a.payroll * k;
            services += public_services(cat, b, &mut scratch);
        }
        let revenue = fx(taxes);
        markets.push(Market {
            price: base.clone(),
            supply: vec![Fixed::ZERO; ng],
            demand: vec![Fixed::ZERO; ng],
            buy_ratio: vec![Fixed::ONE; ng],
            sell_ratio: vec![Fixed::ONE; ng],
            net_import: vec![Fixed::ZERO; ng],
            // A pool that spends its weekly upkeep share at the rate investment flows in.
            pool: fx(inflow.max(0.0) / super::week::UPKEEP_SHARE.to_f64_lossy()),
            treasury: revenue * super::public::RESERVE_WEEKS,
            tfp: Fixed::ONE,
            construction: vec![Fixed::ZERO; ng],
            gdp_running: Fixed::ZERO,
            gdp_last_year: fx(target_gdp),
            tech_tfp: Vec::new(),
            gov_workers: 0,
            queue: Vec::new(),
            laws: Default::default(),
            money: super::money::Money::start(fx(target_gdp)),
            levers: Default::default(),
            uncollected: None,
            admin_efficiency: None,
            admin_computers: None,
            propaganda_spent: None,
            issue_last: None,
            confidence: None,
            budget: super::state::Budget {
                revenue_avg: revenue,
                payroll: fx(payroll),
                services: fx(services),
                ..Default::default()
            },
        });
    }
    let mut econ = Economy {
        regions,
        markets,
        world_price: base,
        history: Vec::new(),
        ledger: Default::default(),
        trade: Default::default(),
    };
    if let Some(o) = inp.opening {
        let blocks = blocks
            .iter()
            .zip(&accounts)
            .zip(&lv)
            .map(|((b, a), levels)| {
                let into = a.pool * b.scale(a) + b.invested;
                (b.market, into, b.target * 52.0, levels.as_slice())
            });
        o.open(cat, &base_f, &mut econ, blocks);
    }
    econ
}

/// Electricity a block's plants used in 1925, a week: what its country generated
/// (`industry.ron`, colonies included in the owner's figure, so all of it goes to the
/// metropole) less what its households and state buy.
fn electricity_1925(inp: &Inputs, cat: &Catalogue, tag: &str, b: &Block, colony: bool) -> f64 {
    let Some(g) = cat.good("electricity") else {
        return 0.0;
    };
    if colony {
        return 0.0;
    }
    let made = inp
        .industry
        .and_then(|f| f.countries.iter().find(|c| c.country == tag))
        .and_then(|c| c.output.iter().find(|(k, _)| k == "electricity"))
        .map_or(0.0, |(_, v)| f64::from(*v) * 1000.0 / 52.0);
    (made - b.final_demand[g as usize]).max(0.0)
}

/// Moves plants of a block to the electric method their building had in 1925, the most urban
/// states first, until the plants use `target` of electricity a week. A plant keeps its output:
/// it runs as many levels of the new method as make what the old ones made.
fn electrify(cat: &Catalogue, b: &Block, regions: &mut [Region], target: f64) {
    let Some(g) = cat.good("electricity") else {
        return;
    };
    let uses = |m: &super::catalogue::Method| -> f64 {
        m.inputs
            .iter()
            .filter(|(gi, _)| *gi == g)
            .map(|(_, q)| q.to_f64_lossy())
            .sum()
    };
    let mut used: f64 = b
        .regions
        .iter()
        .flat_map(|&ri| regions[ri].plants.iter())
        .map(|p| {
            uses(&cat.buildings[p.kind as usize].methods[p.method as usize])
                * p.levels as f64
                * b.tfp_of(cat, p.kind as usize)
        })
        .sum::<f64>();
    let mut order: Vec<(usize, f64)> = b
        .regions
        .iter()
        .copied()
        .zip(b.urban.iter().copied())
        .collect();
    order.sort_by(|a, c| c.1.total_cmp(&a.1).then(a.0.cmp(&c.0)));
    for (ri, _) in order {
        for p in regions[ri].plants.iter_mut() {
            if used >= target {
                return;
            }
            let bd = &cat.buildings[p.kind as usize];
            if bd.public || p.method != 0 || p.levels <= 0 {
                continue;
            }
            let first = &bd.methods[0];
            let Some(&(out, q0)) = first.outputs.first() else {
                continue;
            };
            let Some((mi, m)) = bd.methods.iter().enumerate().skip(1).find(|(_, m)| {
                m.available_from <= 1925
                    && uses(m) > 0.0
                    && m.outputs.first().is_some_and(|(o, _)| *o == out)
            }) else {
                continue;
            };
            let q1 = m.outputs[0].1.to_f64_lossy();
            if q1 <= 0.0 {
                continue;
            }
            let levels = (p.levels as f64 * q0.to_f64_lossy() / q1).ceil().max(1.0) as i64;
            let extra = (uses(m) * levels as f64 - uses(first) * p.levels as f64)
                * b.tfp_of(cat, p.kind as usize);
            // A switch that would overshoot by more than what is missing waits for a smaller one.
            if extra > 2.0 * (target - used) {
                continue;
            }
            used += extra;
            p.method = mi as u8;
            p.levels = levels;
        }
    }
}

/// Share of a state's people the plants of 1925 may employ (with their families) before the
/// rest of a block's industry and services goes to other states: the state also has its
/// servants, soldiers and clergy, and the transport and power laid last.
const TOWN_ROOM: f64 = 0.88;

/// Splits `total` by `weight`, no part above its `room`; what a full part cannot take goes to
/// the others by weight. With too little room in all, every part is full and the rest is lost.
fn fill_by_weight(total: f64, weight: &[f64], room: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0; weight.len()];
    let mut open: Vec<bool> = room.iter().map(|r| *r > 0.0).collect();
    let mut left = total;
    for _ in 0..weight.len() {
        let w: f64 = (0..weight.len())
            .filter(|&i| open[i])
            .map(|i| weight[i])
            .sum();
        if left <= 0.0 || w <= 0.0 {
            break;
        }
        let mut overflow = false;
        for i in 0..weight.len() {
            if open[i] && out[i] + left * weight[i] / w >= room[i] {
                overflow = true;
            }
        }
        if !overflow {
            for i in 0..weight.len() {
                if open[i] {
                    out[i] += left * weight[i] / w;
                }
            }
            break;
        }
        // Fill the parts that overflow, then share what is left among the rest.
        let share = left;
        for i in 0..weight.len() {
            if open[i] && out[i] + share * weight[i] / w >= room[i] {
                left -= room[i] - out[i];
                out[i] = room[i];
                open[i] = false;
            }
        }
    }
    out
}

/// Rounds of the setup's balance: plants for a spending, then the spending those plants pay for.
const ROUNDS: usize = 6;
/// Rounds that fit the farms to the hands of each state and to the levels of each farm.
const HANDS_ROUNDS: usize = 40;

/// GT2: the levels of each farm (by building) in each state of the block: as many as the block
/// needs of each (`levels`), so that the states' farms take hands in proportion to their people
/// outside the towns, and only on land the state has. Proportional fitting from the land's own mix.
fn farms_by_hands(cat: &Catalogue, b: &Block, regions: &[Region], levels: &[f64]) -> Vec<Vec<f64>> {
    let hands = |ki: usize| cat.buildings[ki].methods[0].workers.max(1) as f64;
    let farms: Vec<(usize, u8)> = cat
        .buildings
        .iter()
        .enumerate()
        .filter_map(|(ki, x)| x.farm.map(|f| (ki, f)))
        .filter(|(ki, _)| levels[*ki] > 0.0)
        .collect();
    let mut rows = vec![vec![0.0f64; cat.buildings.len()]; b.regions.len()];
    for (row, &ri) in rows.iter_mut().zip(&b.regions) {
        for &(ki, f) in &farms {
            let land = regions[ri].land.iter().filter(|l| l.0 == f).map(|l| l.1);
            row[ki] = land.sum::<i64>() as f64;
        }
    }
    let rural: Vec<f64> = b
        .sizes
        .iter()
        .zip(&b.urban)
        .map(|(s, u)| *s as f64 * (1.0 - u).max(0.02))
        .collect();
    let all: f64 = rural.iter().sum::<f64>().max(1.0);
    let wanted: f64 = farms.iter().map(|&(ki, _)| levels[ki] * hands(ki)).sum();
    for _ in 0..HANDS_ROUNDS {
        for (row, people) in rows.iter_mut().zip(&rural) {
            let has: f64 = farms.iter().map(|&(ki, _)| row[ki] * hands(ki)).sum();
            if has > 0.0 {
                let k = wanted * people / all / has;
                farms.iter().for_each(|&(ki, _)| row[ki] *= k);
            }
        }
        for &(ki, _) in &farms {
            let has: f64 = rows.iter().map(|r| r[ki]).sum();
            if has > 0.0 {
                let k = levels[ki] / has;
                rows.iter_mut().for_each(|r| r[ki] *= k);
            }
        }
    }
    rows
}

/// GT2: the state's cropland of 1925 (`cropland`, km²) is what its farms work: the land of a
/// level comes from the division, and the ceilings of the open land and of the frontier are
/// counted in levels of that size.
fn share_land(cat: &Catalogue, r: &mut Region, cropland: f64) {
    let crop = |f: u8| crate::resources::on_cropland(FARMS[usize::from(f)]);
    let km2 = |f: u8| cat.farm_km2.get(usize::from(f)).copied().unwrap_or(0) as f64;
    let laid = |r: &Region, f: u8| -> i64 {
        r.plants
            .iter()
            .filter(|p| cat.buildings[usize::from(p.kind)].farm == Some(f))
            .map(|p| p.levels)
            .sum()
    };
    let used: f64 = (0..FARMS.len() as u8)
        .filter(|&f| crop(f))
        .map(|f| laid(r, f) as f64 * km2(f))
        .sum();
    if used <= 0.0 || cropland <= 0.0 {
        return;
    }
    let size = (cropland / used).clamp(0.02, 20.0);
    // Land left by the largest farms allowed stays open, by the land's own mix.
    let left = (1.0 - used * size / cropland).max(0.0);
    r.farm_land = fx(size).max(milli(1));
    let mut land = r.land.clone();
    for l in land.iter_mut().filter(|l| crop(l.0)) {
        l.1 = laid(r, l.0) + (l.1 as f64 * left / size) as i64;
    }
    land.retain(|l| l.1 > 0);
    r.land = land;
    for f in &mut r.frontier {
        f.1 = (f.1 as f64 / size) as i64;
    }
    r.frontier.retain(|f| f.1 > 0);
}

/// With the farms' own productivity (`Inputs::farm_seed`): rounds, how far each goes toward the
/// farm workers of 1925, and the jobs a round may plan above them (a full cap hides the demand).
const FARM_ROUNDS: usize = 30;
const FARM_STEP: f64 = 0.7;
const FARM_HEADROOM: f64 = 1.15;
/// Weeks of income the households start with in savings. Design value.
pub(super) const START_SAVINGS_WEEKS: f64 = 6.0;
/// Share of a block's market workers the 1925 plants employ; the rest look for work.
const WORKER_ROOM: f64 = 0.95;

fn solve_levels(
    cat: &Catalogue,
    blocks: &[Block],
    raw_producers: &[Vec<usize>],
    local_producer: &[Option<usize>],
    rail: Option<&RailPlan>,
) -> Vec<Vec<f64>> {
    let ng = cat.goods.len();
    let nb = cat.buildings.len();
    let nbk = blocks.len();
    // Workers each block can put on commercial farms and in mines.
    let farm_cap: Vec<f64> = blocks.iter().map(|b| b.farm_cap).collect();
    let mine_cap: Vec<f64> = blocks
        .iter()
        .map(|b| b.sizes.iter().map(|&s| workers(s)).sum::<i64>() as f64 * 0.05)
        .collect();
    let mut lv = vec![vec![0.0f64; nb]; nbk];
    for _ in 0..16 {
        let mut demand: Vec<Vec<f64>> = blocks.iter().map(|b| b.final_demand.clone()).collect();
        for (bi, levels) in lv.iter().enumerate() {
            for (ki, n) in levels.iter().enumerate() {
                if *n > 0.0 {
                    for (g, q) in &cat.buildings[ki].methods[0].inputs {
                        demand[bi][*g as usize] +=
                            n * q.to_f64_lossy() * blocks[bi].tfp_of(cat, ki);
                    }
                }
            }
        }
        let mut next = vec![vec![0.0f64; nb]; nbk];
        let mut raw_alloc: Vec<(f64, Allocation)> = vec![(0.0, Vec::new()); ng];
        let mut residual = vec![0.0f64; ng];
        for g in 0..ng {
            // The railways carry what the country's lines carried, at most its demand; the rest
            // goes to traditional transport.
            if let Some(rp) = rail.filter(|rp| rp.good == g) {
                let per_rail = yearly_output(cat, rp.rail, g) / 52.0;
                let per_trad = yearly_output(cat, rp.trad, g) / 52.0;
                let mut need = vec![0.0f64; rp.traffic.len()];
                for (bi, b) in blocks.iter().enumerate() {
                    if let Some(x) = need.get_mut(b.market) {
                        *x += demand[bi][g];
                    }
                }
                for (bi, b) in blocks.iter().enumerate() {
                    let total = need.get(b.market).copied().unwrap_or(0.0);
                    let cap = rp.traffic.get(b.market).copied().unwrap_or(f64::MAX);
                    let share = if total > 0.0 {
                        (cap / total).min(1.0)
                    } else {
                        1.0
                    };
                    let by_rail = demand[bi][g] * share;
                    if per_rail > 0.0 {
                        next[bi][rp.rail] = f64::max(
                            next[bi][rp.rail],
                            by_rail / (per_rail * blocks[bi].tfp_of(cat, rp.rail)),
                        );
                    }
                    if per_trad > 0.0 {
                        next[bi][rp.trad] = f64::max(
                            next[bi][rp.trad],
                            (demand[bi][g] - by_rail)
                                / (per_trad * blocks[bi].tfp_of(cat, rp.trad)),
                        );
                    }
                }
                continue;
            }
            if let Some(ki) = local_producer[g] {
                let per_level = yearly_output(cat, ki, g) / 52.0;
                if per_level > 0.0 {
                    for bi in 0..nbk {
                        next[bi][ki] = f64::max(
                            next[bi][ki],
                            demand[bi][g] / (per_level * blocks[bi].tfp_of(cat, ki)),
                        );
                    }
                }
                continue;
            }
            if raw_producers[g].is_empty() {
                continue;
            }
            let world: f64 = demand.iter().map(|d| d[g]).sum();
            // Shares by capacity, mines weighted toward what they already produced in 1925.
            let mut weights = Vec::new();
            for (bi, block) in blocks.iter().enumerate() {
                for &ki in &raw_producers[g] {
                    let cap = block.capacity[ki];
                    if cap > 0.0 {
                        let w = if cat.buildings[ki].resource.is_some() {
                            block.mines_1925[ki] + 0.1 * cap
                        } else {
                            cap
                        };
                        weights.push((bi, ki, w));
                    }
                }
            }
            raw_alloc[g] = (world, weights);
        }
        // Raw goods: shares by capacity; then each block's farms and mines are scaled to the
        // people it has for them, all goods alike; what that leaves unmet goes to blocks with
        // land and people to spare.
        let place = |next: &mut Vec<Vec<f64>>,
                     g: usize,
                     amount: f64,
                     weights: &[(usize, usize, f64)],
                     limit: &dyn Fn(usize, usize) -> f64|
         -> f64 {
            let total: f64 = weights.iter().map(|w| w.2).sum();
            if total <= 0.0 || amount <= 0.0 {
                return 0.0;
            }
            let mut placed = 0.0;
            for (bi, ki, w) in weights {
                let per_level = yearly_output(cat, *ki, g) / 52.0 * blocks[*bi].tfp_of(cat, *ki);
                if per_level <= 0.0 {
                    continue;
                }
                let want = (amount * w / total / per_level).min(limit(*bi, *ki));
                if want > 0.0 {
                    next[*bi][*ki] += want;
                    placed += want * per_level;
                }
            }
            placed
        };
        for g in 0..ng {
            let (world, weights) = &raw_alloc[g];
            let limit = |bi: usize, ki: usize| {
                let floor = blocks[bi].mines_1925[ki] / blocks[bi].tfp;
                (blocks[bi].capacity[ki] / blocks[bi].tfp_of(cat, ki)).max(floor)
            };
            // Farm goods feed their own block first, as far as its land goes: most food was
            // eaten in the country that grew it, and the weekly world market reaches only part
            // of a surplus (`PurchasesFile::trade`, `reach`). Mines keep the world shares of 1925.
            let mut home = 0.0;
            if raw_producers[g]
                .iter()
                .all(|&ki| cat.buildings[ki].farm.is_some())
            {
                for (bi, d) in demand.iter().enumerate() {
                    let own: Vec<(usize, usize, f64)> =
                        weights.iter().copied().filter(|w| w.0 == bi).collect();
                    home += place(&mut next, g, d[g], &own, &limit);
                }
            }
            let snapshot = next.clone();
            let placed = place(&mut next, g, (world - home).max(0.0), weights, &|bi, ki| {
                (limit(bi, ki) - snapshot[bi][ki]).max(0.0)
            });
            residual[g] = (world - home - placed).max(0.0);
        }
        let used = |next: &Vec<Vec<f64>>, bi: usize, farms: bool| -> f64 {
            next[bi]
                .iter()
                .enumerate()
                .filter(|(ki, _)| {
                    if farms {
                        cat.buildings[*ki].farm.is_some()
                    } else {
                        cat.buildings[*ki].resource.is_some()
                    }
                })
                .map(|(ki, n)| n * cat.buildings[ki].methods[0].workers as f64)
                .sum()
        };
        for bi in 0..nbk {
            for farms in [true, false] {
                let cap = if farms { farm_cap[bi] } else { mine_cap[bi] };
                let u = used(&next, bi, farms);
                if u > cap && u > 0.0 {
                    let k = cap / u;
                    for ki in 0..nb {
                        let is = if farms {
                            cat.buildings[ki].farm.is_some()
                        } else {
                            cat.buildings[ki].resource.is_some()
                        };
                        if !is {
                            continue;
                        }
                        let floor = if farms {
                            0.0
                        } else {
                            blocks[bi].mines_1925[ki] / blocks[bi].tfp
                        };
                        let before = next[bi][ki];
                        let after = (before * k).max(floor.min(before));
                        for (g, q) in &cat.buildings[ki].methods[0].outputs {
                            residual[*g as usize] +=
                                (before - after) * q.to_f64_lossy() * blocks[bi].tfp_of(cat, ki);
                        }
                        next[bi][ki] = after;
                    }
                }
            }
        }
        for g in 0..ng {
            if residual[g] <= 0.0 {
                continue;
            }
            let (_, weights) = &raw_alloc[g];
            let spare: Vec<(usize, usize, f64)> = weights
                .iter()
                .map(|(bi, ki, w)| {
                    let farms = cat.buildings[*ki].farm.is_some();
                    let cap = if farms { farm_cap[*bi] } else { mine_cap[*bi] };
                    let room = (cap - used(&next, *bi, farms)).max(0.0);
                    (*bi, *ki, w * room)
                })
                .collect();
            let snapshot = next.clone();
            place(&mut next, g, residual[g], &spare, &|bi, ki| {
                let farms = cat.buildings[ki].farm.is_some();
                let cap = if farms { farm_cap[bi] } else { mine_cap[bi] };
                let room = (cap - used(&snapshot, bi, farms)).max(0.0)
                    / cat.buildings[ki].methods[0].workers.max(1) as f64;
                room.min(
                    (blocks[bi].capacity[ki] / blocks[bi].tfp_of(cat, ki) - snapshot[bi][ki])
                        .max(0.0),
                )
            });
        }
        lv = next;
    }

    lv
}

#[cfg(test)]
mod tests {
    use super::by_remainder;

    #[test]
    fn a_good_the_rounding_loses_is_shared_by_remainder() {
        let names = [
            ("CHN", true),
            ("CHN", false),
            ("BRA", false),
            ("AAA", false),
        ];
        let of = |v: [f64; 4]| by_remainder(&names, |bi| v[bi]);
        // 1.75 asked, none laid: two, to the largest fractions.
        assert_eq!(of([0.45, 0.48, 0.49, 0.33]), Some(vec![0, 1, 1, 0]));
        // A tie: the first tag, then the metropole.
        assert_eq!(of([0.4, 0.4, 0.4, 0.4]), Some(vec![0, 0, 1, 1]));
        assert_eq!(of([0.4, 0.4, 0.4, 0.0]), Some(vec![0, 0, 1, 0]));
        // Half laid is enough: each rounds on its own.
        assert_eq!(of([0.4, 0.3, 0.3, 1.0]), None);
        assert_eq!(of([0.0; 4]), None);
        // Less than half a level in the whole world: none.
        assert_eq!(of([0.1, 0.1, 0.1, 0.1]), Some(vec![0; 4]));
    }
}
