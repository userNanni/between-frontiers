//! The figures of every state the simulation runs, for the state panel and the state lens: its
//! people, jobs, household income, schooling and towns, the buildings it has and the works
//! under way there. Read once a month, for every state at once (some hundreds, a few microseconds
//! each), so a click on the map needs no round trip to the simulation.

use bf_sim::econ::{Catalogue, Region, scarcity};
use bf_sim::game::{GameWorld, Switches};
use laplace_schelling::Fixed;
use laplace_schelling::calendar::Date;

const PEASANT: usize = bf_sim::econ::prof::PEASANT;

/// Professions the state employs directly.
const GOVERNMENT: [usize; 3] = [
    bf_sim::econ::prof::CIVIL_SERVANT,
    bf_sim::econ::prof::SOLDIER,
    bf_sim::econ::prof::CLERGY,
];

/// One building kind in the state.
#[derive(Clone, Debug, PartialEq)]
pub struct StatePlant {
    /// Building key (`building-<key>`).
    pub key: String,
    pub levels: i64,
    pub workers: f64,
    /// A year's output at this month's prices.
    pub output: f64,
    /// A state firm: its levels are the state's.
    pub state_firm: bool,
    /// The building and its region, for `CloseStateLevels`.
    pub kind: u16,
    pub region: u32,
    /// Levels of a common plant the state owns (`econ::industry`, E0).
    pub owned: i64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StateFigures {
    /// The simulation runs this state (a region of a market).
    pub known: bool,
    /// Index of the market (country) it trades in, in the simulation's order.
    pub market: u16,
    pub colony: bool,
    pub population: i64,
    /// The labour force: each profession's working share (`econ::WORKER_SHARE`, 40 % of its
    /// people, dependents being the rest).
    pub workforce: i64,
    /// Of it, those at work in a plant or for the state (servants, soldiers, clergy).
    pub employed: i64,
    /// Peasants of the labour force with no job in a plant: they live off their own plot
    /// (`week::subsistence_food`).
    pub subsistence: i64,
    /// The rest of the labour force (every profession but peasants), and the jobless in it:
    /// the unemployment the simulation has.
    pub others: i64,
    pub jobless: i64,
    /// Households' income over a year, after tax, at last week's pace.
    pub income: f64,
    /// The food the families grow and eat themselves over a year, at this month's price level
    /// (RC1, `week::own_food_value`); `None` with the switch `own_food_is_income` off.
    pub own_food: Option<f64>,
    /// What a hand earned last week on the land and in the towns' plants (GT1,
    /// `econ::farm_pay`); `None` with the switch `farm_wage_picks_method` off, and each side
    /// `None` with nobody at work in it.
    pub hand_pay: Option<[Option<f64>; 2]>,
    pub literacy: f64,
    pub urban: f64,
    /// Share of the labour force of the towns at work in light, heavy and military industry.
    pub industry: f64,
    /// The plants' output over a year at this month's prices.
    pub output: f64,
    /// The country's GDP of last year shared by the states' household income, as the country
    /// figures split metropole and colonies (`live::read`); `None` before the first year ends.
    pub gdp: Option<f64>,
    /// Building kinds here, most levels first.
    pub plants: Vec<StatePlant>,
    /// Works under way here: public, private.
    pub works: [usize; 2],
    /// N8: per mille of the productivity lost to a nuclear strike's fallout.
    pub fallout: u32,
    /// N11: the people here committed to a death by the fallout's cancer, not dead yet; and the
    /// late dead of the fallout of the country it trades in, apart from the strikes' dead.
    pub committed: u64,
    pub late_dead: u64,
    /// FN7 (switch `occupation_resistance`): the resistance here against its occupier.
    pub resistance: Option<StateResistance>,
    /// `gradual_switches`: the month (1 to 12) its plants look at their methods
    /// (`yearly::switch_month`); `None` with the switch off (every plant in January).
    pub switch_month: Option<u8>,
    /// EW1 (switches `wage_by_scarcity` and `migration_to_vacancy`): the places its plants
    /// cannot fill; `None` with both off, or with no plant that asks for hands.
    pub scarcity: Option<StateScarcity>,
    /// `call_up_from_all`: the men of the state in uniform by the trade they left; `None` with the
    /// switch off or with no soldier from here.
    pub uniform: Option<crate::forces_view::CameFrom>,
}

/// EW1: the empty places of a state's plants and what they do (`econ::scarcity`).
#[derive(Clone, Debug, PartialEq)]
pub struct StateScarcity {
    /// Places for farm hands and labourers, and those filled.
    pub places: i64,
    pub filled: i64,
    /// Professions with places left empty (`economy::PROFESSIONS` index), most empty first.
    pub empty: Vec<EmptyPlaces>,
    /// `wage_by_scarcity`: what the empty places do to the wage.
    pub wage: Option<ScarcityWage>,
    /// `migration_to_vacancy`: the pull on migrants from the country's other states (1 = none).
    pub pull: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EmptyPlaces {
    pub prof: usize,
    /// Share of its places left empty.
    pub share: f64,
    /// At or over `scarcity::POACH_MAX_VACANCY`: with `wage_by_scarcity`, a new plant that asks
    /// for it may not hire away from the others.
    pub closed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScarcityWage {
    pub factor: f64,
    /// Share of value added paid in wages by the plants here, lowest and highest kind: the plain
    /// one and the one the factor makes.
    pub plain: (f64, f64),
    pub paid: (f64, f64),
    /// The wage here over the country's average, 1 at the average (`econ::scarcity::relative`).
    pub relative: f64,
}

/// The state's empty places, with the switches' readings that are on. `relative`: its wage over
/// the country's average.
fn scarcity_of(
    cat: &Catalogue,
    r: &Region,
    switches: &Switches,
    relative: Option<Fixed>,
) -> Option<StateScarcity> {
    if !switches.wage_by_scarcity && !switches.migration_to_vacancy {
        return None;
    }
    let kinds = || {
        r.plants
            .iter()
            .filter(|p| p.levels > 0 && Some(p.kind) != cat.informal)
            .filter_map(|p| cat.buildings.get(usize::from(p.kind)))
    };
    kinds().next()?;
    let (places, filled) = scarcity::manual_places(cat, r);
    let mut empty: Vec<EmptyPlaces> = scarcity::vacancy_by_prof(cat, r)
        .into_iter()
        .enumerate()
        .filter(|(_, v)| *v > Fixed::ZERO)
        .map(|(prof, v)| EmptyPlaces {
            prof,
            share: v.to_f64_lossy(),
            closed: v >= scarcity::POACH_MAX_VACANCY,
        })
        .collect();
    empty.sort_by(|a, b| b.share.total_cmp(&a.share).then(a.prof.cmp(&b.prof)));
    let factor = scarcity::wage_factor(cat, r);
    // Public services pay all their value added, whatever the factor.
    let shares = || {
        kinds()
            .filter(|b| !b.public && !b.informal)
            .map(|b| b.labor_share)
    };
    let wage = shares()
        .min()
        .zip(shares().max())
        .filter(|_| switches.wage_by_scarcity)
        .map(|(low, high)| {
            let paid = |s| scarcity::labor_share(s, factor).to_f64_lossy();
            ScarcityWage {
                factor: factor.to_f64_lossy(),
                plain: (low.to_f64_lossy(), high.to_f64_lossy()),
                paid: (paid(low), paid(high)),
                relative: relative.map_or(1.0, Fixed::to_f64_lossy),
            }
        });
    Some(StateScarcity {
        places,
        filled,
        empty,
        wage,
        pull: switches
            .migration_to_vacancy
            .then(|| scarcity::vacancy_pull(scarcity::vacancy(cat, r)).to_f64_lossy()),
    })
}

/// FN7: the resistance in an occupied state, as of the month's reading.
#[derive(Clone, Debug, PartialEq)]
pub struct StateResistance {
    /// The occupier's tag.
    pub by: String,
    /// Per mille of the people who back the resistance.
    pub support: i32,
    /// Its armed fighters.
    pub armed: u64,
    /// The last week: the occupier's casualties to the ambush, and the fighters'.
    pub ambushed: u64,
    pub lost: u64,
}

impl StateFigures {
    /// Share of the labour force at work in a plant or for the state.
    pub fn employed_share(&self) -> Option<f64> {
        (self.workforce > 0).then_some(self.employed as f64 / self.workforce as f64)
    }

    /// Jobless share of the labour force outside the peasantry.
    pub fn unemployment(&self) -> Option<f64> {
        (self.others > 0).then_some(self.jobless as f64 / self.others as f64)
    }

    /// The money and, where it counts, the food the families grow for themselves.
    pub fn income_per_head(&self) -> Option<f64> {
        (self.population > 0)
            .then(|| (self.income + self.own_food.unwrap_or(0.0)) / self.population as f64)
    }

    /// The part of [`Self::income_per_head`] that is food of their own.
    pub fn own_food_per_head(&self) -> Option<f64> {
        self.own_food
            .filter(|_| self.population > 0)
            .map(|x| x / self.population as f64)
    }

    pub fn levels(&self) -> i64 {
        self.plants.iter().map(|p| p.levels).sum()
    }

    /// Levels of state firms here, and the state's levels of the common plants.
    pub fn state_levels(&self) -> i64 {
        self.plants
            .iter()
            .map(|p| if p.state_firm { p.levels } else { p.owned })
            .sum()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct StatesView {
    pub month: (i32, u8),
    /// By map state (`World::states` index, the state id less one).
    pub states: Vec<StateFigures>,
    /// The monuments begun in the game, for the map.
    pub monuments: Vec<Raised>,
}

/// How far a monument of the game has come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// In works, with so many quarters of them done, 0 to 3.
    Works(u8),
    Done,
}

/// A monument begun in the game.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Raised {
    /// Its key in `data/history/monuments.ron`.
    pub key: String,
    pub stage: Stage,
}

fn raised(world: &GameWorld) -> Vec<Raised> {
    let stage = |s: &bf_sim::monuments::Started| {
        if s.finished.is_some() {
            return Stage::Done;
        }
        let work = world.econ.markets.iter().find_map(|m| {
            let mut queue = m.queue.iter();
            queue.find(|w| (w.region, w.kind) == (s.region, s.kind))
        });
        let done = work.map_or(0.0, |w| {
            1.0 - w.left.to_f64_lossy() / w.points.to_f64_lossy().max(1e-9)
        });
        Stage::Works((done * 4.0).clamp(0.0, 3.0) as u8)
    };
    let all = world.monuments.started.iter();
    all.map(|s| Raised {
        key: s.key.clone(),
        stage: stage(s),
    })
    .collect()
}

pub fn read(
    world: &GameWorld,
    cat: &Catalogue,
    date: Date,
    switches: &Switches,
) -> Option<StatesView> {
    let econ = &world.econ;
    if econ.regions.is_empty() {
        return None;
    }
    let n = econ
        .regions
        .iter()
        .map(|r| usize::from(r.state))
        .max()
        .unwrap_or(0);
    let mut states = vec![StateFigures::default(); n];
    let relative = switches
        .wage_by_scarcity
        .then(|| scarcity::relative(econ, &scarcity::factors(cat, econ)));
    for (ri, r) in econ.regions.iter().enumerate() {
        let Some(slot) = usize::from(r.state)
            .checked_sub(1)
            .and_then(|i| states.get_mut(i))
        else {
            continue;
        };
        let Some(m) = econ.markets.get(usize::from(r.market)) else {
            continue;
        };
        let mut plants: Vec<StatePlant> = r
            .plants
            .iter()
            .filter(|p| p.levels > 0)
            .filter_map(|p| {
                let b = cat.buildings.get(usize::from(p.kind))?;
                let method = b.methods.get(usize::from(p.method))?;
                let (workers, output) = crate::buildings_view::plant_figures(b, method, r, m, p);
                Some(StatePlant {
                    key: b.key.clone(),
                    levels: p.levels,
                    workers,
                    output,
                    state_firm: b.state_firm,
                    kind: p.kind,
                    region: ri as u32,
                    owned: world.industry.state_level(ri, p.kind),
                })
            })
            .collect();
        let in_works: f64 = plants
            .iter()
            .filter(|p| {
                cat.buildings
                    .get(usize::from(p.kind))
                    .is_some_and(|b| b.group.ends_with("_industry"))
            })
            .map(|p| p.workers)
            .sum();
        plants.sort_by(|a, b| b.levels.cmp(&a.levels).then(a.key.cmp(&b.key)));
        let mut works = [0usize; 2];
        for p in m.queue.iter().filter(|p| p.region as usize == ri) {
            works[usize::from(!p.public)] += 1;
        }
        let population = r.population();
        // Each profession's labour force and those of it at work; the state's servants,
        // soldiers and clergy work for it, not in a plant.
        let workforce: Vec<i64> = r
            .pops
            .iter()
            .map(|p| bf_sim::econ::workers(p.size))
            .collect();
        let at_work: Vec<i64> = r
            .pops
            .iter()
            .enumerate()
            .map(|(i, p)| {
                if GOVERNMENT.contains(&i) {
                    workforce[i]
                } else {
                    p.employed.min(workforce[i])
                }
            })
            .collect();
        *slot = StateFigures {
            switch_month: switches
                .gradual_switches
                .then(|| bf_sim::econ::yearly::switch_month(ri)),
            scarcity: scarcity_of(cat, r, switches, relative.as_ref().map(|x| x[ri])),
            uniform: switches
                .call_up_from_all
                .then(|| {
                    let people = std::array::from_fn(|k| r.pops[k].size);
                    crate::forces_view::state_came_from(people, world.called.of(ri))
                })
                .filter(|c| !c.trades.is_empty() || c.unrecorded > 0),
            known: true,
            market: r.market,
            colony: r.colony,
            population,
            workforce: workforce.iter().sum(),
            employed: at_work.iter().sum(),
            subsistence: workforce[PEASANT] - at_work[PEASANT],
            others: workforce.iter().sum::<i64>() - workforce[PEASANT],
            jobless: (0..workforce.len())
                .filter(|&i| i != PEASANT)
                .map(|i| workforce[i] - at_work[i])
                .sum(),
            income: r
                .pops
                .iter()
                .map(|p| p.income.to_f64_lossy().max(0.0))
                .sum::<f64>()
                * 52.0,
            own_food: switches.own_food_is_income.then(|| {
                let level = m.money.price_level.to_f64_lossy()
                    / bf_sim::econ::money::INDEX_BASE.to_f64_lossy();
                bf_sim::econ::week::own_food_value(cat, r, m).to_f64_lossy() * 52.0 * level
            }),
            hand_pay: switches.farm_wage_picks_method.then(|| {
                let on_land = [PEASANT, bf_sim::econ::prof::FARM_LABORER];
                [true, false].map(|land| {
                    let (income, hands) = r
                        .pops
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| !GOVERNMENT.contains(i) && on_land.contains(i) == land)
                        .fold((0.0, 0), |(w, n), (_, p)| {
                            (w + p.income.to_f64_lossy(), n + p.employed)
                        });
                    (hands > 0).then_some(income / hands as f64)
                })
            }),
            literacy: r.literacy.to_f64_lossy(),
            urban: r.urban_share().to_f64_lossy(),
            industry: {
                let hands = bf_sim::econ::workers(bf_sim::econ::migration::urban_population(r));
                (in_works / hands.max(1) as f64).min(1.0)
            },
            output: plants.iter().map(|p| p.output).sum(),
            gdp: None,
            plants,
            works,
            fallout: world
                .war
                .nuclear
                .fallout
                .iter()
                .find(|(x, _)| *x as usize == ri)
                .map_or(0, |(_, l)| *l),
            committed: world.war.late.committed_of(ri as u32),
            late_dead: world.war.late.dead_of(r.market),
            resistance: world
                .occupation_resistance
                .regions
                .binary_search_by_key(&(ri as u32), |x| x.region)
                .ok()
                .map(|i| &world.occupation_resistance.regions[i])
                .and_then(|x| {
                    Some(StateResistance {
                        by: world.countries.iter().nth(usize::from(x.by))?.1.tag.clone(),
                        support: x.support,
                        armed: x.armed,
                        ambushed: x.ambushed,
                        lost: x.lost,
                    })
                }),
        };
    }
    // Last year's GDP of each country, shared by household income.
    let mut income = vec![0.0f64; econ.markets.len()];
    for f in states.iter().filter(|f| f.known) {
        if let Some(x) = income.get_mut(usize::from(f.market)) {
            *x += f.income;
        }
    }
    let year_done = !econ.history.is_empty();
    for f in states.iter_mut().filter(|f| f.known) {
        let total = income.get(usize::from(f.market)).copied().unwrap_or(0.0);
        let gdp = econ
            .markets
            .get(usize::from(f.market))
            .map_or(0.0, |m| m.gdp_last_year.to_f64_lossy());
        f.gdp = (year_done && total > 0.0).then_some(gdp * f.income / total);
    }
    Some(StatesView {
        month: (date.year, date.month),
        states,
        monuments: raised(world),
    })
}
