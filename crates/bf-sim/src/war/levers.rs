//! The player's war levers in place of a rule that otherwise fixes them (the owner's IU1 and
//! IU2, 2026-12-03): the share of each state's transport the army takes for its fronts
//! (`supply_path::SupplyPathRules::requisition`), and the orders of ships and aircraft by the
//! threat ratio (FN17, `ai_orders::AiOrderRule::share_of`). A country missing from a list keeps
//! the rule; the AI never sets them.

use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

/// `GameWorld::war_levers`: sorted by country.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WarLevers {
    /// IU1 (`GameCommand::SetRequisition`): (country, per mille) of the transport the army may
    /// take in each state its routes cross, in place of `requisition`.
    pub requisition: Vec<(u16, u16)>,
    /// IU2: the countries whose government orders ships and aircraft by the threat ratio.
    pub threat_orders: Vec<u16>,
    /// FN6 (`GameCommand::SetOfficerSchool`): (country, per mille) of the military budget the
    /// government puts in the staff school, in place of the rule.
    #[serde(default)]
    pub officer_school: Vec<(u16, u16)>,
}

impl WarLevers {
    pub fn is_empty(&self) -> bool {
        self.requisition.is_empty()
            && self.threat_orders.is_empty()
            && self.officer_school.is_empty()
    }

    /// FN6: the share of the military budget `country` fixed for the staff school, per mille.
    pub fn officer_school_of(&self, country: u16) -> Option<u16> {
        self.officer_school
            .binary_search_by_key(&country, |(c, _)| *c)
            .ok()
            .map(|i| self.officer_school[i].1)
    }

    /// FN6: fixes `country`'s share for the staff school (at most 1,000), or returns it to the
    /// rule (`None`).
    pub fn set_officer_school(&mut self, country: u16, share: Option<u16>) {
        let at = self
            .officer_school
            .binary_search_by_key(&country, |(c, _)| *c);
        match (at, share) {
            (Ok(i), None) => {
                self.officer_school.remove(i);
            }
            (Err(_), None) => {}
            (Ok(i), Some(s)) => self.officer_school[i].1 = s.min(1000),
            (Err(i), Some(s)) => self.officer_school.insert(i, (country, s.min(1000))),
        }
    }

    /// The share `country` fixed, if any, per mille.
    pub fn requisition_of(&self, country: u16) -> Option<u16> {
        self.requisition
            .binary_search_by_key(&country, |(c, _)| *c)
            .ok()
            .map(|i| self.requisition[i].1)
    }

    /// Fixes `country`'s share (at most 1,000), or returns it to the rule (`None`).
    pub fn set_requisition(&mut self, country: u16, share: Option<u16>) {
        let at = self.requisition.binary_search_by_key(&country, |(c, _)| *c);
        match (at, share) {
            (Ok(i), None) => {
                self.requisition.remove(i);
            }
            (Err(_), None) => {}
            (Ok(i), Some(s)) => self.requisition[i].1 = s.min(1000),
            (Err(i), Some(s)) => self.requisition.insert(i, (country, s.min(1000))),
        }
    }

    /// Whether `country` orders ships and aircraft by the threat ratio (IU2).
    pub fn orders_by_threat(&self, country: u16) -> bool {
        self.threat_orders.binary_search(&country).is_ok()
    }

    /// IU2: turns the orders by the threat on or off for `country`.
    pub fn set_threat_orders(&mut self, country: u16, on: bool) {
        match (self.threat_orders.binary_search(&country), on) {
            (Err(i), true) => self.threat_orders.insert(i, country),
            (Ok(i), false) => {
                self.threat_orders.remove(i);
            }
            _ => {}
        }
    }
}

impl HashState for WarLevers {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.requisition.len());
        for (c, s) in &self.requisition {
            h.write_u16(*c);
            h.write_u16(*s);
        }
        h.write_len(self.threat_orders.len());
        for c in &self.threat_orders {
            h.write_u16(*c);
        }
        // FN6: out of the hash while no government fixed its school.
        if !self.officer_school.is_empty() {
            h.write_len(self.officer_school.len());
            for (c, s) in &self.officer_school {
                h.write_u16(*c);
                h.write_u16(*s);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_keeps_the_list_sorted_and_returns_to_the_rule() {
        let mut l = WarLevers::default();
        l.set_requisition(5, Some(500));
        l.set_requisition(2, Some(2000));
        assert_eq!(l.requisition, vec![(2, 1000), (5, 500)]);
        l.set_requisition(5, Some(100));
        assert_eq!(l.requisition_of(5), Some(100));
        l.set_requisition(5, None);
        assert_eq!(l.requisition_of(5), None);
        l.set_threat_orders(3, true);
        l.set_threat_orders(1, true);
        assert_eq!(l.threat_orders, vec![1, 3]);
        l.set_threat_orders(3, false);
        assert!(!l.orders_by_threat(3));
        l.set_requisition(2, None);
        l.set_threat_orders(1, false);
        assert!(l.is_empty());
    }
}
