//! The weekly market: orders, clearing with world trade, settlement.

use std::sync::Arc;

use laplace_schelling::schedule::{Access, Cadence, ResourceId, System, TickCtx};
use laplace_schelling::{Fixed, Weekday};
use rayon::prelude::*;

use super::catalogue::{Building, Catalogue, GoodIx, Method};
use super::local::View;
use super::prof::{self, P};
use super::public::{self, CLASS_OF};
use super::state::{Economy, Market, Plant, Region};
use super::{PAYOUT, PriceBand, SAVE_RATE, Unlocks, WAGE_WEIGHT, fill, milli, plant_tfp, workers};
use crate::game::GameWorld;

pub const ECON: ResourceId = ResourceId(10);

/// Market prices: tension (D − S) / min(D, S), held within 25%–400% of base.
pub(crate) const PRICES: PriceBand = PriceBand {
    floor: milli(250),
    ceiling: milli(4000),
};
/// Share of a market's surplus offered abroad, and of its shortage sought abroad, each week:
/// below 1 so that local prices still carry part of the signal (distance, ports, habits). The
/// world pool's (trade by pair switched off); trade by pair reads `PurchasesFile::trade`.
const TRADE_REACH: Fixed = milli(850);
/// Share of the investment pool spent each week on upkeep and housing (`Catalogue::upkeep_basket`).
pub(crate) const UPKEEP_SHARE: Fixed = milli(30);

/// [`UPKEEP_SHARE`], or nothing where the fund makes good the plants' own wear instead
/// (`Catalogue::replaced_wear`).
pub(crate) fn upkeep_share(cat: &Catalogue) -> Fixed {
    match cat.replaced_wear {
        Some(_) => Fixed::ZERO,
        None => UPKEEP_SHARE,
    }
}

/// What `money` buys of each good of a basket, shared by its weights per mille.
fn basket_orders<'a>(
    basket: impl Iterator<Item = &'a (GoodIx, i64)>,
    money: Fixed,
    price: &[Fixed],
) -> Vec<(GoodIx, Fixed)> {
    basket
        .map(|&(g, per_mille)| (g, money.mul_ratio(per_mille, 1000) / price[g as usize]))
        .collect()
}

/// What the pool orders for upkeep this week, from last week's pool and prices. The same
/// quantities join the demand and are paid for, so the pool pays for what it got.
fn upkeep_orders(cat: &Catalogue, m: &Market) -> Vec<(GoodIx, Fixed)> {
    let money = m.pool.max(Fixed::ZERO) * upkeep_share(cat);
    basket_orders(cat.upkeep_basket.iter(), money, &m.price)
}

/// What the state buys this week with its goods budget. With forces (`military`), their orders
/// come first and the rest buys the civilian part of the basket, its weights renormalized
/// (`docs/war.pt-BR.md`, "Forças em paz"). With the list, the position its forces' orders start at.
fn state_orders(
    cat: &Catalogue,
    m: &Market,
    exists: &[bool],
    military: Option<&[(GoodIx, Fixed)]>,
    dividend: Option<Fixed>,
) -> (Vec<(GoodIx, Fixed)>, usize) {
    // With the military share fixed (D3), the basket's weights move between its civilian and
    // military goods; on the rule they are the basket's own.
    if let Some(fixed) = public::fixed_basket_with(cat, m, dividend) {
        let budget = public::goods_budget(m);
        let goods = fixed.into_iter().filter(|(g, _)| exists[*g as usize]);
        let Some(military) = military else {
            return no_forces(
                goods
                    .map(|(g, w)| (g, budget.mul_ratio(w, 1_000_000) / m.price[g as usize]))
                    .collect(),
            );
        };
        let room = public::military_room(m, cat);
        return crate::war::state_purchases_fixed(cat, goods, military, budget, room, &m.price);
    }
    let goods = cat.state_basket.iter().filter(|(g, _)| exists[*g as usize]);
    let Some(military) = military else {
        return no_forces(basket_orders(goods, public::goods_budget(m), &m.price));
    };
    crate::war::state_purchases(cat, goods, military, public::goods_budget(m), &m.price)
}

/// A list of the state's orders without forces: none of them starts in it.
fn no_forces(orders: Vec<(GoodIx, Fixed)>) -> (Vec<(GoodIx, Fixed)>, usize) {
    let end = orders.len();
    (orders, end)
}

/// Weeks over which construction goods are bought.
pub(crate) const CONSTRUCTION_WEEKS: i64 = 8;

/// Construction goods are bought over about two months: an eighth of what is left each week,
/// and at least one unit.
fn construction_this_week(left: Fixed) -> Fixed {
    left.mul_ratio(1, CONSTRUCTION_WEEKS)
        .max(left.min(Fixed::ONE))
}

pub struct Week {
    /// `game::Switches::switch_by_level` (TM1): a new level runs the method it was built for.
    pub by_level: bool,
    /// TR1 (`econ::tractor`): so does a new farm of the crops the tractor's pace is about.
    pub tractor: bool,
    /// The peace dividend (`game::Switches::peace_dividend`, DP1): the military cut is not
    /// spent on the civilian goods.
    pub peace_dividend: bool,
    /// `game::Switches::annual_rate_compound`: prices grow by the weekly rate that compounds to
    /// the annual one.
    pub annual_compound: bool,
    /// `game::Switches::folder_delegation`: an autonomous central bank sets its own rate.
    pub rate_by_law: bool,
    pub cat: Arc<Catalogue>,
    pub tree: Option<Arc<crate::research::TechTree>>,
    /// Distances for the freight of trade (`econ::trade::Geography`).
    pub geo: Option<Arc<super::trade::Geography>>,
    /// CG1 (a) (`game::Switches::market_orders_trade`): the state's purchases, the construction
    /// goods and the upkeep are sought abroad with the plants' and households' orders.
    pub orders_trade: bool,
    /// `game::Switches::forces_orders_trade`: of the state's purchases, only the forces' orders
    /// are sought abroad.
    pub forces_trade: bool,
    /// Trade by pair (`game::Switches::trade_by_pair`); off, the world pool shares trade pro
    /// rata and the trade state stays empty.
    pub by_pair: bool,
    /// The tariff reads the agreements in force (`game::Switches::treaties_in_force`) instead
    /// of the treaties of `diplomacy.ron`.
    pub treaty_tariffs: bool,
    /// Services across a customs union in force (`game::Switches::union_services`).
    pub union_services: bool,
    /// War closes trade between belligerents, and a blockade the blockaded country's sea pairs
    /// (`game::Switches::war`, owner's decision CT7; `war::fight::war_pairs`, `blockaded`).
    pub war_closes: bool,
    /// Gross trade (`game::Switches::trade_gross`): every market buys abroad a share of what it
    /// both makes and uses, not only its shortage.
    pub gross: bool,
    /// NLD2 (`game::Switches::secession_trade`): a country born of a secession and its old owner
    /// keep a trade preference that falls to none in `trade::SECESSION_PREFERENCE_MONTHS`.
    pub secession_trade: bool,
    /// Customs duties (`game::Switches::customs_duties`): each country's 1925 gap; `None` off.
    pub duties: Option<Arc<super::customs::Duties>>,
    /// `game::Switches::small_market_wage_floor`.
    pub wage_floor: bool,
    /// The state's offices with computers (`econ::admin`, `computer_efficiency` with
    /// `fiscal_capacity`); `None` off.
    pub admin: Option<Arc<super::admin::AdminRules>>,
    /// `game::Switches::fiscal_capacity`: a state short of servants collects less
    /// (`econ::levers::collection`).
    pub fiscal_capacity: bool,
    /// EW1 (A) (`game::Switches::wage_by_scarcity`): the wage share of a state rises with its
    /// empty manual places (`econ::scarcity`).
    pub wage_by_scarcity: bool,
    /// `game::Switches::fear_keeps_money`: the households keep their precautionary saving.
    pub fear_keeps_money: bool,
    /// `game::Switches::basics_by_own_goods`: tier 1 is met as far as its own goods were found.
    pub basics_by_own_goods: bool,
    /// `game::Switches::state_firm_profit_once`: the fund does not pay the state firms' profit.
    pub state_firm_profit_once: bool,
    /// Capital crosses borders (`game::Switches::foreign_flow`); off, the week runs as before
    /// it: no foreign owner is read, no profit is remitted, no work becomes a stake.
    pub foreign_flow: bool,
    /// Diagnostic `remit` (`foreign_capital::CapitalDiag`): the foreign owners take nothing.
    pub keep_profit: bool,
    /// Diagnostic `cap` (`foreign_capital::CapitalDiag`): a ceiling on what leaves a host.
    pub remit_cap: bool,
    /// Diagnostic `homepayout` (`foreign_capital::CapitalDiag`).
    pub home_payout: bool,
    /// Diagnostic `localpayout` (`foreign_capital::CapitalDiag`).
    pub local_payout: bool,
    /// Settlement in money and reserves (`game::Switches::payments_settle`,
    /// `econ::payments::settle`); `None` off.
    pub settle: Option<Arc<super::payments::SettleRules>>,
    /// The gold standard's regimes and rule (`game::Switches::gold_standard`, `econ::gold`);
    /// `None` off, and always with `settle` off.
    pub gold: Option<Arc<super::gold::GoldRules>>,
    /// Private capital that follows the returns, and capital controls
    /// (`game::Switches::capital_follows_rate`, `econ::capital`); `None` off, and always with
    /// `settle` off.
    pub capital: Option<Arc<super::capital::CapitalRules>>,
    /// Stocks by market (`game::Switches::market_stock`, `econ::stock`).
    pub stock: bool,
    /// The household fuel the countryside gathers (`game::Switches::household_biomass`,
    /// `econ::biomass`); `None` off.
    pub biomass: Option<Arc<super::biomass::BiomassRules>>,
    /// `game::Switches::occupied_works`: the works in a region its owner does not hold wait.
    pub occupied_works: bool,
    /// `game::Switches::occupier_works` (OC1): the occupier's railways and roads on the land it
    /// holds go on while it holds it, as the owner's at home.
    pub occupier_works: bool,
    /// `Switches::state_industry`: a productive level the treasury paid for is the state's.
    pub state_industry: bool,
    /// The reach of the mass media (`game::Switches::media`): the week's purchases of the good
    /// sets are bought with.
    pub media: Option<Arc<crate::media::MediaRules>>,
    /// The war economy (`game::Switches::war_economy`): the treasury buys the retooling of the
    /// levels in conversion (`war::conversion::retool_orders`); `None` off.
    pub war_economy: Option<Arc<crate::war::conversion::WarEconomyRules>>,
    /// FN1b (`game::Switches::army_transport`): the army's transport orders
    /// (`GameWorld::army_transport`) join the demand of their regions, and the treasury pays for
    /// what arrives.
    pub army_transport: bool,
    /// C2: private debt as a stock (`game::Switches::private_debt`, `econ::private_debt`);
    /// `None` off.
    pub private_debt: Option<Arc<super::private_debt::PrivateDebtRule>>,
    /// NLD1 (`game::Switches::split_nontradeables`, `econ::split`): the goods that do not travel
    /// settle apart in the metropole and in the colonies of a market.
    pub split: bool,
    /// NLD1b (`game::Switches::split_state_buyers`, `econ::split`): the country-wide buyers of
    /// the split goods are also shared by part, by income. Only with `split`.
    pub split_buyers: bool,
    /// OB1b (`game::Switches::conscript_payroll`, `war::conscript`): the conscripts' pay and
    /// keep; `None` off.
    pub conscripts: Option<Arc<crate::war::conscript::ConscriptPay>>,
    /// `game::Switches::monuments`: the works of the monuments keep to their own time and open
    /// no level; `None` off.
    pub monuments: Option<Arc<crate::monuments::MonumentsSetup>>,
}

/// What a pop wants to buy this week.
#[cfg_attr(test, derive(Debug, PartialEq))]
pub(crate) struct PopPlan {
    /// The pop's orders: this range of its state's list ([`RegionOrders::orders`]; one list
    /// for all the state's pops, not one allocation by pop and week).
    pub(crate) orders: std::ops::Range<u32>,
    /// Where the orders of tier 1 end in that range: the needs come by tier (`needs.ron`).
    basics_end: u32,
    /// Money the full need of each tier would cost, and what the plan covers.
    tier_cost: [Fixed; 4],
    tier_planned: [Fixed; 4],
    /// Share of tier 1 already covered by the pop's own food.
    in_kind: Fixed,
    /// Share of the group the army feeds, clothes and houses (`war::conscript`): out of its
    /// orders, with tiers 1 and 2 met.
    kept: Fixed,
    /// Budget the plan found nothing to spend on: the needs of the rich have a ceiling, and
    /// what they cannot consume they invest (it goes to the pool, not to the buffer).
    pub(crate) unplaced: Fixed,
}

#[cfg_attr(test, derive(Debug, PartialEq))]
struct RegionOrders {
    demand: Vec<Fixed>,
    supply: Vec<Fixed>,
    pops: Vec<Option<PopPlan>>,
    /// The orders of all the state's pops, in the order of the pops (`PopPlan::orders`).
    orders: Vec<(GoodIx, Fixed)>,
    /// Each plant's scale this week ([`plant_run`]), for [`settle_region`]: it reads the same
    /// plant, region and productivity, which nothing in the week changes.
    scales: Vec<Fixed>,
    /// What the farm families keep for their table; empty with `Switches::farm_by_land` off.
    own: OwnTable,
}

#[cfg_attr(test, derive(Debug, PartialEq))]
pub struct RegionSettlement {
    pub pops: Vec<(Fixed, Fixed, [Fixed; 4])>,
    pub plants: Vec<(Fixed, Fixed, Fixed, Fixed)>,
    pub taxes: Fixed,
    /// Inside `taxes`: the tax on consumption and the state firms' profit to the treasury.
    pub indirect: Fixed,
    pub firms: Fixed,
    /// Pay of the servants, soldiers and clergy here.
    pub payroll: Fixed,
    /// Taxes the state did not collect for lack of servants (`Switches::fiscal_capacity`).
    pub uncollected: Fixed,
    pub pool: Fixed,
    pub gdp: Fixed,
    /// The foreign owners' part of the profit, by owner market: what leaves for their funds,
    /// and what they keep here to invest (already in `pool`).
    pub remit: Vec<(u16, Fixed, Fixed)>,
}

pub struct WeekChanges {
    markets: Vec<Market>,
    /// What each state ordered with its goods budget.
    state_orders: Vec<Vec<(GoodIx, Fixed)>>,
    regions: Vec<RegionSettlement>,
    world_price: Vec<Fixed>,
    /// Local goods of each region this week.
    local: Vec<Vec<super::state::LocalGood>>,
    /// The split goods of each region this week (`econ::split`); `None` off.
    split: Option<Vec<Vec<super::state::LocalGood>>>,
    /// What each market's pool ordered for upkeep.
    upkeep: Vec<Vec<(GoodIx, Fixed)>>,
    /// Exports by pair this week at base prices, seller × markets + buyer.
    trade_value: Vec<Fixed>,
    /// The part of `trade_value` that is services across a customs union (`union_services`).
    services_value: Option<Vec<Fixed>>,
    /// The preferences of trade after a month of inertia, in the first week of a month.
    trade_pref: Option<Vec<Vec<(u16, u16)>>>,
    /// The week's customs duties by market, by good and pair (`customs::Charge`).
    duties: Option<Vec<Fixed>>,
    /// Each market's new stocks (`econ::stock`); `None` with the switch off.
    stocks: Option<Vec<Vec<(u16, Fixed)>>>,
    /// What each treasury pays for the transport the army got (FN1b); empty off.
    army_cost: Vec<Fixed>,
}

/// Cost-weighted choice among the goods that meet a need: shares fall with the square of the
/// price per unit of need, so the cheapest good dominates without a cliff. Appends the units of
/// each good per unit of need to `mix` and returns what a unit of the need costs; `options` and
/// `weights` are scratch, kept across needs so that a state's mixes allocate once.
fn need_mix(
    cat: &Catalogue,
    need: usize,
    prices: &[Fixed],
    exists: &[bool],
    options: &mut Vec<(GoodIx, Fixed, Fixed)>,
    weights: &mut Vec<Fixed>,
    mix: &mut Vec<(GoodIx, Fixed)>,
) -> Fixed {
    let n = &cat.needs[need];
    options.clear();
    options.extend(
        n.goods
            .iter()
            .filter(|(g, w)| exists[*g as usize] && *w > Fixed::ZERO)
            .map(|(g, w)| (*g, *w, prices[*g as usize] / *w)),
    );
    let Some(cheapest) = options.iter().map(|o| o.2).min() else {
        return Fixed::ZERO;
    };
    weights.clear();
    weights.extend(options.iter().map(|o| {
        let r = fill(cheapest, o.2);
        r * r
    }));
    let total: Fixed = weights.iter().copied().sum();
    let mut cost = Fixed::ZERO;
    for (o, w) in options.iter().zip(weights.iter()) {
        let share = *w / total;
        cost += share * o.2;
        // Units of the good per unit of need.
        mix.push((o.0, share / o.1));
    }
    cost
}

/// The goods each need is met with at a set of prices, and what a unit of the need costs. The
/// same for every pop that sees those prices, so it is worked out once per state and week.
pub(crate) struct NeedMixes {
    /// Each need's goods, a range of `goods`, and the cost of a unit of it.
    mixes: Vec<(std::ops::Range<u32>, Fixed)>,
    /// Goods across all mixes, need after need: as many as the orders a pop can place.
    goods: Vec<(GoodIx, Fixed)>,
}

impl NeedMixes {
    pub(crate) fn new(cat: &Catalogue, prices: &[Fixed], exists: &[bool]) -> Self {
        let mut goods = Vec::new();
        let mut options = Vec::new();
        let mut weights = Vec::new();
        let mixes = (0..cat.needs.len())
            .map(|i| {
                let start = goods.len() as u32;
                let cost = need_mix(
                    cat,
                    i,
                    prices,
                    exists,
                    &mut options,
                    &mut weights,
                    &mut goods,
                );
                (start..goods.len() as u32, cost)
            })
            .collect();
        Self { mixes, goods }
    }

    /// The mixes at `prices`, taking from `market` (the mixes at `market_prices`, with the same
    /// `exists`) every need whose goods cost the same at both: the states of a market differ
    /// only in the local and split goods, which few needs are met with.
    fn of_state(
        cat: &Catalogue,
        market: &NeedMixes,
        market_prices: &[Fixed],
        prices: &[Fixed],
        exists: &[bool],
    ) -> Self {
        // Which goods meet a need depends on `exists` alone: the lengths are the market's.
        let mut goods = Vec::with_capacity(market.goods.len());
        let mut mixes = Vec::with_capacity(market.mixes.len());
        let mut options = Vec::new();
        let mut weights = Vec::new();
        for (i, n) in cat.needs.iter().enumerate() {
            let start = goods.len() as u32;
            let same = n
                .goods
                .iter()
                .all(|(g, _)| prices[*g as usize] == market_prices[*g as usize]);
            let cost = if same {
                let (mix, cost) = market.mix(i);
                goods.extend_from_slice(mix);
                cost
            } else {
                need_mix(
                    cat,
                    i,
                    prices,
                    exists,
                    &mut options,
                    &mut weights,
                    &mut goods,
                )
            };
            mixes.push((start..goods.len() as u32, cost));
        }
        Self { mixes, goods }
    }

    /// The goods of need `i` and the cost of a unit of it.
    #[inline]
    fn mix(&self, i: usize) -> (&[(GoodIx, Fixed)], Fixed) {
        let (range, cost) = &self.mixes[i];
        (&self.goods[range.start as usize..range.end as usize], *cost)
    }
}

/// `per_capita × size / 1,000,000`, rounded as `Fixed::mul_ratio`: a need's quantity for `size`
/// people. The divisor is a constant, which the compiler turns into a multiplication; the
/// product of every need and pop fits in 64 bits, and anything else takes `mul_ratio` itself.
#[inline]
fn per_capita(per_capita: Fixed, size: i64) -> Fixed {
    const D: i64 = 1_000_000;
    match per_capita
        .raw()
        .checked_mul(size)
        .filter(|p| *p >= 0)
        .and_then(|p| p.checked_add(D / 2))
    {
        Some(p) => Fixed::from_raw(p / D),
        None => per_capita.mul_ratio(size, D),
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn plan_pop(
    cat: &Catalogue,
    mixes: &NeedMixes,
    size: i64,
    budget: Fixed,
    staple_in_kind: Fixed,
    urban: Option<bool>,
    fuel_gathered: Fixed,
    out: &mut Vec<(GoodIx, Fixed)>,
) -> PopPlan {
    let mut tier_cost = [Fixed::ZERO; 4];
    // Each need's quantity and cost, on the stack for any catalogue of real size.
    const ON_STACK: usize = 32;
    let mut stack = [(Fixed::ZERO, Fixed::ZERO); ON_STACK];
    let mut heap = Vec::new();
    let need_cost: &mut [(Fixed, Fixed)] = if cat.needs.len() <= ON_STACK {
        &mut stack[..cat.needs.len()]
    } else {
        heap.resize(cat.needs.len(), (Fixed::ZERO, Fixed::ZERO));
        &mut heap
    };
    let mut in_kind = Fixed::ZERO;
    for (i, n) in cat.needs.iter().enumerate() {
        // City rent is for townspeople; the countryside builds its own shelter.
        let mut qty = match (n.urban, urban) {
            (Some(need), Some(pop)) if need != pop => Fixed::ZERO,
            _ => per_capita(n.per_capita, size),
        };
        // The share of the household fuel the countryside gathers itself (firewood, dung, straw,
        // `econ::biomass`): out of the market, as the food it grows.
        if Some(i) == cat.domestic_fuel_need && fuel_gathered > Fixed::ZERO {
            qty *= Fixed::ONE - fuel_gathered.min(Fixed::ONE);
        }
        if Some(i) == cat.staple_need && qty > Fixed::ZERO {
            in_kind = fill(staple_in_kind, qty);
            qty = (qty - staple_in_kind).max(Fixed::ZERO);
        }
        let cost = qty * mixes.mixes[i].1;
        tier_cost[(n.tier - 1) as usize] += cost;
        need_cost[i] = (qty, cost);
    }
    // Tiers in order; whatever is left buys more of tiers 3 and 4.
    let mut left = budget;
    let mut tier_share = [Fixed::ZERO; 4];
    for t in 0..4 {
        if tier_cost[t] <= Fixed::ZERO {
            tier_share[t] = Fixed::ONE;
            continue;
        }
        let share = fill(left, tier_cost[t]);
        tier_share[t] = share;
        left -= tier_cost[t] * share;
    }
    let upper = tier_cost[2] + tier_cost[3];
    let extra = if left > Fixed::ZERO && upper > Fixed::ZERO {
        (left / upper).min(Fixed::from_int(20))
    } else {
        Fixed::ZERO
    };
    let weighted_upper: Fixed = need_cost
        .iter()
        .enumerate()
        .filter(|(i, _)| cat.needs[*i].tier >= 3)
        .map(|(i, (_, c))| *c * cat.needs[i].spare_weight)
        .sum();
    let extra = if extra > Fixed::ZERO && weighted_upper > Fixed::ZERO {
        // Same money, redistributed by weight, up to `Catalogue::spare_ceiling` times the upper
        // needs.
        (left / weighted_upper).min(cat.spare_ceiling)
    } else {
        Fixed::ZERO
    };
    let start = out.len();
    let mut basics_end = start;
    out.reserve(mixes.goods.len());
    let mut tier_planned = [Fixed::ZERO; 4];
    for (i, (qty, cost)) in need_cost.iter().enumerate() {
        let (mix, _) = mixes.mix(i);
        let t = (cat.needs[i].tier - 1) as usize;
        let mut share = tier_share[t];
        if t >= 2 {
            share += extra * cat.needs[i].spare_weight;
        }
        tier_planned[t] += *cost * share;
        let q = *qty * share;
        if q <= Fixed::ZERO {
            continue;
        }
        for &(g, per_unit) in mix.iter() {
            let units = q * per_unit;
            if units > Fixed::ZERO {
                out.push((g, units));
            }
        }
        if t == 0 {
            basics_end = out.len();
        }
    }
    let placed: Fixed = tier_planned.iter().copied().sum();
    PopPlan {
        orders: start as u32..out.len() as u32,
        basics_end: basics_end as u32,
        tier_cost,
        tier_planned,
        in_kind,
        kept: Fixed::ZERO,
        unplaced: (budget - placed).max(Fixed::ZERO),
    }
}

/// What a plant could run at full use: levels × staffing × productivity.
pub(crate) fn plant_capacity(cat: &Catalogue, r: &Region, m: &Market, p: &Plant) -> Fixed {
    Fixed::from_int(p.levels) * p.staffing * plant_tfp(r, m, &cat.buildings[p.kind as usize])
}

/// A plant's building and method, and the scale it runs at this week: its capacity ×
/// utilization.
pub(crate) fn plant_run<'c>(
    cat: &'c Catalogue,
    r: &Region,
    m: &Market,
    p: &Plant,
) -> (&'c Building, &'c Method, Fixed) {
    let b = &cat.buildings[p.kind as usize];
    let scale = plant_capacity(cat, r, m, p) * p.utilization;
    (b, &b.methods[p.method as usize], scale)
}

/// Grain smallholders bring to market: a sixth of what they eat, rising to half as farming
/// technology (seed, fertilizer, machines) improves. The region's own catch-up in productivity
/// (institutions, schooling) does not make a smallholder's plot yield more.
pub fn peasant_surplus(m: &Market, staple: Fixed) -> Fixed {
    let agri = m.tech_tfp.first().copied().unwrap_or(Fixed::ONE);
    let gain = (agri - Fixed::ONE).clamp(Fixed::ZERO, Fixed::ONE);
    staple * (milli(160) + gain * milli(340))
}

/// Staples the jobless grow for themselves. Smallholders get half the gain of farm technology
/// (better seed, fertilizer): the Green Revolution reached them too. They till only the
/// cropland the farms leave free: where farms hold the land, the jobless grow less and look for
/// work in town instead of crowding the farms out of their market.
pub fn subsistence_food(cat: &Catalogue, r: &Region, m: &Market) -> Fixed {
    let (wanted, land) = subsistence_and_land(cat, r, m);
    wanted.min(land)
}

/// GT2 (`game::Switches::farm_by_land`): what the farm families of a state keep of their own
/// harvest in a week. They eat first, up to a full ration, and sell the rest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnTable {
    /// Share of the staples kept at home, the same on every farm a family works.
    pub share: Fixed,
    /// Staples kept, in units of the need.
    pub food: Fixed,
}

impl OwnTable {
    /// The share a plant keeps of the good `g`: zero where no family works, or it is no staple.
    fn of(&self, cat: &Catalogue, method: &Method, g: GoodIx) -> Fixed {
        if self.share > Fixed::ZERO && staple_weight(cat, g).is_some() && method.family_hands() > 0
        {
            self.share
        } else {
            Fixed::ZERO
        }
    }
}

/// What a unit of the good is worth as a staple, if it is one.
fn staple_weight(cat: &Catalogue, g: GoodIx) -> Option<Fixed> {
    let need = &cat.needs[cat.staple_need?];
    need.goods.iter().find(|(x, _)| *x == g).map(|(_, w)| *w)
}

/// The table of the farm families of `r` ([`OwnTable`]); empty with the switch off. A farm sells
/// at least what pays for its tools.
pub fn own_table(cat: &Catalogue, r: &Region, m: &Market) -> OwnTable {
    let none = OwnTable::default();
    let Some(need) = cat.staple_need.filter(|_| r.farm_land > Fixed::ZERO) else {
        return none;
    };
    let (mut harvest, mut free, mut hands) = (Fixed::ZERO, Fixed::ZERO, Fixed::ZERO);
    for p in &r.plants {
        if !cat.staple_farms.iter().any(|f| f.1 == p.kind) {
            continue;
        }
        let (_, method, scale) = plant_run(cat, r, m, p);
        let family = method.family_hands();
        if family == 0 || scale <= Fixed::ZERO {
            continue;
        }
        let grown: Fixed = method
            .outputs
            .iter()
            .filter_map(|(g, q)| Some(*q * staple_weight(cat, *g)?))
            .sum::<Fixed>()
            * (scale * p.input_ratio);
        let tools: Fixed = method
            .inputs
            .iter()
            .map(|(g, q)| *q * cat.goods[usize::from(*g)].base_price)
            .sum();
        harvest += grown;
        free += grown * (Fixed::ONE - fill(tools, method.output_value));
        hands += Fixed::from_int(family * p.levels) * p.staffing;
    }
    let peasants = &r.pops[prof::PEASANT];
    let adults = workers(peasants.size);
    if harvest <= Fixed::ZERO || adults <= 0 {
        return none;
    }
    let fed = hands.to_int_floor().min(peasants.employed).min(adults);
    let people = peasants.size.mul_div_floor(fed, adults);
    let food = per_capita(cat.needs[need].per_capita, people).min(free);
    OwnTable {
        share: fill(food, harvest),
        food,
    }
}

/// RC1 (`game::Switches::own_food_is_income`): what the people of `r` eat in a week of the
/// staples grown on their own plots, at base prices, so in the money of 1925: the same plate is
/// worth the same whatever the price in town does. Shared by everyone, as [`plan_pop`] shares it,
/// and only as far as they need it; the surplus they sell is income already.
pub fn own_food_value(cat: &Catalogue, r: &Region, m: &Market) -> Fixed {
    let (Some(grain), Some(need)) = (cat.grain, cat.staple_need) else {
        return Fixed::ZERO;
    };
    let eaten = (subsistence_food(cat, r, m) + own_table(cat, r, m).food)
        .min(per_capita(cat.needs[need].per_capita, r.population()));
    eaten * cat.goods[usize::from(grain)].base_price
}

/// Whether the jobless here want more staples than the open land the farms leave free can
/// grow: they are short of land, and clear it if they can (`monthly::pioneers`).
pub fn short_of_land(cat: &Catalogue, r: &Region, m: &Market) -> bool {
    let (wanted, land) = subsistence_and_land(cat, r, m);
    wanted > land
}

/// The part of the jobless here that the free open land feeds, 0 to 1: those with a plot.
pub fn plot_share(cat: &Catalogue, r: &Region, m: &Market) -> Fixed {
    let (wanted, land) = subsistence_and_land(cat, r, m);
    if wanted <= land {
        Fixed::ONE
    } else {
        super::fill(land, wanted)
    }
}

/// Staples the jobless would grow with land enough, and what the free open land can grow.
fn subsistence_and_land(cat: &Catalogue, r: &Region, m: &Market) -> (Fixed, Fixed) {
    let agri = m.tech_tfp.first().copied().unwrap_or(Fixed::ONE);
    let gain = Fixed::ONE + (agri - Fixed::ONE).max(Fixed::ZERO) * milli(500);
    let wanted = r.subsistence.mul_ratio(unemployed_people(r), 1000) * gain;
    if cat.staple_farms.is_empty() {
        return (wanted, Fixed::MAX);
    }
    let mut free = Fixed::ZERO;
    for &(farm, kind, per_level) in &cat.staple_farms {
        let land: i64 = r.land.iter().filter(|l| l.0 == farm).map(|l| l.1).sum();
        let used = r.levels_of(kind);
        free += per_level * (land - used).max(0);
    }
    // A free level grows by hand what its land does, whatever a farm would hold on it.
    let free = if r.farm_land > Fixed::ZERO {
        free * r.farm_land
    } else {
        free
    };
    (wanted, free * gain)
}

fn unemployed_people(r: &Region) -> i64 {
    // Dependents of the jobless count too: they eat from the same plot.
    r.pops
        .iter()
        .map(|p| {
            let w = workers(p.size);
            if w == 0 {
                0
            } else {
                p.size.mul_div_floor(w - p.employed.min(w), w)
            }
        })
        .sum()
}

trait MulDivFloor {
    fn mul_div_floor(self, num: i64, den: i64) -> i64;
}

impl MulDivFloor for i64 {
    fn mul_div_floor(self, num: i64, den: i64) -> i64 {
        ((i128::from(self) * i128::from(num)) / i128::from(den)) as i64
    }
}

/// Share of a fading input still used, by the stage of its technology in the country
/// (`MethodDef::fading`). DESIGN VALUES, without a source: half once the technology is
/// industrial there, none once it is diffused; the real fall of each use is the conference.
pub const FADE_INDUSTRIAL: Fixed = Fixed::from_raw(500);
pub const FADE_DIFFUSED: Fixed = Fixed::ZERO;

/// The share of each fading input still used, by market and by technology of
/// [`Catalogue::fading`] (empty when no method has one, and then nothing changes).
pub fn fade_shares(
    cat: &Catalogue,
    tree: Option<&crate::research::TechTree>,
    research: &crate::research::ResearchState,
    markets: usize,
) -> Vec<Vec<Fixed>> {
    use crate::research::Stage;
    let techs: Vec<Option<usize>> = cat
        .fading
        .iter()
        .map(|k| tree.and_then(|t| t.tech(k)))
        .collect();
    (0..markets)
        .map(|m| {
            techs
                .iter()
                .map(|t| {
                    match t.and_then(|t| research.stage.get(m).and_then(|s| s.get(t)).copied()) {
                        Some(Stage::Diffused) => FADE_DIFFUSED,
                        Some(Stage::Industrial) => FADE_INDUSTRIAL,
                        _ => Fixed::ONE,
                    }
                })
                .collect()
        })
        .collect()
}

/// With `SKIP_IDLE`, a plant running at scale zero (no levels left) is passed over: everything
/// it would add is zero. The tests run both ways. `fade`: the market's [`fade_shares`].
/// A profession's saving rate in market `m`: the precautionary saving of the confidence
/// (`econ::confidence`) on top.
fn save_rate(m: &Market, pi: usize) -> Fixed {
    match m.confidence {
        Some(e) => (SAVE_RATE[pi] + e.precaution).min(Fixed::ONE),
        None => SAVE_RATE[pi],
    }
}

#[allow(clippy::too_many_arguments)]
fn region_orders<const SKIP_IDLE: bool>(
    cat: &Catalogue,
    econ: &Economy,
    r: &Region,
    exists: &[bool],
    national: &[bool],
    split: &[super::state::LocalGood],
    fuel_gathered: Fixed,
    fade: &[Fixed],
    // The mixes at the market's prices, the same for all its states.
    market_mixes: &NeedMixes,
    // Share of the soldiers' group kept in kind (`war::conscript`); zero with the switch off.
    kept: Fixed,
) -> RegionOrders {
    let g = cat.goods.len();
    let m = &econ.markets[r.market as usize];
    let price = super::local::prices_last_week(cat, m, r, national, split);
    let mut demand = vec![Fixed::ZERO; g];
    let mut supply = vec![Fixed::ZERO; g];
    let mut scales = Vec::with_capacity(r.plants.len());
    let own = own_table(cat, r, m);
    for p in &r.plants {
        let (_, method, scale) = plant_run(cat, r, m, p);
        scales.push(scale);
        if SKIP_IDLE && scale == Fixed::ZERO {
            continue;
        }
        for (gi, q) in &method.inputs {
            // Without fading inputs the share is one, and `q × 1` is `q`.
            let q = if method.fading.is_empty() {
                *q
            } else {
                *q * method.input_share(*gi, fade)
            };
            demand[*gi as usize] += q * scale;
        }
        let out_scale = scale * p.input_ratio;
        for (gi, q) in &method.outputs {
            let made = *q * out_scale;
            supply[*gi as usize] += made - made * own.of(cat, method, *gi);
        }
    }
    let staple = subsistence_food(cat, r, m);
    if let Some(grain) = cat.grain {
        supply[grain as usize] += peasant_surplus(m, staple);
    }
    let total = r.population().max(1);
    let mixes = NeedMixes::of_state(cat, market_mixes, &m.price, &price, exists);
    let mut orders = Vec::with_capacity(mixes.goods.len() * r.pops.len());
    let pops = r
        .pops
        .iter()
        .enumerate()
        .map(|(pi, pop)| {
            if pop.size <= 0 {
                return None;
            }
            // What people do not save they mean to spend; a little of the buffer helps when
            // income falls.
            let budget = (pop.income * (Fixed::ONE - save_rate(m, pi))
                + pop.savings.mul_ratio(1, 100))
            .min(pop.savings);
            let kept = if pi == prof::SOLDIER {
                kept
            } else {
                Fixed::ZERO
            };
            let size = pop.size - (kept * pop.size).to_int_round();
            let mut own_food = staple.mul_ratio(size, total);
            if pi == prof::PEASANT {
                own_food += own.food;
            }
            let mut plan = plan_pop(
                cat,
                &mixes,
                size,
                budget.max(Fixed::ZERO),
                own_food,
                Some(super::migration::is_urban(pi)),
                if super::migration::is_urban(pi) {
                    Fixed::ZERO
                } else {
                    fuel_gathered
                },
                &mut orders,
            );
            plan.kept = kept;
            for (gi, q) in &orders[plan.orders.start as usize..plan.orders.end as usize] {
                demand[*gi as usize] += *q;
            }
            Some(plan)
        })
        .collect();
    RegionOrders {
        demand,
        supply,
        pops,
        orders,
        scales,
        own,
    }
}

/// What a market buys this week on top of its plants' and households' orders: the state's
/// purchases, the construction goods and the upkeep. With `Switches::market_orders_trade` (CG1
/// a) it is sought abroad with the rest; off, it joins the demand after trade.
struct MarketExtra {
    demand: Vec<Fixed>,
    orders: Vec<(GoodIx, Fixed)>,
    /// Where the forces' orders are in `orders`, as the budget cut them.
    forces: std::ops::Range<usize>,
    propaganda: Fixed,
}

/// Adds to `sought`, what a market seeks abroad, the tradable goods its forces order.
fn seek_forces(cat: &Catalogue, sought: &mut [Fixed], extra: &MarketExtra) {
    for (g, q) in &extra.orders[extra.forces.clone()] {
        if cat.goods[*g as usize].tradable {
            sought[*g as usize] += *q;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn market_extra(
    cat: &Catalogue,
    m: &Market,
    supply: &[Fixed],
    exists: &[bool],
    upkeep: &[(GoodIx, Fixed)],
    military: Option<&[(GoodIx, Fixed)]>,
    programme: Option<&[(GoodIx, Fixed)]>,
    retool: Option<&[(GoodIx, Fixed)]>,
    admin: Option<(GoodIx, Fixed)>,
    waiting: super::construction::Waiting<'_>,
    propaganda: Option<(&[(GoodIx, i64)], Fixed)>,
    dividend: Option<Fixed>,
) -> MarketExtra {
    // The state's own purchases and construction join the demand.
    let mut demand = vec![Fixed::ZERO; cat.goods.len()];
    let (mut orders, forces_from) = state_orders(cat, m, exists, military, dividend);
    // What follows only appends to the list, so the positions hold.
    let forces = forces_from..orders.len();
    // Paid propaganda (`media`, MD4): part of the civilian goods' money buys it instead.
    let propaganda = propaganda.map_or(Fixed::ZERO, |(basket, want)| {
        crate::media::buy_propaganda(&mut orders, &cat.military, basket, want, &m.price, exists)
    });
    // The offices' computers (`econ::admin`), on top of the basket.
    if let Some((gi, q)) = admin.filter(|(gi, q)| exists[*gi as usize] && q.is_positive()) {
        orders.push((gi, q));
    }
    if let Some(p) = programme {
        orders.extend(
            p.iter()
                .filter(|(g, q)| exists[*g as usize] && q.is_positive()),
        );
    }
    // The retooling of the war economy's levels in conversion (`war::conversion`), on top.
    if let Some(p) = retool {
        orders.extend(
            p.iter()
                .filter(|(g, q)| exists[*g as usize] && q.is_positive()),
        );
    }
    for (gi, q) in &orders {
        demand[*gi as usize] += *q;
    }
    // The state buys everything its schools and hospitals make.
    for &gi in &cat.public_goods {
        demand[gi as usize] += supply[gi as usize];
    }
    if let Some(cg) = cat.construction {
        demand[cg as usize] += super::construction::queue_want(m, waiting);
    }
    for (gi, &left) in m.construction.iter().enumerate() {
        if left > Fixed::ZERO {
            demand[gi] += construction_this_week(left);
        }
    }
    // Capital that found no project still turns over: maintenance, housing, roads.
    for &(gi, q) in upkeep {
        demand[gi as usize] += q;
    }
    MarketExtra {
        demand,
        orders,
        forces,
        propaganda,
    }
}

fn clear_market(
    cat: &Catalogue,
    mut m: Market,
    demand: &[Fixed],
    supply: &[Fixed],
    trade: &[Fixed],
    extra: MarketExtra,
) -> (Market, Vec<(GoodIx, Fixed)>, Fixed) {
    let g = cat.goods.len();
    let mut demand = demand.to_vec();
    for (d, e) in demand.iter_mut().zip(&extra.demand) {
        *d += *e;
    }
    for gi in 0..g {
        let mut s = supply[gi];
        let mut d = demand[gi];
        // Imports (positive) or exports (negative) from the world pool.
        let net = trade[gi];
        if net > Fixed::ZERO {
            s += net;
        } else {
            d -= net;
        }
        m.net_import[gi] = net;
        m.supply[gi] = s;
        m.demand[gi] = d;
        let traded = s.min(d);
        m.buy_ratio[gi] = fill(traded, d);
        m.sell_ratio[gi] = fill(traded, s);
        m.price[gi] = PRICES.next(m.price[gi], cat.goods[gi].base_price, s, d, || {
            (d - s) / s.min(d).max(Fixed::EPSILON)
        });
    }
    (m, extra.orders, extra.propaganda)
}

/// What [`settle_region`] reads of a method that depends only on the catalogue, taken once a
/// week instead of once by plant: each job's weight in the wage bill (`WAGE_WEIGHT × workers`),
/// the reciprocal of their sum, and each input's share in the value of the output (`None` where
/// the input fades with a technology, which depends on the market's [`fade_shares`]). The same
/// operations on the same values as in the loop by plant: the same results.
pub(crate) struct MethodTerms {
    jobs: Vec<(u8, Fixed)>,
    job_divisor: Option<super::trade::Divisor>,
    loss_share: Vec<Option<Fixed>>,
}

/// [`MethodTerms`] by building kind and method.
pub(crate) fn method_terms(cat: &Catalogue) -> Vec<Vec<MethodTerms>> {
    cat.buildings
        .iter()
        .map(|b| {
            b.methods
                .iter()
                .map(|method| MethodTerms {
                    jobs: method
                        .jobs
                        .iter()
                        .map(|(pi, n)| (*pi, WAGE_WEIGHT[*pi as usize] * *n))
                        .collect(),
                    job_divisor: (method.job_weight > Fixed::ZERO)
                        .then(|| super::trade::Divisor::new(method.job_weight.raw() as u64)),
                    loss_share: method
                        .inputs
                        .iter()
                        .map(|(gi, q)| {
                            if method.fading.iter().any(|(x, _)| x == gi) {
                                return None;
                            }
                            Some(input_loss_share(cat, method, *gi, *q))
                        })
                        .collect(),
                })
                .collect()
        })
        .collect()
}

/// Of input `gi` (`q` per level, after fading), its share in the value of the method's output:
/// a shortage of it cuts output by that much.
pub(crate) fn input_loss_share(cat: &Catalogue, method: &Method, gi: GoodIx, q: Fixed) -> Fixed {
    let mut share = fill(q * cat.goods[gi as usize].base_price, method.output_value);
    // Freight: what the plant cannot ship it does not sell.
    if Some(gi) == cat.freight && method.freight > Fixed::ZERO {
        share = share.max(super::local::ACCESS_WEIGHT);
    }
    share
}

/// With `SKIP_IDLE`, a plant at scale zero skips the sums it would add zero to (cost, revenue,
/// output, pay); its input ratio and utilization still move as for any plant, so it restarts
/// where it would have. The tests run both ways. `abroad`: the foreign owners of the region's
/// plants, as (kind, owner market, share of the plant's levels; `ForeignState::owners_in`).
#[allow(clippy::too_many_arguments)]
fn settle_region<const SKIP_IDLE: bool, const ABROAD: bool>(
    cat: &Catalogue,
    m: &Market,
    r: &Region,
    orders: &RegionOrders,
    wage: Fixed,
    v: &View,
    abroad: &[(u16, u16, Fixed)],
    fiscal_capacity: Option<Fixed>,
    fade: &[Fixed],
    owned: &[(u16, i64)],
    terms: &[Vec<MethodTerms>],
    // EW1 (A): what the state's empty manual places raise its wage share by (`econ::scarcity`);
    // 1 with the switch off.
    scarcity: Fixed,
    // OB1b: the soldiers' pay over the soldier's wage (`war::conscript`); 1 with the switch off.
    soldier_pay: Fixed,
    // `Switches::fear_keeps_money`.
    fear_keeps: bool,
    // `Switches::basics_by_own_goods`.
    own_basics: bool,
    // `Switches::state_firm_profit_once`.
    firm_profit_once: bool,
) -> RegionSettlement {
    let laws = m.laws.of(r);
    // The share of the taxes the state's servants here can collect (1 with the switch off), each
    // servant worth what the offices' computers make him (`econ::admin`; 1 without them).
    let collected = match fiscal_capacity {
        Some(worth) => super::levers::collection_with(r, worth),
        None => Fixed::ONE,
    };
    let mut uncollected = Fixed::ZERO;
    let mut wages = [Fixed::ZERO; P];
    let mut owners_industry = Fixed::ZERO;
    let mut owners_land = Fixed::ZERO;
    // Farm profit the land tenure law hands from the landowners to the tenants.
    let mut tenants = Fixed::ZERO;
    let mut pool = Fixed::ZERO;
    // The profit of the state firms (U2), whole to the treasury.
    let mut state_firm_profit = Fixed::ZERO;
    let mut gdp = Fixed::ZERO;
    let mut remit: Vec<(u16, Fixed, Fixed)> = Vec::new();
    let mut plants = Vec::with_capacity(r.plants.len());
    for (i, p) in r.plants.iter().enumerate() {
        // The scale the orders took (the same plant, region and productivity), else its own.
        let b = &cat.buildings[p.kind as usize];
        let method = &b.methods[p.method as usize];
        let scale = match orders.scales.get(i) {
            Some(&s) => s,
            None => plant_run(cat, r, m, p).2,
        };
        let terms = &terms[p.kind as usize][p.method as usize];
        let idle = SKIP_IDLE && scale == Fixed::ZERO;
        let mut cost = Fixed::ZERO;
        let mut cost_base = Fixed::ZERO;
        // Missing inputs cut output by their share in the value of the output (a linear
        // Cobb–Douglas): a shortage of explosives in a mine costs it a tenth, a shortage of ore
        // in a steel mill stops it.
        let output_value = method.output_value;
        let mut loss = Fixed::ZERO;
        for ((gi, q), known) in method.inputs.iter().zip(&terms.loss_share) {
            // A known loss share means the input does not fade: its share is one, `q × 1 = q`.
            let q = &if known.is_some() {
                *q
            } else {
                *q * method.input_share(*gi, fade)
            };
            let base = cat.goods[*gi as usize].base_price;
            if !idle {
                let bought = *q * scale * v.buy[*gi as usize];
                cost += bought * v.price[*gi as usize];
                cost_base += bought * base;
            }
            if output_value > Fixed::ZERO {
                let share = known.unwrap_or_else(|| input_loss_share(cat, method, *gi, *q));
                loss += share * (Fixed::ONE - v.buy[*gi as usize]);
            }
        }
        let input_ratio = (Fixed::ONE - loss).max(Fixed::ZERO);
        let out_scale = scale * p.input_ratio;
        let mut revenue = Fixed::ZERO;
        let mut revenue_base = Fixed::ZERO;
        for (gi, q) in method.outputs.iter().filter(|_| !idle) {
            let made = *q * out_scale;
            let home = made * orders.own.of(cat, method, *gi);
            // The family's own plate counts in GDP at the base price, as a smallholder's does.
            gdp += home * cat.goods[*gi as usize].base_price;
            let sold = (made - home) * v.sell[*gi as usize];
            revenue += sold * v.price[*gi as usize];
            revenue_base += sold * cat.goods[*gi as usize].base_price;
        }
        gdp += revenue_base - cost_base;
        let value_added = revenue - cost;
        // Public services have no owners: all their value added is pay.
        let wage_bill = if b.public || b.informal {
            value_added.max(Fixed::ZERO)
        } else {
            value_added.max(Fixed::ZERO) * super::scarcity::labor_share(b.labor_share, scarcity)
        };
        let profit = value_added - wage_bill;
        let weight_total = method.job_weight;
        if !idle && let Some(d) = &terms.job_divisor {
            // `wage_bill × weight / weight_total`, the division by the method's reciprocal
            // where the dividend is non-negative and fits (`trade::Divisor`), as `/` would.
            for &(pi, weight) in &terms.jobs {
                let part = wage_bill * weight;
                wages[pi as usize] += match part.raw().checked_mul(Fixed::SCALE) {
                    Some(n) if n >= 0 => Fixed::from_raw(d.div_round(n as u64) as i64),
                    _ => part / weight_total,
                };
            }
        }
        // The state's levels of a common plant (`econ::industry`, E0): their share of the
        // profit, or of the loss, is the treasury's, as a state firm's (E2).
        let own = owned
            .iter()
            .find(|e| e.0 == p.kind)
            .map_or(0, |e| e.1.min(p.levels));
        let (theirs, profit_kept) = if own > 0 && p.levels > 0 {
            let s = profit.mul_ratio(own, p.levels);
            (s, profit - s)
        } else {
            (Fixed::ZERO, profit)
        };
        state_firm_profit += theirs;
        if b.state_firm {
            // A state firm's profit, or its loss, is the treasury's (U2).
            state_firm_profit += profit_kept;
        } else if profit_kept > Fixed::ZERO {
            let profit = profit_kept;
            // The foreign owners' share leaves for their funds, less what they reinvest here,
            // which stays in this country's fund as their claim; the rest splits as at home
            // (`docs/foreign-capital.pt-BR.md`, section 8).
            let mut kept = profit;
            for &(_, owner, share) in abroad.iter().filter(|e| ABROAD && e.0 == p.kind) {
                let theirs = crate::foreign_capital::remittance(profit, share, Fixed::ZERO);
                let out = crate::foreign_capital::remittance(
                    profit,
                    share,
                    crate::foreign_capital::REINVESTED,
                );
                kept -= theirs;
                pool += theirs - out;
                match remit.iter_mut().find(|e| e.0 == owner) {
                    Some(e) => {
                        e.1 += out;
                        e.2 += theirs - out;
                    }
                    None => remit.push((owner, out, theirs - out)),
                }
            }
            let profit = kept;
            let to_owners = profit * PAYOUT;
            if b.agriculture {
                // Free tenancy gives the landowners the owners' payout; harsher tenure takes more
                // (out of what would be saved), reform hands the cut to the tenants.
                let rent = (to_owners * laws.landowner_rent).min(profit);
                owners_land += rent;
                tenants += (to_owners - rent).max(Fixed::ZERO);
                pool += profit - to_owners.max(rent);
            } else {
                owners_industry += to_owners;
                pool += profit - to_owners;
            }
        } else {
            pool += profit_kept;
        }
        // Plants follow demand for their main output: they ramp up while everything sells and
        // ease off in step with what goes unsold.
        let fading_main = method
            .outputs
            .first()
            .is_some_and(|(g, _)| cat.fades.get(usize::from(*g)).copied().unwrap_or(false));
        let sold_share = if fading_main && method.outputs.len() > 1 {
            method
                .outputs
                .iter()
                .map(|(gi, _)| v.sell[*gi as usize])
                .max()
                .unwrap_or(Fixed::ONE)
        } else {
            method.outputs.first().map_or(Fixed::ONE, |(gi, _)| {
                // What the family eats has its buyer.
                let home = orders.own.of(cat, method, *gi);
                home + (Fixed::ONE - home) * v.sell[*gi as usize]
            })
        };
        let utilization = if sold_share >= milli(990) {
            (p.utilization + milli(50)).min(Fixed::ONE)
        } else {
            (p.utilization * (sold_share + milli(30))).clamp(milli(50), Fixed::ONE)
        };
        plants.push((input_ratio, profit, value_added, utilization));
    }
    // Owners absent from the state: their dividends go to the country's savings.
    // State firms: the ownership law's share of the owners' payout goes to the state, which
    // books part of it as revenue and reinvests the rest.
    let state_take = owners_industry * laws.state_ownership;
    let state_revenue = state_take * laws.state_profit_to_treasury + state_firm_profit;
    owners_industry -= state_take;
    pool += state_take - state_revenue;
    if firm_profit_once {
        // The state firms' own profit was never in the fund: only the law's share leaves it.
        pool += state_firm_profit;
    }
    if r.pops[prof::CAPITALIST].size > 0 {
        wages[prof::CAPITALIST] += owners_industry;
    } else {
        pool += owners_industry;
    }
    if r.pops[prof::LANDOWNER].size > 0 {
        wages[prof::LANDOWNER] += owners_land;
    } else {
        pool += owners_land;
    }
    if r.pops[prof::PEASANT].size > 0 {
        wages[prof::PEASANT] += tenants;
    } else {
        pool += tenants;
    }
    // Smallholders sell what they grow beyond their own table.
    let staple = subsistence_food(cat, r, m);
    if let Some(grain) = cat.grain {
        let surplus = peasant_surplus(m, staple);
        let sold = surplus * v.sell[grain as usize] * v.price[grain as usize];
        wages[prof::PEASANT] += sold;
        gdp += sold;
    }
    // The state pays its servants from the treasury, at the country's going wage.
    // A treasury that could not borrow pays in arrears (`public::pay_share`).
    let mut payroll = Fixed::ZERO;
    let paid = super::public::pay_share(m);
    // Public pay over the private wage: the rule's, or the one the government fixed (D2).
    let public_pay = m.levers.public_pay();
    for pi in [prof::CIVIL_SERVANT, prof::CLERGY, prof::SOLDIER] {
        let mut pay = wage * WAGE_WEIGHT[pi] * public_pay * workers(r.pops[pi].size) * paid;
        if pi == prof::SOLDIER {
            pay *= soldier_pay;
        }
        wages[pi] += pay;
        payroll += pay;
    }
    // The state's own output is counted at cost, as national accounts do: what it pays its
    // servants, soldiers and clergy.
    gdp += payroll;
    let mut taxes = state_revenue;
    let mut indirect = Fixed::ZERO;
    let mut pops = Vec::with_capacity(P);
    for (pi, pop) in r.pops.iter().enumerate() {
        let gross = wages[pi];
        let mut tax = gross * m.budget.tax_rates[CLASS_OF[pi]] * laws.tax_collection;
        if collected < Fixed::ONE {
            let due = tax;
            tax = due * collected;
            uncollected += due - tax;
        }
        taxes += tax;
        let income = gross - tax;
        let unplaced = orders.pops[pi].as_ref().map_or(Fixed::ZERO, |p| p.unplaced);
        let (spent, satisfaction) = match &orders.pops[pi] {
            Some(plan) => {
                let mut spent = Fixed::ZERO;
                let mut wanted = Fixed::ZERO;
                let range = plan.orders.start as usize..plan.orders.end as usize;
                for (gi, q) in &orders.orders[range] {
                    let money = *q * v.price[*gi as usize];
                    wanted += money;
                    spent += money * v.buy[*gi as usize];
                }
                // What was bought is what was fulfilled.
                let ratio = fill(spent, wanted);
                // Tier 1 by what was found of its own goods: a shortage of banking or of cars is
                // not hunger.
                let basics = if own_basics {
                    let (mut spent, mut wanted) = (Fixed::ZERO, Fixed::ZERO);
                    for (gi, q) in
                        &orders.orders[plan.orders.start as usize..plan.basics_end as usize]
                    {
                        let money = *q * v.price[*gi as usize];
                        wanted += money;
                        spent += money * v.buy[*gi as usize];
                    }
                    fill(spent, wanted)
                } else {
                    ratio
                };
                let mut sat = [Fixed::ZERO; 4];
                for t in 0..4 {
                    sat[t] = if plan.tier_cost[t] <= Fixed::ZERO {
                        Fixed::ONE
                    } else {
                        let got = if t == 0 { basics } else { ratio };
                        fill(plan.tier_planned[t] * got, plan.tier_cost[t])
                    };
                }
                sat[0] = (sat[0] + plan.in_kind).min(Fixed::ONE);
                if plan.kept > Fixed::ZERO {
                    for (t, s) in sat.iter_mut().enumerate() {
                        *s *= Fixed::ONE - plan.kept;
                        if t < 2 {
                            *s += plan.kept;
                        }
                    }
                }
                (spent.min(pop.savings.max(Fixed::ZERO)), sat)
            }
            None => (Fixed::ZERO, [Fixed::ZERO; 4]),
        };
        // Savings go to the country's investment pool; the buffer keeps what was meant for
        // consumption but not spent.
        // The precautionary saving stays in it too with `fear_keeps`, and comes back to
        // consumption as the buffer does ([`region_orders`]); without, it is invested at once, so
        // that fear builds.
        let rate = if fear_keeps {
            SAVE_RATE[pi]
        } else {
            save_rate(m, pi)
        };
        let saved = income * rate;
        // Tax on consumption, out of what is left after buying and saving.
        let before_tax = pop.savings - spent + income - saved;
        let mut consumption_tax = (spent * m.budget.indirect_rate).min(before_tax.max(Fixed::ZERO));
        if collected < Fixed::ONE {
            let due = consumption_tax;
            consumption_tax = due * collected;
            uncollected += due - consumption_tax;
        }
        indirect += consumption_tax;
        let buffer = before_tax - consumption_tax;
        let invested = unplaced.min(buffer).max(Fixed::ZERO);
        pool += saved + invested;
        pops.push((income, buffer - invested, satisfaction));
    }
    // Food the jobless grow for themselves counts in GDP at the base price of grain.
    if let Some(grain) = cat.grain {
        gdp += staple * cat.goods[grain as usize].base_price;
    }
    RegionSettlement {
        pops,
        plants,
        taxes: taxes + indirect,
        indirect,
        firms: state_revenue,
        payroll,
        uncollected,
        pool,
        gdp,
        remit,
    }
}

/// The world pool (trade by pair switched off): each market offers part of its surplus and
/// seeks part of its shortage; what is traded is the smaller side, shared pro rata.
fn world_pool(cat: &Catalogue, supply: &[Vec<Fixed>], demand: &[Vec<Fixed>]) -> Vec<Vec<Fixed>> {
    let g = cat.goods.len();
    let nm = supply.len();
    let mut trade = vec![vec![Fixed::ZERO; g]; nm];
    for gi in 0..g {
        if !cat.goods[gi].tradable {
            continue;
        }
        let mut offered = Fixed::ZERO;
        let mut sought = Fixed::ZERO;
        for mi in 0..nm {
            let gap = supply[mi][gi] - demand[mi][gi];
            if gap > Fixed::ZERO {
                offered += gap * TRADE_REACH;
            } else {
                sought -= gap * TRADE_REACH;
            }
        }
        let traded = offered.min(sought);
        if traded <= Fixed::ZERO {
            continue;
        }
        for mi in 0..nm {
            let gap = supply[mi][gi] - demand[mi][gi];
            trade[mi][gi] = if gap > Fixed::ZERO {
                -(gap * TRADE_REACH * traded / offered)
            } else {
                -gap * TRADE_REACH * traded / sought
            };
        }
    }
    trade
}

/// What trade by pair hands the week: the trade of each market by good, the exports by pair
/// at base prices (seller × markets + buyer) and the month's preferences in its first week.
/// Trade by good, the pairs' values, the month's preferences (first week), the week's customs
/// duties by market (with `customs_duties` and its revenue) and the part of the pairs' values
/// that is services across a customs union (with `union_services` and a union in force).
type PairTrade = (
    Vec<Vec<Fixed>>,
    Vec<Fixed>,
    Option<Vec<Vec<(u16, u16)>>>,
    Option<Vec<Fixed>>,
    Option<Vec<Fixed>>,
);

impl Week {
    /// Trade by pair (`econ::trade`, docs/trade.pt-BR.md): each market offers part of its
    /// surplus and seeks part of its shortage, and every buyer splits what it seeks among the
    /// sellers by what they offer and how much it leans toward each.
    fn trade_by_pair(
        &self,
        ctx: &TickCtx,
        world: &GameWorld,
        supply: &[Vec<Fixed>],
        demand: &[Vec<Fixed>],
    ) -> PairTrade {
        let cat = &*self.cat;
        let econ = &world.econ;
        let g = cat.goods.len();
        let nm = econ.markets.len();
        let reach = Fixed::from_f64_lossy(f64::from(cat.trade.reach));
        let mut trade = vec![vec![Fixed::ZERO; g]; nm];
        let mut trade_value = vec![Fixed::ZERO; nm * nm];
        // Preferences move once a month, in its first week, part of the way toward the cost
        // of arrival (`econ::trade::step`); the clearing uses the month's.
        let geo = self.geo.as_deref();
        let groups = crate::economy::BUILDING_GROUPS.len();
        let date = ctx.date.to_string();
        // The pairs closed this week, once (the closures compare dates as text): the dated
        // closures, the embargoes ordered by governments (CT6) and, with war on, the pairs at war
        // and those a blockade cuts, resolved by the sea graph (CT7).
        let closed = geo.and_then(|g| {
            let mut extra = world.tariffs.embargoes.clone();
            if self.war_closes {
                extra.extend(crate::war::fight::war_pairs(world));
                extra.extend(crate::war::fight::blockaded_pairs(world));
            }
            g.closed_with(&date, nm, &extra)
        });
        let trade_pref = (ctx.date.day <= 7 || econ.trade.pref.is_empty()).then(|| {
            let trade_ix = crate::research::EFFECTS
                .iter()
                .position(|e| *e == "trade")
                .unwrap_or(0);
            let effect: Vec<Fixed> = (0..nm)
                .map(|c| {
                    world
                        .research
                        .effects
                        .get(c)
                        .map_or(Fixed::ZERO, |e| e[trade_ix])
                })
                .collect();
            let gdp: Vec<Fixed> = econ.markets.iter().map(|m| m.gdp_last_year).collect();
            let transport: Vec<Fixed> = econ
                .markets
                .iter()
                .map(|m| {
                    cat.freight.map_or(Fixed::ONE, |f| {
                        m.price[f as usize] / cat.goods[f as usize].base_price
                    })
                })
                .collect();
            let factors = super::trade::FreightFactors::of(&effect, &gdp, &transport);
            // The tariff relations of the agreements in force, when they are kept
            // (`treaties_in_force`); else those of `diplomacy.ron`, the same in 1925.
            let links = self.treaty_tariffs.then(|| {
                let tags: Vec<String> =
                    world.countries.iter().map(|(_, c)| c.tag.clone()).collect();
                world.treaties.tariff_relations(&tags, &date)
            });
            // With gross trade, each buyer's own product is among its sellers, at its price
            // index with no freight nor tariff, weighed by the home bias.
            let home = self
                .gross
                .then(|| Fixed::from_f64_lossy(f64::from(cat.trade.home_bias)));
            let mut eq = super::trade::equilibrium(
                cat,
                geo,
                &econ.markets,
                &factors,
                &date,
                links.as_deref(),
                (
                    home,
                    self.duties.as_deref(),
                    Some(&world.tariffs),
                    closed.as_deref(),
                ),
            );
            // NLD2: (old owner, country born of its secession, weight of the preference).
            if let Some(h) = home.filter(|_| self.secession_trade) {
                let pairs = super::trade::secession_pairs(world, &ctx.date);
                super::trade::secession_preferences(cat, &econ.markets, &pairs, h, &mut eq);
            }
            let lambda = Fixed::from_f64_lossy(f64::from(cat.trade.monthly_step));
            super::trade::step(&econ.trade.pref, &eq, lambda)
        });
        let prefs = trade_pref.as_deref().unwrap_or(&econ.trade.pref);
        let pref_rows = prefs.len();
        let pref_table = super::trade::dense_flat(prefs, nm);
        let is_closed = |s: usize, b: usize| closed.as_ref().is_some_and(|c| c[s * nm + b]);
        // Customs duties: what each market seeks abroad at its tariff (`customs::import_factor`).
        let import_factor: Option<Vec<Fixed>> = self.duties.as_ref().and_then(|d| {
            let e = Fixed::from_f64_lossy(f64::from(cat.trade.customs.elasticity));
            (e > Fixed::ZERO).then(|| {
                econ.markets
                    .iter()
                    .enumerate()
                    .map(|(mi, m)| super::customs::import_factor(d.rate(mi, m), e))
                    .collect()
            })
        });
        // Customs duties by good and pair (`customs::Charge`): the rule's rate, the governments'
        // tables and the relations in force.
        let charge = self
            .duties
            .as_ref()
            .filter(|_| cat.trade.customs.revenue)
            .map(|d| {
                let links = self.treaty_tariffs.then(|| {
                    let tags: Vec<String> =
                        world.countries.iter().map(|(_, c)| c.tag.clone()).collect();
                    world.treaties.tariff_relations(&tags, &date)
                });
                super::customs::Charge {
                    rule: econ
                        .markets
                        .iter()
                        .enumerate()
                        .map(|(mi, m)| d.rate(mi, m))
                        .collect(),
                    tables: &world.tariffs,
                    pairs: super::trade::PairRules::new(geo, &date, links.as_deref(), nm),
                }
            });
        let mut duties = charge.as_ref().map(|_| vec![Fixed::ZERO; nm]);
        // Each tradable good clears on its own, in parallel: the flows are merged after, and the
        // sums are the same integers as one good after the other.
        let sparse = prefs;
        // Each good's duties by buyer, in the good's own thread. Every term is the same product
        // as in one sum; the sums are of integers that never come near the bounds, so adding them
        // by good and then across the goods gives the same totals.
        let duty_of = |value: &[(usize, Fixed)], gi: usize| {
            charge.as_ref().map(|c| {
                let mut d = vec![Fixed::ZERO; nm];
                for &(pair, v) in value.iter() {
                    let (s, b) = (pair / nm, pair % nm);
                    d[b] += v * c.rate(s, b, gi);
                }
                d
            })
        };
        let goods: Vec<Option<GoodFlows>> = (0..g)
            .into_par_iter()
            .map_init(GoodBuffers::default, |buf, gi| {
                if !cat.goods[gi].tradable {
                    return None;
                }
                let k = cat.good_group[gi].map(usize::from);
                let table_of = |bm: usize| {
                    k.map(|k| bm * groups + k)
                        .filter(|&r| r < pref_rows)
                        .map(|r| (r, &pref_table[r * nm..(r + 1) * nm]))
                };
                buf.sellers.clear();
                buf.offered.clear();
                buf.buyers.clear();
                buf.sought.clear();
                for mi in 0..nm {
                    let gap = supply[mi][gi] - demand[mi][gi];
                    if gap > Fixed::ZERO {
                        buf.sellers.push(mi);
                        buf.offered.push(gap * reach);
                    } else if gap < Fixed::ZERO {
                        buf.buyers.push(mi);
                        // A tariff makes imports dearer: the country seeks less abroad.
                        let want = -gap * reach;
                        buf.sought.push(match &import_factor {
                            Some(f) => want * f[mi],
                            None => want,
                        });
                    }
                }
                let mut value = Vec::new();
                if self.gross {
                    let rows = (&pref_table[..], pref_rows, sparse);
                    let at = (gi, cat.goods[gi].base_price, k.map(|k| (k, groups)));
                    let scratch = (&mut buf.want, &mut buf.touched, &mut buf.weights);
                    swap(at, (supply, demand), rows, &is_closed, scratch, &mut value);
                }
                if buf.sellers.is_empty() || buf.buyers.is_empty() {
                    return (!value.is_empty()).then(|| {
                        let duty = duty_of(&value, gi);
                        GoodFlows {
                            gi,
                            sellers: Vec::new(),
                            buyers: Vec::new(),
                            exports: Vec::new(),
                            imports: Vec::new(),
                            value,
                            duty,
                        }
                    });
                }
                // How much each buyer leans toward each seller: the month's preference in the
                // good's group; a buyer with none toward any seller of the good leans equally.
                // A market never buys from itself.
                let (ns, nb) = (buf.sellers.len(), buf.buyers.len());
                buf.pref.clear();
                buf.pref.resize(ns * nb, Fixed::ZERO);
                for (b, &bm) in buf.buyers.iter().enumerate() {
                    let row = &mut buf.pref[b * ns..(b + 1) * ns];
                    let table = table_of(bm).map(|(_, t)| t);
                    let mut any = false;
                    for (s, &sm) in buf.sellers.iter().enumerate() {
                        // A closed pair trades nothing from the week it closes.
                        if sm == bm || is_closed(sm, bm) {
                            continue;
                        }
                        let v = table.map_or(Fixed::ONE, |t| t[sm]);
                        row[s] = v;
                        any |= v > Fixed::ZERO;
                    }
                    if !any {
                        for (s, &sm) in buf.sellers.iter().enumerate() {
                            if sm != bm && !is_closed(sm, bm) {
                                row[s] = Fixed::ONE;
                            }
                        }
                    }
                    // Scaled so that the favourite seller has 1: nothing to do when it already
                    // has (`v / 1 = v`), else `v / top` for every seller, by one reciprocal.
                    let top = row.iter().copied().max().unwrap_or(Fixed::ZERO);
                    if top > Fixed::ZERO && top != Fixed::ONE {
                        super::trade::scale_to(row, top);
                    }
                }
                super::trade::clear_good_flat(&buf.offered, &buf.sought, &buf.pref, &mut buf.clear);
                let base = cat.goods[gi].base_price;
                for s in 0..ns {
                    let row = &buf.clear.flow[s * nb..(s + 1) * nb];
                    for (b, q) in row.iter().enumerate() {
                        if *q > Fixed::ZERO {
                            value.push((buf.sellers[s] * nm + buf.buyers[b], *q * base));
                        }
                    }
                }
                let duty = duty_of(&value, gi);
                Some(GoodFlows {
                    gi,
                    sellers: buf.sellers.clone(),
                    buyers: buf.buyers.clone(),
                    exports: buf.clear.exports.clone(),
                    imports: buf.clear.imports.clone(),
                    value,
                    duty,
                })
            })
            .collect();
        let goods: Vec<GoodFlows> = goods.into_iter().flatten().collect();
        // The value by pair: one block of goods per thread adds its flows into a table of its own,
        // then the tables add up pair by pair, the pairs in parallel. The same exact sums as one
        // good after the other (integers far from the bounds).
        let threads = rayon::current_num_threads().max(1);
        let per = goods.len().div_ceil(threads).max(1);
        let parts: Vec<Vec<Fixed>> = goods
            .par_chunks(per)
            .map(|block| {
                let mut t = vec![Fixed::ZERO; nm * nm];
                for f in block {
                    for &(pair, v) in &f.value {
                        t[pair] += v;
                    }
                }
                t
            })
            .collect();
        if nm > 0 {
            trade_value
                .par_chunks_mut(nm)
                .enumerate()
                .for_each(|(s, row)| {
                    for t in &parts {
                        for (v, &x) in row.iter_mut().zip(&t[s * nm..(s + 1) * nm]) {
                            *v += x;
                        }
                    }
                });
        }
        for f in &goods {
            if let (Some(fd), Some(d)) = (&f.duty, duties.as_mut()) {
                for (d, &v) in d.iter_mut().zip(fd) {
                    *d += v;
                }
            }
            for (k, &mi) in f.sellers.iter().enumerate() {
                trade[mi][f.gi] -= f.exports[k];
            }
            for (k, &mi) in f.buyers.iter().enumerate() {
                trade[mi][f.gi] += f.imports[k];
            }
        }
        let mut services_value = None;
        if self.union_services {
            let tags: Vec<String> = world.countries.iter().map(|(_, c)| c.tag.clone()).collect();
            let pairs = world.treaties.customs_unions(&tags, &date);
            if !pairs.is_empty() {
                let view = UnionView {
                    pairs: &pairs,
                    prefs: (&pref_table, pref_rows),
                    closed: &is_closed,
                    reach,
                };
                let mut services = vec![Fixed::ZERO; nm * nm];
                union_services(cat, (supply, demand), &view, &mut trade, &mut services);
                for (v, s) in trade_value.iter_mut().zip(&services) {
                    *v += *s;
                }
                services_value = Some(services);
            }
        }
        (trade, trade_value, trade_pref, duties, services_value)
    }
}

/// The pairs in a customs union and the week's preferences, for `union_services`.
struct UnionView<'a> {
    /// Pairs bound by a customs union in force, both orders, sorted (`customs_unions`).
    pairs: &'a [(u16, u16)],
    /// The preferences of the month as a flat table, and how many rows it has.
    prefs: (&'a [Fixed], usize),
    closed: &'a dyn Fn(usize, usize) -> bool,
    reach: Fixed,
}

/// Services across a customs union in force (`game::Switches::union_services`,
/// docs/trade.pt-BR.md, section 12): services and finance, which no market sells abroad, trade by
/// pair between two countries bound by a customs union, as the tradable goods do between all.
/// Only the pairs of a union trade them, and only their own surpluses and shortages: Monaco's
/// bank serves France, and nobody else. `services_value`: the pairs' values of the week's
/// services, seller × markets + buyer, at base prices (they join the pairs' trade values).
fn union_services(
    cat: &Catalogue,
    (supply, demand): (&[Vec<Fixed>], &[Vec<Fixed>]),
    view: &UnionView<'_>,
    trade: &mut [Vec<Fixed>],
    services_value: &mut [Fixed],
) {
    let nm = supply.len();
    let groups = crate::economy::BUILDING_GROUPS.len();
    let (pref_table, pref_rows) = view.prefs;
    let in_union = |s: usize, b: usize| view.pairs.binary_search(&(s as u16, b as u16)).is_ok();
    let mut member = vec![false; nm];
    for &(a, _) in view.pairs {
        if let Some(m) = member.get_mut(usize::from(a)) {
            *m = true;
        }
    }
    let (mut sellers, mut offered, mut buyers, mut sought) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut pref: Vec<Fixed> = Vec::new();
    let mut clear = super::trade::ClearBuffers::default();
    for key in ["services", "finance"] {
        let Some(gi) = cat.good(key).map(usize::from) else {
            continue;
        };
        sellers.clear();
        offered.clear();
        buyers.clear();
        sought.clear();
        for mi in (0..nm).filter(|&m| member[m]) {
            let gap = supply[mi][gi] - demand[mi][gi];
            if gap > Fixed::ZERO {
                sellers.push(mi);
                offered.push(gap * view.reach);
            } else if gap < Fixed::ZERO {
                buyers.push(mi);
                sought.push(-gap * view.reach);
            }
        }
        if sellers.is_empty() || buyers.is_empty() {
            continue;
        }
        let k = cat.good_group[gi].map(usize::from);
        let (ns, nb) = (sellers.len(), buyers.len());
        pref.clear();
        pref.resize(ns * nb, Fixed::ZERO);
        for (b, &bm) in buyers.iter().enumerate() {
            let row = &mut pref[b * ns..(b + 1) * ns];
            let table = k
                .map(|k| bm * groups + k)
                .filter(|&r| r < pref_rows)
                .map(|r| &pref_table[r * nm..(r + 1) * nm]);
            let open = |sm: usize| in_union(sm, bm) && !(view.closed)(sm, bm);
            let mut any = false;
            for (s, &sm) in sellers.iter().enumerate() {
                if open(sm) {
                    let v = table.map_or(Fixed::ONE, |t| t[sm]);
                    row[s] = v;
                    any |= v > Fixed::ZERO;
                }
            }
            if !any {
                for (s, &sm) in sellers.iter().enumerate() {
                    if open(sm) {
                        row[s] = Fixed::ONE;
                    }
                }
            }
            let top = row.iter().copied().max().unwrap_or(Fixed::ZERO);
            if top > Fixed::ZERO && top != Fixed::ONE {
                super::trade::scale_to(row, top);
            }
        }
        super::trade::clear_good_flat(&offered, &sought, &pref, &mut clear);
        let base = cat.goods[gi].base_price;
        for s in 0..ns {
            for (b, q) in clear.flow[s * nb..(s + 1) * nb].iter().enumerate() {
                if *q > Fixed::ZERO {
                    services_value[sellers[s] * nm + buyers[b]] += *q * base;
                }
            }
        }
        for (s, &mi) in sellers.iter().enumerate() {
            trade[mi][gi] = -clear.exports[s];
        }
        for (b, &mi) in buyers.iter().enumerate() {
            trade[mi][gi] = clear.imports[b];
        }
    }
}

/// Each market's own balance of its net trade in the week, at its prices (what its buyers paid
/// for the goods that came in, less what its sellers were paid for the goods that left), and
/// its volume of trade.
pub fn trade_balances(cat: &Catalogue, markets: &[Market]) -> (Vec<Fixed>, Vec<Fixed>) {
    let mut balance = vec![Fixed::ZERO; markets.len()];
    let mut volume = vec![Fixed::ZERO; markets.len()];
    for (mi, m) in markets.iter().enumerate() {
        for gi in 0..cat.goods.len() {
            let n = m.net_import[gi];
            if n > Fixed::ZERO {
                balance[mi] += n * m.sell_ratio[gi] * m.price[gi];
                volume[mi] += n * m.price[gi];
            } else if n < Fixed::ZERO {
                balance[mi] += n * m.buy_ratio[gi] * m.price[gi];
                volume[mi] -= n * m.price[gi];
            }
        }
    }
    (balance, volume)
}

/// What trade gives back to each market's pool in a week. The clearing makes buyers pay for the
/// goods that came in, which no plant of the market sold, and pays the plants for the goods that
/// left, which no buyer of the market bought: by itself it takes each market's balance (imports
/// at the share sold times the price, less exports at the share bought times the price) out of
/// its money. The balance goes back to the same pool, so trade makes and destroys no money in
/// any market. Before, only each market's balance less its share of the world's came back, and
/// the world's balance (the gap between importers' and exporters' prices) left the world's
/// money: 0.35 to 0.5 % of world GDP a year (docs/trade.pt-BR.md, section 14). Paying for what
/// changes country is the settlement's (`payments::settle`).
pub fn margin_transfers(cat: &Catalogue, markets: &[Market]) -> Vec<Fixed> {
    trade_balances(cat, markets).0
}

impl System<GameWorld> for Week {
    type Changes = WeekChanges;

    fn name(&self) -> &'static str {
        "economy-week"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Weekly(Weekday::Monday)
    }

    fn access(&self) -> Access {
        let access = Access::new()
            .read(ECON)
            .read(crate::war::WAR)
            .write(ECON)
            .read(crate::research_system::RESEARCH)
            .read(crate::foreign_stakes::FOREIGN)
            .write(crate::foreign_stakes::FOREIGN);
        match self.conscripts {
            // The law of each class under arms and the men of its age.
            Some(_) => access
                .read(crate::polity::POLITY)
                .read(crate::demography::DEMOGRAPHY),
            None => access,
        }
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> WeekChanges {
        let cat = &*self.cat;
        let econ = &world.econ;
        let unlocks = Unlocks::new(cat, ctx.date.year, self.tree.as_deref(), &world.research);
        let exists = &unlocks.goods;
        let stopped = self
            .occupied_works
            .then(|| super::construction::stopped(world))
            .flatten();
        // The occupier's works (OC1): a work goes on while its queue's market holds the land.
        let holders = (self.occupied_works && self.occupier_works)
            .then(|| super::construction::holders(world))
            .flatten();
        // The monuments in works, each with its own least time.
        let pace = self
            .monuments
            .as_ref()
            .map(|s| (s.kind, s.pace(&world.monuments)));
        // The rural households' fuel gathered by market (`econ::biomass`); empty off.
        let biomass = self
            .biomass
            .as_ref()
            .map(|b| super::biomass::shares(b, econ))
            .unwrap_or_default();
        let national = super::local::national(
            cat,
            self.tree.as_deref(),
            &world.research,
            econ.markets.len(),
        );
        let fade = fade_shares(
            cat,
            self.tree.as_deref(),
            &world.research,
            econ.markets.len(),
        );
        let market_mixes: Vec<NeedMixes> = econ
            .markets
            .par_iter()
            .map(|m| NeedMixes::new(cat, &m.price, exists))
            .collect();
        // OB1b: the soldiers' pay and keep in each market's metropole; empty off.
        let conscripts = self
            .conscripts
            .as_ref()
            .map(|k| crate::war::conscript::week(k, world, ctx.date))
            .unwrap_or_default();
        let soldiers_of = |r: &Region| {
            conscripts
                .get(r.market as usize)
                .filter(|_| !r.colony)
                .copied()
                .unwrap_or(crate::war::conscript::SoldierPay::FULL)
        };
        let mut orders: Vec<RegionOrders> = econ
            .regions
            .par_iter()
            .enumerate()
            .map(|(ri, r)| {
                let mi = r.market as usize;
                let gathered = biomass.get(mi).copied().unwrap_or(Fixed::ZERO);
                let split = super::split::of(&world.split_goods, ri);
                region_orders::<true>(
                    cat,
                    econ,
                    r,
                    exists,
                    &national[mi],
                    split,
                    gathered,
                    &fade[mi],
                    &market_mixes[mi],
                    soldiers_of(r).kept,
                )
            })
            .collect();
        // FN1b: the army's transport orders join their regions' demand, where the transport
        // clears state by state.
        let army = cat
            .freight
            .filter(|_| self.army_transport && !world.army_transport.is_empty())
            .and_then(|g| Some((g as usize, super::local::local_index(cat, g)?)));
        if let Some((g, li)) = army {
            for &(r, q) in &world.army_transport.orders {
                let Some(reg) = econ.regions.get(r as usize) else {
                    continue;
                };
                if national[reg.market as usize][li] {
                    continue;
                }
                if let Some(o) = orders.get_mut(r as usize) {
                    o.demand[g] += q;
                }
            }
        }
        let g = cat.goods.len();
        let mut demand = vec![vec![Fixed::ZERO; g]; econ.markets.len()];
        let mut supply = vec![vec![Fixed::ZERO; g]; econ.markets.len()];
        for (r, o) in econ.regions.iter().zip(&orders) {
            let mi = r.market as usize;
            for gi in 0..g {
                demand[mi][gi] += o.demand[gi];
                supply[mi][gi] += o.supply[gi];
            }
        }
        // Local goods clear state by state first; the country-wide buyers get what is left.
        let region_demand: Vec<&[Fixed]> = orders.iter().map(|o| &o.demand[..]).collect();
        let region_supply: Vec<&[Fixed]> = orders.iter().map(|o| &o.supply[..]).collect();
        let mut cleared = super::local::clear(cat, econ, &region_demand, &region_supply, &national);
        // What the army got of its orders, at the state's price, by market.
        let mut army_cost = Vec::new();
        if let Some((_, li)) = army {
            army_cost = vec![Fixed::ZERO; econ.markets.len()];
            for &(r, q) in &world.army_transport.orders {
                let (Some(reg), Some(l)) = (
                    econ.regions.get(r as usize),
                    cleared.regions.get(r as usize).and_then(|x| x.get(li)),
                ) else {
                    continue;
                };
                if !national[reg.market as usize][li] {
                    army_cost[reg.market as usize] += q * l.buy * l.price;
                }
            }
        }
        for (ri, (r, o)) in econ.regions.iter().zip(&orders).enumerate() {
            let mi = r.market as usize;
            for (li, &lg) in cat.local.iter().enumerate() {
                if national[mi][li] {
                    continue;
                }
                let lg = lg as usize;
                demand[mi][lg] -= o.demand[lg];
                supply[mi][lg] += cleared.leftover[ri][li] - o.supply[lg];
            }
        }
        // NLD1: the split goods settle part by part, metropole and colonies; the country-wide
        // buyers get what is left, as with the local goods.
        let mut split = self.split.then(|| {
            super::split::clear(
                cat,
                econ,
                self.split_buyers,
                &world.split_goods,
                &region_demand,
                &region_supply,
                &national,
            )
        });
        if let Some(sc) = &split {
            for (ri, (r, o)) in econ.regions.iter().zip(&orders).enumerate() {
                let mi = r.market as usize;
                for (si, &sg) in cat.split.iter().enumerate() {
                    let Some(l) = sc.regions[ri].get(si) else {
                        continue;
                    };
                    if !l.price.is_positive() {
                        continue;
                    }
                    let sg = sg as usize;
                    demand[mi][sg] -= o.demand[sg];
                    supply[mi][sg] += sc.leftover[ri][si] - o.supply[sg];
                }
            }
        }
        // The stocks join the supply before trade (`econ::stock`); what the markets made
        // themselves caps what they keep.
        let made = self.stock.then(|| supply.clone());
        if self.stock {
            super::stock::offer(cat, &world.stocks, &mut supply);
        }
        let upkeep: Vec<_> = econ.markets.iter().map(|m| upkeep_orders(cat, m)).collect();
        // The state's offices with computers (`econ::admin`): by market, the good, the computers
        // the servants use this week, and what a servant is worth (by the share found last week).
        let offices: Vec<Option<(GoodIx, Fixed, Fixed)>> = (0..econ.markets.len())
            .map(|mi| {
                let rules = self.admin.as_ref()?;
                let (factor, per_thousand) = super::admin::step(rules, &world.research, mi)?;
                let servants: i64 = econ
                    .regions
                    .iter()
                    .filter(|r| r.market as usize == mi)
                    .map(|r| r.pops[super::prof::CIVIL_SERVANT].size)
                    .sum();
                let found = econ.markets[mi]
                    .buy_ratio
                    .get(rules.good as usize)
                    .copied()
                    .unwrap_or(Fixed::ZERO);
                Some((
                    rules.good,
                    per_thousand.mul_ratio(servants, 1000),
                    super::admin::efficiency(factor, found),
                ))
            })
            .collect();
        // Paid propaganda (`media`, MD4): what each government fixed asks this week.
        let propaganda = self.media.as_ref().and_then(|r| r.propaganda.as_ref());
        // What each market buys on top of its plants' and households' orders: the state, the
        // construction goods, the upkeep.
        let extras: Vec<MarketExtra> = econ
            .markets
            .iter()
            .enumerate()
            .map(|(mi, m)| {
                let military = world.war.orders(mi);
                // A nuclear programme buys on top of the budget (`war::programme`).
                let programme = world.war.nuclear.of(mi as u16).map(|p| p.buying.as_slice());
                let retool = self.war_economy.as_ref().and_then(|r| {
                    let money = world.war_economy.retool.get(mi).copied()?;
                    money
                        .is_positive()
                        .then(|| crate::war::conversion::retool_orders(r, money, &m.price))
                });
                let office = offices[mi].map(|o| (o.0, o.1));
                market_extra(
                    cat,
                    m,
                    &supply[mi],
                    exists,
                    &upkeep[mi],
                    military,
                    programme,
                    retool.as_deref(),
                    office,
                    super::construction::Waiting {
                        stopped: stopped.as_deref(),
                        holders: holders.as_deref().map(|h| (h, mi as u16)),
                        slow: pace.as_ref().map(|(kind, of)| (*kind, of.as_slice())),
                    },
                    propaganda.and_then(|p| {
                        crate::media::propaganda_want(p, &world.media, mi, m.gdp_last_year)
                            .map(|want| (p.basket.as_slice(), want))
                    }),
                    self.peace_dividend
                        .then(|| world.dividend.get(mi).copied().unwrap_or(Fixed::ZERO)),
                )
            })
            .collect();
        // CG1 (a) (`Switches::market_orders_trade`): what the state, the works and the upkeep
        // ask is sought abroad with the plants' and households' orders.
        // `Switches::forces_orders_trade`: of it all, only what the forces order. The first rule
        // already seeks that part, so the second adds nothing to it.
        let sought = (self.orders_trade || self.forces_trade).then(|| {
            let mut d = demand.clone();
            for (dm, e) in d.iter_mut().zip(&extras) {
                if !self.orders_trade {
                    seek_forces(cat, dm, e);
                    continue;
                }
                for (gi, (x, y)) in dm.iter_mut().zip(&e.demand).enumerate() {
                    if cat.goods[gi].tradable {
                        *x += *y;
                    }
                }
            }
            d
        });
        let trade_demand = sought.as_ref().unwrap_or(&demand);
        // Trade between markets: by pair when switched on, else the world pool.
        let (trade, trade_value, trade_pref, duties, services_value) = if self.by_pair {
            self.trade_by_pair(ctx, world, &supply, trade_demand)
        } else {
            (
                world_pool(cat, &supply, trade_demand),
                Vec::new(),
                None,
                None,
                None,
            )
        };
        let (mut markets, state_orders): (Vec<Market>, Vec<_>) = econ
            .markets
            .iter()
            .zip(extras)
            .enumerate()
            .map(|(mi, (m, extra))| {
                let (d, s, t) = (&demand[mi], &supply[mi], &trade[mi]);
                let (mut m, orders, spent) = clear_market(cat, m.clone(), d, s, t, extra);
                if let Some((gi, want, worth)) = offices[mi] {
                    m.admin_efficiency = Some(worth);
                    m.admin_computers = Some((want, want * m.buy_ratio[gi as usize]));
                } else if self.admin.is_some() {
                    m.admin_efficiency = Some(Fixed::ONE);
                    m.admin_computers = Some((Fixed::ZERO, Fixed::ZERO));
                }
                m.propaganda_spent = propaganda.map(|_| spent);
                (m, orders)
            })
            .unzip();
        super::local::finish(
            cat,
            econ,
            &mut markets,
            &mut cleared,
            &region_demand,
            &region_supply,
            &national,
        );
        if let Some(sc) = &mut split {
            super::split::finish(
                cat,
                econ,
                &mut markets,
                sc,
                &region_demand,
                &region_supply,
                &national,
            );
        }
        let split = split.map(|sc| sc.regions);
        let no_split: &[super::state::LocalGood] = &[];
        let split_of = |ri: usize| {
            split
                .as_ref()
                .and_then(|s| s.get(ri))
                .map_or(no_split, Vec::as_slice)
        };
        // What the stocks sold goes to the pools, what is left is kept (`econ::stock`).
        let stocks = made.map(|made| {
            markets
                .iter_mut()
                .enumerate()
                .map(|(mi, m)| super::stock::settle(cat, &world.stocks, mi, &made[mi], m))
                .collect::<Vec<_>>()
        });
        let local = cleared.regions;
        let wages = super::monthly::market_wages(econ, self.wage_floor);
        // The state's levels of each region's common plants (`econ::industry`, E0).
        let state_levels = &world.industry.state_levels;
        let owned = |ri: usize| state_levels.get(ri).map_or(&[][..], Vec::as_slice);
        let terms = method_terms(cat);
        // Capital across borders is tested once: off, this is the loop of before it.
        // EW1 (A): each state's wage factor from its empty manual places, before the week moves
        // anyone.
        let scarcity = self
            .wage_by_scarcity
            .then(|| super::scarcity::factors(cat, econ));
        let regions: Vec<RegionSettlement> = if self.foreign_flow {
            let (foreign, year) = (&world.foreign, ctx.date.year);
            econ.regions
                .par_iter()
                .enumerate()
                .zip(orders.par_iter())
                .zip(local.par_iter())
                .map(|(((ri, r), o), l)| {
                    let mi = r.market as usize;
                    let m = &markets[mi];
                    // The foreign owners of the state's plants, in the state's own task: empty
                    // (no allocation) where nobody abroad owns a plant.
                    let mut a = if self.keep_profit {
                        Vec::new()
                    } else {
                        foreign.owners_in(ri as u32, year, |k| r.levels_of(k))
                    };
                    if self.local_payout {
                        for e in &mut a {
                            e.2 *= Fixed::ONE - PAYOUT;
                        }
                    }
                    let v = View::new(cat, m, l, &[]).with_split(cat, split_of(ri));
                    settle_region::<true, true>(
                        cat,
                        m,
                        r,
                        o,
                        wages[mi],
                        &v,
                        &a,
                        self.fiscal_capacity
                            .then(|| offices[mi].map_or(Fixed::ONE, |o| o.2)),
                        &fade[mi],
                        owned(ri),
                        &terms,
                        scarcity.as_ref().map_or(Fixed::ONE, |f| f[ri]),
                        soldiers_of(r).pay,
                        self.fear_keeps_money,
                        self.basics_by_own_goods,
                        self.state_firm_profit_once,
                    )
                })
                .collect()
        } else {
            econ.regions
                .par_iter()
                .enumerate()
                .zip(orders.par_iter())
                .zip(local.par_iter())
                .map(|(((ri, r), o), l)| {
                    let mi = r.market as usize;
                    let m = &markets[mi];
                    let v = View::new(cat, m, l, &[]).with_split(cat, split_of(ri));
                    settle_region::<true, false>(
                        cat,
                        m,
                        r,
                        o,
                        wages[mi],
                        &v,
                        &[],
                        self.fiscal_capacity
                            .then(|| offices[mi].map_or(Fixed::ONE, |o| o.2)),
                        &fade[mi],
                        owned(ri),
                        &terms,
                        scarcity.as_ref().map_or(Fixed::ONE, |f| f[ri]),
                        soldiers_of(r).pay,
                        self.fear_keeps_money,
                        self.basics_by_own_goods,
                        self.state_firm_profit_once,
                    )
                })
                .collect()
        };
        // World price: average of the market prices weighted by volume.
        let world_price = (0..g)
            .map(|gi| {
                let mut num = Fixed::ZERO;
                let mut den = Fixed::ZERO;
                for m in &markets {
                    let v = m.supply[gi].min(m.demand[gi]);
                    num += m.price[gi] * v;
                    den += v;
                }
                if den > Fixed::ZERO {
                    num / den
                } else {
                    cat.goods[gi].base_price
                }
            })
            .collect();
        WeekChanges {
            markets,
            state_orders,
            regions,
            world_price,
            local,
            split,
            upkeep,
            trade_value,
            services_value,
            trade_pref,
            duties,
            stocks,
            army_cost,
        }
    }

    fn apply(&self, ctx: &TickCtx, changes: WeekChanges, world: &mut GameWorld) {
        let stopped = self
            .occupied_works
            .then(|| super::construction::stopped(world))
            .flatten();
        // The occupier's works (OC1): a work goes on while its queue's market holds the land.
        let holders = (self.occupied_works && self.occupier_works)
            .then(|| super::construction::holders(world))
            .flatten();
        // The monuments in works, each with its own least time.
        let pace = self
            .monuments
            .as_ref()
            .map(|s| (s.kind, s.pace(&world.monuments)));
        let cat = &*self.cat;
        let econ = &mut world.econ;
        let levers = &world.levers;
        let year = ctx.date.year;
        // Settlement of the week before (`econ::payments::settle`), before its lines are
        // cleared: the reserves move now, the pools with this week's below.
        let settled = self.settle.as_ref().map(|rules| {
            super::payments::settle(
                rules,
                &econ.markets,
                &world.payments,
                &mut world.reserves,
                year,
            )
        });
        // The balance of payments: a record, out of the hash (`econ::payments`).
        let payments = &mut world.payments;
        payments.begin_week(econ.markets.len(), year);
        // Off, the trade state stays empty and out of the world's hash.
        if self.by_pair {
            let nm = econ.markets.len();
            econ.trade.fit(nm);
            if let Some(p) = changes.trade_pref {
                econ.trade.pref = p;
            }
            for (k, v) in changes.trade_value.iter().enumerate() {
                if *v > Fixed::ZERO {
                    econ.trade.add(k / nm, k % nm, *v);
                }
            }
            payments.record_trade(
                year,
                nm,
                &changes.trade_value,
                changes.services_value.as_deref(),
            );
        }
        if let Some(stocks) = changes.stocks {
            world.stocks.markets = stocks;
        }
        let mut markets = changes.markets;
        if let Some(pools) = settled {
            for (m, p) in markets.iter_mut().zip(pools) {
                m.pool += p;
            }
        }
        // What the clearing took out of each market for its trade goes back to it
        // (`margin_transfers`): trade makes and destroys no money.
        let construction_good = cat.construction;
        let mut done = Vec::new();
        // The share of each market's equipment orders that came this week (`econ::switching`).
        let mut delivered = match world.switching.is_empty() {
            true => Vec::new(),
            false => vec![vec![Fixed::ONE; cat.goods.len()]; markets.len()],
        };
        let transfers = margin_transfers(cat, &markets);
        // Customs duties (`customs::duties`): from the importers' money to the treasury.
        let duties: Option<Vec<Fixed>> = changes.duties.clone().or_else(|| {
            self.duties
                .as_ref()
                .filter(|_| cat.trade.customs.revenue)
                .map(|d| {
                    let rates: Vec<Fixed> = markets
                        .iter()
                        .enumerate()
                        .map(|(mi, m)| d.rate(mi, m))
                        .collect();
                    // With trade by pair, the duty is on every partner's goods, gross trade's
                    // varieties included.
                    let imports = self.by_pair.then(|| {
                        super::customs::imports_by_buyer(&changes.trade_value, markets.len())
                    });
                    super::customs::duties(cat, &markets, &rates, imports.as_deref())
                })
        });
        // The peace dividend's reference follows the military room (DP1).
        if self.peace_dividend {
            world.dividend.resize(markets.len(), Fixed::ZERO);
            for (m, r) in markets.iter().zip(world.dividend.iter_mut()) {
                public::follow_military(m, cat, r);
            }
        }
        for (mi, m) in markets.iter_mut().enumerate() {
            m.pool += transfers[mi];
            // The state pays for the goods it got and for what its schools and hospitals made.
            let goods: Fixed = changes.state_orders[mi]
                .iter()
                .map(|(g, q)| *q * m.buy_ratio[*g as usize] * m.price[*g as usize])
                .sum();
            // The health and education laws say how much of it the treasury pays; the users pay
            // the rest out of their savings.
            let shares = &m.laws.effects[0];
            let can = super::public::pay_share(m);
            let (services, fees) = cat
                .public_goods
                .iter()
                .map(|&g| g as usize)
                .map(|g| {
                    let cost = m.supply[g] * m.sell_ratio[g] * m.price[g];
                    let paid = cost * shares.public_share(g) * can;
                    (paid, cost - paid)
                })
                .fold((Fixed::ZERO, Fixed::ZERO), |(a, b), (p, f)| (a + p, b + f));
            // The transport the army got (FN1b) is a purchase of the state's.
            let goods = goods + changes.army_cost.get(mi).copied().unwrap_or(Fixed::ZERO);
            m.treasury -= goods + services;
            m.pool -= fees;
            m.budget.goods = goods;
            m.budget.services = services;
            m.budget.revenue = Fixed::ZERO;
            m.budget.revenue_indirect = Fixed::ZERO;
            m.budget.revenue_firms = Fixed::ZERO;
            m.budget.payroll = Fixed::ZERO;
            if let Some(d) = &duties {
                super::customs::pay(m, d[mi]);
            }
            m.uncollected = self.fiscal_capacity.then_some(Fixed::ZERO);
            // The building trade delivers points to the queue of works.
            m.budget.works = Fixed::ZERO;
            if let Some(cg) = construction_good {
                let cg = cg as usize;
                // The public works in the order the government fixed (D8).
                if let Some(order) = levers.order(mi) {
                    super::levers::order_queue(m, order);
                }
                let d = super::construction::deliver(
                    m,
                    m.buy_ratio[cg],
                    m.price[cg],
                    super::construction::Waiting {
                        stopped: stopped.as_deref(),
                        holders: holders.as_deref().map(|h| (h, mi as u16)),
                        slow: pace.as_ref().map(|(kind, of)| (*kind, of.as_slice())),
                    },
                );
                m.pool -= d.private_cost;
                m.treasury -= d.public_cost;
                m.budget.works = d.public_cost;
                done.extend(d.done);
            }
            for gi in 0..cat.goods.len() {
                let left = m.construction[gi];
                if left > Fixed::ZERO {
                    let bought = construction_this_week(left) * m.buy_ratio[gi];
                    m.construction[gi] = (left - bought).max(Fixed::ZERO);
                    if let Some(d) = delivered.get_mut(mi) {
                        d[gi] = (bought / left).min(Fixed::ONE);
                    }
                    m.pool -= bought * m.price[gi];
                }
            }
            for &(gi, q) in &changes.upkeep[mi] {
                m.pool -= q * m.buy_ratio[gi as usize] * m.price[gi as usize];
            }
        }
        // The week's duties, kept for the budget's line (a record: no rule reads it).
        let revenue = &mut world.tariffs.revenue;
        revenue.clear();
        revenue.resize(markets.len(), Fixed::ZERO);
        if let Some(d) = &duties {
            for (r, v) in revenue.iter_mut().zip(d) {
                *r = *v;
            }
        }
        // How busy each market was, for its central bank (`money::week`).
        let activity = super::money::activity(cat, &econ.regions, &markets);
        for (r, l) in econ.regions.iter_mut().zip(changes.local) {
            r.local = l;
        }
        if let Some(split) = changes.split {
            world.split_goods = split;
        }
        let mut remitted: Vec<(u16, u16, Fixed, Fixed)> = Vec::new();
        // The metropole's GDP of the week, for the yearly series (`econ::series`).
        let mut metro_gdp = vec![Fixed::ZERO; markets.len()];
        for (r, s) in econ.regions.iter_mut().zip(changes.regions) {
            if !r.colony {
                metro_gdp[r.market as usize] += s.gdp;
            }
            let m = &mut markets[r.market as usize];
            m.treasury += s.taxes - s.payroll;
            m.budget.revenue += s.taxes;
            m.budget.revenue_indirect += s.indirect;
            m.budget.revenue_firms += s.firms;
            m.budget.payroll += s.payroll;
            if let Some(u) = &mut m.uncollected {
                *u += s.uncollected;
            }
            m.pool += s.pool;
            m.gdp_running += s.gdp;
            if self.foreign_flow {
                remitted.extend(
                    s.remit
                        .into_iter()
                        .map(|(o, out, kept)| (o, r.market, out, kept)),
                );
            }
            for (pop, (income, savings, sat)) in r.pops.iter_mut().zip(s.pops) {
                pop.income = income;
                pop.savings = savings;
                pop.satisfaction = sat;
            }
            for (plant, (input_ratio, profit, _va, utilization)) in
                r.plants.iter_mut().zip(s.plants)
            {
                plant.input_ratio = input_ratio;
                plant.utilization = utilization;
                plant.profit = profit;
                plant.losing_weeks = if profit < Fixed::ZERO {
                    plant.losing_weeks.saturating_add(1)
                } else {
                    0
                };
            }
        }
        if self.remit_cap {
            // Diagnostic `cap`: each host lets out at most its ceiling of the week; the owners'
            // parts shrink in proportion and the rest stays with them in the host.
            let mut out_of = vec![Fixed::ZERO; markets.len()];
            for &(_, host, out, _) in &remitted {
                out_of[host as usize] += out;
            }
            for e in &mut remitted {
                let host = e.1 as usize;
                let cap = markets[host].gdp_last_year * crate::foreign_capital::REMIT_CAP_DIAG / 52;
                if out_of[host] > cap && out_of[host] > Fixed::ZERO {
                    let allowed = e.2 * cap / out_of[host];
                    e.3 += e.2 - allowed;
                    e.2 = allowed;
                }
            }
        }
        // Diagnostic `homepayout`: the capitalists of each owner country, for the payout.
        let capitalists: Vec<i64> = if self.home_payout {
            let mut n = vec![0i64; markets.len()];
            for r in econ.regions.iter().filter(|r| !r.colony) {
                n[r.market as usize] += r.pops[prof::CAPITALIST].size;
            }
            n
        } else {
            Vec::new()
        };
        let mut payout = vec![Fixed::ZERO; capitalists.len()];
        for (owner, host, out, kept) in remitted {
            if self.local_payout {
                // The owners' part taken off the stake (`owners_in` above).
                let stayed = (out + kept) * PAYOUT / (Fixed::ONE - PAYOUT);
                world
                    .records
                    .stayed(year, usize::from(host), markets.len(), stayed);
            }
            payments.record_remittance(year, owner as usize, host as usize, out);
            if capitalists.get(owner as usize).is_some_and(|&n| n > 0) {
                let p = out * PAYOUT;
                payout[owner as usize] += p;
                markets[owner as usize].pool += out - p;
            } else {
                markets[owner as usize].pool += out;
            }
            if kept > Fixed::ZERO {
                world.foreign.retain(owner, host, kept);
            }
        }
        if payout.iter().any(|p| *p > Fixed::ZERO) {
            for r in econ.regions.iter_mut().filter(|r| !r.colony) {
                let mi = r.market as usize;
                let size = r.pops[prof::CAPITALIST].size;
                if payout[mi] > Fixed::ZERO && size > 0 {
                    r.pops[prof::CAPITALIST].savings += payout[mi].mul_ratio(size, capitalists[mi]);
                }
            }
        }
        for m in &mut markets {
            let b = &mut m.budget;
            b.revenue_avg += (b.revenue - b.revenue_avg).mul_ratio(1, public::REVENUE_SMOOTHING);
        }
        econ.markets = markets;
        econ.world_price = changes.world_price;
        // The yearly series' running sums (`econ::series`): a record, out of the hash.
        let base: Vec<Fixed> = cat.goods.iter().map(|g| g.base_price).collect();
        world.series.add_week(&base, &econ.markets, &metro_gdp);
        // The sets the households bought (`media`), for the year's stocks.
        if let Some(rules) = &self.media {
            let g = usize::from(rules.electronics);
            let bought: Vec<Fixed> = econ
                .markets
                .iter()
                .map(|m| m.demand[g] * m.buy_ratio[g])
                .collect();
            world.media.add_week(&bought);
            // The stock of paid propaganda (MD4) moves toward what the week bought.
            if let Some(p) = &rules.propaganda {
                let gdp: Vec<Fixed> = econ.markets.iter().map(|m| m.gdp_last_year).collect();
                let spent: Vec<Fixed> = econ
                    .markets
                    .iter()
                    .map(|m| m.propaganda_spent.unwrap_or(Fixed::ZERO))
                    .collect();
                world.media.propaganda_week(p, &spent, &gdp);
            }
        }
        // The gold standard (`econ::gold`): the cover, exits and returns, and what each central
        // bank is asked this week.
        let pegs = self
            .gold
            .as_ref()
            .filter(|_| self.settle.is_some())
            .map(|rules| {
                // FN19a: the AI's choice reads each country's rise of unemployment over a
                // year, measured in the first economy week of each month.
                let player = world
                    .player
                    .and_then(|p| world.countries.iter().position(|(id, _)| id == p));
                if rules.ai.is_some() {
                    let u = super::gold::unemployment(&econ.regions, econ.markets.len());
                    world.ai_currency.measure(ctx.date.month, &u);
                }
                let before = world.gold.events.len();
                let mem = &world.ai_currency;
                let pegs = super::gold::step(
                    rules,
                    &mut world.gold,
                    &world.reserves,
                    &econ.markets,
                    ctx.date,
                    rules.ai.map(|_| super::gold::AiInput {
                        rise: &mem.rise,
                        devalued: &mem.devalued,
                        player,
                    }),
                );
                if rules.ai.is_some() {
                    world.ai_currency.after(&world.gold, before, player);
                }
                pegs
            });
        // Private capital (`econ::capital`): the controls of the week, the rule's where the
        // country holds its parity behind exchange control, and the risk of each parity.
        let capital = self
            .capital
            .as_ref()
            .filter(|_| self.settle.is_some())
            .map(|rules| {
                let n = econ.markets.len();
                let control: Vec<bool> = (0..n)
                    .map(|mi| {
                        world
                            .gold
                            .countries
                            .get(mi)
                            .is_some_and(|s| s.regime == super::gold::Regime::Control)
                    })
                    .collect();
                let seed = world.capital.begin(n, &control);
                let mut risk = match (&self.gold, pegs.is_some()) {
                    (Some(g), true) => super::gold::at_risk(g, &world.gold, rules.risk_band),
                    _ => Vec::new(),
                };
                risk.resize(n, Fixed::ZERO);
                (rules, risk, seed)
            });
        // Prices, central banks and bonds: the treasury's gap becomes debt.
        let abroad = super::money::week(
            econ,
            &activity,
            ctx.date.year,
            pegs.as_deref(),
            capital
                .as_ref()
                .map(|(rules, risk, seed)| super::money::CapitalWeek {
                    rules,
                    state: &mut world.capital,
                    risk,
                    seed: *seed,
                }),
            self.annual_compound,
            self.rate_by_law,
        );
        payments.record_money(year, &abroad);
        if let Some(rule) = &self.private_debt {
            super::private_debt::week(rule, &mut world.private_debt, econ, &abroad.bank_lending);
        }
        if pegs.is_some() {
            // Foreign exchange is worth what its currency's exchange rate moved (PO7).
            super::gold::revalue(&mut world.gold, &mut world.reserves, &econ.markets);
        }
        // The levels whose new equipment came run the new method (TM1).
        if !delivered.is_empty() {
            super::switching::week(cat, econ, &mut world.switching, &delivered);
        }
        // Finished works start running; one paid from abroad becomes its owner's stake.
        let tractors = super::tractor::Methods::new(cat, self.tractor);
        for p in done {
            let r = &mut econ.regions[p.region as usize];
            // A finished monument stands; it is no level.
            if self.monuments.as_ref().is_some_and(|s| s.kind == p.kind) {
                world.monuments.finish(p.region, p.kind, ctx.date, r.market);
                continue;
            }
            r.open_level(p.kind, p.method, self.by_level || tractors.covers(p.kind));
            // A productive level the state paid for is the state's (`econ::industry`, E0).
            // Only the works the government ordered: the rule's railways, roads and housing
            // stay private levels.
            if self.state_industry && p.public && world.industry.take_order(p.region, p.kind) {
                world.industry.add_state_level(p.region as usize, p.kind, 1);
            }
            if self.foreign_flow && !p.public {
                world.foreign.finished(p.region, p.kind, ctx.date.year);
            }
        }
    }
}

/// The goods a pop of `size` would order with `budget` (for calibration tools).
pub fn plan_pop_public(
    cat: &Catalogue,
    prices: &[Fixed],
    year: i32,
    size: i64,
    budget: Fixed,
    in_kind: Fixed,
) -> Vec<(GoodIx, Fixed)> {
    let mixes = NeedMixes::new(cat, prices, &Unlocks::by_year(cat, year).goods);
    let mut orders = Vec::new();
    plan_pop(
        cat,
        &mixes,
        size,
        budget,
        in_kind,
        None,
        Fixed::ZERO,
        &mut orders,
    );
    orders
}

/// The goods a pop of `size` living in town (`urban`) or in the countryside would order.
#[allow(clippy::too_many_arguments)]
pub fn plan_pop_where(
    cat: &Catalogue,
    prices: &[Fixed],
    year: i32,
    size: i64,
    budget: Fixed,
    in_kind: Fixed,
    urban: bool,
    fuel_gathered: Fixed,
) -> Vec<(GoodIx, Fixed)> {
    let mixes = NeedMixes::new(cat, prices, &Unlocks::by_year(cat, year).goods);
    let mut orders = Vec::new();
    plan_pop(
        cat,
        &mixes,
        size,
        budget,
        in_kind,
        Some(urban),
        fuel_gathered,
        &mut orders,
    );
    orders
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The need's quantity by the constant divisor is `mul_ratio`'s, sign and edge included.
    #[test]
    fn per_capita_matches_mul_ratio() {
        let mut x: u64 = 0x2545_F491_4F6C_DD1D;
        for c in 0..100_000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let pc = match c % 4 {
                0 => (x % 100_000) as i64,
                1 => (x % 10_000_000_000) as i64,
                2 => -((x % 1_000) as i64),
                _ => (x >> 1) as i64,
            };
            let size = match c % 3 {
                0 => (x.rotate_left(17) % 100_000_000) as i64,
                1 => (x.rotate_left(9) % 1_000) as i64,
                _ => (x.rotate_left(31) >> 1) as i64,
            };
            let f = Fixed::from_raw(pc);
            assert_eq!(
                per_capita(f, size),
                f.mul_ratio(size, 1_000_000),
                "{pc} {size}"
            );
        }
        assert_eq!(per_capita(Fixed::from_raw(499_999), 1), Fixed::ZERO);
        assert_eq!(per_capita(Fixed::from_raw(500_000), 1), Fixed::from_raw(1));
    }

    /// The mixes laid end to end in one list are the ones built need by need (the reference
    /// below is the old `need_mix`), over the real catalogue and sweeps of prices and goods.
    #[test]
    fn need_mixes_match_the_reference() {
        fn reference(
            cat: &Catalogue,
            need: usize,
            prices: &[Fixed],
            exists: &[bool],
        ) -> (Vec<(GoodIx, Fixed)>, Fixed) {
            let n = &cat.needs[need];
            let options: Vec<(GoodIx, Fixed, Fixed)> = n
                .goods
                .iter()
                .filter(|(g, w)| exists[*g as usize] && *w > Fixed::ZERO)
                .map(|(g, w)| (*g, *w, prices[*g as usize] / *w))
                .collect();
            let Some(cheapest) = options.iter().map(|o| o.2).min() else {
                return (Vec::new(), Fixed::ZERO);
            };
            let weights: Vec<Fixed> = options
                .iter()
                .map(|o| {
                    let r = fill(cheapest, o.2);
                    r * r
                })
                .collect();
            let total: Fixed = weights.iter().copied().sum();
            let mut cost = Fixed::ZERO;
            let mix = options
                .iter()
                .zip(&weights)
                .map(|(o, w)| {
                    let share = *w / total;
                    cost += share * o.2;
                    (o.0, share / o.1)
                })
                .collect();
            (mix, cost)
        }
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let data = crate::data::GameData::load(&root).unwrap();
        let cat = &*data.catalogue;
        let g = cat.goods.len();
        let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        for case in 0..500 {
            let prices: Vec<Fixed> = (0..g)
                .map(|gi| match case % 3 {
                    0 => cat.goods[gi].base_price,
                    1 => Fixed::from_raw((next() % 5_000_000) as i64 + 1),
                    _ => Fixed::from_raw((next() % 1_000) as i64),
                })
                .collect();
            let exists: Vec<bool> = (0..g).map(|_| case % 5 == 0 || next() % 4 != 0).collect();
            let mixes = NeedMixes::new(cat, &prices, &exists);
            let mut goods = 0;
            for i in 0..cat.needs.len() {
                let (mix, cost) = mixes.mix(i);
                let (want, want_cost) = reference(cat, i, &prices, &exists);
                assert_eq!((mix, cost), (&want[..], want_cost), "case {case}, need {i}");
                goods += want.len();
            }
            assert_eq!(mixes.goods.len(), goods);
            // A state that pays other prices for some goods, from the market's mixes.
            let state: Vec<Fixed> = prices
                .iter()
                .map(|p| match next() % 8 {
                    0 => Fixed::from_raw((next() % 5_000_000) as i64 + 1),
                    _ => *p,
                })
                .collect();
            let from_market = NeedMixes::of_state(cat, &mixes, &prices, &state, &exists);
            let alone = NeedMixes::new(cat, &state, &exists);
            assert_eq!(from_market.mixes, alone.mixes, "case {case}");
            assert_eq!(from_market.goods, alone.goods, "case {case}");
        }
    }

    /// The terms taken once by method give what the loop by plant computed: each input's share
    /// in the value of the output, and each job's part of a wage bill, over every method of the
    /// catalogue and a sweep of wage bills from zero to near the top of the range.
    #[test]
    fn method_terms_match_the_loop_by_plant() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let data = crate::data::GameData::load(&root).unwrap();
        let cat = &*data.catalogue;
        let terms = method_terms(cat);
        let mut bills: Vec<Fixed> = (0..2_000).map(Fixed::from_raw).collect();
        let mut x: i64 = 1;
        while x < i64::MAX / 7 {
            bills.extend([x - 1, x, x + 1, x * 3 + 499, x * 5 + 500].map(Fixed::from_raw));
            x *= 7;
        }
        bills.push(Fixed::MAX);
        let mut checked = 0;
        for (b, bt) in cat.buildings.iter().zip(&terms) {
            for (method, t) in b.methods.iter().zip(bt) {
                for ((gi, q), known) in method.inputs.iter().zip(&t.loss_share) {
                    if let Some(share) = known {
                        let q = *q * method.input_share(*gi, &[]);
                        let mut want =
                            fill(q * cat.goods[*gi as usize].base_price, method.output_value);
                        if Some(*gi) == cat.freight && method.freight > Fixed::ZERO {
                            want = want.max(super::super::local::ACCESS_WEIGHT);
                        }
                        assert_eq!(*share, want, "{}.{} input {gi}", b.key, method.key);
                    }
                }
                let Some(d) = &t.job_divisor else {
                    assert!(method.job_weight <= Fixed::ZERO);
                    continue;
                };
                for (&(pi, n), &(tp, weight)) in method.jobs.iter().zip(&t.jobs) {
                    assert_eq!(pi, tp);
                    for &bill in &bills {
                        let want = bill * (WAGE_WEIGHT[pi as usize] * n) / method.job_weight;
                        let part = bill * weight;
                        let got = match part.raw().checked_mul(Fixed::SCALE) {
                            Some(n) if n >= 0 => Fixed::from_raw(d.div_round(n as u64) as i64),
                            _ => part / method.job_weight,
                        };
                        assert_eq!(got, want, "{}.{} job {pi} bill {bill:?}", b.key, method.key);
                        checked += 1;
                    }
                }
            }
        }
        assert!(checked > 10_000, "only {checked} cases");
    }

    /// `state_firm_profit_once` moves only the fund: in every state of 1925, with the plants all
    /// the state's, their profit or loss is the treasury's either way; on, the fund no longer
    /// pays for it. With no state firm nothing changes.
    #[test]
    fn a_state_firms_profit_does_not_leave_the_fund() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let data = crate::data::GameData::load(&root).unwrap();
        let cat = &*data.catalogue;
        let world = data.new_world();
        let econ = &world.econ;
        let unlocks = Unlocks::new(cat, 1925, data.tree.as_deref(), &world.research);
        let national = super::super::local::national(
            cat,
            data.tree.as_deref(),
            &world.research,
            econ.markets.len(),
        );
        let terms = method_terms(cat);
        let (mut gains, mut losses) = (0, 0);
        for r in &econ.regions {
            let nat = &national[r.market as usize];
            let m = &econ.markets[r.market as usize];
            let mixes = NeedMixes::new(cat, &m.price, &unlocks.goods);
            let orders = region_orders::<true>(
                cat,
                econ,
                r,
                &unlocks.goods,
                nat,
                &[],
                Fixed::ZERO,
                &[],
                &mixes,
                Fixed::ZERO,
            );
            let v = View::last_week(cat, m, r, nat);
            // A week with no buyer turns the same plants' profit into a loss.
            let mut unsold = View::last_week(cat, m, r, nat);
            unsold.sell.iter_mut().for_each(|s| *s = Fixed::ZERO);
            let settle = |v: &View, owned: &[(u16, i64)], once: bool| {
                settle_region::<true, false>(
                    cat,
                    m,
                    r,
                    &orders,
                    Fixed::from_int(3),
                    v,
                    &[],
                    None,
                    &[],
                    owned,
                    &terms,
                    Fixed::ONE,
                    Fixed::ONE,
                    false,
                    false,
                    once,
                )
            };
            let all: Vec<(u16, i64)> = r.plants.iter().map(|p| (p.kind, p.levels)).collect();
            for v in [&v, &unsold] {
                assert_eq!(settle(v, &[], false), settle(v, &[], true));
                let (off, mut on) = (settle(v, &all, false), settle(v, &all, true));
                // Every plant is the state's, so all the firm revenue is their own profit.
                assert_eq!(on.pool, off.pool + off.firms);
                gains += usize::from(off.firms > Fixed::ZERO);
                losses += usize::from(off.firms < Fixed::ZERO);
                on.pool = off.pool;
                assert_eq!(off, on);
            }
        }
        assert!(gains > 0 && losses > 0, "{gains} gains, {losses} losses");
    }

    /// `basics_by_own_goods` moves only the satisfaction of tier 1: in every state of 1925, with
    /// no banking to buy, off, the households go short of tier 1; on, they are as well fed as with
    /// the banks open. Short of its own goods, tier 1 falls either way.
    #[test]
    fn a_shortage_of_banking_is_not_hunger() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let data = crate::data::GameData::load(&root).unwrap();
        let cat = &*data.catalogue;
        assert!(
            cat.needs.is_sorted_by_key(|n| n.tier),
            "`PopPlan::basics_end` reads the needs by tier"
        );
        let good = |k: &str| cat.goods.iter().position(|g| g.key == k).unwrap();
        let (finance, grain) = (good("finance"), good("grain"));
        let econ = data.new_world().econ;
        let research = data.new_world().research;
        let unlocks = Unlocks::new(cat, 1925, data.tree.as_deref(), &research);
        let national =
            super::super::local::national(cat, data.tree.as_deref(), &research, econ.markets.len());
        let terms = method_terms(cat);
        let (mut spared, mut hungry) = (0, 0);
        for r in &econ.regions {
            let nat = &national[r.market as usize];
            let m = &econ.markets[r.market as usize];
            let mixes = NeedMixes::new(cat, &m.price, &unlocks.goods);
            let orders = region_orders::<true>(
                cat,
                &econ,
                r,
                &unlocks.goods,
                nat,
                &[],
                Fixed::ZERO,
                &[],
                &mixes,
                Fixed::ZERO,
            );
            let settle = |short: Option<usize>, own: bool| {
                let mut v = View::last_week(cat, m, r, nat);
                v.buy.iter_mut().for_each(|b| *b = Fixed::ONE);
                if let Some(g) = short {
                    v.buy[g] = Fixed::ZERO;
                }
                settle_region::<true, false>(
                    cat,
                    m,
                    r,
                    &orders,
                    Fixed::from_int(3),
                    &v,
                    &[],
                    None,
                    &[],
                    &[],
                    &terms,
                    Fixed::ONE,
                    Fixed::ONE,
                    false,
                    own,
                    false,
                )
            };
            let full = settle(None, false);
            assert_eq!(full, settle(None, true));
            let (off, on) = (settle(Some(finance), false), settle(Some(finance), true));
            let starved = settle(Some(grain), true);
            for (pi, p) in on.pops.iter().enumerate() {
                let (before, all) = (&off.pops[pi], &full.pops[pi]);
                assert_eq!((p.0, p.1, &p.2[1..]), (before.0, before.1, &before.2[1..]));
                assert_eq!(p.2[0], all.2[0]);
                spared += usize::from(before.2[0] < p.2[0]);
                hungry += usize::from(starved.pops[pi].2[0] < all.2[0]);
            }
            assert_eq!((on.pool, on.taxes, on.gdp), (off.pool, off.taxes, off.gdp));
        }
        assert!(spared > 100, "only {spared} pops spared");
        assert!(hungry > 100, "only {hungry} pops hungry without grain");
    }

    /// `fear_keeps_money` moves money and loses none: in every state of 1925 with households in
    /// panic, what leaves the fund's week is in the pops' savings, to the last unit, and nothing
    /// else changes; without fear the switch changes nothing.
    #[test]
    fn scared_households_keep_what_the_fund_loses() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let data = crate::data::GameData::load(&root).unwrap();
        let cat = &*data.catalogue;
        let econ = data.new_world().econ;
        let research = data.new_world().research;
        let unlocks = Unlocks::new(cat, 1925, data.tree.as_deref(), &research);
        let national =
            super::super::local::national(cat, data.tree.as_deref(), &research, econ.markets.len());
        let terms = method_terms(cat);
        let mut moved = 0;
        for scared in [false, true] {
            for r in &econ.regions {
                let nat = &national[r.market as usize];
                let mut m = econ.markets[r.market as usize].clone();
                let mut e = super::super::confidence::Effects::NEUTRAL;
                if scared {
                    e.precaution = milli(100);
                }
                m.confidence = Some(e);
                let mixes = NeedMixes::new(cat, &m.price, &unlocks.goods);
                let orders = region_orders::<true>(
                    cat,
                    &econ,
                    r,
                    &unlocks.goods,
                    nat,
                    &[],
                    Fixed::ZERO,
                    &[],
                    &mixes,
                    Fixed::ZERO,
                );
                let v = View::last_week(cat, &m, r, nat);
                let settle = |keeps: bool| {
                    settle_region::<true, false>(
                        cat,
                        &m,
                        r,
                        &orders,
                        Fixed::from_int(3),
                        &v,
                        &[],
                        None,
                        &[],
                        &[],
                        &terms,
                        Fixed::ONE,
                        Fixed::ONE,
                        keeps,
                        false,
                        false,
                    )
                };
                let (off, on) = (settle(false), settle(true));
                let held = |s: &RegionSettlement| {
                    let savings: Fixed = s.pops.iter().map(|p| p.1).sum();
                    savings + s.pool + s.taxes
                };
                assert_eq!(held(&off), held(&on));
                if scared {
                    assert!(on.pool <= off.pool);
                    moved += usize::from(on.pool < off.pool);
                } else {
                    assert_eq!(off, on);
                }
            }
        }
        assert!(moved > 100, "only {moved} states kept anything");
    }

    /// Skipping plants at scale zero changes nothing: on the 1925 world, with one plant per state
    /// idled (no levels), then brought back to one level after a week idle, the orders and the
    /// settlement of every state are the same with and without the skip.
    #[test]
    fn idle_plants_skip_only_zeros_and_restart_the_same() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let data = crate::data::GameData::load(&root).unwrap();
        let cat = &*data.catalogue;
        let mut world = data.new_world();
        let unlocks = Unlocks::new(cat, 1925, data.tree.as_deref(), &world.research);
        let terms = method_terms(cat);
        let national = super::super::local::national(
            cat,
            data.tree.as_deref(),
            &world.research,
            world.econ.markets.len(),
        );
        let compare = |econ: &Economy| {
            let mut idle = 0;
            let mut settled = Vec::new();
            for (ri, r) in econ.regions.iter().enumerate() {
                let nat = &national[r.market as usize];
                let m = &econ.markets[r.market as usize];
                let mixes = NeedMixes::new(cat, &m.price, &unlocks.goods);
                let skip = region_orders::<true>(
                    cat,
                    econ,
                    r,
                    &unlocks.goods,
                    nat,
                    &[],
                    Fixed::ZERO,
                    &[],
                    &mixes,
                    Fixed::ZERO,
                );
                let full = region_orders::<false>(
                    cat,
                    econ,
                    r,
                    &unlocks.goods,
                    nat,
                    &[],
                    Fixed::ZERO,
                    &[],
                    &mixes,
                    Fixed::ZERO,
                );
                assert_eq!(skip, full, "orders of state {ri}");
                // Short of every good, so that an input's shortfall moves the input ratio.
                let mut v = View::last_week(cat, m, r, nat);
                v.buy.iter_mut().for_each(|b| *b = milli(700));
                let wage = Fixed::from_int(3);
                let s = settle_region::<true, false>(
                    cat,
                    m,
                    r,
                    &skip,
                    wage,
                    &v,
                    &[],
                    None,
                    &[],
                    &[],
                    &terms,
                    Fixed::ONE,
                    Fixed::ONE,
                    false,
                    false,
                    false,
                );
                let f = settle_region::<false, false>(
                    cat,
                    m,
                    r,
                    &full,
                    wage,
                    &v,
                    &[],
                    None,
                    &[],
                    &[],
                    &terms,
                    Fixed::ONE,
                    Fixed::ONE,
                    false,
                    false,
                    false,
                );
                assert_eq!(s, f, "settlement of state {ri}");
                idle += r
                    .plants
                    .iter()
                    .filter(|p| plant_run(cat, r, m, p).2 == Fixed::ZERO)
                    .count();
                settled.push(s);
            }
            (idle, settled)
        };
        // A week idle: the first plant of every state loses its levels, at half use (so the
        // utilization the idle week moves is visible).
        for r in &mut world.econ.regions {
            if let Some(p) = r.plants.first_mut() {
                p.levels = 0;
                p.utilization = milli(500);
            }
        }
        let (idle, settled) = compare(&world.econ);
        assert!(idle >= world.econ.regions.len() / 2, "{idle} idle plants");
        // The week's input ratio and utilization go back to the plants, as the week's apply does,
        // and the idled plants get a level again.
        for (r, s) in world.econ.regions.iter_mut().zip(&settled) {
            for (p, &(input_ratio, _, _, utilization)) in r.plants.iter_mut().zip(&s.plants) {
                p.input_ratio = input_ratio;
                p.utilization = utilization;
            }
            if let Some(p) = r.plants.first_mut() {
                p.levels = 1;
            }
        }
        compare(&world.econ);
    }
}

/// The scratch of one good's clearing, one per worker (`Week::trade_by_pair`).
#[derive(Default)]
struct GoodBuffers {
    sellers: Vec<usize>,
    offered: Vec<Fixed>,
    buyers: Vec<usize>,
    sought: Vec<Fixed>,
    pref: Vec<Fixed>,
    clear: super::trade::ClearBuffers,
    /// Gross trade's wants by pair (`seller × markets + buyer`), zero outside `touched`.
    want: Vec<Fixed>,
    touched: Vec<usize>,
    weights: Vec<(usize, Fixed)>,
}

/// What one good's clearing leaves: each seller's exports and each buyer's imports, and the
/// value of every pair's flow at base prices (`seller × markets + buyer`).
struct GoodFlows {
    gi: usize,
    sellers: Vec<usize>,
    buyers: Vec<usize>,
    exports: Vec<Fixed>,
    imports: Vec<Fixed>,
    value: Vec<(usize, Fixed)>,
    /// The duty each buyer owes on the good's flows (`customs::Charge`), when they are charged.
    duty: Option<Vec<Fixed>>,
}

/// The month's preferences as a dense table (`trade::dense_flat`), its rows, and as kept.
type PrefRows<'a> = (&'a [Fixed], usize, &'a [Vec<(u16, u16)>]);

/// Gross trade's exchange of varieties (`game::Switches::trade_gross`, docs/trade.pt-BR.md,
/// section 14), into `value` (`seller × markets + buyer`, at base prices). Of what a market both
/// makes and uses, it buys abroad the share its preferences give the foreign sellers against its
/// own product (Armington: each seller weighed by what it makes and the buyer's preference, the
/// buyer's own product by the home bias in the month's preference), spread over those sellers
/// by the same weights; of each pair it keeps the part that goes both ways (the smaller of the
/// two directions), so each pair moves no good and no money on net, and only the balances clear
/// physically (`trade::clear_good_flat`).
/// It counts as trade: the pair's flows, the tariff and the influence read it, and a closed pair
/// has none.
fn swap(
    (gi, base, group): (usize, Fixed, Option<(usize, usize)>),
    (supply, demand): (&[Vec<Fixed>], &[Vec<Fixed>]),
    (table, rows, sparse): PrefRows<'_>,
    closed: &dyn Fn(usize, usize) -> bool,
    (want, touched, weights): (&mut Vec<Fixed>, &mut Vec<usize>, &mut Vec<(usize, Fixed)>),
    value: &mut Vec<(usize, Fixed)>,
) {
    let Some((k, groups)) = group else {
        return;
    };
    let nm = supply.len();
    // Each buyer's purchases abroad by seller, in a dense scratch (`seller × markets + buyer`)
    // left at zero outside `touched`; only the part of a pair that goes both ways is kept.
    if want.len() != nm * nm {
        want.clear();
        want.resize(nm * nm, Fixed::ZERO);
    }
    touched.clear();
    for b in 0..nm {
        let both = supply[b][gi].min(demand[b][gi]);
        let r = b * groups + k;
        if both <= Fixed::ZERO || r >= rows {
            continue;
        }
        let t = &table[r * nm..(r + 1) * nm];
        weights.clear();
        let mut foreign = Fixed::ZERO;
        for &(sm, _) in &sparse[r] {
            let sm = usize::from(sm);
            if sm == b || closed(sm, b) || supply[sm][gi] <= Fixed::ZERO {
                continue;
            }
            let w = supply[sm][gi] * t[sm];
            if w > Fixed::ZERO {
                weights.push((sm, w));
                foreign += w;
            }
        }
        if foreign <= Fixed::ZERO {
            continue;
        }
        let abroad = both * (foreign / (foreign + supply[b][gi] * t[b]));
        // `abroad × w / foreign` in one rounding (raw units: `a × w / f`), the reciprocal of
        // `foreign` taken once by buyer and good (`trade::Divisor`).
        let d = super::trade::Divisor::new(foreign.raw() as u64);
        for &(sm, w) in weights.iter() {
            let q = match abroad.raw().checked_mul(w.raw()) {
                Some(n) if n >= 0 => Fixed::from_raw(d.div_round(n as u64) as i64),
                _ => abroad * (w / foreign),
            };
            if q > Fixed::ZERO {
                want[sm * nm + b] = q;
                touched.push(sm * nm + b);
            }
        }
    }
    // The exchange of varieties is the trade that overlaps in a pair: each side sells the other
    // as much of the good as the other sells it, the smaller of the two wants (intra-industry
    // trade, Grubel and Lloyd, 1975). What one side wants beyond that is a balance, which the
    // clearing of shortages already trades; kept here it made a phantom deficit for the market
    // small against its partners and a surplus for the large one (docs/trade.pt-BR.md, section
    // 14). Each pair moves no good and no money on net.
    // Each pair once, from its lower seller, in the order the wants were found (by buyer, then
    // seller): the same order whatever the threads. At most two entries per want, reserved once
    // instead of growing the list by copies.
    value.reserve(2 * touched.len());
    for &kk in touched.iter() {
        let (s, b) = (kk / nm, kk % nm);
        if s > b && want[b * nm + s] > Fixed::ZERO {
            continue;
        }
        let both = want[kk].min(want[b * nm + s]) * base;
        if both > Fixed::ZERO {
            value.push((kk, both));
            value.push((b * nm + s, both));
        }
    }
    for &kk in touched.iter() {
        want[kk] = Fixed::ZERO;
    }
}

#[cfg(test)]
mod swap_tests {
    use super::*;

    #[test]
    fn the_exchange_of_varieties_goes_both_ways_in_every_pair() {
        // Three markets, one good, one group: a large one, a middle one and a small one, all
        // making and using the good; every buyer likes every seller alike.
        let n = 3;
        let supply = vec![
            vec![Fixed::from_int(1000)],
            vec![Fixed::from_int(100)],
            vec![Fixed::from_int(10)],
        ];
        let demand = supply.clone();
        let table = vec![Fixed::ONE; n * n];
        let sparse: Vec<Vec<(u16, u16)>> = (0..n)
            .map(|_| (0..n as u16).map(|s| (s, u16::MAX)).collect())
            .collect();
        let mut value = Vec::new();
        swap(
            (0, Fixed::ONE, Some((0, 1))),
            (&supply, &demand),
            (&table, n, &sparse),
            &|_, _| false,
            (&mut Vec::new(), &mut Vec::new(), &mut Vec::new()),
            &mut value,
        );
        assert!(!value.is_empty(), "some exchange");
        let mut flow = vec![Fixed::ZERO; n * n];
        for (pair, v) in &value {
            flow[*pair] += *v;
        }
        for a in 0..n {
            for b in 0..n {
                assert_eq!(
                    flow[a * n + b],
                    flow[b * n + a],
                    "pair {a}-{b} moves value on net"
                );
            }
            let sold: Fixed = (0..n).map(|b| flow[a * n + b]).sum();
            let bought: Fixed = (0..n).map(|s| flow[s * n + a]).sum();
            assert_eq!(sold, bought, "market {a} has a balance from the exchange");
        }
        // A closed pair exchanges nothing.
        let mut closed = Vec::new();
        swap(
            (0, Fixed::ONE, Some((0, 1))),
            (&supply, &demand),
            (&table, n, &sparse),
            &|s, b| (s, b) == (0, 2) || (s, b) == (2, 0),
            (&mut Vec::new(), &mut Vec::new(), &mut Vec::new()),
            &mut closed,
        );
        assert!(closed.iter().all(|(p, _)| *p != 2 && *p != 2 * n));
    }
}
