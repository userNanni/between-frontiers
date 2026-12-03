//! FN3, the range of the nuclear launchers (`docs/war.pt-BR.md`, "Alcance dos lançadores"):
//! each launcher type and generation reaches so many km (`data/military/rules.ron`,
//! `launcher_range`), from where it can be:
//!
//! - **bombers and missiles**: the states of the country (its regions, colonies included) and the
//!   states where an agreement in force gives it a base (`ClauseKind::Base`);
//! - **missile submarines**: the sea; the target is in range when its centre is within range of
//!   a port state's centre (the nearest coast).
//!
//! The target is the other country's capital state. The balance (`war::balance`) counts only the
//! launchers that reach it: the warheads go first on those that do.
//!
//! The geometry is resolved on load (floating point, like the other map distances) into integers:
//! unit vectors of the state centres and the cosine of each range's angle, so the weekly checks
//! are integer dot products.

use std::collections::{BTreeMap, BTreeSet};

use super::catalogue::{Military, TypeIx};
use crate::game::GameWorld;
use crate::treaty::{AgreementStatus, ClauseKind};

/// The mean radius of the Earth, km.
const EARTH_KM: f64 = 6371.0;
/// The scale of a unit vector's components.
const UNIT: f64 = 1_000_000.0;

/// The resolved geometry of the ranges.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LauncherRange {
    /// The unit vector of each state's centre, components ×1e6.
    pub centre: BTreeMap<u16, [i64; 3]>,
    /// The km from each state's centre to the nearest port state's centre.
    pub coast_km: BTreeMap<u16, u32>,
    /// (type, generation) → (km, the cosine of its angle ×1e12; `i64::MIN` reaches anywhere).
    pub ranges: BTreeMap<(TypeIx, u8), (u32, i64)>,
    /// The capital state of each country, by tag.
    pub capitals: BTreeMap<String, u16>,
    /// State keys of the map (`Base { at }`) to their ids.
    pub state_ids: BTreeMap<String, u16>,
    /// The missile submarine's type: it launches from the sea.
    pub submarine: Option<TypeIx>,
}

fn unit(lon: f64, lat: f64) -> [f64; 3] {
    let (lo, la) = (lon.to_radians(), lat.to_radians());
    [la.cos() * lo.cos(), la.cos() * lo.sin(), la.sin()]
}

fn great_circle_km(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dot = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0);
    dot.acos() * EARTH_KM
}

impl LauncherRange {
    /// Resolves the ranges of `mil.rules.launcher_range` on the map: `lon_lat` of each state's
    /// centre (degrees), the port states, the capitals and the state keys.
    pub fn new(
        mil: &Military,
        lon_lat: &BTreeMap<u16, (f64, f64)>,
        ports: &BTreeSet<u16>,
        capitals: BTreeMap<String, u16>,
        state_ids: BTreeMap<String, u16>,
    ) -> Self {
        let units: BTreeMap<u16, [f64; 3]> = lon_lat
            .iter()
            .map(|(&id, &(lon, lat))| (id, unit(lon, lat)))
            .collect();
        let centre = units
            .iter()
            .map(|(&id, u)| (id, u.map(|x| (x * UNIT).round() as i64)))
            .collect();
        let coast_km = units
            .iter()
            .map(|(&id, u)| {
                let km = ports
                    .iter()
                    .filter_map(|p| units.get(p))
                    .map(|p| great_circle_km(*u, *p))
                    .fold(f64::INFINITY, f64::min);
                (
                    id,
                    if km.is_finite() {
                        km.round() as u32
                    } else {
                        u32::MAX
                    },
                )
            })
            .collect();
        let mut ranges = BTreeMap::new();
        for (key, kms) in &mil.rules.launcher_range {
            let Some(ty) = mil.unit(key) else {
                continue;
            };
            for (g, &km) in kms.iter().enumerate() {
                let angle = f64::from(km) / EARTH_KM;
                let cos = if angle >= std::f64::consts::PI {
                    i64::MIN
                } else {
                    (angle.cos() * UNIT * UNIT).round() as i64
                };
                ranges.insert((ty, g as u8), (km, cos));
            }
        }
        Self {
            centre,
            coast_km,
            ranges,
            capitals,
            state_ids,
            submarine: mil.unit("missile_submarine"),
        }
    }

    /// Whether the centres of states `a` and `b` lie within the angle whose cosine is `cos`.
    fn within(&self, a: u16, b: u16, cos: i64) -> bool {
        if cos == i64::MIN {
            return true;
        }
        match (self.centre.get(&a), self.centre.get(&b)) {
            (Some(x), Some(y)) => x[0] * y[0] + x[1] * y[1] + x[2] * y[2] >= cos,
            _ => false,
        }
    }

    /// The capital state of country `c` (its index in `world.countries`).
    pub fn target(&self, world: &GameWorld, c: u16) -> Option<u16> {
        let (_, s) = world.countries.iter().nth(usize::from(c))?;
        self.capitals.get(&s.tag).copied()
    }

    /// Where country `by` launches from: its states and the states where an agreement in force
    /// gives it a base, sorted.
    pub fn launch_states(&self, world: &GameWorld, by: u16) -> Vec<u16> {
        let mut out: BTreeSet<u16> = world
            .econ
            .regions
            .iter()
            .filter(|r| r.market == by)
            .map(|r| r.state)
            .collect();
        if let Some((_, s)) = world.countries.iter().nth(usize::from(by)) {
            let tag = s.tag.as_str();
            for a in &world.treaties.agreements {
                if !matches!(a.status, AgreementStatus::InForce) {
                    continue;
                }
                for k in &a.kept {
                    if let ClauseKind::Base { at } = &k.kind
                        && a.side(&k.receiver).contains(&tag)
                    {
                        out.extend(at.iter().filter_map(|key| self.state_ids.get(key)));
                    }
                }
            }
        }
        out.into_iter().collect()
    }

    /// Whether a launcher of type `ty` and generation `g` reaches `target` from `from` (the
    /// launch states). A type without a listed range reaches anywhere; a generation past the
    /// listed ones takes the last.
    pub fn reaches(&self, ty: TypeIx, g: u8, from: &[u16], target: u16) -> bool {
        let Some(&(km, cos)) = self
            .ranges
            .range((ty, 0)..=(ty, g))
            .next_back()
            .map(|(_, v)| v)
        else {
            return true;
        };
        if Some(ty) == self.submarine {
            return self.coast_km.get(&target).is_some_and(|&c| c <= km);
        }
        from.iter().any(|&s| self.within(s, target, cos))
    }
}
