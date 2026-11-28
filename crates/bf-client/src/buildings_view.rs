//! What the player's country has built: every building kind with its levels, workers, output,
//! use and profit, summed over the states and state by state (the economy window's buildings
//! tab). Read only, once a month and when the works queue changes.
//!
//! Per plant the simulation keeps its levels, one method, staffing, the share of inputs it got,
//! utilization and the owners' weekly profit (`econ::Plant`). Workers and output follow from
//! them as the week computes them (`week::plant_run`): workers are the method's jobs × levels ×
//! staffing; output is the method's outputs × levels × staffing × productivity × utilization ×
//! inputs obtained, valued at the market's prices.

use bf_sim::econ::Catalogue;
use bf_sim::game::GameWorld;
use laplace_schelling::Fixed;
use laplace_schelling::calendar::Date;

/// One building kind in one state.
#[derive(Clone, Debug, PartialEq)]
pub struct StateRow {
    /// Region index in the simulation.
    pub region: u32,
    /// Map state id.
    pub state: u16,
    /// A colony of the country (the region's `colony`).
    pub colony: bool,
    pub levels: i64,
    /// Levels under construction here (public and private works).
    pub building: i64,
    /// Method key the plant runs.
    pub method: String,
    pub workers: f64,
    /// Value of a year's output at this month's prices.
    pub output: f64,
    /// Owners' profit over a year at last week's pace (negative: a loss).
    pub profit: f64,
    pub utilization: f64,
    pub staffing: f64,
    /// Share of its inputs the plant obtained.
    pub inputs: f64,
}

/// One building kind over the whole country.
#[derive(Clone, Debug, PartialEq)]
pub struct KindRow {
    pub kind: u16,
    pub key: String,
    /// Index into `economy::BUILDING_GROUPS`.
    pub group: u8,
    /// Built and paid for by the state (schools, hospitals, roads).
    pub public: bool,
    /// A state firm (`Building::state_firm`): every level is the state's, its profit or loss
    /// the treasury's.
    pub state_firm: bool,
    /// Levels of the common plants of the kind the state owns (`econ::industry`, E0).
    pub owned: i64,
    pub levels: i64,
    pub building: i64,
    pub workers: f64,
    pub output: f64,
    pub profit: f64,
    /// Means weighted by levels.
    pub utilization: f64,
    pub staffing: f64,
    /// Its states, most levels first.
    pub states: Vec<StateRow>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BuildingsView {
    pub month: (i32, u8),
    /// Length of the works queue when read: a work that finished or started reads it again.
    pub queue: usize,
    pub kinds: Vec<KindRow>,
}

impl KindRow {
    /// The kind over the states `keep` keeps, its totals summed again; `None` when it keeps
    /// none.
    pub fn over(&self, keep: impl Fn(&StateRow) -> bool) -> Option<KindRow> {
        let states: Vec<StateRow> = self.states.iter().filter(|s| keep(s)).cloned().collect();
        if states.is_empty() {
            return None;
        }
        let levels: i64 = states.iter().map(|s| s.levels).sum();
        let weighted = |f: fn(&StateRow) -> f64| {
            if levels > 0 {
                states.iter().map(|s| f(s) * s.levels as f64).sum::<f64>() / levels as f64
            } else {
                0.0
            }
        };
        Some(KindRow {
            levels,
            building: states.iter().map(|s| s.building).sum(),
            workers: states.iter().map(|s| s.workers).sum(),
            output: states.iter().map(|s| s.output).sum(),
            profit: states.iter().map(|s| s.profit).sum(),
            utilization: weighted(|s| s.utilization),
            staffing: weighted(|s| s.staffing),
            states,
            key: self.key.clone(),
            ..*self
        })
    }
}

impl BuildingsView {
    /// The country has colonies among the states with buildings.
    pub fn has_colonies(&self) -> bool {
        self.kinds.iter().any(|k| k.states.iter().any(|s| s.colony))
    }

    /// Levels of state firms and the state's levels of common plants, and the state firms'
    /// under construction.
    pub fn state_levels(&self) -> (i64, i64) {
        self.kinds.iter().fold((0, 0), |(l, b), k| {
            if k.state_firm {
                (l + k.levels, b + k.building)
            } else {
                (l + k.owned, b)
            }
        })
    }

    /// Totals by group (`economy::BUILDING_GROUPS` order): levels, workers, output, profit.
    pub fn groups(&self) -> Vec<[f64; 4]> {
        let mut out = vec![[0.0; 4]; bf_sim::economy::BUILDING_GROUPS.len()];
        for k in &self.kinds {
            if let Some(g) = out.get_mut(usize::from(k.group)) {
                g[0] += k.levels as f64;
                g[1] += k.workers;
                g[2] += k.output;
                g[3] += k.profit;
            }
        }
        out
    }
}

fn f(x: Fixed) -> f64 {
    x.to_f64_lossy()
}

/// A plant's workers and a year's output at the market's prices, as the week runs it
/// (`week::plant_run`): levels × staffing × productivity × utilization × inputs obtained.
pub fn plant_figures(
    b: &bf_sim::econ::Building,
    method: &bf_sim::econ::catalogue::Method,
    r: &bf_sim::econ::Region,
    m: &bf_sim::econ::Market,
    p: &bf_sim::econ::Plant,
) -> (f64, f64) {
    let tfp = bf_sim::econ::plant_tfp(r, m, b);
    let scale = Fixed::from_int(p.levels) * p.staffing * tfp * p.utilization * p.input_ratio;
    let price = |g: u16| m.price.get(usize::from(g)).copied().unwrap_or(Fixed::ZERO);
    let output: Fixed = method
        .outputs
        .iter()
        .map(|(g, q)| *q * scale * price(*g))
        .sum();
    let workers = method.workers as f64 * p.levels as f64 * f(p.staffing);
    (workers, f(output) * 52.0)
}

/// The player's buildings, or `None` without a player or an economy.
pub fn read(world: &GameWorld, tag: &str, cat: &Catalogue, date: Date) -> Option<BuildingsView> {
    let ci = world.countries.iter().position(|(_, c)| c.tag == tag)?;
    let m = world.econ.markets.get(ci)?;
    let mut kinds: Vec<Option<KindRow>> = vec![None; cat.buildings.len()];
    let mut queued: std::collections::BTreeMap<(u32, u16), i64> = Default::default();
    for p in &m.queue {
        *queued.entry((p.region, p.kind)).or_default() += 1;
    }
    let mut add =
        |ri: u32, r: &bf_sim::econ::Region, kind: u16, plant: Option<&bf_sim::econ::Plant>| {
            let Some(b) = cat.buildings.get(usize::from(kind)) else {
                return;
            };
            let building = queued.get(&(ri, kind)).copied().unwrap_or(0);
            let (levels, row) = match plant {
                Some(p) if p.levels > 0 => {
                    let Some(method) = b.methods.get(usize::from(p.method)) else {
                        return;
                    };
                    let (workers, output) = plant_figures(b, method, r, m, p);
                    (
                        p.levels,
                        StateRow {
                            region: ri,
                            state: r.state,
                            colony: r.colony,
                            levels: p.levels,
                            building,
                            method: method.key.clone(),
                            workers,
                            output,
                            profit: f(p.profit) * 52.0,
                            utilization: f(p.utilization),
                            staffing: f(p.staffing),
                            inputs: f(p.input_ratio),
                        },
                    )
                }
                _ if building > 0 => (
                    0,
                    StateRow {
                        region: ri,
                        state: r.state,
                        colony: r.colony,
                        levels: 0,
                        building,
                        method: String::new(),
                        workers: 0.0,
                        output: 0.0,
                        profit: 0.0,
                        utilization: 0.0,
                        staffing: 0.0,
                        inputs: 0.0,
                    },
                ),
                _ => return,
            };
            let k = kinds[usize::from(kind)].get_or_insert_with(|| KindRow {
                kind,
                key: b.key.clone(),
                group: b.group_ix,
                public: b.public,
                state_firm: b.state_firm,
                owned: 0,
                levels: 0,
                building: 0,
                workers: 0.0,
                output: 0.0,
                profit: 0.0,
                utilization: 0.0,
                staffing: 0.0,
                states: Vec::new(),
            });
            k.owned += world.industry.state_level(ri as usize, kind);
            k.levels += levels;
            k.building += row.building;
            k.workers += row.workers;
            k.output += row.output;
            k.profit += row.profit;
            k.utilization += row.utilization * levels as f64;
            k.staffing += row.staffing * levels as f64;
            k.states.push(row);
        };
    for (ri, r) in world.econ.regions.iter().enumerate() {
        if usize::from(r.market) != ci {
            continue;
        }
        let ri = ri as u32;
        for p in r.plants.iter().filter(|p| p.levels > 0) {
            add(ri, r, p.kind, Some(p));
        }
        // Works for a building the state has none of yet.
        for (&(qr, kind), _) in queued.range((ri, 0)..=(ri, u16::MAX)) {
            debug_assert_eq!(qr, ri);
            if !r.plants.iter().any(|p| p.kind == kind && p.levels > 0) {
                add(ri, r, kind, None);
            }
        }
    }
    let mut kinds: Vec<KindRow> = kinds.into_iter().flatten().collect();
    for k in &mut kinds {
        if k.levels > 0 {
            k.utilization /= k.levels as f64;
            k.staffing /= k.levels as f64;
        }
        k.states
            .sort_by(|a, b| b.levels.cmp(&a.levels).then(b.building.cmp(&a.building)));
    }
    Some(BuildingsView {
        month: (date.year, date.month),
        queue: m.queue.len(),
        kinds,
    })
}
