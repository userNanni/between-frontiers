//! What the save's three decimals and its whole people leave out, kept for the next turn
//! (`game::Switches::carry_tfp_rest` and `carry_vital_rest`, off;
//! docs/rounding.pt-BR.md). Without it a yearly step of productivity below 0.0005 is lost every
//! year, and in a small territory the fraction of a death in each age group is lost every month.

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

/// The remainders of every region; each list is empty while its switch is off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Remainders {
    /// What `Region::tfp` leaves out, in [`NANO`]ths: from -0.0005 to 0.0005.
    pub tfp: Vec<i32>,
    /// The parts of a birth and of a death not yet counted.
    pub vital: Vec<VitalRest>,
}

/// Fractions of a person left by a region's last month (`demography::month`).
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
        self.tfp.is_empty() && self.vital.is_empty()
    }
}

impl HashState for Remainders {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.tfp.len());
        for x in &self.tfp {
            h.write_i64(i64::from(*x));
        }
        h.write_len(self.vital.len());
        for v in &self.vital {
            h.write_u32(v.births);
            h.write_u32(v.deaths);
        }
    }
}

/// One in the precision of the productivity's own account: nine decimals.
pub const NANO: i128 = 1_000_000_000;
/// A thousandth, the step of [`Fixed`], in [`NANO`]ths.
const STEP: i128 = NANO / 1000;

/// A [`Fixed`] in [`NANO`]ths.
pub fn nano(x: Fixed) -> i128 {
    i128::from(x.raw()) * STEP
}

/// The product of two numbers in [`NANO`]ths, to the nearest.
pub fn times(a: i128, b: i128) -> i128 {
    (a * b + NANO / 2).div_euclid(NANO)
}

/// The ratio of two numbers in [`NANO`]ths; `b` is positive.
pub fn over(a: i128, b: i128) -> i128 {
    (a * NANO + b / 2).div_euclid(b)
}

/// The nearest [`Fixed`] and what it leaves out.
pub fn split(x: i128) -> (Fixed, i32) {
    let raw = (x + STEP / 2).div_euclid(STEP);
    (Fixed::from_raw(raw as i64), (x - raw * STEP) as i32)
}
