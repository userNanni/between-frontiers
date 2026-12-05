//! The demobilization in installments (`Switches::demob_follows_war`, off): the reservists a
//! war called up go back to the reserve and to their trades a share a month, over
//! [`DemobRule::months`], instead of all in the week the mobilization ends. Design in
//! `docs/war.pt-BR.md`, "A desmobilização em parcelas".

use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

/// `data/military/peace.ron`, `demob`: the months over which the called-up men go home.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemobRule {
    /// Months of equal installments. DESIGN VALUE (calibration): a short war's reservists go home
    /// in weeks, the armies of 1945 took about a year (US and UK, 1945-46).
    pub months: u32,
}

/// The installment of each country demobilizing: the men a month, fixed in the first week out
/// of the war as the called-up men over the months. Sorted by country; empty with the switch
/// off and in peace.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemobState {
    pub countries: Vec<(u16, u64)>,
}

impl DemobState {
    pub fn is_empty(&self) -> bool {
        self.countries.is_empty()
    }

    pub fn of(&self, country: u16) -> Option<u64> {
        self.countries
            .binary_search_by_key(&country, |x| x.0)
            .ok()
            .map(|i| self.countries[i].1)
    }
}

impl HashState for DemobState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.countries.len());
        for (c, n) in &self.countries {
            h.write_u16(*c);
            h.write_u64(*n);
        }
    }
}

/// The men a month: the called-up men in equal shares over the months, rounded up so that the
/// last installment is not left over.
pub fn installment(called: u64, months: u32) -> u64 {
    called.div_ceil(u64::from(months.max(1))).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_months_take_three_installments() {
        let n = installment(126_700_000, 3);
        assert_eq!(n, 42_233_334);
        assert!(n * 2 < 126_700_000 && n * 3 >= 126_700_000);
        assert_eq!(installment(5, 0), 5);
    }
}
