//! Monthly systems: labour (jobs and changes of profession), demography, investment.

use std::sync::Arc;

use laplace_schelling::Fixed;
use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use rayon::prelude::*;

use super::catalogue::Catalogue;
use super::prof::{self, P};
use super::state::Region;
use super::week::ECON;
use super::{Unlocks, WORKER_SHARE, fill, livelihood, milli, plant_tfp, workers};
use crate::game::GameWorld;
use crate::records::{HostRoom, Outflow};

// ---------------------------------------------------------------------------------------------
// Labour

/// People move between professions toward open jobs. Each line: target, source, monthly share
/// of the shortage that can move, and whether literacy limits it.
const PROMOTIONS: [(usize, usize, i64, bool); 12] = [
    (prof::FARM_LABORER, prof::PEASANT, 250, false),
    (prof::LABORER, prof::PEASANT, 200, false),
    (prof::SKILLED, prof::LABORER, 120, true),
    (prof::SKILLED, prof::FARM_LABORER, 60, true),
    (prof::CLERK, prof::LABORER, 100, true),
    (prof::ENGINEER, prof::SKILLED, 60, true),
    (prof::ENGINEER, prof::CLERK, 40, true),
    (prof::PROFESSIONAL, prof::CLERK, 50, true),
    (prof::MANAGER, prof::CLERK, 60, true),
    (prof::MANAGER, prof::SKILLED, 40, true),
    (prof::CAPITALIST, prof::MANAGER, 20, false),
    (prof::LANDOWNER, prof::PEASANT, 10, false),
];
/// Schooling a profession asks of who enters it, with schooling by cohort: 0 primary, 1
/// secondary, 2 tertiary; `None` for professions that ask none.
pub const SCHOOLING_ASKED: [Option<usize>; P] = {
    let mut a = [None; P];
    a[prof::SKILLED] = Some(0);
    a[prof::CLERK] = Some(0);
    a[prof::CIVIL_SERVANT] = Some(0);
    a[prof::MANAGER] = Some(1);
    a[prof::ENGINEER] = Some(2);
    a[prof::PROFESSIONAL] = Some(2);
    a
};

/// Workers of a region with at least each level of schooling who do not yet work in a
/// profession that asks for it, given `qualified`, the share of those 15–64 with at least
/// primary, secondary and tertiary (`demography::education`).
pub fn graduates_free(pops: &[(i64, i64)], qualified: [Fixed; 3]) -> [i64; 3] {
    let total: i64 = pops.iter().map(|p| p.0).sum();
    std::array::from_fn(|l| {
        let pool = (Fixed::from_int(workers(total)) * qualified[l]).to_int_floor();
        let taken: i64 = pops
            .iter()
            .enumerate()
            .filter(|(pi, _)| SCHOOLING_ASKED[*pi].is_some_and(|a| a >= l))
            .map(|(_, p)| workers(p.0))
            .sum();
        (pool - taken).max(0)
    })
}

/// Open jobs of each profession that wait for graduates: jobs the plants offer beyond the
/// workers the profession has, in professions whose level of schooling has no free graduates
/// left in the region. What the screen shows as "missing graduates".
pub fn graduates_missing(cat: &Catalogue, r: &Region, qualified: [Fixed; 3]) -> [i64; P] {
    let mut required = [0i64; P];
    for p in r.plants.iter().filter(|p| Some(p.kind) != cat.informal) {
        let m = &cat.buildings[p.kind as usize].methods[p.method as usize];
        for (pi, n) in &m.jobs {
            required[*pi as usize] += *n * p.levels;
        }
    }
    let pops: Vec<(i64, i64)> = r.pops.iter().map(|p| (p.size, 0)).collect();
    let free = graduates_free(&pops, qualified);
    std::array::from_fn(|pi| match SCHOOLING_ASKED[pi] {
        Some(l) if free[l] == 0 => (required[pi] - workers(pops[pi].0)).max(0),
        _ => 0,
    })
}

/// Workers in urban self-employment in market `market` (`BuildingDef::informal`).
pub fn informal_jobs(cat: &Catalogue, econ: &super::Economy, market: usize) -> i64 {
    let Some(k) = cat.informal else { return 0 };
    let per_level = cat.buildings[k as usize].methods[0].workers;
    econ.regions
        .iter()
        .filter(|r| r.market as usize == market)
        .flat_map(|r| r.plants.iter())
        .filter(|p| p.kind == k)
        .map(|p| p.levels * per_level)
        .sum()
}

/// Share of the population the state employs, by profession.
pub(crate) const STATE_SHARE: [(usize, i64); 3] = [
    (prof::CIVIL_SERVANT, 12),
    (prof::SOLDIER, 10),
    (prof::CLERGY, 5),
];

pub struct Labour {
    pub cat: Arc<Catalogue>,
    /// Jobs follow use (`game::Switches::jobs_follow_use`): a plant that sells less than it
    /// could make lays off part of its crew each month, toward the jobs of its levels ×
    /// utilization, instead of paying a full crew out of what it sells.
    pub jobs_follow_use: bool,
    /// NLD4 (`game::Switches::colony_migration_distance`): a move between the metropole and a
    /// colony weighs the distance between them (`econ::migration::plan`).
    pub colony_distance: bool,
    /// MC1 (`game::Switches::colony_one_road`): nobody crosses between the metropole and a
    /// colony by the internal migration (`econ::migration::plan`).
    pub colony_one_road: bool,
    /// D1 (`game::Switches::demob_follows_war`): with forces, the soldier pop takes the whole
    /// gap to the forces' men in the month (the reservists leave their trades in the month of
    /// the call-up and go back to them as each installment comes home), not a tenth of it.
    pub soldiers_follow: bool,
    /// EW1 (B) (`game::Switches::migration_to_vacancy`): the empty manual places pull the
    /// country's migrants (`econ::migration::plan`).
    pub to_vacancy: bool,
    /// PS1 (`game::Switches::savings_follow_people`): who changes profession or state takes
    /// their savings along, by head ([`Purse`]).
    pub savings_follow: bool,
    /// `game::Switches::call_up_from_all`: the soldiers come from every trade of their state and
    /// go back to the trade they left, all of the gap in the month (`econ::called`).
    pub from_all: bool,
    /// `game::Switches::laid_off_wait`, which needs `jobs_follow_use`: a plant keeps its whole
    /// crew down to `BUSY_UTILIZATION`, and whoever it lays off does no street work until hired
    /// again or, slowly, settled there (`livelihood::laid_off`).
    pub laid_off_wait: bool,
    /// DEP1 (`game::Switches::lost_living`): who lost a job or an income from the land is
    /// counted (`econ::livelihood`).
    pub lost_living: bool,
    /// RC1 (`game::Switches::own_food_is_income`): the income from the land takes in the food
    /// the family grows and eats.
    pub own_food: bool,
    /// GT1 (`game::Switches::farm_wage_picks_method`): what the land pays is followed
    /// (`econ::farm_pay`), with the floor of the small markets (`Switches::small_market_wage_floor`)
    /// where nobody is paid for it.
    pub farm_pay: Option<WageFloor>,
}

/// `Switches::small_market_wage_floor`, for whoever reads [`market_wages`].
#[derive(Clone, Copy, Debug)]
pub struct WageFloor(pub bool);

/// Share of the gap between the crew a plant has and the crew its use needs that it lays off
/// in a month: 15 %, a half-life of about four months. Firms hoard labour when orders fall
/// (training, firing costs, hope of recovery) and adjust employment to output with a lag of a
/// few months in manufacturing (Hamermesh, *Labor Demand*, 1993, on dynamic labour demand; Fay and Medoff, AER
/// 75(4), 1985, on labour hoarding in US plants). A design value within that range.
pub const LAYOFF_PER_MONTH: Fixed = milli(150);

/// Jobs a plant fills at its use: the jobs of its levels × utilization, rounded up.
pub(crate) fn jobs_in_use(jobs: i64, utilization: Fixed) -> i64 {
    -(Fixed::from_int(-jobs) * utilization.min(Fixed::ONE)).to_int_floor()
}

pub struct LabourChange {
    pops: Vec<(i64, i64)>,
    /// The pops' savings after the moves (`Labour::savings_follow`); `None`, each pop's savings
    /// are scaled by its size.
    savings: Option<[Fixed; P]>,
    /// Those in uniform by the trade they left (`Labour::from_all`).
    called: Option<[i64; P]>,
    staffing: Vec<Fixed>,
    /// Levels of urban self-employment the town's jobless labourers fill this month.
    informal: Option<i64>,
    /// The laid off not yet hired again (`Labour::laid_off_wait`); `None` with it off.
    laid_off: Option<i64>,
    /// Pioneers: land cleared toward the next level, and the levels they open this month.
    pioneers: (Fixed, Option<(u8, i64)>),
    /// Who came only because of the empty places (`Moves::by_vacancy`), for the records.
    by_vacancy: i64,
}

/// The savings of a region's pops while its people change profession (PS1,
/// `game::Switches::savings_follow_people`). Every move takes its share by head out of the pop
/// left and puts it in the pop joined, also when that one was empty: the region's sum never
/// changes. `None` with the switch off.
struct Purse(Option<[Fixed; P]>);

impl Purse {
    /// `people` go from a pop of `size` (before they leave) to another.
    fn carry(&mut self, from: usize, to: usize, people: i64, size: i64) {
        if let Some(s) = &mut self.0 {
            let part = super::migration::share_by_head(s[from], people, size);
            s[from] -= part;
            s[to] += part;
        }
    }
}

fn move_people(
    pops: &mut [(i64, i64)],
    purse: &mut Purse,
    from: usize,
    to: usize,
    workers_moved: i64,
) {
    if workers_moved <= 0 {
        return;
    }
    let people = (Fixed::from_int(workers_moved) / WORKER_SHARE)
        .to_int_floor()
        .min(pops[from].0);
    purse.carry(from, to, people, pops[from].0);
    pops[from].0 -= people;
    pops[to].0 += people;
}

/// Jobs follow use (`game::Switches::jobs_follow_use`): by profession, the plants hire at once
/// up to the jobs their use needs and lay off a share of the excess a month
/// (`LAYOFF_PER_MONTH`), never above the jobs of their levels. `whole_crew_at` is the use down to
/// which a plant keeps its whole crew: full use, or less with `laid_off_wait`.
fn jobs_after_layoffs(cat: &Catalogue, r: &Region, whole_crew_at: Fixed, required: &mut [i64; P]) {
    let mut in_use = [0i64; P];
    let mut informal = [0i64; P];
    for p in &r.plants {
        let m = &cat.buildings[p.kind as usize].methods[p.method as usize];
        let own = Some(p.kind) == cat.informal;
        for (pi, n) in &m.jobs {
            if own {
                informal[*pi as usize] += *n * p.levels;
            } else {
                in_use[*pi as usize] += jobs_in_use(*n * p.levels, p.utilization / whole_crew_at);
            }
        }
    }
    for pi in 0..P {
        if required[pi] == 0 {
            continue;
        }
        // The crew the plants held last month, without the self-employed.
        let held = (r.pops[pi].employed - informal[pi]).clamp(0, required[pi]);
        required[pi] = crew_next_month(held, in_use[pi]);
    }
}

/// The crew a plant keeps next month: up to what its use needs at once, down by a share of the
/// excess (`LAYOFF_PER_MONTH`, rounded up so that the last worker goes too).
fn crew_next_month(held: i64, target: i64) -> i64 {
    if target >= held {
        target
    } else {
        held - jobs_in_use(held - target, LAYOFF_PER_MONTH)
    }
}

/// The building group a strike against the war stops (`war::antiwar`).
const MILITARY_INDUSTRY: &str = "military_industry";

/// The war industry on strike (`war::antiwar`): `strike` per mille of the staffing of its
/// plants stops. The strikers keep their jobs and their place among the people (the pops are not
/// touched), and the plants run without them.
fn on_strike(cat: &Catalogue, r: &Region, staffing: &mut [Fixed], strike: u16) {
    if strike == 0 {
        return;
    }
    let cut = Fixed::from_ratio(i64::from(strike.min(1000)), 1000);
    for (p, s) in r.plants.iter().zip(staffing.iter_mut()) {
        if cat.buildings[p.kind as usize].group == MILITARY_INDUSTRY {
            *s -= *s * cut;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn labour_region(
    cat: &Catalogue,
    r: &Region,
    moves: &super::migration::Moves,
    soldiers: Option<i64>,
    qualified: Option<[Fixed; 3]>,
    // The use down to which a plant keeps its whole crew; `None`, it never lays off.
    whole_crew_at: Option<Fixed>,
    payroll: Option<[i64; 2]>,
    soldiers_follow: bool,
    savings: Option<[Fixed; P]>,
    mut called: Option<[i64; P]>,
    // The laid off still without work (`Labour::laid_off_wait`).
    waiting: Option<i64>,
) -> LabourChange {
    let mut required = [0i64; P];
    // Self-employment is sized below, from the labourers the plants leave idle.
    for p in r.plants.iter().filter(|p| Some(p.kind) != cat.informal) {
        let m = &cat.buildings[p.kind as usize].methods[p.method as usize];
        for (pi, n) in &m.jobs {
            required[*pi as usize] += *n * p.levels;
        }
    }
    if let Some(use_) = whole_crew_at {
        jobs_after_layoffs(cat, r, use_, &mut required);
    }
    let mut pops: Vec<(i64, i64)> = r.pops.iter().map(|p| (p.size, 0)).collect();
    // Migration first: idle peasants who left for town, and newcomers from other states.
    // Their savings already moved (`migration::carry_savings`).
    super::migration::apply(&mut pops, moves);
    let mut purse = Purse(savings);
    let literacy = r.literacy;
    // The state hires toward its share of the population.
    let total: i64 = pops.iter().map(|p| p.0).sum();
    for (pi, per_mille) in STATE_SHARE {
        // A payroll the government fixed (`econ::levers`, D1) replaces the rule's share of
        // servants and clergy; the soldiers keep theirs.
        let fixed = match (pi, payroll) {
            (prof::CIVIL_SERVANT, Some([s, _])) => Some(s),
            (prof::CLERGY, Some([_, c])) => Some(c),
            _ => None,
        };
        let target = total * fixed.unwrap_or(per_mille) / 1000;
        // With forces, the soldiers are their men, hired and sent home (`war::place_soldiers`).
        let target = match (pi, soldiers) {
            (prof::SOLDIER, Some(men)) => {
                (Fixed::from_int(men) / super::WORKER_SHARE).to_int_round()
            }
            _ => target,
        };
        let mut gap = target - pops[pi].0;
        if let (prof::SOLDIER, Some(_), Some(called)) = (pi, soldiers, called.as_mut()) {
            let sizes: [i64; P] = std::array::from_fn(|i| pops[i].0);
            for (i, n) in super::called::draft(&sizes, called, gap)
                .into_iter()
                .enumerate()
            {
                if n > 0 {
                    purse.carry(i, pi, n, pops[i].0);
                } else {
                    purse.carry(pi, i, -n, pops[pi].0);
                }
                pops[i].0 -= n;
                pops[pi].0 += n;
            }
            continue;
        }
        // The posts of the servants and the clergy in uniform wait for them.
        if let (Some(called), true) = (&called, gap > 0) {
            gap = (gap - called[pi]).max(0);
        }
        // Above a fixed payroll, the excess leaves gradually (retirements, frozen posts,
        // lay-offs) and joins the town's labourers.
        if gap < 0 && fixed.is_some() {
            let n = (-gap / super::levers::PAYROLL_CUT_PER_MONTH)
                .max(1)
                .min(pops[pi].0);
            purse.carry(pi, prof::LABORER, n, pops[pi].0);
            pops[pi].0 -= n;
            pops[prof::LABORER].0 += n;
        }
        // D1: the soldiers follow the forces within the month; off, a tenth of the gap.
        let whole = soldiers_follow && pi == prof::SOLDIER && soldiers.is_some();
        if gap < 0 && pi == prof::SOLDIER && soldiers.is_some() {
            let n = if whole { -gap } else { (-gap / 10).max(1) }.min(pops[pi].0);
            purse.carry(pi, prof::PEASANT, n, pops[pi].0);
            pops[pi].0 -= n;
            pops[prof::PEASANT].0 += n;
        }
        if gap > 0 {
            let src = if pops[prof::PEASANT].0 > gap {
                prof::PEASANT
            } else {
                prof::LABORER
            };
            let n = if whole { gap } else { (gap / 10).max(1) }.min(pops[src].0);
            purse.carry(src, pi, n, pops[src].0);
            pops[src].0 -= n;
            pops[pi].0 += n;
        }
    }
    // Promotions toward open jobs.
    for (to, from, per_mille, needs_letters) in PROMOTIONS {
        let have = workers(pops[to].0);
        let gap = required[to] - have;
        if gap <= 0 {
            continue;
        }
        let mut n = gap * per_mille / 1000;
        match (qualified, SCHOOLING_ASKED[to]) {
            // With schooling by cohort: no more than the graduates of the level still free.
            (Some(q), Some(l)) => n = n.min(graduates_free(&pops, q)[l]),
            (Some(_), None) => {}
            (None, _) => {
                if needs_letters {
                    n = (Fixed::from_int(n) * literacy).to_int_floor();
                }
            }
        }
        let available = workers(pops[from].0) - required[from].min(workers(pops[from].0));
        move_people(&mut pops, &mut purse, from, to, n.min(available).max(0));
    }
    // `laid_off_wait`: the month's lay-offs count before the street takes anybody. The jobless of
    // the other trades are part of the stock; the rest of it are labourers, kept off the street.
    let mut kept = 0;
    let laid_off = waiting.map(|stock| {
        let (mut hired, mut idle, mut others) = (0, 0, 0);
        for pi in livelihood::WAGE_TRADES {
            let w = workers(pops[pi].0);
            let without = (w - required[pi]).max(0);
            hired += w - without;
            idle += without;
            others += if pi == prof::LABORER { 0 } else { without };
        }
        let stock = livelihood::laid_off(stock, livelihood::hands(cat, r), (hired, idle));
        kept = (stock - others).max(0);
        stock
    });
    // Labourers no plant employs work on their own (street trade, domestic service), where
    // the town pays better than the land and has room for them; plants hire them first.
    let informal = cat.informal.map(|k| {
        let per_level = cat.buildings[k as usize].methods[0].workers.max(1);
        if moves.push_back {
            return 0;
        }
        let idle = (workers(pops[prof::LABORER].0) - required[prof::LABORER] - kept).max(0);
        let levels = idle / per_level;
        for (pi, n) in &cat.buildings[k as usize].methods[0].jobs {
            required[*pi as usize] += *n * levels;
        }
        levels
    });
    // Idle workers drift back: to labourers from skilled jobs, to the land from the rest. Jobless
    // labourers stay in town while it pays better than the land and has room for them.
    for pi in [
        prof::FARM_LABORER,
        prof::LABORER,
        prof::SKILLED,
        prof::CLERK,
        prof::ENGINEER,
        prof::PROFESSIONAL,
        prof::MANAGER,
    ] {
        let mut idle = workers(pops[pi].0) - required[pi];
        // A town that pays and has room keeps its jobless.
        if pi == prof::LABORER && !moves.push_back {
            idle = 0;
        }
        if idle > 0 {
            let back = if matches!(
                pi,
                prof::SKILLED | prof::CLERK | prof::ENGINEER | prof::PROFESSIONAL | prof::MANAGER
            ) {
                prof::LABORER
            } else {
                prof::PEASANT
            };
            move_people(&mut pops, &mut purse, pi, back, idle / 10);
        }
    }
    // Employment and staffing.
    let mut fill_rate = [Fixed::ONE; P];
    for pi in 0..P {
        let w = workers(pops[pi].0);
        let employed = if matches!(pi, prof::CIVIL_SERVANT | prof::SOLDIER | prof::CLERGY) {
            w
        } else {
            w.min(required[pi])
        };
        pops[pi].1 = employed;
        fill_rate[pi] = fill(Fixed::from_int(employed), Fixed::from_int(required[pi]));
    }
    let staffing = r
        .plants
        .iter()
        .map(|p| {
            let m = &cat.buildings[p.kind as usize].methods[p.method as usize];
            if m.workers == 0 || p.levels == 0 {
                return Fixed::ZERO;
            }
            let filled: Fixed = m
                .jobs
                .iter()
                .map(|(pi, n)| fill_rate[*pi as usize] * *n)
                .sum();
            filled / m.workers
        })
        .collect();
    LabourChange {
        pops,
        savings: purse.0,
        called,
        staffing,
        informal,
        laid_off,
        pioneers: (r.pioneer_km2, None),
        by_vacancy: moves.by_vacancy,
    }
}

/// Land a pioneer clears with his own labour in a year, km² per idle peasant worker: 1.5 ha.
/// Colonist families on the Transamazon cleared about 10 ha every other year in their first
/// eight years (Walker, Homma, Scatena et al., Revista de Economia e Sociologia Rural 35(2),
/// pp. 121-122); settlers in northern British Columbia, clearing by hand, 2 to 3.7 acres a year
/// per farm (1943-45). Two to three workers a family.
const PIONEER_KM2_PER_WORKER: Fixed = milli(15);

/// Peasants without work or free land clear the state's frontier for their own plot, with
/// their labour and no capital: as far as the land law lets them keep it (`frontier_access`)
/// and as far as transport reaches the place. Returns the land cleared toward the next level
/// and the levels opened, of the staple farm with the most frontier.
pub fn pioneers(cat: &Catalogue, r: &Region, m: &super::Market) -> (Fixed, Option<(u8, i64)>) {
    let Some(farm) = r
        .frontier
        .iter()
        .filter(|f| f.1 > 0 && cat.staple_farms.iter().any(|s| s.0 == f.0))
        .max_by_key(|f| (f.1, std::cmp::Reverse(f.0)))
        .map(|f| f.0)
    else {
        return (r.pioneer_km2, None);
    };
    let km2 = r.level_km2(cat, farm);
    if km2 <= Fixed::ZERO || !super::week::short_of_land(cat, r, m) {
        return (r.pioneer_km2, None);
    }
    let p = &r.pops[prof::PEASANT];
    let idle = (workers(p.size) - p.employed).max(0);
    let reach = cat
        .freight
        .and_then(|g| cat.local.iter().position(|&l| l == g))
        .and_then(|li| r.local.get(li))
        .map_or(Fixed::ONE, |l| l.buy);
    let cleared = PIONEER_KM2_PER_WORKER.mul_ratio(idle, 12) * m.laws.of(r).frontier_access * reach;
    let total = r.pioneer_km2 + cleared;
    let open = r.frontier.iter().find(|f| f.0 == farm).map_or(0, |f| f.1);
    let levels = (total / km2).to_int_floor().min(open);
    (
        total - km2 * levels,
        Some((farm, levels)).filter(|x| x.1 > 0),
    )
}

impl System<GameWorld> for Labour {
    type Changes = Vec<LabourChange>;
    fn name(&self) -> &'static str {
        "economy-labour"
    }
    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 1 }
    }
    fn access(&self) -> Access {
        Access::new()
            .read(ECON)
            .read(crate::war::WAR)
            .write(ECON)
            .read(crate::demography::DEMOGRAPHY)
    }
    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Vec<LabourChange> {
        // Not on the first day: the crews are still the scenario's.
        let waits = self.laid_off_wait && self.jobs_follow_use && ctx.tick > 0;
        let whole_crew_at = self.jobs_follow_use.then_some(if self.laid_off_wait {
            BUSY_UTILIZATION
        } else {
            Fixed::ONE
        });
        let territories = self
            .colony_distance
            .then_some(world.demography.territories.as_slice());
        let vacancy: Option<Vec<Fixed>> = self.to_vacancy.then(|| {
            world
                .econ
                .regions
                .par_iter()
                .map(|r| super::scarcity::vacancy(&self.cat, r))
                .collect()
        });
        let moves = super::migration::plan(
            &self.cat,
            &world.econ,
            territories,
            vacancy.as_deref(),
            self.colony_one_road,
        );
        let savings = self
            .savings_follow
            .then(|| super::migration::carry_savings(&world.econ, &moves));
        world
            .econ
            .regions
            .par_iter()
            .zip(moves.par_iter())
            .enumerate()
            .map(|(ri, (r, mv))| {
                let qualified = crate::demography::education::qualified(world, ri);
                let mut c = labour_region(
                    &self.cat,
                    r,
                    mv,
                    world.war.soldiers(ri),
                    qualified,
                    whole_crew_at,
                    world.econ.markets[r.market as usize].levers.payroll(),
                    self.soldiers_follow,
                    savings.as_ref().map(|s| s[ri]),
                    self.from_all.then(|| world.called.of(ri)),
                    waits.then(|| world.livelihood.of(ri).map_or(0, |l| l.laid_off)),
                );
                if !r.colony {
                    let strike = world.war.antiwar.strike(r.market);
                    on_strike(&self.cat, r, &mut c.staffing, strike);
                }
                c.pioneers = pioneers(&self.cat, r, &world.econ.markets[r.market as usize]);
                c
            })
            .collect()
    }
    fn apply(&self, ctx: &TickCtx, changes: Vec<LabourChange>, world: &mut GameWorld) {
        // Before the hands move: last week's incomes are of the hands that earned them. Not on the
        // first day of a game, when the incomes are still the scenario's.
        if let Some(WageFloor(floor)) = self.farm_pay
            && ctx.tick > 0
        {
            let now =
                super::farm_pay::pay(&self.cat, &world.econ, market_wages(&world.econ, floor));
            world.farm_pay.follow(now);
        }
        let econ = &mut world.econ;
        for m in &mut econ.markets {
            m.gov_workers = 0;
        }
        let mut called = Vec::new();
        let lives = &mut world.livelihood.regions;
        // Not on the first day of a game: the incomes are still the scenario's, not a week's, and the
        // trend would start from them.
        let lost_living = self.lost_living && ctx.tick > 0;
        let waits = self.laid_off_wait && self.jobs_follow_use && ctx.tick > 0;
        if lost_living || waits {
            lives.resize(econ.regions.len(), Default::default());
        }
        world.records.by_vacancy = if self.to_vacancy {
            changes.iter().map(|c| c.by_vacancy).collect()
        } else {
            Vec::new()
        };
        for (ri, (r, c)) in econ.regions.iter_mut().zip(changes).enumerate() {
            if let Some(by) = c.called.filter(|by| by.iter().any(|&n| n > 0)) {
                called.push((ri as u32, by));
            }
            let before = lost_living.then(|| livelihood::hands(&self.cat, r));
            for (pi, (pop, (size, employed))) in r.pops.iter_mut().zip(c.pops).enumerate() {
                if let Some(s) = &c.savings {
                    pop.savings = s[pi];
                } else if pop.size > 0 && size != pop.size {
                    // Each pop's savings scaled by its size: money appears where people arrive
                    // and vanishes where they leave (PS1, `savings_follow_people`, mends it).
                    pop.savings = pop.savings.mul_ratio(size.max(0), pop.size);
                }
                pop.size = size;
                pop.employed = employed;
            }
            for (plant, s) in r.plants.iter_mut().zip(c.staffing) {
                plant.staffing = s;
            }
            if let Some(n) = c.laid_off {
                lives[ri].laid_off = n;
            }
            r.pioneer_km2 = c.pioneers.0;
            if let Some((farm, levels)) = c.pioneers.1 {
                for _ in 0..levels {
                    clear_land(&self.cat, r, farm);
                }
            }
            if let (Some(k), Some(levels)) = (self.cat.informal, c.informal)
                && (levels > 0 || r.plants.iter().any(|p| p.kind == k))
            {
                let p = r.plant_mut(k);
                p.levels = levels;
                p.method = 0;
            }
            if let Some(before) = before {
                let l = &mut lives[ri];
                // With `laid_off_wait` the labour market already kept the month's stock.
                if !waits {
                    l.laid_off =
                        livelihood::laid_off(l.laid_off, before, livelihood::hands(&self.cat, r));
                }
                let m = &econ.markets[usize::from(r.market)];
                let own_food = if self.own_food {
                    super::week::own_food_value(&self.cat, r, m) / r.population().max(1)
                } else {
                    Fixed::ZERO
                };
                livelihood::land(l, r, m, own_food);
            }
            let gov: i64 = [prof::CIVIL_SERVANT, prof::SOLDIER, prof::CLERGY]
                .iter()
                .map(|&p| workers(r.pops[p].size))
                .sum();
            econ.markets[r.market as usize].gov_workers += gov;
        }
        if self.from_all {
            world.called.regions = called;
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Investment

/// Years of the value it adds at base prices that a level costs, where the building has no number
/// of its own (`Building::capital_years`).
pub(crate) const CAPITAL_YEARS: i64 = 3;
/// The least yearly return worth building for.
const MIN_RETURN: Fixed = milli(50);
/// Above the floor, a project must beat the real rate on the country's bonds by this, up to
/// the ceiling.
const RETURN_SPREAD: Fixed = milli(20);
const MAX_HURDLE: Fixed = milli(250);

/// The least return a project needs in market `m`: tight money and risky debt stop building.
pub fn hurdle(m: &super::Market) -> Fixed {
    let real = super::money::real_rate(m) / 100;
    let base = (real + RETURN_SPREAD).clamp(MIN_RETURN, MAX_HURDLE);
    // The confidence (`econ::confidence`): fear raises it, euphoria lowers it below the floor.
    match m.confidence {
        Some(e) => (base + e.hurdle).clamp(Fixed::ZERO, MAX_HURDLE),
        None => base,
    }
}
/// Most new levels a market starts in a month.
const MAX_BUILDS: usize = 400;
/// A quarter of losses closes a level.
const LOSING_WEEKS_TO_CLOSE: u16 = 13;

pub struct Investment {
    pub cat: Arc<Catalogue>,
    pub tree: Option<Arc<crate::research::TechTree>>,
    /// `game::Switches::small_market_wage_floor`.
    pub wage_floor: bool,
    /// `Switches::foreign_flow`: the funds build abroad with what they have left.
    pub foreign_flow: bool,
    /// `Switches::capital_brake`: the braked caps (`foreign_capital::caps`), and a host whose
    /// room of the month does not take one level of a kind is no destination for it.
    pub capital_brake: bool,
    /// `Switches::capital_local_payout`: a fund weighs a site by the share of the profit it
    /// takes (`foreign_capital::LOCAL_PAYOUT_OWNER_SHARE`), not the whole.
    pub local_payout: bool,
    /// `Switches::host_share_risk`: a site's risk grows with its host's foreign share
    /// (`foreign_capital::host_share_premium`).
    pub host_share_risk: bool,
    /// `Switches::capital_by_gap`: what leaves a fund follows the gap in return
    /// (`foreign_capital::by_gap_share`), not the month's leftover.
    pub by_gap: bool,
    /// Diagnostic `crowd` (`foreign_capital::CapitalDiag`): the home builders do not see the
    /// foreign levels and works.
    pub no_crowding: bool,
    /// Diagnostic `norelease` (`foreign_capital::CapitalDiag`): the earnings kept in a host
    /// never go home.
    pub no_release: bool,
    /// `Switches::occupied_works`: no work starts in a region its owner does not hold.
    pub occupied_works: bool,
    /// `Switches::occupier_works` (OC1): the occupier builds railways and roads on the land it
    /// holds.
    pub occupier_works: bool,
    /// `Switches::switch_by_level` (TM1): a new level runs the method it was built for.
    pub by_level: bool,
    /// TR1 (`Switches::tractor_pace_by_gain`): a new farm takes a tractor
    /// only out of the country's quota, else it is worked by hand (`econ::tractor`).
    pub tractor: bool,
    /// `Switches::fixed_methods`: new plants of a kind whose method is fixed run it.
    pub fixed_methods: bool,
    /// `Switches::state_industry`: the state's plants start on the country's method.
    pub state_industry: bool,
    /// `Switches::construction_loop_fix`: the committed money counts the construction goods at
    /// base price, and a maker of a construction good the market is short of is not held back
    /// by it ([`short_maker`]).
    pub loop_fix: bool,
    /// `Switches::fear_keeps_money`: the investors' fear holds back the fund's new works.
    pub fear_keeps: bool,
    /// The peace dividend (`Switches::peace_dividend`, DP1): its works' part joins the public
    /// works' budget.
    pub dividend: Option<Arc<super::public::DividendRule>>,
    /// `Switches::schools_on_account`: a school starts on the next months' education shares.
    pub schools_on_account: bool,
    /// `Switches::own_input_fix`: a plant short of its own output as input can still be built.
    pub own_input: bool,
    /// `Switches::method_by_input_loss` (CG1 b).
    pub input_loss: bool,
    /// `Switches::confidence` (C3): the private debt of the levels that close for their losses
    /// is written off, the banks' loss.
    pub private_default: bool,
    /// EW1 (A) (`Switches::wage_by_scarcity`): new plants weigh the state's dearer hands and may
    /// hire away from the old ones (`econ::scarcity`).
    pub scarcity: bool,
    /// EF1 (`Switches::builder_from_goods`, `econ::last_plant`): a country without a building
    /// trade raises its first builder from goods and hands.
    pub builder_from_goods: bool,
    /// `Switches::new_level_family_hours` with `Switches::family_hours_unpaid`: a new farm level
    /// counts no wage for the idle peasants who would work it ([`family_at_hand`]).
    pub family_hours: bool,
    /// `Switches::farm_levels_put_back` (GT5): a farm short of levels on its open land puts up
    /// several a month ([`put_back`]).
    pub put_back: bool,
    /// GT5 (`Switches::hand_farms_last`): the farms the fund has no wear to make good for
    /// (`last_plant::mend`).
    pub hand_farms: bool,
}

/// GT5: the levels a farm puts up in a month when its open land is `short` of so many: a twelfth
/// of them, as far as the `idle` peasants can work them at `hands` a level; one at least, which
/// is what every plant may ask for.
pub fn put_back(short: i64, hands: i64, idle: i64) -> i64 {
    ((short + 11) / 12).min(idle / hands.max(1)).max(1)
}

/// The hands of a new level of `b` that cost no wage: the farm families its hand-worked method
/// feeds, as many as sit idle in the state. They eat whether they work or not.
pub fn family_at_hand(b: &super::catalogue::Building, idle_peasants: i64) -> i64 {
    let family = b.methods.iter().map(|m| m.family_hands()).max();
    family.unwrap_or(0).min(idle_peasants).max(0)
}

impl Investment {
    /// The state's factories (`Switches::state_industry`), with what picks their method.
    fn state_rule(&self) -> Option<StateRule> {
        self.state_industry.then_some(StateRule {
            fixed_methods: self.fixed_methods,
            wage_floor: self.wage_floor,
            tractor: self.tractor,
        })
    }
}

/// The state's factories are on (`Switches::state_industry`, `econ::industry`): what picks the
/// method of a new one.
#[derive(Clone, Copy, Debug)]
pub struct StateRule {
    /// `Switches::fixed_methods`.
    pub fixed_methods: bool,
    /// `Switches::small_market_wage_floor`.
    pub wage_floor: bool,
    /// TR1 (`Investment::tractor`): the state's farm starts by hand unless the government fixed
    /// the tractor, and takes one up with the others.
    pub tractor: bool,
}

/// [`market_method`], by hand where the tractor has a quota (TR1) and no order fixed it.
pub fn state_method(
    cat: &Catalogue,
    world: &GameWorld,
    unlocks: &Unlocks<'_>,
    q: &super::levers::WorkRequest,
    b: &super::catalogue::Building,
    rule: &StateRule,
) -> Option<u8> {
    let method = market_method(cat, world, unlocks, q, b, rule)?;
    let quota = rule.tractor
        && super::tractor::Methods::new(cat, true).uses(q.kind, method)
        && !(rule.fixed_methods
            && world.industry.fixed(usize::from(q.market), q.kind) == Some(method));
    Some(if quota { 0 } else { method })
}

/// The method a state level asked for in `q` runs (`econ::industry`, E1): its plant's, or for a
/// new plant the method fixed for the kind, else the one most of the country's plants of the
/// kind run, else the market's best.
fn market_method(
    cat: &Catalogue,
    world: &GameWorld,
    unlocks: &Unlocks<'_>,
    q: &super::levers::WorkRequest,
    b: &super::catalogue::Building,
    rule: &StateRule,
) -> Option<u8> {
    let econ = &world.econ;
    let (mi, kind) = (usize::from(q.market), usize::from(q.kind));
    let r = econ.regions.get(q.region as usize)?;
    if let Some(p) = r.plants.iter().find(|p| p.kind == q.kind && p.levels > 0) {
        return Some(p.method);
    }
    let m = econ.markets.get(mi)?;
    let tfp = super::plant_tfp(r, m, b);
    let wage = market_wages(econ, rule.wage_floor)
        .get(mi)
        .copied()
        .unwrap_or(Fixed::ZERO);
    let wage = world.farm_pay.wage_for(b, mi, wage);
    if let Some(fixed) = fixed_method(
        cat,
        world,
        rule.fixed_methods,
        kind,
        unlocks,
        mi,
        &m.price,
        &m.buy_ratio,
        tfp,
        wage,
    ) {
        return fixed.map(|(me, _)| me);
    }
    let mut by_method = vec![0i64; b.methods.len()];
    for r in econ.regions.iter().filter(|r| usize::from(r.market) == mi) {
        for p in r.plants.iter().filter(|p| p.kind == q.kind) {
            if let Some(n) = by_method.get_mut(usize::from(p.method)) {
                *n += p.levels;
            }
        }
    }
    let most = (0..by_method.len())
        .filter(|&me| by_method[me] > 0)
        .max_by_key(|&me| (by_method[me], std::cmp::Reverse(me)));
    if let Some(me) = most {
        return Some(me as u8);
    }
    best_method(cat, kind, unlocks, mi, &m.price, &m.buy_ratio, tfp, wage).map(|(me, _)| me)
}

#[derive(Clone)]
pub struct Build {
    region: usize,
    kind: u16,
    method: u8,
    /// The method worked by hand, for a farm that waits for the country's quota of tractors
    /// (`econ::tractor`); `None` where `method` needs none. It costs the same to build.
    by_hand: Option<u8>,
    /// Equipment bought directly, and construction points for the queue.
    goods: Vec<(u16, Fixed)>,
    points: Fixed,
    cost: Fixed,
    /// The farm (`FARMS` index) whose land this level clears from pasture or forest.
    clears: Option<u8>,
    /// The market whose fund pays for a level built abroad; `None` at home.
    owner: Option<u16>,
    /// Paid with the earnings the owner keeps in the host, already in the host's fund.
    from_retained: bool,
}

pub struct InvestmentChanges {
    builds: Vec<Build>,
    /// Levels of `builds` that take a tractor out of the quota, by market (`econ::tractor`).
    crossed: Vec<i64>,
    /// Money each market's pool has left this month after the works it started at home: the
    /// reading point for capital that crosses borders (not applied; the hash does not see it).
    pub leftover: Vec<Fixed>,
    /// Plants that close levels for their losses: state, kind, method.
    closes: Vec<(usize, u16, u8)>,
    public: Vec<super::state::Project>,
    /// Productive works the government ordered this month (`econ::industry`): (region, kind).
    ordered: Vec<(u32, u16)>,
    /// The occupier's works on the land it holds (OC1): (occupier, work).
    abroad: Vec<(u16, super::state::Project)>,
    /// The month's upkeep of the plants (`Switches::upkeep_replaces_wear`).
    mended: super::last_plant::Mended,
    /// What moved or held the money the funds offered abroad, for the records.
    outflows: Vec<Outflow>,
    rooms: Vec<HostRoom>,
}

/// Value added per level per week at base prices of a method (used for capital cost).
pub(crate) fn base_value_added(cat: &Catalogue, kind: usize, method: usize) -> Fixed {
    cat.buildings[kind].methods[method]
        .value_added(|g| cat.goods[g].base_price)
        .max(Fixed::ZERO)
}

/// Capital of a level of `kind` that adds `value` a week: the building's own years of it, or
/// `CAPITAL_YEARS`.
fn capital_of(cat: &Catalogue, kind: usize, value: Fixed) -> Fixed {
    match cat.buildings[kind].capital_years {
        Some(years) => value * (years * 52),
        None => value * (52 * CAPITAL_YEARS),
    }
}

/// Capital a level of `method` costs: some years ([`capital_of`]) of the value it adds at base
/// prices and at the productivity `tfp` it will run with. A level that makes more needs more machines: the
/// capital-output ratio, not the capital per level, is alike across countries.
pub fn level_capital(cat: &Catalogue, kind: usize, method: usize, tfp: Fixed) -> Fixed {
    capital_of(cat, kind, base_value_added(cat, kind, method) * tfp)
}

/// Capital a level of `method` costs to build or to switch to. Where the building declares
/// capital by method (`Method::capital`), the first method's level times the method's share:
/// a nuclear plant costs more than a gas turbine for the same work. Elsewhere, as before:
/// `level_capital` of the method.
pub fn method_capital(cat: &Catalogue, kind: usize, method: usize, tfp: Fixed) -> Fixed {
    match cat.buildings[kind].methods[method].capital {
        Some(share) => level_capital(cat, kind, 0, tfp) * share,
        None => level_capital(cat, kind, method, tfp),
    }
}

/// What the choice of method weighs: the profit of a level over the capital it ties up, where
/// the building declares capital by method; the profit itself elsewhere.
pub fn method_score(m: &super::catalogue::Method, profit: Fixed) -> Fixed {
    match m.capital {
        Some(share) => profit / share,
        None => profit,
    }
}

/// Average weekly pay of a worker in each market: what a method that needs fewer hands saves.
/// With `floor` (`game::Switches::small_market_wage_floor`), a market too small to have a wage
/// of its own reads the lowest of the others.
pub fn market_wages(econ: &crate::econ::Economy, floor: bool) -> Vec<Fixed> {
    let (wages, hands) = wages_and_hands(econ);
    market_wages_of(wages, &hands, floor)
}

/// [`market_wages`] from the markets' average pay and hands in jobs ([`wages_and_hands`]).
fn market_wages_of(mut wages: Vec<Fixed>, hands: &[i64], floor: bool) -> Vec<Fixed> {
    // A market with fewer workers than a few plant levels (San Marino, Andorra, Liechtenstein
    // in 1925) has no wage of its own to read: its two or three plants run at the floor of use
    // with full crews and pay almost nothing. Its people could work across the border, so it
    // reads the lowest wage among the markets with a reading when its own is lower.
    if !floor {
        return wages;
    }
    let floor = wages
        .iter()
        .zip(hands)
        .filter(|(w, h)| **h >= MIN_HANDS_FOR_A_WAGE && **w > Fixed::ZERO)
        .map(|(w, _)| *w)
        .min();
    // In full below half the threshold, fading linearly to nothing at it: a market that grows
    // past it from one month to the next sees no jump in its wage.
    if let Some(floor) = floor {
        for (w, h) in wages.iter_mut().zip(hands) {
            *w = small_market_wage(*w, floor, *h);
        }
    }
    wages
}

/// Fewest workers in jobs for a market's average wage to count as a reading: below it (the
/// microstates, a few thousand people) the average of a handful of jobs is noise.
pub const WAGE_READING_HANDS: i64 = 10_000;

/// The wage a foreign fund expects to pay in each market: the market's own where it has a
/// reading ([`WAGE_READING_HANDS`]), else the lowest wage among the markets that have one. A
/// country with no reading does not offer labour for free.
pub fn site_wages(econ: &crate::econ::Economy) -> Vec<Fixed> {
    let (wages, hands) = wages_and_hands(econ);
    site_wages_of(&wages, &hands)
}

/// [`site_wages`] from the markets' average pay and hands in jobs ([`wages_and_hands`]).
fn site_wages_of(wages: &[Fixed], hands: &[i64]) -> Vec<Fixed> {
    let floor = wages
        .iter()
        .zip(hands)
        .filter(|(w, h)| **h >= WAGE_READING_HANDS && **w > Fixed::ZERO)
        .map(|(w, _)| *w)
        .min()
        .unwrap_or(Fixed::ZERO);
    wages
        .iter()
        .zip(hands)
        .map(|(w, h)| if *h >= WAGE_READING_HANDS { *w } else { floor })
        .collect()
}

/// Each market's average pay of a worker in jobs, and the hands in jobs it averages over.
fn wages_and_hands(econ: &crate::econ::Economy) -> (Vec<Fixed>, Vec<i64>) {
    let mut pay = vec![Fixed::ZERO; econ.markets.len()];
    let mut hands = vec![0i64; econ.markets.len()];
    for r in &econ.regions {
        for (pi, p) in r.pops.iter().enumerate() {
            if matches!(
                pi,
                prof::CAPITALIST
                    | prof::LANDOWNER
                    | prof::CIVIL_SERVANT
                    | prof::CLERGY
                    | prof::SOLDIER
            ) || p.employed <= 0
            {
                continue;
            }
            pay[r.market as usize] += p.income;
            hands[r.market as usize] += p.employed;
        }
    }
    let wages = pay
        .iter()
        .zip(&hands)
        .map(|(p, h)| if *h > 0 { *p / *h } else { Fixed::ZERO })
        .collect();
    (wages, hands)
}

/// The wage a market with `hands` plant workers reads, its own pay being `own`: the floor in
/// full below half of `MIN_HANDS_FOR_A_WAGE`, fading linearly to its own pay at it.
fn small_market_wage(own: Fixed, floor: Fixed, hands: i64) -> Fixed {
    if own >= floor || hands >= MIN_HANDS_FOR_A_WAGE {
        return own;
    }
    let half = MIN_HANDS_FOR_A_WAGE / 2;
    let weight = if hands <= half {
        Fixed::ONE
    } else {
        Fixed::from_ratio(MIN_HANDS_FOR_A_WAGE - hands, half)
    };
    own + (floor - own) * weight
}

/// Workers in plants below which a market's average pay is not read in full as its wage
/// (`market_wages`): about ten plant levels.
pub const MIN_HANDS_FOR_A_WAGE: i64 = 10_000;

/// Whether a plant of `kind` can run method `mi` here: the method is known and the market can
/// supply its inputs. With `Unlocks::own_input` (`Switches::own_input_fix`), an input the
/// method also makes does not count: the tool works that buy tools are what ends a shortage of
/// tools, and refusing them for it locked the shortage in (`docs/confidence.pt-BR.md`, "O
/// gargalo de ferramentas").
pub fn method_usable(
    cat: &Catalogue,
    kind: usize,
    mi: usize,
    unlocks: &Unlocks<'_>,
    country: usize,
    buy: &[Fixed],
) -> bool {
    let Some(m) = cat.buildings[kind].methods.get(mi) else {
        return false;
    };
    let own =
        |g: &super::catalogue::GoodIx| unlocks.own_input && m.outputs.iter().any(|(o, _)| o == g);
    if unlocks.input_loss {
        // CG1 (b): the output the short inputs would cost the plant, each by its share in the
        // value of the output, as the week cuts a running plant's (`week::input_loss_share`):
        // tools bought at a third cost a builder 0.6 % of its output, iron ore at half a steel
        // mill 8 %.
        if !unlocks.method(cat, country, kind, mi)
            || m.inputs.iter().any(|(g, _)| !unlocks.goods[*g as usize])
        {
            return false;
        }
        // Only a method short of some input below half is judged by its loss: the rule lets in
        // the methods whose short inputs are cheap and refuses none the old rule took.
        if !m
            .inputs
            .iter()
            .any(|(g, _)| buy[*g as usize] < milli(500) && !own(g))
        {
            return true;
        }
        let loss: Fixed = m
            .inputs
            .iter()
            .filter(|(g, _)| !own(g))
            .map(|(g, q)| {
                super::week::input_loss_share(cat, m, *g, *q)
                    * (Fixed::ONE - buy[*g as usize].min(Fixed::ONE))
            })
            .sum();
        return loss <= MAX_INPUT_LOSS;
    }
    unlocks.method(cat, country, kind, mi)
        // A method whose inputs the market cannot supply is not an option.
        && !m
            .inputs
            .iter()
            .any(|(g, _)| (buy[*g as usize] < milli(500) && !own(g)) || !unlocks.goods[*g as usize])
}

/// CG1 (b) (`Switches::method_by_input_loss`): the most output a new plant's short inputs may
/// cost it, by their shares in the value of the output, when some input is bought below half: a
/// twentieth. Design value (docs/capital-goods.pt-BR.md): the inputs are under a sixth of the
/// value of the output in three methods out of four, so a quarter would never refuse most of
/// them.
pub const MAX_INPUT_LOSS: Fixed = milli(50);

/// The method the government fixed for `kind` in market `country` (`econ::industry`), when the
/// rule is on and the ownership law allows it: `Some(None)` when it is fixed but a plant here
/// cannot run it (not known, or its inputs out of reach), and `Some(Some((method, profit)))`
/// with the weekly owners' profit per level when it can.
#[allow(clippy::too_many_arguments)]
pub fn fixed_method(
    cat: &Catalogue,
    world: &GameWorld,
    on: bool,
    kind: usize,
    unlocks: &Unlocks<'_>,
    country: usize,
    price: &[Fixed],
    buy: &[Fixed],
    tfp: Fixed,
    wage: Fixed,
) -> Option<Option<(u8, Fixed)>> {
    if !on || world.industry.methods.is_empty() {
        return None;
    }
    let m = world.econ.markets.get(country)?;
    if !super::industry::may_fix(&m.laws.effects[0]) {
        return None;
    }
    let mi = world.industry.fixed(country, u16::try_from(kind).ok()?)?;
    Some(
        method_usable(cat, kind, usize::from(mi), unlocks, country, buy).then(|| {
            let profit = cat.buildings[kind].methods[usize::from(mi)].profit(price, tfp, wage);
            (mi, profit)
        }),
    )
}

/// Best method a building can use at market prices, with its weekly owners' profit per level:
/// value added less the market wage of the workers it needs. Mechanizing pays where labour is
/// dear and not where it is cheap.
#[allow(clippy::too_many_arguments)]
pub fn best_method(
    cat: &Catalogue,
    kind: usize,
    unlocks: &Unlocks<'_>,
    country: usize,
    price: &[Fixed],
    buy: &[Fixed],
    tfp: Fixed,
    wage: Fixed,
) -> Option<(u8, Fixed)> {
    best_method_with_family(cat, kind, unlocks, country, price, buy, tfp, wage, 0)
}

/// [`best_method`] for a farm that already has `family` hands of its own a level, whose time is
/// no saving (`Switches::family_hours_unpaid`): every method is charged only for the hands beyond
/// them ([`super::catalogue::Method::profit_with_family`]).
#[allow(clippy::too_many_arguments)]
pub fn best_method_with_family(
    cat: &Catalogue,
    kind: usize,
    unlocks: &Unlocks<'_>,
    country: usize,
    price: &[Fixed],
    buy: &[Fixed],
    tfp: Fixed,
    wage: Fixed,
    family: i64,
) -> Option<(u8, Fixed)> {
    best_method_among(
        cat,
        kind,
        unlocks,
        country,
        price,
        buy,
        tfp,
        wage,
        family,
        |_| true,
    )
}

/// [`best_method_with_family`] among the methods `allowed`.
#[allow(clippy::too_many_arguments)]
fn best_method_among(
    cat: &Catalogue,
    kind: usize,
    unlocks: &Unlocks<'_>,
    country: usize,
    price: &[Fixed],
    buy: &[Fixed],
    tfp: Fixed,
    wage: Fixed,
    family: i64,
    allowed: impl Fn(u8) -> bool,
) -> Option<(u8, Fixed)> {
    let b = &cat.buildings[kind];
    let mut best: Option<(u8, Fixed, Fixed)> = None;
    for (mi, m) in b.methods.iter().enumerate() {
        if !allowed(mi as u8) || !method_usable(cat, kind, mi, unlocks, country, buy) {
            continue;
        }
        let profit = m.profit_with_family(price, tfp, wage, family);
        let score = method_score(m, profit);
        if best.is_none_or(|(_, _, s)| score > s) {
            best = Some((mi as u8, profit, score));
        }
    }
    best.map(|(mi, profit, _)| (mi, profit))
}

/// A market adds levels of a kind only while it runs at least this much of what it has.
pub(super) const BUSY_UTILIZATION: Fixed = milli(900);

/// Clearing for a crop costs as much again as the farm level that will work the land.
const CLEARING: Fixed = Fixed::ONE;

/// Opens a level of `farm` on pasture and forest, in proportion to what is left of each: the
/// level moves from the frontier to the open land, and the ranches and forestry of the state
/// keep the share of their land that is left.
fn clear_land(cat: &Catalogue, r: &mut Region, farm: u8) {
    let Some(f) = r.frontier.iter_mut().find(|f| f.0 == farm && f.1 > 0) else {
        return;
    };
    f.1 -= 1;
    match r.land.iter_mut().find(|l| l.0 == farm) {
        Some(l) => l.1 += 1,
        None => r.land.push((farm, 1)),
    }
    let km2 = r.level_km2(cat, farm).to_int_floor();
    let wild = r.wild_km2[0] + r.wild_km2[1];
    if wild <= 0 || km2 <= 0 {
        return;
    }
    let from_pasture = (km2 * r.wild_km2[0] / wild).min(r.wild_km2[0]);
    let from_forest = (km2 - from_pasture).min(r.wild_km2[1]);
    for (i, (taken, kind)) in [
        (from_pasture, cat.pasture_farm),
        (from_forest, cat.forest_farm),
    ]
    .into_iter()
    .enumerate()
    {
        let before = r.wild_km2[i];
        r.wild_km2[i] -= taken;
        r.cleared_km2[i] += taken;
        if let Some(k) = kind
            && let Some(l) = r.land.iter_mut().find(|l| l.0 == k)
            && before > 0
        {
            l.1 = l.1 * r.wild_km2[i] / before;
        }
    }
}

/// Money of the pool already promised: construction goods still to buy and the private works
/// in the queue. `loop_fix` (`Switches::construction_loop_fix`): the goods still to buy at their
/// base price, not today's, so that a good short and dear does not make every new work look
/// unaffordable.
pub fn committed(cat: &Catalogue, m: &super::Market, loop_fix: bool) -> Fixed {
    m.construction
        .iter()
        .zip(&m.price)
        .enumerate()
        .map(|(g, (q, p))| {
            if loop_fix {
                *q * cat.goods[g].base_price
            } else {
                *q * *p
            }
        })
        .sum::<Fixed>()
        + cat.construction.map_or(Fixed::ZERO, |cg| {
            m.queue
                .iter()
                .filter(|p| !p.public)
                .map(|p| p.left * m.price[cg as usize])
                .sum()
        })
}

/// Whether a plant of `kind` makes a construction good the market is short of: demand above
/// twice the supply, and works still to buy it (`Switches::construction_loop_fix`). Its build is
/// the one that would end the shortage, so the money already promised does not hold it back.
pub fn short_maker(cat: &Catalogue, m: &super::Market, kind: u16) -> bool {
    cat.buildings[kind as usize].methods.iter().any(|mt| {
        mt.outputs.iter().any(|(o, _)| {
            let o = *o as usize;
            // The upkeep's building work (`econ::last_plant`) is no work held up for goods.
            cat.construction != Some(o as u16)
                && m.demand[o].is_positive()
                && m.supply[o] * 2 < m.demand[o]
                && m.construction.get(o).is_some_and(|q| q.is_positive())
        })
    })
}

/// TR1: gives the works that need it a tractor out of what `open` has left by market, in their
/// order, and the hand to the others. A level whose method the government fixed waits for no
/// quota. Returns the levels that took one, by market.
fn take_quota(
    cat: &Catalogue,
    world: &GameWorld,
    fixed_methods: bool,
    tractors: &super::tractor::Methods,
    open: &mut [i64],
    builds: &mut [Build],
) -> Vec<i64> {
    let mut crossed = vec![0; open.len()];
    for b in builds {
        let mi = usize::from(world.econ.regions[b.region].market);
        let ordered = fixed_methods
            && b.owner.is_none()
            && world.industry.fixed(mi, b.kind) == Some(b.method)
            && super::industry::may_fix(&world.econ.markets[mi].laws.effects[0]);
        if ordered || !tractors.uses(b.kind, b.method) {
            continue;
        }
        if open[mi] > 0 {
            open[mi] -= 1;
            crossed[mi] += 1;
        } else {
            debug_assert!(
                !tractors.uses(b.kind, 0),
                "{}",
                cat.buildings[b.kind as usize].key
            );
            b.method = b.by_hand.unwrap_or(0);
        }
    }
    crossed
}

impl System<GameWorld> for Investment {
    type Changes = InvestmentChanges;
    fn name(&self) -> &'static str {
        "economy-investment"
    }
    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 8 }
    }
    fn access(&self) -> Access {
        let a = Access::new()
            .read(ECON)
            .write(ECON)
            .read(crate::demography::DEMOGRAPHY)
            .read(crate::foreign_stakes::FOREIGN)
            .write(crate::foreign_stakes::FOREIGN);
        // The control of the land is the war's (`occupied_works`).
        if self.occupied_works {
            a.read(crate::war::WAR)
        } else {
            a
        }
    }
    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> InvestmentChanges {
        let cat = &*self.cat;
        let econ = &world.econ;
        // Regions whose owner does not hold them: no work starts there (OC1, OC2: the fund
        // looks for its works in the regions it holds).
        let stopped = self
            .occupied_works
            .then(|| super::construction::stopped(world))
            .flatten();
        let stopped = stopped.as_deref();
        let is_stopped = |ri: usize| stopped.is_some_and(|s| s[ri]);
        let year = ctx.date.year;
        let unlocks = Unlocks::new(cat, year, self.tree.as_deref(), &world.research)
            .with_own_input(self.own_input)
            .with_input_loss(self.input_loss);
        let national = super::local::national(
            cat,
            self.tree.as_deref(),
            &world.research,
            econ.markets.len(),
        );
        // The month's pay is counted once, for the works at home and (switched on) abroad.
        let (pay, hands) = wages_and_hands(econ);
        let site = self.foreign_flow.then(|| site_wages_of(&pay, &hands));
        let wages = market_wages_of(pay, &hands, self.wage_floor);
        // EW1 (A): each state's share of manual places left empty and its wage over the
        // country's average (`econ::scarcity`).
        // The poaching reads every profession's vacancy: a plant short of clerks or skilled
        // workers would stand half empty.
        type Scarcity = (Vec<[Fixed; prof::P]>, Vec<Fixed>);
        let scarcity: Option<Scarcity> = self.scarcity.then(|| {
            let vacancy: Vec<[Fixed; prof::P]> = econ
                .regions
                .par_iter()
                .map(|r| super::scarcity::vacancy_by_prof(cat, r))
                .collect();
            let factors = super::scarcity::factors(cat, econ);
            (vacancy, super::scarcity::relative(econ, &factors))
        });
        let mut closes = Vec::new();
        for (ri, r) in econ.regions.iter().enumerate() {
            for p in &r.plants {
                // A state firm (U2) is not closed for its losses: they are the treasury's, and
                // the state keeps it while it wants it.
                // Nor are the state's levels of a common plant (`econ::industry`, E2): only
                // the private ones close.
                if p.levels > 0
                    && r.levels_of(p.kind) > world.industry.state_level(ri, p.kind)
                    && p.losing_weeks >= LOSING_WEEKS_TO_CLOSE
                    && !cat.buildings[p.kind as usize].state_firm
                {
                    closes.push((ri, p.kind, p.method));
                }
            }
        }
        // Utilization of each building across its market: nobody adds levels of a kind the
        // market already leaves idle. Levels under construction count as idle.
        let nk = cat.buildings.len();
        let mut used = vec![vec![Fixed::ZERO; nk]; econ.markets.len()];
        let mut built = vec![vec![Fixed::ZERO; nk]; econ.markets.len()];
        for r in &econ.regions {
            for p in &r.plants {
                let levels = Fixed::from_int(p.levels);
                used[r.market as usize][p.kind as usize] += levels * p.utilization;
                built[r.market as usize][p.kind as usize] += levels;
            }
        }
        let mut queued: Vec<Vec<(u16, i64)>> = vec![Vec::new(); econ.regions.len()];
        for (mi, m) in econ.markets.iter().enumerate() {
            for p in &m.queue {
                built[mi][p.kind as usize] += Fixed::ONE;
                let q = &mut queued[p.region as usize];
                match q.iter_mut().find(|(k, _)| *k == p.kind) {
                    Some(e) => e.1 += 1,
                    None => q.push((p.kind, 1)),
                }
            }
        }
        // Diagnostic `crowd`: the home builders judge without the foreign levels and works; the
        // funds abroad still see them (`queued` is theirs).
        let mut foreign_here: Vec<Vec<(u16, i64)>> = Vec::new();
        let mut queued_home = queued.clone();
        if self.no_crowding {
            foreign_here = vec![Vec::new(); econ.regions.len()];
            for s in world.foreign.stakes() {
                let r = &econ.regions[s.region as usize];
                let (mi, k) = (r.market as usize, s.kind as usize);
                let u = r.utilization_of(s.kind).unwrap_or(Fixed::ZERO);
                built[mi][k] -= Fixed::from_int(s.levels);
                used[mi][k] -= Fixed::from_int(s.levels) * u;
                let f = &mut foreign_here[s.region as usize];
                match f.iter_mut().find(|(k, _)| *k == s.kind) {
                    Some(e) => e.1 += s.levels,
                    None => f.push((s.kind, s.levels)),
                }
            }
            for (&(region, kind), owners) in &world.foreign.building {
                let r = &econ.regions[region as usize];
                let n = owners.len() as i64;
                built[r.market as usize][kind as usize] -= Fixed::from_int(n);
                if let Some(e) = queued_home[region as usize]
                    .iter_mut()
                    .find(|(k, _)| *k == kind)
                {
                    e.1 = (e.1 - n).max(0);
                }
            }
        }
        // TR1: the methods with a tractor and the levels each market may still put on one.
        let tractors = super::tractor::Methods::new(cat, self.tractor);
        let mut open_tractors = if self.tractor {
            world.tractors.open(econ.markets.len())
        } else {
            Vec::new()
        };
        let construction = cat.construction;
        let busy: Vec<Vec<bool>> = used
            .iter()
            .zip(&built)
            .map(|(u, b)| {
                u.iter()
                    .zip(b)
                    .map(|(u, b)| *b <= Fixed::ZERO || *u >= *b * BUSY_UTILIZATION)
                    .collect()
            })
            .collect();

        // EF1: where no builder is left and none is on its way, the first one is no work like the
        // others: nothing else goes up without it, so the money promised to them does not hold it
        // back, and the fund pays month by month (`last_plant::raise_first_builders`).
        let first_builder: Vec<bool> = if self.builder_from_goods {
            let mut none = super::last_plant::without_builder(cat, econ);
            for (n, m) in none.iter_mut().zip(&econ.markets) {
                *n &= !m
                    .queue
                    .iter()
                    .any(|p| !p.public && super::last_plant::builds(cat, usize::from(p.kind)));
            }
            none
        } else {
            Vec::new()
        };
        // Tools are the usual short input of such a country, and about 1 % of what a builder
        // makes: the first one is judged by what the shortage costs it (`method_usable`,
        // CG1 b), or the country that lacks both stays without a builder for good.
        let first_unlocks = self.builder_from_goods.then(|| {
            Unlocks::new(cat, year, self.tree.as_deref(), &world.research)
                .with_own_input(self.own_input)
                .with_input_loss(true)
        });

        // Candidates per market, ranked by yearly return.
        let mut by_market: Vec<Vec<(Fixed, Build)>> =
            (0..econ.markets.len()).map(|_| Vec::new()).collect();
        let candidates: Vec<Vec<(Fixed, Build)>> = econ
            .regions
            .par_iter()
            .enumerate()
            .map(|(ri, r)| {
                if is_stopped(ri) {
                    return Vec::new();
                }
                let m = &econ.markets[r.market as usize];
                let view = super::local::View::last_week(cat, m, r, &national[r.market as usize])
                    .with_split(cat, super::split::of(&world.split_goods, ri));
                // Hands a new plant can hire here: idle peasants, jobless labourers and those
                // working on their own in town, who take a plant's wage over the street.
                let idle_of = |pi: usize| (workers(r.pops[pi].size) - r.pops[pi].employed).max(0);
                let informal: i64 = cat.informal.map_or(0, |k| {
                    r.plants
                        .iter()
                        .filter(|p| p.kind == k)
                        .map(|p| p.levels * cat.buildings[k as usize].methods[0].workers)
                        .sum()
                });
                let idle: i64 = idle_of(prof::PEASANT) + idle_of(prof::LABORER) + informal;
                let mut out = Vec::new();
                for (kind, b) in cat.buildings.iter().enumerate() {
                    // A state firm (U2) is built only when the state asks for it.
                    if b.public || b.informal || b.state_firm || b.traditional {
                        continue;
                    }
                    let built = r.levels_of(kind as u16);
                    let foreign = foreign_here
                        .get(ri)
                        .and_then(|f| f.iter().find(|(k, _)| *k as usize == kind))
                        .map_or(0, |e| e.1);
                    let existing = (built - foreign).max(0)
                        + queued_home[ri]
                            .iter()
                            .find(|(k, _)| *k as usize == kind)
                            .map_or(0, |e| e.1);
                    // A good that clears state by state is judged by the state: a railway is
                    // built where trains are full, not where the country's are.
                    let local = super::local::local_output(cat, kind)
                        .filter(|&li| !national[r.market as usize][li]);
                    let busy_here = match local {
                        Some(_) => {
                            built <= 0
                                || r.utilization_of(kind as u16)
                                    .is_none_or(|u| u >= BUSY_UTILIZATION)
                        }
                        None => busy[r.market as usize][kind],
                    };
                    if !busy_here {
                        continue;
                    }
                    let ceiling = super::public::level_ceiling(cat, kind, r, year);
                    // A farm on all its open land can clear pasture or forest suited to its crop.
                    let clears = b.farm.filter(|&farm| {
                        existing >= ceiling && r.frontier.iter().any(|f| f.0 == farm && f.1 > 0)
                    });
                    if existing >= ceiling && clears.is_none() {
                        continue;
                    }
                    // A kind whose method the government fixed is built with it where it can
                    // run (`econ::industry`, M1); elsewhere the market's best, until it can.
                    let tfp = plant_tfp(r, m, b);
                    let wage =
                        world
                            .farm_pay
                            .wage_for(b, usize::from(r.market), wages[r.market as usize]);
                    let wage = match &scarcity {
                        Some((_, rel)) => wage * rel[ri],
                        None => wage,
                    };
                    let unlocks = match &first_unlocks {
                        Some(u)
                            if first_builder[r.market as usize]
                                && super::last_plant::builds(cat, kind) =>
                        {
                            u
                        }
                        _ => &unlocks,
                    };
                    let fixed = fixed_method(
                        cat,
                        world,
                        self.fixed_methods,
                        kind,
                        unlocks,
                        r.market as usize,
                        &view.price,
                        &view.buy,
                        tfp,
                        wage,
                    )
                    .flatten();
                    let family = if self.family_hours {
                        family_at_hand(b, idle_of(prof::PEASANT))
                    } else {
                        0
                    };
                    let ordered = fixed.is_some();
                    let Some((method, profit)) = fixed.or_else(|| {
                        best_method_with_family(
                            cat,
                            kind,
                            unlocks,
                            r.market as usize,
                            &view.price,
                            &view.buy,
                            tfp,
                            wage,
                            family,
                        )
                    }) else {
                        continue;
                    };
                    // TR1: with no quota left the farm goes up by hand; with some, it may still
                    // have to when its turn comes.
                    let waits = !ordered && tractors.uses(kind as u16, method);
                    let hand = waits
                        .then(|| {
                            best_method_among(
                                cat,
                                kind,
                                unlocks,
                                r.market as usize,
                                &view.price,
                                &view.buy,
                                tfp,
                                wage,
                                family,
                                |me| !tractors.uses(kind as u16, me),
                            )
                        })
                        .flatten();
                    let (method, profit, by_hand) =
                        if waits && open_tractors[r.market as usize] <= 0 {
                            let Some((me, profit)) = hand else { continue };
                            (me, profit, None)
                        } else {
                            (method, profit, hand)
                        };
                    // EW1 (A): short of idle hands, a plant may still hire away from the old ones
                    // while every profession it needs has few places empty in the state, at the
                    // state's dearer wage.
                    let need = &cat.buildings[kind].methods[method as usize];
                    if need.workers > idle
                        && scarcity.as_ref().is_none_or(|(vacancy, _)| {
                            need.jobs.iter().any(|(pi, _)| {
                                vacancy[ri][*pi as usize] >= super::scarcity::POACH_MAX_VACANCY
                            })
                        })
                    {
                        continue;
                    }
                    // A new level is built in the building's first method's terms, at the
                    // capital of the method it will run.
                    let level = match b.methods[method as usize].capital {
                        Some(share) => level_capital(cat, kind, 0, plant_tfp(r, m, b)) * share,
                        None => level_capital(cat, kind, 0, plant_tfp(r, m, b)),
                    };
                    if level <= Fixed::ZERO {
                        continue;
                    }
                    // Clearing is work: as much again as the farm level, all of it building
                    // work, in construction points.
                    let clearing = if clears.is_some() {
                        level * CLEARING
                    } else {
                        Fixed::ZERO
                    };
                    let cost = level + clearing;
                    let ret = profit * 52 / cost;
                    if ret < hurdle(m) {
                        continue;
                    }
                    let by_hand = by_hand
                        .filter(|&(me, profit)| {
                            b.methods[usize::from(me)].workers <= idle
                                && profit * 52 / cost >= hurdle(m)
                        })
                        .map(|(me, _)| me);
                    // The building itself becomes points at the base price of construction;
                    // without a building trade in the catalogue it is bought as goods.
                    let mut points = Fixed::ZERO;
                    let goods = b
                        .construction
                        .iter()
                        .filter_map(|&(g, share, work)| {
                            if let Some(cg) = construction
                                && work
                            {
                                points += level.mul_ratio(share, 1000)
                                    / cat.goods[cg as usize].base_price;
                                return None;
                            }
                            Some((g, level.mul_ratio(share, 1000) / m.price[g as usize]))
                        })
                        .collect();
                    if let Some(cg) = construction {
                        points += clearing / cat.goods[cg as usize].base_price;
                    }
                    out.push((
                        ret,
                        Build {
                            region: ri,
                            kind: kind as u16,
                            method,
                            by_hand,
                            goods,
                            points,
                            cost,
                            clears,
                            owner: None,
                            from_retained: false,
                        },
                    ));
                }
                out
            })
            .collect();
        for (r, list) in econ.regions.iter().zip(candidates) {
            by_market[r.market as usize].extend(list);
        }
        let mut builds = Vec::new();
        let mut leftover = Vec::with_capacity(econ.markets.len());
        // GT5: the peasants without a farm in each state, less those the farms on their way take.
        let mut idle: Vec<i64> = if self.put_back {
            let farm_hands = |k: u16| {
                let b = &cat.buildings[usize::from(k)];
                b.farm.map_or(0, |_| b.methods[0].workers)
            };
            econ.regions
                .iter()
                .zip(&queued)
                .map(|(r, q)| {
                    let p = &r.pops[prof::PEASANT];
                    let coming: i64 = q.iter().map(|&(k, n)| farm_hands(k) * n).sum();
                    (workers(p.size) - p.employed - coming).max(0)
                })
                .collect()
        } else {
            Vec::new()
        };
        // The fund's free money before the works at home (`Switches::capital_by_gap`).
        let mut free = Vec::with_capacity(econ.markets.len());
        // What the plants wear out comes before any new work.
        let mended = (cat.replaced_wear)
            .map(|rate| {
                let month = i64::from(ctx.date.month);
                super::last_plant::mend(cat, world, rate, month, self.hand_farms)
            })
            .unwrap_or_default();
        for (mi, mut list) in by_market.into_iter().enumerate() {
            let m = &econ.markets[mi];
            let mut budget = m.pool - committed(cat, m, self.loop_fix) - mended.cost(mi);
            if self.fear_keeps {
                budget = super::confidence::open_to_works(m.confidence.as_ref(), budget);
            }
            free.push(budget.max(Fixed::ZERO));
            // Highest return first; ties by region then kind, so the order never depends on threads.
            list.sort_by(|a, b| {
                b.0.cmp(&a.0)
                    .then(a.1.region.cmp(&b.1.region))
                    .then(a.1.kind.cmp(&b.1.kind))
            });
            let mut started = 0;
            let mut waiting = false;
            let mut first = first_builder.get(mi).copied().unwrap_or(false);
            for (_, build) in list.into_iter().take(MAX_BUILDS * 4) {
                if started >= MAX_BUILDS {
                    waiting = true;
                    break;
                }
                let is_first = first
                    && m.pool > Fixed::ZERO
                    && super::last_plant::builds(cat, usize::from(build.kind));
                first &= !is_first;
                if build.cost > budget
                    && !is_first
                    && !(self.loop_fix && build.cost <= m.pool && short_maker(cat, m, build.kind))
                {
                    continue;
                }
                budget -= build.cost.min(budget.max(Fixed::ZERO));
                if let Some(idle) = idle.get_mut(build.region) {
                    let r = &econ.regions[build.region];
                    let b = &cat.buildings[usize::from(build.kind)];
                    let coming = queued[build.region]
                        .iter()
                        .find(|(k, _)| *k == build.kind)
                        .map_or(0, |e| e.1);
                    let mut n = 1;
                    // Those of the method by hand, if the quota may run out on the way.
                    let hands = b.methods[usize::from(build.by_hand.unwrap_or(build.method))]
                        .workers
                        .max(b.methods[usize::from(build.method)].workers);
                    let shared = r.farm_land > Fixed::ZERO
                        && build.clears.is_none()
                        && b.farm.is_some_and(|f| {
                            crate::resources::on_cropland(crate::resources::FARMS[usize::from(f)])
                        });
                    let most = if shared {
                        let open =
                            super::public::level_ceiling(cat, usize::from(build.kind), r, year);
                        put_back(open - r.levels_of(build.kind) - coming, hands, *idle)
                    } else {
                        1
                    };
                    while n < most && build.cost <= budget {
                        budget -= build.cost;
                        builds.push(build.clone());
                        n += 1;
                    }
                    if b.farm.is_some() {
                        *idle = (*idle - n * hands).max(0);
                    }
                }
                builds.push(build);
                started += 1;
            }
            // A fund with works still waiting at home for next month has nothing to spare; by the
            // gap, the cash the works did not spend this month bounds what leaves.
            leftover.push(if waiting && !self.by_gap {
                Fixed::ZERO
            } else {
                budget
            });
        }
        let (mut outflows, mut rooms) = (Vec::new(), Vec::new());
        if let Some(site) = &site {
            let works;
            (works, outflows, rooms) = abroad(
                cat,
                world,
                year,
                (&busy, &queued),
                (&leftover, self.by_gap.then_some(free.as_slice())),
                site,
                (
                    self.capital_brake,
                    if self.local_payout {
                        crate::foreign_capital::LOCAL_PAYOUT_OWNER_SHARE
                    } else {
                        Fixed::ONE
                    },
                    self.host_share_risk,
                ),
            );
            builds.extend(works.into_iter().filter(|b| !is_stopped(b.region)));
        }
        // TR1: the farms take the tractors left, the first to be built first; those that come
        // after go up by hand.
        let crossed = if self.tractor {
            take_quota(
                cat,
                world,
                self.fixed_methods,
                &tractors,
                &mut open_tractors,
                &mut builds,
            )
        } else {
            Vec::new()
        };
        let schools: Option<Vec<[i64; 3]>> = (world.education.regions.len() == econ.regions.len())
            .then(|| {
                (0..econ.regions.len())
                    .map(|ri| crate::demography::education::places_needed(world, ri))
                    .collect()
            });
        let mut public = super::public::public_works(
            cat,
            econ,
            &unlocks,
            schools.as_deref(),
            self.wage_floor,
            stopped,
            self.loop_fix,
            self.dividend
                .as_deref()
                .map(|rule| (rule, world.dividend.as_slice())),
            self.schools_on_account,
        );
        // Works the governments asked for (D8) that the daily `WorkRequests` did not take yet;
        // the state's own factories among them (`econ::industry`) will be its levels.
        let state = self.state_rule();
        let mut ordered: Vec<(u32, u16)> = Vec::new();
        let occupier = self.occupied_works && self.occupier_works;
        let mut abroad: Vec<(u16, super::state::Project)> = Vec::new();
        for (p, own, market) in accept_requests(
            cat,
            world,
            &unlocks,
            year,
            &is_stopped,
            &public,
            state.as_ref(),
            occupier,
        ) {
            if own {
                ordered.push((p.region, p.kind));
            }
            if econ.regions[p.region as usize].market == market {
                public.push(p);
            } else {
                abroad.push((market, p));
            }
        }
        // The occupier's railways and roads on the land it holds (OC1).
        if occupier {
            abroad.extend(super::occupier::works(cat, world, &unlocks, &public));
        }
        InvestmentChanges {
            builds,
            crossed,
            leftover,
            closes,
            public,
            ordered,
            abroad,
            mended,
            outflows,
            rooms,
        }
    }
    fn apply(&self, ctx: &TickCtx, changes: InvestmentChanges, world: &mut GameWorld) {
        world.tractors.spend(&changes.crossed);
        let by_hand = super::tractor::Methods::new(&self.cat, self.tractor);
        let econ = &mut world.econ;
        changes.mended.apply(econ);
        let foreign = &mut world.foreign;
        // C3: levels closed by market, for the private default.
        let mut closed = vec![
            0i64;
            if self.private_default {
                econ.markets.len()
            } else {
                0
            }
        ];
        for (ri, kind, method) in changes.closes {
            let market = usize::from(econ.regions[ri].market);
            // A tenth of a losing plant closes each month, at least one level.
            let r = &mut econ.regions[ri];
            let before = r.levels_of(kind);
            let private = before - world.industry.state_level(ri, kind);
            let Some(p) = r
                .plants
                .iter_mut()
                .find(|p| p.kind == kind && p.method == method)
            else {
                continue;
            };
            // Of the plant on this method, when the state runs two (`econ::switching`).
            let private = private.min(p.levels);
            let shut = (private / 10).max(1).min(private);
            p.levels -= shut;
            p.losing_weeks = 0;
            if let Some(c) = closed.get_mut(market) {
                *c += shut;
            }
            foreign.plant_shrank(ri as u32, kind, before, before - shut);
            world
                .confidence_series
                .closed(econ.regions[ri].market, shut);
        }
        // The private debt falls on the levels in proportion: the closed ones' part is lost.
        if closed.iter().any(|&c| c > 0) && !world.private_debt.is_empty() {
            let mut levels = vec![0i64; closed.len()];
            for r in &econ.regions {
                if let Some(l) = levels.get_mut(usize::from(r.market)) {
                    *l += r.plants.iter().map(|p| p.levels).sum::<i64>();
                }
            }
            for (mi, &c) in closed.iter().enumerate() {
                let Some(stock) = world.private_debt.stock.get_mut(mi) else {
                    continue;
                };
                if c == 0 || *stock <= Fixed::ZERO {
                    continue;
                }
                let lost = stock.mul_div(Fixed::from_int(c), Fixed::from_int(levels[mi] + c));
                *stock -= lost;
                world.confidence.defaulted(mi, lost);
            }
        }
        world.records.outflows = changes.outflows;
        world.records.rooms = changes.rooms;
        for b in changes.builds {
            if let Some(farm) = b.clears {
                clear_land(&self.cat, &mut econ.regions[b.region], farm);
            }
            let market = econ.regions[b.region].market as usize;
            for (g, q) in b.goods {
                econ.markets[market].construction[g as usize] += q;
            }
            if let Some(owner) = b.owner {
                if let Some(o) = world.records.outflows.get_mut(usize::from(owner)) {
                    *if b.from_retained {
                        &mut o.from_kept
                    } else {
                        &mut o.sent
                    } += b.cost;
                }
                if let Some(r) = world.records.rooms.get_mut(market) {
                    r.used += b.cost;
                }
                // The owner's fund pays the host's for the work, which the host's builders do
                // and its pool pays as they deliver (`docs/foreign-capital.pt-BR.md`, section 3).
                // Earnings kept in the host are in its fund already: the claim pays.
                if b.from_retained {
                    foreign.retain(owner, market as u16, -b.cost);
                } else {
                    econ.markets[owner as usize].pool -= b.cost;
                    econ.markets[market].pool += b.cost;
                    let year = ctx.date.year;
                    world
                        .payments
                        .record_investment(year, owner as usize, market, b.cost);
                }
                foreign.paid(b.region as u32, b.kind, owner);
            }
            if b.points > Fixed::ZERO {
                // The level runs when the building trade has delivered its points.
                econ.markets[market].queue.push(super::state::Project {
                    region: b.region as u32,
                    kind: b.kind,
                    method: b.method,
                    public: false,
                    points: b.points,
                    left: b.points,
                });
            } else {
                econ.regions[b.region].open_level(
                    b.kind,
                    b.method,
                    self.by_level || by_hand.covers(b.kind),
                );
                foreign.finished(b.region as u32, b.kind, ctx.date.year);
            }
        }
        for p in changes.public {
            let market = econ.regions[p.region as usize].market as usize;
            econ.markets[market].queue.push(p);
        }
        for (market, p) in changes.abroad {
            econ.markets[usize::from(market)].queue.push(p);
        }
        world.levers.requests.clear();
        for (r, kind) in changes.ordered {
            world.industry.add_order(r, kind);
        }
        // Earnings kept for an expansion that did not come go home bit by bit.
        let release: Vec<(u16, u16, Fixed)> = foreign
            .retained
            .iter()
            .filter(|_| !self.no_release)
            .map(|(&(owner, host), &amount)| {
                (
                    owner,
                    host,
                    amount * crate::foreign_capital::RETAINED_RELEASE,
                )
            })
            .collect();
        for (owner, host, out) in release {
            // Earnings going home late: a remittance in the balance of payments.
            world
                .payments
                .record_remittance(ctx.date.year, owner as usize, host as usize, out);
            econ.markets[host as usize].pool -= out;
            econ.markets[owner as usize].pool += out;
            foreign.retain(owner, host, -out);
        }
        // A work on land the peace left to another leaves the occupier's queue (OC1).
        if self.occupied_works && self.occupier_works {
            super::occupier::drop_after_peace(world);
        }
        // EF1: the month's work on the first builder of a country without one.
        if self.builder_from_goods {
            let stopped = self
                .occupied_works
                .then(|| super::construction::stopped(world))
                .flatten();
            super::last_plant::raise_first_builders(
                &self.cat,
                world,
                self.wage_floor,
                stopped.as_deref(),
            );
        }
        // C1: what the confidence system will read, a record only (out of the hash).
        world
            .confidence_series
            .month(ctx.date, &world.econ, &world.reserves);
    }
}

/// What held the money funds offered abroad, summed over a run, in raw fixed-point units:
/// offered (after `ABROAD_CAP`), placed by the split, placed at sites full by their idle
/// hands, placed at sites full by the host's yearly room (`MAX_INFLOW`), and, turning money
/// into whole levels, what the hands and the room left unbuilt; in whole reference units.
/// Diagnostics for the bench only:
/// never read by the simulation, so they do not touch the state or its hash.
pub static ABROAD_HELD: [std::sync::atomic::AtomicI64; 6] =
    [const { std::sync::atomic::AtomicI64::new(0) }; 6];

fn held(i: usize, v: Fixed) {
    ABROAD_HELD[i].fetch_add(v.raw() / 1000, std::sync::atomic::Ordering::Relaxed);
}

/// Dearest destination states a fund looks at in each open country: those with the most idle
/// hands. Bounds the sites a fund weighs each month.
const ABROAD_STATES: usize = 4;

/// Kinds a fund looks at abroad: those its country has most levels of among the ones it runs
/// full. A country's firms go abroad in the trades they lead at home; it bounds the sites a
/// fund weighs each month.
const ABROAD_KINDS: usize = 8;

/// Levels a fund starts abroad in a month, at most.
const MAX_ABROAD: i64 = MAX_BUILDS as i64;

/// The levels each fund builds abroad this month with what it has left after building at home
/// (`docs/foreign-capital.pt-BR.md`, section 3). A site is a kind the fund's country runs full
/// at home, in one of the open countries' states with the most idle hands; the contract
/// (`foreign_capital::allocate`) splits the money among the sites that beat the return at home,
/// and each site gets the whole levels its money pays for. The plant runs at the host's
/// productivity until the technique of the owner reaches it (decision C5).
/// What each fund runs full at home (by kind) and the works already queued in each state.
type HomeWorks<'a> = (&'a [Vec<bool>], &'a [Vec<(u16, i64)>]);

fn abroad(
    cat: &Catalogue,
    world: &GameWorld,
    year: i32,
    (busy, queued): HomeWorks<'_>,
    // The month's leftover at home, and with `Switches::capital_by_gap` the fund's free money.
    (leftover, free): (&[Fixed], Option<&[Fixed]>),
    wages: &[Fixed],
    // The brake (`Switches::capital_brake`), the share of the profit a foreign owner takes and
    // the host's risk for its foreign share (`Switches::host_share_risk`).
    (brake, owner_share, share_risk): (bool, Fixed, bool),
) -> (Vec<Build>, Vec<Outflow>, Vec<HostRoom>) {
    use crate::foreign_capital::{
        Expropriation, Openness, Site, allocate_capped, expropriation_premium,
    };
    let (abroad_cap, max_inflow) = crate::foreign_capital::caps(brake);
    let econ = &world.econ;
    let nm = econ.markets.len();
    if nm < 2 || !leftover.iter().any(|l| *l > Fixed::ZERO) {
        return Default::default();
    }
    // Hands a new plant can hire in each state, as the home builders count them.
    let idle: Vec<i64> = econ
        .regions
        .iter()
        .map(|r| {
            let idle_of = |pi: usize| (workers(r.pops[pi].size) - r.pops[pi].employed).max(0);
            let informal: i64 = cat.informal.map_or(0, |k| {
                r.plants
                    .iter()
                    .filter(|p| p.kind == k)
                    .map(|p| p.levels * cat.buildings[k as usize].methods[0].workers)
                    .sum()
            });
            idle_of(prof::PEASANT) + idle_of(prof::LABORER) + informal
        })
        .collect();
    // Less the hands the works already in the queue will hire when they finish: a level
    // promised is a level whose workers are spoken for (the queue had piled up in states
    // too small to staff it).
    let idle: Vec<i64> = idle
        .iter()
        .enumerate()
        .map(|(ri, &n)| {
            let promised: i64 = queued[ri]
                .iter()
                .map(|&(k, levels)| levels * cat.buildings[k as usize].methods[0].workers)
                .sum();
            (n - promised).max(0)
        })
        .collect();
    // The open states of each country, most idle hands first.
    let mut states: Vec<Vec<usize>> = vec![Vec::new(); nm];
    for (ri, r) in econ.regions.iter().enumerate() {
        let m = &econ.markets[r.market as usize];
        if idle[ri] > 0 && !Openness::from_pull(m.laws.of(r).foreign_investment).is_closed() {
            states[r.market as usize].push(ri);
        }
    }
    for list in &mut states {
        list.sort_by(|a, b| idle[*b].cmp(&idle[*a]).then(a.cmp(b)));
        list.truncate(ABROAD_STATES);
    }
    // The method each country runs a kind with: that of its largest plant.
    let mut method_of: Vec<Vec<Option<(i64, u8)>>> = vec![vec![None; cat.buildings.len()]; nm];
    for r in &econ.regions {
        for p in &r.plants {
            let e = &mut method_of[r.market as usize][p.kind as usize];
            if p.levels > 0 && e.is_none_or(|(l, _)| p.levels > l) {
                *e = Some((p.levels, p.method));
            }
        }
    }
    let premium: Vec<Fixed> = (0..nm)
        .map(|mi| {
            let past: Vec<Expropriation> = world
                .foreign
                .expropriations
                .iter()
                .filter(|e| usize::from(e.host) == mi)
                .map(|e| Expropriation {
                    years_ago: i64::from(year - e.year),
                    share: e.share,
                })
                .collect();
            expropriation_premium(&past)
        })
        .collect();
    // The host's risk for its foreign share: what foreign stakes hold of its levels.
    let premium: Vec<Fixed> = if share_risk {
        let mut total = vec![0i64; nm];
        for r in &econ.regions {
            total[usize::from(r.market)] += r.plants.iter().map(|p| p.levels).sum::<i64>();
        }
        let mut foreign = vec![0i64; nm];
        for (k, l) in &world.foreign.stakes {
            foreign[usize::from(econ.regions[k.region as usize].market)] += *l;
        }
        premium
            .iter()
            .enumerate()
            .map(|(m, p)| *p + crate::foreign_capital::host_share_premium(foreign[m], total[m]))
            .collect()
    } else {
        premium
    };
    let existing = |ri: usize, kind: usize| -> i64 {
        econ.regions[ri].levels_of(kind as u16)
            + queued[ri]
                .iter()
                .find(|(k, _)| *k as usize == kind)
                .map_or(0, |e| e.1)
    };
    // Sites and the contract's split, fund by fund.
    struct Plan {
        sites: Vec<(usize, u16, u8, Fixed)>,
        amounts: Vec<(Fixed, Fixed)>,
        /// The bench's counters 0 to 3 for this fund ([`ABROAD_HELD`]), added after the
        /// parallel part, in fund order.
        held: [i64; 4],
        /// The same for the records.
        flow: Outflow,
    }
    // The first method's base value added by kind, for a level's capital (`level_capital`).
    let base0: Vec<Fixed> = (0..cat.buildings.len())
        .map(|k| base_value_added(cat, k, 0))
        .collect();
    // The kinds each fund weighs abroad: the `ABROAD_KINDS` it has most levels of among those
    // it runs full.
    let fund_kinds: Vec<Vec<(i64, usize, u8)>> = (0..nm)
        .map(|o| {
            if leftover[o] <= Fixed::ZERO {
                return Vec::new();
            }
            let mut kinds: Vec<(i64, usize, u8)> = cat
                .buildings
                .iter()
                .enumerate()
                .filter(|(kind, b)| {
                    !b.public
                        && !b.informal
                        && !b.state_firm
                        && !b.traditional
                        && b.farm.is_none()
                        && busy[o][*kind]
                })
                .filter_map(|(kind, _)| method_of[o][kind].map(|(l, m)| (l, kind, m)))
                .collect();
            kinds.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
            kinds.truncate(ABROAD_KINDS);
            kinds
        })
        .collect();
    // What a site is worth whoever builds it, once per kind weighed and open state (rule 6 of
    // `docs/performance.pt-BR.md`): `None` where the deposits are used up, else the state's
    // productivity for the kind, a level's capital at the first method and the host's room.
    #[derive(Clone, Copy)]
    struct Pre {
        ri: usize,
        dest: usize,
        tfp: Fixed,
        level: Fixed,
        by_room: Fixed,
        openness: Openness,
    }
    let mut slot: Vec<usize> = vec![usize::MAX; cat.buildings.len()];
    let mut used: Vec<usize> = Vec::new();
    for kinds in &fund_kinds {
        for &(_, kind, _) in kinds {
            if slot[kind] == usize::MAX {
                slot[kind] = used.len();
                used.push(kind);
            }
        }
    }
    // In the order the funds weigh them: by destination, then its states most idle first.
    let open: Vec<usize> = states.iter().flatten().copied().collect();
    let (base0_of, existing_of, open_list) = (&base0, &existing, &open);
    let pre: Vec<Vec<Pre>> = used
        .par_iter()
        .map(|&kind| {
            let b = &cat.buildings[kind];
            open_list
                .iter()
                .filter_map(|&ri| {
                    let r = &econ.regions[ri];
                    let m = &econ.markets[r.market as usize];
                    if cat.lacks_coast(kind, r.state) {
                        return None;
                    }
                    if let Some(res) = b.resource {
                        let ceiling: i64 = r
                            .deposits
                            .iter()
                            .filter(|x| x.0 == res && x.1 <= year)
                            .map(|x| x.2)
                            .sum();
                        if existing_of(ri, kind) >= ceiling {
                            return None;
                        }
                    }
                    let tfp = plant_tfp(r, m, b);
                    let level = capital_of(cat, kind, base0_of[kind] * tfp);
                    let by_room = m.gdp_last_year * max_inflow / 12;
                    // With the brake, a host whose room of the month does not take one level of
                    // the kind is no destination for it this month: no fund weighs it.
                    if brake && by_room < level {
                        return None;
                    }
                    Some(Pre {
                        ri,
                        dest: r.market as usize,
                        tfp,
                        level,
                        by_room,
                        openness: Openness::from_pull(m.laws.of(r).foreign_investment),
                    })
                })
                .collect()
        })
        .collect();
    // A site's return depends on the fund only through the kind, the method its country runs
    // and its tariff (the freight to the buyers): the sites are weighed once per such group, and
    // each fund keeps those that beat its own home return (rule 6 of
    // `docs/performance.pt-BR.md`). Same arithmetic and order as fund by fund.
    #[derive(Clone, Copy)]
    struct Cand {
        ri: usize,
        dest: usize,
        site: Site,
        net: Fixed,
        level: Fixed,
        by_hands: Fixed,
        by_room: Fixed,
    }
    let tariff = |o: usize| econ.markets[o].laws.effects[0].tariff;
    let mut groups: Vec<(usize, u8, Fixed)> = (0..nm)
        .filter(|&o| leftover[o] > Fixed::ZERO)
        .flat_map(|o| {
            fund_kinds[o]
                .iter()
                .map(move |&(_, kind, method)| (kind, method, tariff(o)))
        })
        .collect();
    groups.sort_unstable();
    groups.dedup();
    let (idle_of, pre_of, slot_of, premium_of) = (&idle, &pre, &slot, &premium);
    let weighed: Vec<Vec<Cand>> = groups
        .par_iter()
        .map(|&(kind, method, freight)| {
            let b = &cat.buildings[kind];
            let def = &b.methods[method as usize];
            if def.workers <= 0 {
                return Vec::new();
            }
            let value_added = base_value_added(cat, kind, method as usize);
            let mut out = Vec::new();
            for p in &pre_of[slot_of[kind]] {
                let (ri, d) = (p.ri, p.dest);
                if idle_of[ri] < def.workers {
                    continue;
                }
                let level = match def.capital {
                    Some(share) => p.level * share,
                    None => p.level,
                };
                // With the brake, the method's level must fit the host's room too.
                if level <= Fixed::ZERO || (brake && level > p.by_room) {
                    continue;
                }
                let by_hands = level * (idle_of[ri] / def.workers);
                let site = Site {
                    dest: d as u16,
                    value_added,
                    capital_years: b.capital_years,
                    workers: def.workers,
                    wage: wages[d],
                    reach: p.tfp,
                    freight,
                    expropriation: premium_of[d],
                    // Relation and diaspora wait for the influence in the tick.
                    relation: Fixed::ZERO,
                    diaspora: Fixed::ZERO,
                    openness: p.openness,
                    room: by_hands.min(p.by_room),
                };
                if site.openness.is_closed() || site.room <= Fixed::ZERO {
                    continue;
                }
                let net = crate::foreign_capital::site_return_for(&site, owner_share).net;
                out.push(Cand {
                    ri,
                    dest: d,
                    site,
                    net,
                    level,
                    by_hands,
                    by_room: p.by_room,
                });
            }
            out
        })
        .collect();
    let plans: Vec<Plan> = (0..nm)
        .into_par_iter()
        .map(|o| {
            let mut plan = Plan {
                sites: Vec::new(),
                amounts: Vec::new(),
                held: [0; 4],
                flow: Outflow::default(),
            };
            if leftover[o] <= Fixed::ZERO {
                return plan;
            }
            let home = &econ.markets[o];
            // The return at home on the same base as the sites': a fund keeps only its owner
            // share of a plant's profit at home too (the rest is the owners' payout), so with
            // `capital_local_payout` both sides scale by it.
            let home_return = hurdle(home) * owner_share;
            plan.flow.home_return = home_return;
            let mut sites = Vec::new();
            let mut rooms = Vec::new();
            for &(_, kind, method) in &fund_kinds[o] {
                let Ok(g) = groups.binary_search(&(kind, method, tariff(o))) else {
                    continue;
                };
                // Only a site the split would give money to: open, with room, and beating the
                // return at home (`allocate` weighs nothing else); never at home.
                for c in weighed[g]
                    .iter()
                    .filter(|c| c.dest != o && c.net > home_return)
                {
                    plan.flow.sites += 1;
                    plan.flow.best_return = plan.flow.best_return.max(c.net);
                    rooms.push((c.by_hands, c.by_room));
                    sites.push(c.site);
                    plan.sites.push((c.ri, kind as u16, method, c.level));
                }
            }
            // By the gap: the free money × `by_gap_share` of the best site's excess, at most the
            // cash left at home; otherwise the cap on the leftover.
            let (send, cap) = match free {
                Some(free) => {
                    let gap = sites
                        .iter()
                        .map(|s| {
                            crate::foreign_capital::site_return_for(s, owner_share).net
                                - home_return
                        })
                        .fold(Fixed::ZERO, Fixed::max);
                    let want = free[o] * crate::foreign_capital::by_gap_share(gap, home_return);
                    (want.min(leftover[o].max(Fixed::ZERO)), Fixed::ONE)
                }
                None => (leftover[o], abroad_cap),
            };
            plan.amounts = allocate_capped(send, cap, home_return, &sites)
                .iter()
                .map(|p| (p.amount, p.weight))
                .collect();
            plan.held[0] += (send * cap).raw() / 1000;
            plan.flow.offered = send * cap;
            for (s, (&(amount, _), &(by_hands, by_room))) in
                sites.iter().zip(plan.amounts.iter().zip(&rooms))
            {
                plan.held[1] += amount.raw() / 1000;
                if amount > Fixed::ZERO && amount >= s.room {
                    plan.held[if by_hands <= by_room { 2 } else { 3 }] += amount.raw() / 1000;
                    *if by_hands <= by_room {
                        &mut plan.flow.full_hands
                    } else {
                        &mut plan.flow.full_room
                    } += amount;
                }
            }
            plan
        })
        .collect();
    // Whole levels, fund by fund in market order, each taking the hands it hires and the room
    // the host has left this month (`foreign_capital::MAX_INFLOW`).
    let mut idle = idle;
    let mut absorb: Vec<Fixed> = econ
        .markets
        .iter()
        .map(|m| m.gdp_last_year * max_inflow / 12)
        .collect();
    let rooms: Vec<HostRoom> = absorb
        .iter()
        .map(|&ceiling| HostRoom {
            ceiling,
            used: Fixed::ZERO,
        })
        .collect();
    let mut out = Vec::new();
    let mut flows = Vec::with_capacity(nm);
    let construction = cat.construction;
    for (o, plan) in plans.into_iter().enumerate() {
        let mut flow = plan.flow;
        for (i, v) in plan.held.iter().enumerate() {
            ABROAD_HELD[i].fetch_add(*v, std::sync::atomic::Ordering::Relaxed);
        }
        let mut started = 0i64;
        let mut levels: Vec<i64> = vec![0; plan.sites.len()];
        // First the earnings the fund keeps in each host: whole levels at the sites there that
        // beat its home return, the heaviest first.
        let mut from_retained: Vec<i64> = vec![0; plan.sites.len()];
        let mut kept: Vec<(u16, Fixed)> = world
            .foreign
            .retained
            .range((o as u16, 0)..=(o as u16, u16::MAX))
            .map(|(&(_, host), &amount)| (host, amount))
            .collect();
        if !kept.is_empty() {
            let mut order: Vec<usize> = (0..plan.sites.len())
                .filter(|&i| plan.amounts[i].1 > Fixed::ZERO)
                .collect();
            order.sort_by(|a, b| plan.amounts[*b].1.cmp(&plan.amounts[*a].1).then(a.cmp(b)));
            for i in order {
                let (ri, kind, method, cost) = plan.sites[i];
                let host = econ.regions[ri].market;
                let hands = cat.buildings[kind as usize].methods[method as usize].workers;
                let Some(k) = kept.iter_mut().find(|k| k.0 == host) else {
                    continue;
                };
                let room = &mut absorb[host as usize];
                while k.1 >= cost && *room >= cost && idle[ri] >= hands && started < MAX_ABROAD {
                    k.1 -= cost;
                    *room -= cost;
                    from_retained[i] += 1;
                    idle[ri] -= hands;
                    started += 1;
                }
            }
        }
        let mut spare = Fixed::ZERO;
        for (i, &(ri, kind, method, cost)) in plan.sites.iter().enumerate() {
            let (amount, _) = plan.amounts[i];
            if amount <= Fixed::ZERO {
                continue;
            }
            let hands = cat.buildings[kind as usize].methods[method as usize].workers;
            let host = econ.regions[ri].market as usize;
            let want = (amount / cost).to_int_floor().max(0);
            let staffed = want.min(idle[ri] / hands);
            let n = staffed
                .min((absorb[host] / cost).to_int_floor())
                .min(MAX_ABROAD - started)
                .max(0);
            held(4, cost * (want - staffed));
            held(5, cost * (staffed - n));
            flow.unbuilt_hands += cost * (want - staffed);
            flow.unbuilt_room += cost * (staffed - n);
            levels[i] = n;
            absorb[host] -= cost * n;
            idle[ri] -= n * hands;
            started += n;
            spare += amount - cost * n;
        }
        // What the split left in pieces too small for a level goes, a level at a time, to
        // the sites of most weight.
        let mut order: Vec<usize> = (0..plan.sites.len())
            .filter(|&i| plan.amounts[i].1 > Fixed::ZERO)
            .collect();
        order.sort_by(|a, b| plan.amounts[*b].1.cmp(&plan.amounts[*a].1).then(a.cmp(b)));
        for i in order {
            let (ri, kind, method, cost) = plan.sites[i];
            let hands = cat.buildings[kind as usize].methods[method as usize].workers;
            let host = econ.regions[ri].market as usize;
            if started >= MAX_ABROAD || spare < cost || idle[ri] < hands || absorb[host] < cost {
                continue;
            }
            levels[i] += 1;
            absorb[host] -= cost;
            idle[ri] -= hands;
            started += 1;
            spare -= cost;
        }
        for (i, &(ri, kind, method, cost)) in plan.sites.iter().enumerate() {
            let host = &econ.markets[econ.regions[ri].market as usize];
            let b = &cat.buildings[kind as usize];
            for n in 0..levels[i] + from_retained[i] {
                let mut points = Fixed::ZERO;
                let goods = b
                    .construction
                    .iter()
                    .filter_map(|&(g, share, work)| {
                        if let Some(cg) = construction
                            && work
                        {
                            points +=
                                cost.mul_ratio(share, 1000) / cat.goods[cg as usize].base_price;
                            return None;
                        }
                        Some((g, cost.mul_ratio(share, 1000) / host.price[g as usize]))
                    })
                    .collect();
                out.push(Build {
                    region: ri,
                    kind,
                    method,
                    // A farm from abroad waits for the host's quota as those at home do.
                    by_hand: None,
                    goods,
                    points,
                    cost,
                    clears: None,
                    owner: Some(o as u16),
                    from_retained: n < from_retained[i],
                });
            }
        }
        flows.push(flow);
    }
    (out, flows, rooms)
}

/// The public works the governments asked for (D8, `GameCommand::AddWork`), each checked
/// against what the state may build there; one it may not build is dropped. `rule` holds the
/// public works the rule queues this month, counted against the state's ceiling.
#[allow(clippy::too_many_arguments)]
pub fn accept_requests(
    cat: &Catalogue,
    world: &GameWorld,
    unlocks: &Unlocks<'_>,
    year: i32,
    is_stopped: &dyn Fn(usize) -> bool,
    rule: &[super::state::Project],
    state: Option<&StateRule>,
    occupier: bool,
) -> Vec<(super::state::Project, bool, u16)> {
    let mut public: Vec<(super::state::Project, bool, u16)> = Vec::new();
    for q in &world.levers.requests {
        let earlier: Vec<super::state::Project> = public.iter().map(|e| e.0.clone()).collect();
        if let Some((p, own)) = accept_one(
            cat, world, unlocks, year, is_stopped, rule, &earlier, q, state, occupier,
        ) {
            public.push((p, own, q.market));
        }
    }
    public
}

/// One public work asked for (`accept_requests`): the work that joins the queue, and whether it
/// is a factory of the state's own (`state` on and a kind the state may own, `econ::industry`),
/// or `None` when the state may not build it there. `rule` and `earlier` are works not in the
/// queue yet that count against the state's ceiling.
#[allow(clippy::too_many_arguments)]
pub fn accept_one(
    cat: &Catalogue,
    world: &GameWorld,
    unlocks: &Unlocks<'_>,
    year: i32,
    is_stopped: &dyn Fn(usize) -> bool,
    rule: &[super::state::Project],
    earlier: &[super::state::Project],
    q: &super::levers::WorkRequest,
    state: Option<&StateRule>,
    occupier: bool,
) -> Option<(super::state::Project, bool)> {
    let econ = &world.econ;
    // A work on land the country does not own: only a railway or a road on land it holds, with
    // the occupier's works (`Switches::occupier_works`, OC1).
    if econ
        .regions
        .get(q.region as usize)
        .is_some_and(|r| r.market != q.market)
    {
        if !occupier {
            return None;
        }
        return super::occupier::work(
            cat,
            world,
            unlocks,
            usize::from(q.market),
            q.region,
            usize::from(q.kind),
        )
        .map(|p| (p, false));
    }
    if is_stopped(q.region as usize) {
        return None;
    }
    let (_, method, points) =
        super::public::buildable_in(cat, econ, unlocks, usize::from(q.market), q.region as usize)
            .into_iter()
            .find(|x| x.0 == usize::from(q.kind))
            .or_else(|| {
                // A productive building (a state firm, or a plant the state builds itself): wherever a
                // method of it is known and the state's deposits or land leave room for another level,
                // counting the levels already in the queue.
                let b = cat.buildings.get(usize::from(q.kind))?;
                if b.public || b.informal || b.traditional {
                    return None;
                }
                let r = econ.regions.get(q.region as usize)?;
                let queued = econ
                    .markets
                    .get(usize::from(q.market))?
                    .queue
                    .iter()
                    .chain(rule)
                    .chain(earlier)
                    .filter(|p| p.region == q.region && p.kind == q.kind)
                    .count() as i64;
                let built = r.levels_of(q.kind);
                if built + queued >= super::public::level_ceiling(cat, usize::from(q.kind), r, year)
                {
                    return None;
                }
                super::public::state_plant_in(
                    cat,
                    econ,
                    unlocks,
                    usize::from(q.market),
                    q.region as usize,
                    usize::from(q.kind),
                )
            })?;
    // A factory of the state's own runs what the country's plants of the kind run (E1).
    let own = state.filter(|_| {
        cat.buildings
            .get(usize::from(q.kind))
            .is_some_and(super::industry::state_builds)
    });
    let method = own
        .and_then(|r| {
            state_method(
                cat,
                world,
                unlocks,
                q,
                &cat.buildings[usize::from(q.kind)],
                r,
            )
        })
        .unwrap_or(method);
    Some((
        super::state::Project {
            region: q.region,
            kind: q.kind,
            method,
            public: true,
            points,
            left: points,
        },
        own.is_some(),
    ))
}

/// The works the governments asked for enter the queue the day after they are asked
/// (`accept_requests`), not at the month's investment: a decision shows in the queue at once.
pub struct WorkRequests {
    pub cat: Arc<Catalogue>,
    pub tree: Option<Arc<crate::research::TechTree>>,
    /// `Switches::occupied_works`: no work starts in a region its owner does not hold.
    pub occupied_works: bool,
    /// `Switches::occupier_works` (OC1): the occupier builds railways and roads on the land it
    /// holds.
    pub occupier_works: bool,
    /// `Switches::state_industry`: the factories the state orders are its own.
    pub state: Option<StateRule>,
    /// `Switches::own_input_fix`.
    pub own_input: bool,
    /// `Switches::method_by_input_loss` (CG1 b).
    pub input_loss: bool,
}

impl System<GameWorld> for WorkRequests {
    type Changes = Vec<(super::state::Project, bool, u16)>;
    fn name(&self) -> &'static str {
        "economy-work-requests"
    }
    fn cadence(&self) -> Cadence {
        Cadence::Daily
    }
    fn access(&self) -> Access {
        let a = Access::new().read(ECON).write(ECON);
        if self.occupied_works {
            a.read(crate::war::WAR)
        } else {
            a
        }
    }
    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        if world.levers.requests.is_empty() {
            return Vec::new();
        }
        let cat = &*self.cat;
        let stopped = self
            .occupied_works
            .then(|| super::construction::stopped(world))
            .flatten();
        let stopped = stopped.as_deref();
        let is_stopped = |ri: usize| stopped.is_some_and(|s| s[ri]);
        let year = ctx.date.year;
        let unlocks = Unlocks::new(cat, year, self.tree.as_deref(), &world.research)
            .with_own_input(self.own_input)
            .with_input_loss(self.input_loss);
        accept_requests(
            cat,
            world,
            &unlocks,
            year,
            &is_stopped,
            &[],
            self.state.as_ref(),
            self.occupied_works && self.occupier_works,
        )
    }
    fn apply(&self, _ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        if world.levers.requests.is_empty() {
            return;
        }
        for (p, own, market) in changes {
            if own {
                world.industry.add_order(p.region, p.kind);
            }
            world.econ.markets[usize::from(market)].queue.push(p);
        }
        world.levers.requests.clear();
    }
}

#[cfg(test)]
mod capital_tests {
    use super::*;
    use crate::econ::catalogue::Method;

    #[test]
    fn without_declared_capital_the_choice_is_the_profit_itself() {
        let m = Method::default();
        let profit = Fixed::from_int(1234);
        assert_eq!(method_score(&m, profit), profit);
        let unit = Method {
            capital: Some(Fixed::ONE),
            ..Method::default()
        };
        assert_eq!(method_score(&unit, profit), profit);
    }

    #[test]
    fn a_method_that_ties_up_more_capital_needs_more_profit() {
        // A gas turbine at a third of the capital beats a reactor earning twice as much.
        let gas = Method {
            capital: Some(milli(385)),
            ..Method::default()
        };
        let nuclear = Method {
            capital: Some(milli(3960)),
            ..Method::default()
        };
        assert!(
            method_score(&gas, Fixed::from_int(25)) > method_score(&nuclear, Fixed::from_int(74))
        );
    }
}

#[cfg(test)]
mod layoff_tests {
    use super::*;

    #[test]
    fn a_plant_at_the_floor_of_use_lays_off_gradually() {
        // A level of 1,000 jobs at 5 % use needs 50: the crew falls 15 % of the excess a month.
        let target = jobs_in_use(1000, milli(50));
        assert_eq!(target, 50);
        let mut crew = 1000;
        let mut months = 0;
        while crew > target + 100 {
            crew = crew_next_month(crew, target);
            months += 1;
        }
        // About four months of half-life: within 100 of the need in a year or so, not in a week.
        assert!((10..=14).contains(&months), "{months} months");
        assert_eq!(crew_next_month(1000, 1000), 1000);
        assert_eq!(crew_next_month(51, 50), 50, "the last worker goes too");
    }

    #[test]
    fn the_wage_floor_of_a_small_market_fades_without_a_jump() {
        let (own, floor) = (milli(1_000), Fixed::from_int(20));
        assert_eq!(small_market_wage(own, floor, 2_000), floor);
        assert_eq!(small_market_wage(own, floor, 5_000), floor);
        let mid = small_market_wage(own, floor, 7_500);
        assert!(mid > own && mid < floor);
        // One worker either side of the threshold: no jump.
        let below = small_market_wage(own, floor, MIN_HANDS_FOR_A_WAGE - 1);
        assert!(below - own < milli(10), "{}", below.to_f64_lossy());
        assert_eq!(small_market_wage(own, floor, MIN_HANDS_FOR_A_WAGE), own);
        assert_eq!(
            small_market_wage(Fixed::from_int(30), floor, 100),
            Fixed::from_int(30)
        );
    }

    #[test]
    fn hiring_up_to_the_use_is_at_once() {
        assert_eq!(crew_next_month(200, 900), 900);
        assert_eq!(jobs_in_use(1000, Fixed::ONE), 1000);
        assert_eq!(jobs_in_use(999, milli(500)), 500, "rounded up");
    }
}

#[cfg(test)]
mod strike_tests {
    use super::*;

    /// A strike against the war (`war::antiwar`) stops the war industry and keeps the people:
    /// the same sizes and the same employed, every other plant staffed as before.
    #[test]
    fn a_strike_stops_the_war_industry_and_keeps_the_people() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let d = crate::data::GameData::load(&root).unwrap_or_else(|e| panic!("{e}"));
        let w = d.new_world();
        let cat = &*d.catalogue;
        let military = |r: &crate::econ::Region| {
            r.plants
                .iter()
                .any(|p| p.levels > 0 && cat.buildings[p.kind as usize].group == MILITARY_INDUSTRY)
        };
        let r = w
            .econ
            .regions
            .iter()
            .find(|r| military(r))
            .expect("a region with war industry");
        let mv = super::super::migration::Moves::default();
        let run = |strike| {
            let mut c = labour_region(cat, r, &mv, None, None, None, None, false, None, None, None);
            on_strike(cat, r, &mut c.staffing, strike);
            c
        };
        let calm = run(0);
        let struck = run(300);
        assert_eq!(
            calm.pops, struck.pops,
            "the strikers stay in the people, employed"
        );
        let mut stopped = 0;
        for ((p, a), b) in r.plants.iter().zip(&calm.staffing).zip(&struck.staffing) {
            if cat.buildings[p.kind as usize].group == MILITARY_INDUSTRY && a.is_positive() {
                assert_eq!(*b, *a - *a * Fixed::from_ratio(300, 1000));
                stopped += 1;
            } else {
                assert_eq!(a, b);
            }
        }
        assert!(stopped > 0);
    }
}

#[cfg(test)]
mod laid_off_wait_tests {
    use super::*;

    /// The most populous state, every plant at `used`, its crews full or as short as the people
    /// allow, one month on.
    fn month(used: Fixed, whole_crew_at: Option<Fixed>, waiting: Option<i64>) -> LabourChange {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let d = crate::data::GameData::load(&root).unwrap_or_else(|e| panic!("{e}"));
        let cat = &*d.catalogue;
        let w = d.new_world();
        let mut r = w
            .econ
            .regions
            .iter()
            .max_by_key(|r| r.population())
            .expect("a state")
            .clone();
        let mv = super::super::migration::Moves::default();
        let full = labour_region(
            cat, &r, &mv, None, None, None, None, false, None, None, None,
        );
        for (pop, (size, employed)) in r.pops.iter_mut().zip(full.pops) {
            (pop.size, pop.employed) = (size, employed);
        }
        if let (Some(k), Some(levels)) = (cat.informal, full.informal) {
            let p = r.plant_mut(k);
            (p.levels, p.method) = (levels, 0);
        }
        for p in &mut r.plants {
            p.utilization = used;
        }
        labour_region(
            cat,
            &r,
            &mv,
            None,
            None,
            whole_crew_at,
            None,
            false,
            None,
            None,
            waiting,
        )
    }

    fn idle(c: &LabourChange) -> i64 {
        livelihood::WAGE_TRADES
            .iter()
            .map(|&p| (workers(c.pops[p].0) - c.pops[p].1).max(0))
            .sum()
    }

    #[test]
    fn a_plant_keeps_its_whole_crew_down_to_the_busy_use() {
        let kept = month(BUSY_UTILIZATION, Some(BUSY_UTILIZATION), Some(0));
        let never = month(BUSY_UTILIZATION, None, None);
        assert_eq!(kept.pops, never.pops);
        assert_eq!(kept.laid_off, Some(0));
        // Below it, and without the slack at the same use, somebody goes.
        let below = month(milli(600), Some(BUSY_UTILIZATION), Some(0));
        assert!(below.laid_off > Some(0), "{:?}", below.laid_off);
        let no_slack = month(BUSY_UTILIZATION, Some(Fixed::ONE), Some(0));
        assert!(no_slack.laid_off > Some(0), "{:?}", no_slack.laid_off);
    }

    #[test]
    fn the_laid_off_are_unemployed_and_not_on_the_street() {
        let street = month(milli(500), Some(BUSY_UTILIZATION), None);
        let waits = month(milli(500), Some(BUSY_UTILIZATION), Some(0));
        assert_eq!(street.laid_off, None);
        assert!(waits.informal < street.informal);
        assert!(idle(&waits) > idle(&street));
        // Nobody appears or vanishes, and the plants keep the same crews.
        let people = |c: &LabourChange| c.pops.iter().map(|p| p.0).sum::<i64>();
        assert_eq!(people(&waits), people(&street));
        // The stock never counts more people than are without a plant's job.
        assert!(waits.laid_off.unwrap() <= idle(&waits) + 1);
    }
}
