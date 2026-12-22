//! EW1: the wage of hands that are short, and the people who move toward the jobs.
//!
//! (A, `game::Switches::wage_by_scarcity`) A state whose plants have more places for manual
//! hands than it has people to fill them pays more: the share of value added that goes to wages
//! rises with the share of those places left empty. A new plant may then hire away from the old
//! ones (the staffing is shared out pro rata, `monthly::labour_region`), and the choice of method
//! and of new plants reads the state's dearer hands. (B, `game::Switches::migration_to_vacancy`)
//! The empty places pull migrants, from the country's other states and from abroad.
//!
//! Nothing here is saved: the share of empty places is read from the plants and the pops as they
//! stand, so the wage follows the vacancies month by month as hiring and migration fill them.
//! See `docs/labour-scarcity.pt-BR.md`.

use laplace_schelling::Fixed;

use super::catalogue::Catalogue;
use super::state::{Economy, Region};
use super::{milli, prof, workers};

/// The manual trades whose empty places raise the wage: farm hands and labourers. Skilled workers
/// are out: their places stay empty for want of schooling (promotion reads literacy), not of
/// hands, and in 1935 half the world's states would pay at the ceiling (measured,
/// `docs/labour-scarcity.pt-BR.md`).
pub const MANUAL: [usize; 2] = [prof::FARM_LABORER, prof::LABORER];

/// Wage rise per share of empty places: +10 % for each 1 % of the manual places left empty.
/// Design value, to calibrate.
pub const SLOPE: i64 = 10;

/// Most of value added that wages take, whatever the scarcity: the owners keep 5 %.
pub const MAX_LABOR_SHARE: Fixed = milli(950);

/// A new plant hires away from the old ones only while the state has fewer than this share of
/// its manual places empty. Design value, to calibrate.
pub const POACH_MAX_VACANCY: Fixed = milli(50);

/// Pull of the empty places on migrants: at 10 % of the places empty, twice the pull.
/// Design value, to calibrate.
pub const VACANCY_PULL: i64 = 10;

/// Manual places the plants of `r` offer and the manual hands in jobs there.
pub fn manual_places(cat: &Catalogue, r: &Region) -> (i64, i64) {
    let mut required = [0i64; MANUAL.len()];
    for p in r.plants.iter().filter(|p| Some(p.kind) != cat.informal) {
        let m = &cat.buildings[p.kind as usize].methods[p.method as usize];
        for (pi, n) in &m.jobs {
            if let Some(i) = MANUAL.iter().position(|&x| x == *pi as usize) {
                required[i] += *n * p.levels;
            }
        }
    }
    let mut places = 0;
    let mut filled = 0;
    for (i, &pi) in MANUAL.iter().enumerate() {
        places += required[i];
        filled += r.pops[pi]
            .employed
            .min(required[i])
            .min(workers(r.pops[pi].size));
    }
    (places, filled)
}

/// Share of the places of each profession in the plants of `r` left empty, 0 to 1 (0 where no
/// plant asks for the profession): a new plant hires away from the old ones only where every
/// profession it needs is at hand ([`POACH_MAX_VACANCY`]).
pub fn vacancy_by_prof(cat: &Catalogue, r: &Region) -> [Fixed; prof::P] {
    let mut required = [0i64; prof::P];
    for p in r.plants.iter().filter(|p| Some(p.kind) != cat.informal) {
        let m = &cat.buildings[p.kind as usize].methods[p.method as usize];
        for (pi, n) in &m.jobs {
            required[*pi as usize] += *n * p.levels;
        }
    }
    let mut out = [Fixed::ZERO; prof::P];
    for (pi, v) in out.iter_mut().enumerate() {
        if required[pi] > 0 {
            let filled = r.pops[pi]
                .employed
                .min(required[pi])
                .min(workers(r.pops[pi].size));
            *v = Fixed::from_ratio(required[pi] - filled, required[pi]);
        }
    }
    out
}

/// Share of the manual places of `r` left empty, 0 to 1.
pub fn vacancy(cat: &Catalogue, r: &Region) -> Fixed {
    let (places, filled) = manual_places(cat, r);
    if places <= 0 {
        return Fixed::ZERO;
    }
    Fixed::from_ratio((places - filled).max(0), places)
}

/// What the wage of `r` is worth over its plain share of value added: 1 with no place empty.
pub fn wage_factor(cat: &Catalogue, r: &Region) -> Fixed {
    Fixed::ONE + vacancy(cat, r) * SLOPE
}

/// The share of value added a plant of `r` pays in wages, its kind's share raised by the
/// state's `factor`, up to [`MAX_LABOR_SHARE`].
pub fn labor_share(share: Fixed, factor: Fixed) -> Fixed {
    if factor <= Fixed::ONE {
        return share;
    }
    (share * factor).min(MAX_LABOR_SHARE.max(share))
}

/// Each state's wage factor ([`wage_factor`]).
pub fn factors(cat: &Catalogue, econ: &Economy) -> Vec<Fixed> {
    use rayon::prelude::*;
    econ.regions
        .par_iter()
        .map(|r| wage_factor(cat, r))
        .collect()
}

/// Each state's wage relative to its country's average, from the states' factors: the
/// country's average pay already carries the scarcity of its states, so a state reads its own
/// factor over the country's, weighted by the manual hands in jobs.
pub fn relative(econ: &Economy, factors: &[Fixed]) -> Vec<Fixed> {
    let nm = econ.markets.len();
    let mut sum = vec![Fixed::ZERO; nm];
    let mut hands = vec![0i64; nm];
    for (r, f) in econ.regions.iter().zip(factors) {
        let h: i64 = MANUAL.iter().map(|&pi| r.pops[pi].employed.max(0)).sum();
        sum[r.market as usize] += *f * h;
        hands[r.market as usize] += h;
    }
    econ.regions
        .iter()
        .zip(factors)
        .map(|(r, f)| {
            let mi = r.market as usize;
            if hands[mi] <= 0 || sum[mi] <= Fixed::ZERO {
                return Fixed::ONE;
            }
            f.mul_div(Fixed::from_int(hands[mi]), sum[mi])
        })
        .collect()
}

/// The pull of a destination with `vacancy` empty places on migrants, 1 with none.
pub fn vacancy_pull(vacancy: Fixed) -> Fixed {
    Fixed::ONE + vacancy * VACANCY_PULL
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_empty_place_keeps_the_wage() {
        assert_eq!(labor_share(milli(600), Fixed::ONE), milli(600));
        assert_eq!(vacancy_pull(Fixed::ZERO), Fixed::ONE);
    }

    #[test]
    fn empty_places_raise_the_wage_to_a_ceiling() {
        // 2 % empty: +20 %.
        let f = Fixed::ONE + milli(20) * SLOPE;
        assert_eq!(f, milli(1200));
        assert_eq!(labor_share(milli(600), f), milli(720));
        // 10 % empty: the owners keep 5 %.
        assert_eq!(labor_share(milli(600), milli(2000)), MAX_LABOR_SHARE);
        // A share already above the ceiling is not cut.
        assert_eq!(labor_share(milli(980), milli(1500)), milli(980));
    }
}
