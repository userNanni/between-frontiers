//! The land of a farm level in each state (`game::Switches::farm_by_land`, off; GT2,
//! docs/land-people.pt-BR.md, "A fazenda de 1925 pela terra (GT2)"): a level always takes the same
//! hands, so where many work little land it holds less of it, and grows less.

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

use super::state::Region;

/// Land of a crop level relative to `resources::land_per_level`, by region; empty with the
/// switch off. Set by the seed; the regions carry a copy (`Region::farm_land`), not saved.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FarmLand {
    pub regions: Vec<Fixed>,
}

impl FarmLand {
    pub fn is_empty(&self) -> bool {
        self.regions.is_empty()
    }

    /// Takes the regions' copies; stays empty where no region has one.
    pub fn read(&mut self, regions: &[Region]) {
        self.regions.clear();
        if regions.iter().any(|r| r.farm_land != Fixed::ZERO) {
            self.regions.extend(regions.iter().map(|r| r.farm_land));
        }
    }

    /// Gives the regions their copies, after a load.
    pub fn sync(&self, regions: &mut [Region]) {
        for (r, land) in regions.iter_mut().zip(&self.regions) {
            r.farm_land = *land;
        }
    }
}

impl HashState for FarmLand {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.regions.len());
        for x in &self.regions {
            x.hash_state(h);
        }
    }
}
