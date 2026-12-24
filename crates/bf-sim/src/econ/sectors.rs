//! The industry's and the services' own productivity (`game::Switches::trades_by_census`, off; IS1,
//! docs/land-people.pt-BR.md, "A fábrica e o serviço de 1925 pelo censo (IS1)"): the seed gives
//! each country the two that employ the census's shares of 1925, relative to `Region::tfp`.

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

use super::state::Region;

/// Place of the industry and of the services in `Region::trade_tfp`.
pub const INDUSTRY: u8 = 0;
pub const SERVICES: u8 = 1;

/// The sector a building's productivity follows, by the census's classes (`initial::Workforce`):
/// industry has manufacturing, construction and power; services have transport too. Farms have a
/// productivity of their own (`econ::farms`), and mines the 1925 output that sizes them: neither
/// is in a sector here.
pub fn sector_of(key: &str, group: &str) -> Option<u8> {
    match group {
        "heavy_industry" | "light_industry" | "military_industry" | "energy" => Some(INDUSTRY),
        "infrastructure" if key == "construction_sector" => Some(INDUSTRY),
        "infrastructure" | "services" => Some(SERVICES),
        _ => None,
    }
}

/// Productivity of industry and of services relative to `Region::tfp`, by region; empty with the
/// switch off. Set by the seed; the regions carry a copy (`Region::trade_tfp`), not saved.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sectors {
    pub own: Vec<[Fixed; 2]>,
}

impl Sectors {
    pub fn is_empty(&self) -> bool {
        self.own.is_empty()
    }

    /// Takes the regions' copies; stays empty where no region has one.
    pub fn read(&mut self, regions: &[Region]) {
        self.own.clear();
        if regions.iter().any(|r| r.trade_tfp != [Fixed::ZERO; 2]) {
            self.own.extend(regions.iter().map(|r| r.trade_tfp));
        }
    }

    /// Gives the regions their copies, after a load.
    pub fn sync(&self, regions: &mut [Region]) {
        for (r, own) in regions.iter_mut().zip(&self.own) {
            r.trade_tfp = *own;
        }
    }
}

impl HashState for Sectors {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.own.len());
        for x in self.own.iter().flatten() {
            x.hash_state(h);
        }
    }
}
