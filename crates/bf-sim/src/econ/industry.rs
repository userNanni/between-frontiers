//! What a government fixes over the market in industry (`docs/wiki/o-que-o-jogador-decide.md`,
//! owner's decisions M1, M2 and E0 to E4 of 2026-11-28), behind `Switches::fixed_methods`.
//!
//! - **The method of a building kind (M1, M2):** the government may fix the method every plant
//!   of a kind in the country runs, private or the state's. At the yearly switch the plants
//!   move to it, paid by the investment pool as any switch, ahead of the switches the market
//!   wants; new plants of the kind are built with it. The owners lose the profit of the
//!   difference and nothing more (M2). Under the `laissez_faire` ownership law
//!   (`state_ownership` zero) the government may fix nothing, and what was fixed rests until a
//!   law with state ownership is back.
//! - **The state's levels (E0 to E4), behind `Switches::state_industry`:** the government asks
//!   for a productive building in a state (`GameCommand::AddWork`, an open order in `orders`);
//!   the treasury pays the work, and the level it adds to the state's common plant is the
//!   state's (`state_levels`). The rule's own public works (railways, roads, housing) stay
//!   private levels, as before. The
//!   plant runs one method, so a new state level runs what the plant runs (E1); a new plant
//!   starts on the method fixed for the kind, or else the one most of the country's plants of
//!   the kind run, or else the market's best. The state's share of the plant's profit or loss
//!   is the treasury's (E2); its levels do not close for losses (only the player closes them,
//!   `GameCommand::CloseStateLevels`), and they wear out as any, the treasury asking for the
//!   worn ones again as public works. The only limit is the treasury's cash
//!   (E4): the public work waits while the treasury pays late.
//!
//! With nothing fixed anywhere the state stays out of the hash and the save holds two empty
//! lists.

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

use super::state::LawEffects;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndustryState {
    /// M1: by market, the method each building kind must run (kind, method), sorted by kind.
    pub methods: Vec<Vec<(u16, u8)>>,
    /// E0: by region, the levels of each plant the state owns (kind, levels), sorted by kind.
    pub state_levels: Vec<Vec<(u16, i64)>>,
    /// The productive works the government ordered and that are not done yet (region, kind,
    /// works), sorted: a public work of the kind done in the region is the state's while one
    /// is open. The rule's own public works (railways, roads, housing) stay out.
    pub orders: Vec<(u32, u16, i64)>,
}

/// Whether the ownership law lets the government fix methods: every law but `laissez_faire`,
/// the only one with no state ownership (`data/politics/laws.ron`).
pub fn may_fix(laws: &LawEffects) -> bool {
    laws.state_ownership > Fixed::ZERO
}

/// Whether the state may own levels of `b` (a productive building that is not a public service,
/// the informal sector, a traditional craft or a state firm already).
pub fn state_builds(b: &super::catalogue::Building) -> bool {
    !b.public && !b.informal && !b.traditional && !b.state_firm
}

impl IndustryState {
    /// Records a productive work the government ordered in region `r`.
    pub fn add_order(&mut self, r: u32, kind: u16) {
        match self.orders.binary_search_by_key(&(r, kind), |e| (e.0, e.1)) {
            Ok(i) => self.orders[i].2 += 1,
            Err(i) => self.orders.insert(i, (r, kind, 1)),
        }
    }

    /// Takes one open order of `kind` in region `r`: true when there was one (the work done or
    /// cancelled was the government's).
    pub fn take_order(&mut self, r: u32, kind: u16) -> bool {
        let Ok(i) = self.orders.binary_search_by_key(&(r, kind), |e| (e.0, e.1)) else {
            return false;
        };
        self.orders[i].2 -= 1;
        if self.orders[i].2 <= 0 {
            self.orders.remove(i);
        }
        true
    }

    /// Levels of `kind` the state owns in region `ri`.
    pub fn state_level(&self, ri: usize, kind: u16) -> i64 {
        self.state_levels
            .get(ri)
            .and_then(|l| l.iter().find(|e| e.0 == kind))
            .map_or(0, |e| e.1)
    }

    /// Adds `n` (negative: removes) state levels of `kind` in region `ri`, never below zero.
    pub fn add_state_level(&mut self, ri: usize, kind: u16, n: i64) {
        if self.state_levels.len() <= ri {
            if n <= 0 {
                return;
            }
            self.state_levels.resize(ri + 1, Vec::new());
        }
        let list = &mut self.state_levels[ri];
        match list.binary_search_by_key(&kind, |e| e.0) {
            Ok(i) => {
                list[i].1 = (list[i].1 + n).max(0);
                if list[i].1 == 0 {
                    list.remove(i);
                }
            }
            Err(i) if n > 0 => list.insert(i, (kind, n)),
            Err(_) => {}
        }
        while self.state_levels.last().is_some_and(Vec::is_empty) {
            self.state_levels.pop();
        }
    }

    /// Cuts the state's levels of each plant to the plant's levels (after a plant shrank or a
    /// region changed hands).
    pub fn clamp_to(&mut self, levels: impl Fn(usize, u16) -> i64) {
        for (ri, list) in self.state_levels.iter_mut().enumerate() {
            for e in list.iter_mut() {
                e.1 = e.1.min(levels(ri, e.0)).max(0);
            }
            list.retain(|e| e.1 > 0);
        }
        while self.state_levels.last().is_some_and(Vec::is_empty) {
            self.state_levels.pop();
        }
    }

    /// Nothing fixed and nothing owned anywhere: out of the hash.
    pub fn is_empty(&self) -> bool {
        self.methods.iter().all(Vec::is_empty)
            && self.state_levels.iter().all(Vec::is_empty)
            && self.orders.is_empty()
    }

    /// The method market `mi` fixed for building `kind`, if any.
    pub fn fixed(&self, mi: usize, kind: u16) -> Option<u8> {
        let list = self.methods.get(mi)?;
        list.binary_search_by_key(&kind, |e| e.0)
            .ok()
            .map(|i| list[i].1)
    }

    /// Fixes (or, with `None`, hands back to the market) the method of `kind` in market `mi`.
    pub fn set_method(&mut self, mi: usize, kind: u16, method: Option<u8>) {
        if self.methods.len() <= mi {
            if method.is_none() {
                return;
            }
            self.methods.resize(mi + 1, Vec::new());
        }
        let list = &mut self.methods[mi];
        match (list.binary_search_by_key(&kind, |e| e.0), method) {
            (Ok(i), Some(m)) => list[i].1 = m,
            (Ok(i), None) => {
                list.remove(i);
            }
            (Err(i), Some(m)) => list.insert(i, (kind, m)),
            (Err(_), None) => {}
        }
        // An empty tail leaves the world as if nothing had been fixed.
        while self.methods.last().is_some_and(Vec::is_empty) {
            self.methods.pop();
        }
    }
}

impl HashState for IndustryState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_u64(self.methods.len() as u64);
        for list in &self.methods {
            h.write_u64(list.len() as u64);
            for &(k, m) in list {
                h.write_u16(k);
                h.write_u8(m);
            }
        }
        h.write_u64(self.orders.len() as u64);
        for &(r, k, n) in &self.orders {
            h.write_u32(r);
            h.write_u16(k);
            h.write_i64(n);
        }
        h.write_u64(self.state_levels.len() as u64);
        for list in &self.state_levels {
            h.write_u64(list.len() as u64);
            for &(k, l) in list {
                h.write_u16(k);
                h.write_i64(l);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixing_and_handing_back_leaves_it_empty() {
        let mut s = IndustryState::default();
        s.set_method(2, 7, Some(1));
        s.set_method(2, 3, Some(0));
        assert_eq!(s.fixed(2, 7), Some(1));
        assert_eq!(s.fixed(2, 3), Some(0));
        assert_eq!(s.fixed(1, 7), None);
        assert!(!s.is_empty());
        s.set_method(2, 7, None);
        s.set_method(2, 3, None);
        assert!(s.is_empty());
        assert!(s.methods.is_empty());
        s.set_method(9, 1, None);
        assert!(s.methods.is_empty());
    }

    #[test]
    fn state_levels_add_and_go() {
        let mut s = IndustryState::default();
        s.add_state_level(4, 9, 2);
        s.add_state_level(4, 3, 1);
        assert_eq!(s.state_level(4, 9), 2);
        s.add_state_level(4, 9, -5);
        assert_eq!(s.state_level(4, 9), 0);
        s.clamp_to(|_, _| 0);
        assert!(s.is_empty());
        assert!(s.state_levels.is_empty());
    }
}
