//! Farms' own productivity (OF1; `game::Switches::farm_productivity_seed` and `farm_gap_closes`,
//! off; docs/trades-1925.pt-BR.md, "As chaves da OF1"): the seed gives each country's farms the
//! productivity that employs its farm workers of 1925, relative to the rest of its economy, and
//! the gap closes as the farms take up machines and fertilizer.

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

use super::catalogue::Catalogue;
use super::milli;
use super::state::Region;

/// Farms' productivity relative to `Region::tfp`, by region; empty with the switch off. The
/// regions carry a copy (`Region::farm_tfp`), not saved.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FarmsState {
    pub own: Vec<Fixed>,
}

impl FarmsState {
    pub fn is_empty(&self) -> bool {
        self.own.is_empty()
    }

    /// Takes the regions' copies; stays empty where no region has one.
    pub fn read(&mut self, regions: &[Region]) {
        self.own.clear();
        if regions.iter().any(|r| r.farm_tfp != Fixed::ZERO) {
            self.own.extend(regions.iter().map(|r| r.farm_tfp));
        }
    }

    /// Gives the regions their copies, after a load.
    pub fn sync(&self, regions: &mut [Region]) {
        for (r, own) in regions.iter_mut().zip(&self.own) {
            r.farm_tfp = *own;
        }
    }
}

impl HashState for FarmsState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.own.len());
        for x in &self.own {
            x.hash_state(h);
        }
    }
}

/// Share of the farms' 1925 gap a state closes a year once all its farms work with machines or
/// fertilizer (`Switches::farm_gap_closes`). DESIGN VALUE, without a source.
const FARM_CLOSE: Fixed = milli(50);

/// Share of a state's farm levels that work with bought machines or fertilizer.
fn modern_farms(cat: &Catalogue, r: &Region) -> Fixed {
    let bought = [cat.good("machinery"), cat.good("fertilizer")];
    let (mut modern, mut all) = (0, 0);
    for p in &r.plants {
        let b = &cat.buildings[p.kind as usize];
        if b.farm.is_none() {
            continue;
        }
        all += p.levels;
        let inputs = &b.methods[p.method as usize].inputs;
        if inputs.iter().any(|(g, _)| bought.contains(&Some(*g))) {
            modern += p.levels;
        }
    }
    if all > 0 {
        Fixed::from_ratio(modern, all)
    } else {
        Fixed::ZERO
    }
}

/// The farms' productivity of `r` after a year: the gap closes by the share of modern farms.
pub(crate) fn closed(cat: &Catalogue, r: &Region) -> Fixed {
    r.farm_tfp + (Fixed::ONE - r.farm_tfp) * modern_farms(cat, r) * FARM_CLOSE
}
