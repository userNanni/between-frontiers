//! Changing method level by level (`game::Switches::switch_by_level`, off; TM1,
//! docs/trades-1925.pt-BR.md, "A troca nível a nível"). The levels a plant switches keep running
//! the old method until the equipment of each one is delivered: the pace comes from the machines
//! the country makes and imports. Off, the whole plant changes on the day it orders them.
//!
//! A state with levels on both methods has one plant for each, side by side
//! (`Region::plant_with`): each hires, buys and earns by its own method.

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

use super::{Catalogue, Economy, milli};

/// Share of a level's equipment that may still be on order when the level starts: orders are
/// filled an eighth a week of what is left, so the last screws would never come. Design value.
const MISSING_AT_START: Fixed = milli(100);

/// Levels of a plant changing method, and how much of their equipment is still to come.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Switching {
    pub region: u32,
    pub kind: u16,
    pub from: u8,
    pub to: u8,
    /// Levels ordered, and those that already run the new method.
    pub levels: i64,
    pub done: i64,
    /// Share of the order not yet delivered, 0–1 (of the good that lags most).
    pub left: Fixed,
}

/// The switches under way, in the order they were paid. Empty with the switch off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SwitchingState {
    pub orders: Vec<Switching>,
}

impl SwitchingState {
    pub fn is_empty(&self) -> bool {
        self.orders.is_empty()
    }

    /// Levels of the plant of `kind` on method `from` in `region` that wait for their machines.
    pub fn waiting(&self, region: usize, kind: u16, from: u8) -> i64 {
        self.orders
            .iter()
            .filter(|o| o.region as usize == region && o.kind == kind && o.from == from)
            .map(|o| o.levels - o.done)
            .sum()
    }
}

impl HashState for SwitchingState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.orders.len());
        for o in &self.orders {
            h.write_u32(o.region);
            h.write_u32(u32::from(o.kind));
            h.write_u32(u32::from(o.from));
            h.write_u32(u32::from(o.to));
            h.write_i64(o.levels);
            h.write_i64(o.done);
            o.left.hash_state(h);
        }
    }
}

/// A week of deliveries: `delivered[market][good]` is the share of each market's equipment
/// orders that came. The levels whose equipment is complete move to the new method.
pub fn week(
    cat: &Catalogue,
    econ: &mut Economy,
    state: &mut SwitchingState,
    delivered: &[Vec<Fixed>],
) {
    for o in &mut state.orders {
        let r = &mut econ.regions[o.region as usize];
        let came = cat.buildings[usize::from(o.kind)]
            .construction
            .iter()
            .filter(|(_, _, work)| !work)
            .map(|(g, _, _)| delivered[usize::from(r.market)][usize::from(*g)])
            .min()
            .unwrap_or(Fixed::ONE);
        o.left -= o.left * came;
        let ready = (Fixed::from_int(o.levels) * (Fixed::ONE - o.left) + MISSING_AT_START)
            .to_int_floor()
            .min(o.levels);
        let n = ready - o.done;
        if n <= 0 {
            continue;
        }
        o.done = ready;
        // Levels that closed or wore out while they waited have nothing left to change.
        let moved = r.leave_method(o.kind, o.from, n);
        if moved > 0 {
            r.plant_with(o.kind, o.to).levels += moved;
            r.drop_empty_twins(o.kind);
        }
    }
    state.orders.retain(|o| o.done < o.levels);
}
