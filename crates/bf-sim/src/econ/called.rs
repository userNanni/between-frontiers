//! Where the soldiers came from (`game::Switches::call_up_from_all`, off; docs/war.pt-BR.md, "A
//! convocação de todos os ofícios"): a call-up takes people out of every trade of the state, by
//! its size, and each goes back to the trade they left. Off, the soldiers come from the peasants
//! or, when those are too few, from the labourers alone, and all go back to the land.

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

use super::prof::{self, P};

/// People in uniform by the trade they left, by region: sorted by region, without the regions
/// that have none. Empty with the switch off. The soldiers of the start and of a save before
/// version 82 are not in it: nobody recorded their trades.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalledState {
    pub regions: Vec<(u32, [i64; P])>,
}

impl CalledState {
    pub fn is_empty(&self) -> bool {
        self.regions.is_empty()
    }

    pub fn of(&self, region: usize) -> [i64; P] {
        self.regions
            .binary_search_by_key(&(region as u32), |x| x.0)
            .map_or([0; P], |i| self.regions[i].1)
    }
}

impl HashState for CalledState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.regions.len());
        for (r, by) in &self.regions {
            h.write_u32(*r);
            for n in by {
                h.write_i64(*n);
            }
        }
    }
}

/// `n` people split by `weights`, exactly, never more than a weight; nobody when all are zero.
fn split(n: i64, weights: &[i64; P]) -> [i64; P] {
    let total: i64 = weights.iter().sum();
    let n = n.min(total);
    if n <= 0 {
        return [0; P];
    }
    let w: Vec<Fixed> = weights.iter().map(|&x| Fixed::from_int(x)).collect();
    let parts = crate::war::calc::apportion(n as u64, &w);
    std::array::from_fn(|i| parts[i] as i64)
}

/// Moves `gap` people between the soldiers and the trades of a region with `sizes` by trade and
/// `called` in uniform by the trade they left: positive, they join, from every trade by its
/// size; negative, they go home. Updates `called` and returns who leaves each trade for the
/// army (negative: who comes back to it).
///
/// The dead leave the record in proportion. Those who go home beyond the record (the soldiers of
/// the start) take up the trades of the region by their sizes, as a class drawn from all of them
/// would.
pub fn draft(sizes: &[i64; P], called: &mut [i64; P], gap: i64) -> [i64; P] {
    let uniform = sizes[prof::SOLDIER].max(0);
    if called.iter().sum::<i64>() > uniform {
        *called = split(uniform, called);
    }
    let mut trades = *sizes;
    trades[prof::SOLDIER] = 0;
    if gap >= 0 {
        let go = split(gap, &trades);
        for (c, n) in called.iter_mut().zip(go) {
            *c += n;
        }
        return go;
    }
    let n = (-gap).min(uniform);
    let mut home = split(n, called);
    for (c, x) in called.iter_mut().zip(home) {
        *c -= x;
    }
    let rest = n - home.iter().sum::<i64>();
    // An empty region has no trades to weigh by: the land takes them.
    if trades.iter().sum::<i64>() < rest {
        home[prof::PEASANT] += rest;
    } else {
        for (h, x) in home.iter_mut().zip(split(rest, &trades)) {
            *h += x;
        }
    }
    home.map(|x| -x)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trades() -> [i64; P] {
        let mut s = [0; P];
        s[prof::PEASANT] = 1_000;
        s[prof::LABORER] = 3_000;
        s[prof::CLERK] = 6_000;
        s
    }

    fn apply(s: &mut [i64; P], moves: [i64; P]) {
        for (x, m) in s.iter_mut().zip(moves) {
            *x -= m;
        }
        s[prof::SOLDIER] += moves.iter().sum::<i64>();
    }

    #[test]
    fn everyone_goes_back_to_the_trade_they_left() {
        let before = trades();
        let (mut s, mut called) = (before, [0; P]);
        let go = draft(&s, &mut called, 5_000);
        assert_eq!(go[prof::PEASANT], 500);
        assert_eq!(go[prof::LABORER], 1_500);
        assert_eq!(go[prof::CLERK], 3_000);
        apply(&mut s, go);
        for _ in 0..3 {
            let gap = -(s[prof::SOLDIER].min(1_667));
            let back = draft(&s, &mut called, gap);
            apply(&mut s, back);
        }
        assert_eq!(s, before);
        assert_eq!(called, [0; P]);
    }

    #[test]
    fn a_call_up_takes_no_more_than_there_are() {
        let (mut s, mut called) = (trades(), [0; P]);
        let go = draft(&s, &mut called, 50_000);
        apply(&mut s, go);
        assert_eq!(s[prof::SOLDIER], 10_000);
        assert!(s.iter().all(|&n| n >= 0));
    }

    #[test]
    fn the_dead_leave_the_record_and_the_first_soldiers_spread() {
        let (mut s, mut called) = (trades(), [0; P]);
        let go = draft(&s, &mut called, 5_000);
        apply(&mut s, go);
        s[prof::SOLDIER] = 2_000;
        let back = draft(&s, &mut called, -2_000);
        assert_eq!(back.iter().sum::<i64>(), -2_000);
        assert_eq!(back[prof::CLERK], -1_200);
        assert_eq!(called, [0; P]);
        // Soldiers without a record: by the size of the trades.
        let mut s = trades();
        s[prof::SOLDIER] = 100;
        let back = draft(&s, &mut [0; P], -100);
        assert_eq!(back[prof::LABORER], -30);
    }
}
