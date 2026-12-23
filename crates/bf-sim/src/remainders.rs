//! The fractions of a person a month of births and deaths leaves out, kept for the next month
//! (`game::Switches::carry_vital_rest`, off; docs/rounding.pt-BR.md). Without it a small
//! territory loses the fraction of a death of every age group every month, and too few die.

use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

/// The remainders of every region; empty while the switch is off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Remainders {
    pub vital: Vec<VitalRest>,
}

/// The parts of a birth and of a death not yet counted (`demography::month`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VitalRest {
    /// In `demography::BIRTH_UNIT`ths of a birth.
    pub births: u32,
    /// In `demography::DEATH_UNIT`ths of a death. One number for the whole region: within the
    /// month the fraction of an age group passes to the next, and the last one waits here. A
    /// number by group gives the same people and ages and adds 2 % to the save.
    pub deaths: u32,
}

impl Remainders {
    pub fn is_empty(&self) -> bool {
        self.vital.is_empty()
    }
}

impl HashState for Remainders {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.vital.len());
        for v in &self.vital {
            h.write_u32(v.births);
            h.write_u32(v.deaths);
        }
    }
}
