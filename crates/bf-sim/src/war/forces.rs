//! Armies, navies and air forces on the start date (`data/scenario/1925/forces.ron`).
//!
//! Each row is one unit type of one country, counted in the element of its domain: men for land
//! (the catalogue's element is 1,000 men), ships for the sea, aircraft for the air. Every row has
//! a source; a row whose number is not stated by the source carries `estimate` with the method.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::catalogue::{Domain, Military};
use crate::research::{Stage, TechTree};
use crate::scenario::{CountriesFile, Tag};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ForcesFile {
    /// ISO date the file describes; the same as `countries.ron`.
    pub start_date: String,
    pub countries: Vec<CountryForces>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CountryForces {
    pub tag: Tag,
    pub rows: Vec<ForceRow>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Station {
    /// In the metropole (or the whole country, for one without colonies).
    #[default]
    Metropole,
    /// Raised or stationed in the colonies.
    Colonies,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ForceRow {
    /// Unit type key in `data/military/units.ron`.
    #[serde(rename = "type")]
    pub unit: String,
    /// Men (land), ships (sea) or aircraft (air and strategic).
    pub count: u64,
    #[serde(default)]
    pub station: Station,
    /// Total displacement of the ships of the row, in tonnes, when the source gives it. The
    /// catalogue's tonnage is a class average; a navy of small torpedo boats counted as
    /// destroyers keeps its real weight here.
    #[serde(default)]
    pub tonnage: Option<u64>,
    /// Trained men out of service (reserve, militia, territorials), called up on mobilization
    /// ([`crate::war::call_up`]). Land only.
    #[serde(default)]
    pub reserve: bool,
    pub source: String,
    /// How the number was estimated, when the source does not state it.
    #[serde(default)]
    pub estimate: Option<String>,
}

impl ForceRow {
    /// Elements of the catalogue: count ÷ 1,000 for land, the count itself otherwise.
    pub fn elements(&self, military: &Military) -> u64 {
        match military
            .unit(&self.unit)
            .map(|t| military.types[t as usize].domain)
        {
            Some(Domain::Land) => self.count.div_ceil(1000),
            _ => self.count,
        }
    }
}

impl ForcesFile {
    pub fn country(&self, tag: &str) -> Option<&CountryForces> {
        self.countries.iter().find(|c| c.tag == tag)
    }

    /// Men in the reserve of a country.
    pub fn reserve(&self, tag: &str) -> u64 {
        self.country(tag).map_or(0, |c| {
            c.rows.iter().filter(|r| r.reserve).map(|r| r.count).sum()
        })
    }

    /// Sum of the counts of one domain for a country, in service (the reserve apart).
    pub fn total(&self, military: &Military, tag: &str, domain: Domain) -> u64 {
        self.country(tag).map_or(0, |c| {
            c.rows
                .iter()
                .filter(|r| !r.reserve)
                .filter(|r| {
                    military
                        .unit(&r.unit)
                        .is_some_and(|t| military.types[t as usize].domain == domain)
                })
                .map(|r| r.count)
                .sum()
        })
    }

    /// Rows with `estimate`, and rows without.
    pub fn estimated_and_sourced(&self) -> (usize, usize) {
        let rows = self.countries.iter().flat_map(|c| &c.rows);
        let estimated = rows.clone().filter(|r| r.estimate.is_some()).count();
        (estimated, rows.count() - estimated)
    }

    /// Checks the file against the catalogue, the tree and the countries. Every problem is
    /// reported.
    pub fn validate(
        &self,
        military: &Military,
        tree: &TechTree,
        countries: &CountriesFile,
    ) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        if self.start_date != countries.start_date {
            errors.push(format!(
                "start_date {} differs from countries.ron {}",
                self.start_date, countries.start_date
            ));
        }
        let known: BTreeSet<&str> = countries.countries.iter().map(|c| c.tag.as_str()).collect();
        let mut seen = BTreeSet::new();
        for c in &self.countries {
            if !known.contains(c.tag.as_str()) {
                errors.push(format!("{}: not a country of the scenario", c.tag));
            }
            if !seen.insert(c.tag.as_str()) {
                errors.push(format!("{}: listed twice", c.tag));
            }
            let has_colonies = countries
                .countries
                .iter()
                .find(|d| d.tag == c.tag)
                .is_some_and(|d| d.colonies.is_some());
            let mut rows = BTreeSet::new();
            for r in &c.rows {
                let what = format!("{} {}", c.tag, r.unit);
                if !rows.insert((r.unit.as_str(), r.station as u8, r.reserve)) {
                    errors.push(format!("{what}: listed twice for the same station"));
                }
                if r.count == 0 {
                    errors.push(format!("{what}: count is zero"));
                }
                if r.source.trim().is_empty() {
                    errors.push(format!("{what}: no source"));
                }
                if r.estimate.as_ref().is_some_and(|e| e.trim().is_empty()) {
                    errors.push(format!("{what}: empty estimate method"));
                }
                if r.station == Station::Colonies && !has_colonies {
                    errors.push(format!(
                        "{what}: stationed in colonies the country does not have"
                    ));
                }
                let Some(ty) = military.unit(&r.unit) else {
                    errors.push(format!("{what}: unknown unit type"));
                    continue;
                };
                if r.reserve && military.types[ty as usize].domain != Domain::Land {
                    errors.push(format!("{what}: only land forces have a reserve"));
                }
                // The first generation must be known in the country on the start date.
                for &t in &military.spec(ty, 0).requires {
                    if tree.start_stage(t as usize, &c.tag) == Stage::Unknown {
                        errors.push(format!(
                            "{what}: needs {}, unknown in {} on the start date",
                            tree.techs[t as usize].key, c.tag
                        ));
                    }
                }
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

/// `data/scenario/1925/forces_quality.ron` (the League's Armaments Year-Book 1924): the equipment of each army on the start date, per mille
/// of the full equipment of its land units (switch `forces_1925_quality`, the owner's IA8). The
/// training comes from the men's literacy at load ([`apply_quality`]).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct QualityFile {
    /// Per mille for an army no source covers: a design value, the same for all. Absent: full
    /// equipment.
    #[serde(default)]
    pub without_source: Option<u16>,
    pub countries: Vec<ArmyQuality>,
}

impl QualityFile {
    /// The equipment share of a country's army: its row, or the value for an army without a source.
    pub fn share(&self, tag: &str) -> laplace_schelling::Fixed {
        let per_mille = self
            .countries
            .iter()
            .find(|q| q.tag == tag)
            .map(|q| q.equipment)
            .or(self.without_source)
            .unwrap_or(1000);
        laplace_schelling::Fixed::from_ratio(i64::from(per_mille.min(1000)), 1000)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ArmyQuality {
    pub tag: Tag,
    /// Per mille of the full equipment.
    pub equipment: u16,
    pub source: String,
    #[serde(default)]
    pub estimate: Option<String>,
}

/// Literacy at which an army of 1925 counts as fully trained, and the floor (orchestrator's
/// decision on IA8): the training measures the recruit, not the command.
pub const TRAINED_LITERACY: (i64, i64) = (9, 10);
pub const TRAINING_FLOOR: (i64, i64) = (3, 10);

/// The quality of 1925 on the forces just laid down: each land formation keeps `equipment` per
/// mille of its equipment, and trains at its country's literacy over 90 %, at least 0.3.
pub fn apply_quality(
    military: &super::catalogue::Military,
    quality: &QualityFile,
    world: &mut crate::game::GameWorld,
) {
    use laplace_schelling::Fixed;
    let tags: Vec<String> = world.countries.iter().map(|(_, c)| c.tag.clone()).collect();
    let mut literate = vec![(0i128, 0i128); tags.len()];
    // The metropole's people: the colonies' are not the army's recruits.
    for r in world.econ.regions.iter().filter(|r| !r.colony) {
        if let Some(l) = literate.get_mut(usize::from(r.market)) {
            let n = i128::from(r.population().max(0));
            l.0 += n * i128::from(r.literacy.raw());
            l.1 += n;
        }
    }
    for (ci, cw) in world.war.countries.iter_mut().enumerate() {
        let Some(tag) = tags.get(ci) else { continue };
        let share = quality.share(tag);
        let lit = literate
            .get(ci)
            .filter(|l| l.1 > 0)
            .map_or(Fixed::ONE, |l| Fixed::from_raw((l.0 / l.1) as i64));
        let training = (lit / Fixed::from_ratio(TRAINED_LITERACY.0, TRAINED_LITERACY.1)).clamp(
            Fixed::from_ratio(TRAINING_FLOOR.0, TRAINING_FLOOR.1),
            Fixed::ONE,
        );
        for f in &mut cw.formations {
            if military.types[f.unit as usize].domain != super::catalogue::Domain::Land {
                continue;
            }
            for e in &mut f.equipment {
                e.1 *= share;
            }
            f.training = training;
        }
    }
}

/// The standard of 1925 (the owner's IA10, `Switches::forces_1925_standard`): the share of the full
/// equipment each land formation keeps as the army's establishment, the one the peace rule makes
/// good, while it stays on the generation of 1925 and the country has not reached the doctrine.
/// A newer generation, or the doctrine's research industrial, is the modernization that ends it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Standard {
    /// By market index: the equipment share of `forces_quality.ron` ([`QualityFile::share`]).
    pub share: Vec<laplace_schelling::Fixed>,
    /// (country, unit type, generation of 1925), sorted: the generations the armies started on.
    pub gens: Vec<(u16, u16, u8)>,
    /// The doctrine's research (`command.doctrine_tech`), index in the tree.
    pub doctrine: Option<u16>,
}

impl Standard {
    /// Built from the quality file and the armies on the start date.
    pub fn new(
        quality: &QualityFile,
        start: &crate::war::WarState,
        tags: &[String],
        doctrine: Option<u16>,
    ) -> Self {
        let share = tags.iter().map(|t| quality.share(t)).collect();
        let mut gens: Vec<(u16, u16, u8)> = start
            .countries
            .iter()
            .enumerate()
            .flat_map(|(ci, c)| {
                c.formations
                    .iter()
                    .map(move |f| (ci as u16, f.unit, f.generation))
            })
            .collect();
        gens.sort_unstable();
        gens.dedup_by_key(|g| (g.0, g.1));
        Self {
            share,
            gens,
            doctrine,
        }
    }

    /// The share of the full equipment country `ci`'s land formation of `unit` and `generation`
    /// keeps: the 1925 share while it is on its 1925 generation (or an older one) and the
    /// doctrine is not industrial; else the whole.
    pub fn of(
        &self,
        world: &crate::game::GameWorld,
        ci: usize,
        unit: u16,
        generation: u8,
    ) -> laplace_schelling::Fixed {
        use laplace_schelling::Fixed;
        let share = self.share.get(ci).copied().unwrap_or(Fixed::ONE);
        if share >= Fixed::ONE {
            return Fixed::ONE;
        }
        let modern = self.doctrine.is_some_and(|t| {
            world
                .research
                .stage
                .get(ci)
                .and_then(|s| s.get(usize::from(t)))
                .is_some_and(|&st| st >= crate::research::Stage::Industrial)
        });
        let of_1925 = self
            .gens
            .binary_search_by_key(&(ci as u16, unit), |g| (g.0, g.1))
            .ok()
            .map(|i| self.gens[i].2);
        match of_1925 {
            Some(g) if !modern && generation <= g => share,
            _ => Fixed::ONE,
        }
    }
}
