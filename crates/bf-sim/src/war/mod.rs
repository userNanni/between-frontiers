//! War (phase 5): the unit catalogue, the combat rules, the forces on the start date and the pure
//! functions the war systems will be built from. Not wired into the simulation: nothing here is
//! in the schedule, the `GameWorld` or the save. Design in `docs/war.pt-BR.md`.
//!
//! - [`catalogue`]: `data/military/units.ron` and `data/military/rules.ron`, resolved against the
//!   economy catalogue and the technology tree into [`Military`].
//! - [`forces`]: `data/scenario/1925/forces.ron`, the armies, navies and air forces of 1925.
//! - [`calc`]: costs, mobilization, supply, front allocation, the land, sea and air combat steps
//!   and war exhaustion. Every function is deterministic, in fixed point, with no clock and no
//!   random draw, and returns its result term by term.
//! - [`doctrine`]: the generation of an army (second or third), its causes, and how it changes
//!   the way a front concentrates and breaks through.
//! - [`nuclear`]: second strike hurdle by hurdle, deterrence and the rungs of the crisis ladder
//!   it leaves open.
//! - [`ledger`]: the war's cost, week by week and in total.

pub mod aging;
pub mod ai_orders;
pub mod antiwar;
pub mod arms;
pub mod army;
pub mod balance;
pub mod budget;
pub mod calc;
pub mod casus_belli;
pub mod catalogue;
pub mod civil;
pub mod colonial;
pub mod composition;
pub mod conscript;
pub mod conversion;
pub mod crisis;
pub mod demob;
pub mod doctrine;
pub mod fight;
pub mod fleet_fuel;
pub mod forces;
pub mod founding;
pub mod fronts;
pub mod grievance;
pub mod join;
pub mod late;
pub mod ledger;
pub mod levels;
pub mod levers;
pub mod memory;
pub mod mobilise;
pub mod nuclear;
pub mod nuclear_ai;
pub mod nuclear_use;
pub mod occupation;
pub mod programme;
pub mod range;
pub mod rearm;
pub mod record;
pub mod reserve;
pub mod resettle;
pub mod resistance;
pub mod rival_aid;
pub mod scorch;
pub mod sea;
pub mod state;
pub mod supply_path;
pub mod support;
pub mod system;
pub mod target;
pub mod terrain;
pub mod third;
pub mod training;
pub mod view;

use std::path::Path;

pub use calc::*;
pub use catalogue::*;
pub use crisis::{
    Conflicts, Crisis, CrisisRules, CrisisSetup, Stage, War as WarOn, Weighing, crisis_decide,
    crisis_week, weigh, weigh_crisis,
};
pub use doctrine::*;
pub use forces::*;
pub use ledger::*;
pub use nuclear::*;
pub use state::*;
pub use system::{
    AmmunitionReading, BudgetReading, ByClassAhead, ByClassParts, CallUpRoom, DepotLine, Forces,
    add_goods, ammunition_reading, budget_reading, by_class_ahead, by_class_reading,
    call_up_reading, can_equip, depot_reading, depot_unspent, kit_reading, needs_of,
    newest_generation, place_soldiers, state_purchases, state_purchases_fixed, station_soldiers,
};
pub use terrain::*;
pub use view::{OrderLine, OrdersView, UnitOffer, orders_view};

use crate::econ::Catalogue;
use crate::research::TechTree;
use crate::scenario::CountriesFile;

/// Everything the war data holds, loaded and checked.
#[derive(Clone, Debug)]
pub struct War {
    pub military: Military,
    /// The forces on the start date, when `data/scenario/1925/forces.ron` exists.
    pub forces_1925: Option<ForcesFile>,
    /// The equipment of each army in 1925, when `data/scenario/1925/forces_quality.ron` exists
    /// (the League's Armaments Year-Book 1924, `tools/war/forces_quality_1925.py`).
    pub quality_1925: Option<QualityFile>,
    /// Terrain of every state, when `assets/map/terrain.ron` exists.
    pub terrain: Option<TerrainFile>,
    /// How the forces sit in peace, when `data/military/peace.ron` exists.
    pub peace: Option<PeaceRules>,
    /// How crises run, when `data/military/crisis.ron` exists (slice B).
    pub crisis: Option<CrisisRules>,
    /// The km of border between neighbouring states, when `assets/map/borders.ron` exists.
    pub borders: Option<BordersFile>,
    /// War support and occupation, when `data/military/war.ron` exists (slice C).
    pub conduct: Option<support::ConductFile>,
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    ron::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Reads `data/military/` and the 1925 forces. `None` when `units.ron` is absent; an error when
/// it is present without the technology tree, or when anything fails to resolve or validate.
pub fn load(
    data: &Path,
    catalogue: &Catalogue,
    tree: Option<&TechTree>,
    countries: &CountriesFile,
) -> Result<Option<War>, String> {
    let units_path = data.join("military/units.ron");
    if !units_path.is_file() {
        return Ok(None);
    }
    let tree = tree.ok_or("data/military needs data/research/technologies.ron")?;
    let mut units: UnitsFile = read(&units_path)?;
    // Without the technology `helicopter` (the switch off), the helicopter units need
    // `gas_turbine`, as before it.
    if tree.tech("helicopter").is_none() {
        let swap = |list: &mut Vec<String>| {
            for k in list.iter_mut() {
                if k == "helicopter" {
                    *k = "gas_turbine".to_owned();
                }
            }
            let mut seen = Vec::new();
            list.retain(|k| {
                let new = !seen.contains(k);
                seen.push(k.clone());
                new
            });
        };
        for u in &mut units.types {
            swap(&mut u.requires);
            for g in &mut u.generations {
                swap(&mut g.requires);
            }
        }
    }
    let rules: RulesFile = read(&data.join("military/rules.ron"))?;
    let military = Military::build(&units, &rules, catalogue, tree)
        .map_err(|e| format!("data/military: {}", e.join("; ")))?;
    let forces_path = data.join("scenario/1925/forces.ron");
    let forces_1925 = if forces_path.is_file() {
        let file: ForcesFile = read(&forces_path)?;
        file.validate(&military, tree, countries)
            .map_err(|e| format!("scenario/1925/forces.ron: {}", e.join("; ")))?;
        Some(file)
    } else {
        None
    };
    let quality_path = data.join("scenario/1925/forces_quality.ron");
    let quality_1925 = if quality_path.is_file() {
        Some(read::<QualityFile>(&quality_path)?)
    } else {
        None
    };
    let terrain_path = data.join("../assets/map/terrain.ron");
    let terrain = if terrain_path.is_file() {
        Some(read::<TerrainFile>(&terrain_path)?)
    } else {
        None
    };
    let peace_path = data.join("military/peace.ron");
    let peace = if peace_path.is_file() {
        let peace = read::<PeaceRules>(&peace_path)?;
        if let Some(why) = peace.conscript_pay.as_ref().and_then(|r| r.check()) {
            return Err(format!("{}: {why}", peace_path.display()));
        }
        if let Some(Err(why)) = peace.training.as_ref().map(|r| r.validate()) {
            return Err(format!("{}: {why}", peace_path.display()));
        }
        Some(peace)
    } else {
        None
    };
    let crisis_path = data.join("military/crisis.ron");
    let crisis = if crisis_path.is_file() {
        Some(read::<CrisisRules>(&crisis_path)?)
    } else {
        None
    };
    let borders_path = data.join("../assets/map/borders.ron");
    let borders = if borders_path.is_file() {
        Some(read::<BordersFile>(&borders_path)?)
    } else {
        None
    };
    let conduct_path = data.join("military/war.ron");
    let conduct = if conduct_path.is_file() {
        Some(read::<support::ConductFile>(&conduct_path)?)
    } else {
        None
    };
    Ok(Some(War {
        military,
        forces_1925,
        quality_1925,
        terrain,
        peace,
        crisis,
        borders,
        conduct,
    }))
}
