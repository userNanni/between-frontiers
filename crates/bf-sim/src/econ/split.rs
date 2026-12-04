//! NLD1 (`game::Switches::split_nontradeables`, docs/borders.pt-BR.md, "A Holanda de 1995"):
//! the goods that do not travel (services, finance, telecommunications, construction, and
//! electricity once it flows across the country) settle apart in the metropole and in the
//! colonies of a market. The Dutch bank does not serve the Javanese household: each part's
//! demand meets that part's supply first; what is still left serves the buyers that are not
//! in any state (the state's own purchases, upkeep, the works), as with the local goods
//! (`econ::local`). Off, or in a market without colonies, the good clears across the market as
//! before.

use laplace_schelling::Fixed;

use super::catalogue::Catalogue;
use super::fill;
use super::state::{Economy, LocalGood, Market};

/// The two parts of a market: its home states and its colonies.
const PARTS: usize = 2;

fn part(colony: bool) -> usize {
    usize::from(colony)
}

/// Whether each market has both a home state and a colony.
pub fn split_markets(econ: &Economy) -> Vec<bool> {
    let mut seen = vec![[false; PARTS]; econ.markets.len()];
    for r in &econ.regions {
        if let Some(s) = seen.get_mut(r.market as usize) {
            s[part(r.colony)] = true;
        }
    }
    seen.into_iter().map(|s| s[0] && s[1]).collect()
}

/// Whether split good `si` (`Catalogue::split` order) settles apart in market `mi`: a good
/// that clears state by state (`Catalogue::local`) does only once it flows across the country.
fn applies(cat: &Catalogue, national: &[Vec<bool>], mi: usize, si: usize) -> bool {
    let g = cat.split[si];
    match super::local::local_index(cat, g) {
        Some(li) => national
            .get(mi)
            .and_then(|n| n.get(li))
            .copied()
            .unwrap_or(false),
        None => true,
    }
}

/// The outcome of one week, for every region (global order); a region of a market that does
/// not split has no entries.
pub struct Cleared {
    /// New state of each split good in each region: its part's price and shares. A price of
    /// zero marks a good that does not settle apart there (the region sees the market's).
    pub regions: Vec<Vec<LocalGood>>,
    /// Share of each region's supply its own part bought.
    pub sold_here: Vec<Vec<Fixed>>,
    /// What is left of each region's supply, offered to the country-wide buyers.
    pub leftover: Vec<Vec<Fixed>>,
    /// Whether each market splits.
    pub markets: Vec<bool>,
}

/// The split goods as region `ri` saw them last week (`GameWorld::split_goods`): empty where
/// nothing settles apart.
pub fn of(split: &[Vec<LocalGood>], ri: usize) -> &[LocalGood] {
    split.get(ri).map_or(&[], Vec::as_slice)
}

/// Clears the split goods part by part. `demand` and `supply` are each region's, from its
/// plants and people; `prev` last week's state (`GameWorld::split_goods`); `national` from
/// `local::national`. With `buyers` (NLD1b, `game::Switches::split_state_buyers`), the
/// country-wide buyers' demand is also the parts', by the income of their people, and each part
/// offers them no more than its share: the colony's taxes and savings buy in the colony.
pub fn clear(
    cat: &Catalogue,
    econ: &Economy,
    buyers: bool,
    prev: &[Vec<LocalGood>],
    demand: &[&[Fixed]],
    supply: &[&[Fixed]],
    national: &[Vec<bool>],
) -> Cleared {
    let nr = econ.regions.len();
    let ns = cat.split.len();
    let nm = econ.markets.len();
    let markets = split_markets(econ);
    let mut regions: Vec<Vec<LocalGood>> = econ
        .regions
        .iter()
        .map(|r| {
            if markets[r.market as usize] {
                vec![LocalGood::default(); ns]
            } else {
                Vec::new()
            }
        })
        .collect();
    let mut sold_here = vec![vec![Fixed::ZERO; ns]; nr];
    let mut leftover = vec![vec![Fixed::ZERO; ns]; nr];
    // NLD1b: each part's share of the country-wide buyers, by its people's income last week.
    let mut income = vec![[Fixed::ZERO; PARTS]; nm];
    if buyers {
        for r in &econ.regions {
            let mi = r.market as usize;
            if markets[mi] {
                income[mi][part(r.colony)] += r.pops.iter().map(|p| p.income).sum::<Fixed>();
            }
        }
    }
    for (si, &g) in cat.split.iter().enumerate() {
        let g = g as usize;
        let base = cat.goods[g].base_price;
        let mut d = vec![[Fixed::ZERO; PARTS]; nm];
        let mut s = vec![[Fixed::ZERO; PARTS]; nm];
        // Last week's price of each part: every region of a part holds the same.
        let mut old: Vec<[Option<Fixed>; PARTS]> = vec![[None; PARTS]; nm];
        // Last week's demand of the states, to tell the country-wide buyers' part of the
        // market's demand (this week's before the first split week).
        let mut states_before = vec![Fixed::ZERO; nm];
        // Whether the market split last week: in its first week nobody has a share yet.
        let mut was_split = vec![false; nm];
        for (ri, r) in econ.regions.iter().enumerate() {
            let mi = r.market as usize;
            if !markets[mi] {
                continue;
            }
            let p = part(r.colony);
            d[mi][p] += demand[ri][g];
            s[mi][p] += supply[ri][g];
            states_before[mi] += of(prev, ri).get(si).map_or(demand[ri][g], |l| l.demand);
            was_split[mi] |= !of(prev, ri).is_empty();
            if old[mi][p].is_none() {
                old[mi][p] = of(prev, ri)
                    .get(si)
                    .map(|l| l.price)
                    .filter(|p| p.is_positive());
            }
        }
        let mut price = vec![[Fixed::ZERO; PARTS]; nm];
        // Each part's demand with its share of the country-wide buyers', and that share.
        let mut asked = vec![[Fixed::ZERO; PARTS]; nm];
        let mut wide_part = vec![[Fixed::ZERO; PARTS]; nm];
        for mi in 0..nm {
            if !markets[mi] || !applies(cat, national, mi, si) {
                continue;
            }
            // The country-wide buyers (the state, upkeep, the works) take what the parts leave
            // over: each part's price also feels their demand of last week, shared by the
            // parts' supply. Without it a good the states hardly buy (construction) would sell
            // at the floor while the works pay the market's price.
            let m = &econ.markets[mi];
            let wide = (m.demand[g] - states_before[mi]).max(Fixed::ZERO);
            let supply_all = s[mi][0] + s[mi][1];
            let income_all = income[mi][0] + income[mi][1];
            for p in 0..PARTS {
                let sp = s[mi][p];
                let share = if buyers && income_all.is_positive() {
                    fill(income[mi][p], income_all)
                } else if supply_all.is_positive() {
                    fill(sp, supply_all)
                } else {
                    Fixed::ONE / PARTS as i64
                };
                let dp = d[mi][p] + wide * share;
                asked[mi][p] = dp;
                wide_part[mi][p] = wide * share;
                let was = old[mi][p].unwrap_or(m.price[g]);
                price[mi][p] = super::week::PRICES.next(was, base, sp, dp, || {
                    (dp - sp) / dp.min(sp).max(Fixed::EPSILON)
                });
            }
        }
        for (ri, r) in econ.regions.iter().enumerate() {
            let mi = r.market as usize;
            if !markets[mi] || !applies(cat, national, mi, si) {
                continue;
            }
            let p = part(r.colony);
            let (dp, sp) = (d[mi][p], s[mi][p]);
            // Short, the part's supply goes pro rata to its states and to its share of the
            // country-wide buyers, as the market shared it.
            let own = dp * fill(sp, asked[mi][p]);
            let sold = fill(own, sp);
            let here = supply[ri][g];
            sold_here[ri][si] = sold;
            leftover[ri][si] = if buyers && was_split[mi] {
                // The part offers the country-wide buyers its share and no more: a glut in the
                // metropole does not serve the colony's works.
                let offered = (sp - own).min(wide_part[mi][p]).max(Fixed::ZERO);
                here * fill(offered, sp)
            } else {
                here - here * sold
            };
            regions[ri][si] = LocalGood {
                price: price[mi][p],
                buy: fill(own, dp),
                sell: sold,
                demand: demand[ri][g],
            };
        }
    }
    Cleared {
        regions,
        sold_here,
        leftover,
        markets,
    }
}

/// Folds the country-wide buyers into each region's sales and sets the market's figures of the
/// split goods: totals, and the demand-weighted average price of its parts.
pub fn finish(
    cat: &Catalogue,
    econ: &Economy,
    markets: &mut [Market],
    cleared: &mut Cleared,
    demand: &[&[Fixed]],
    supply: &[&[Fixed]],
    national: &[Vec<bool>],
) {
    let nm = markets.len();
    for (si, &g) in cat.split.iter().enumerate() {
        let g = g as usize;
        let mut d_total = vec![Fixed::ZERO; nm];
        let mut s_total = vec![Fixed::ZERO; nm];
        let mut weighted = vec![Fixed::ZERO; nm];
        for (ri, r) in econ.regions.iter().enumerate() {
            let mi = r.market as usize;
            if !cleared.markets[mi] || !applies(cat, national, mi, si) {
                continue;
            }
            let m = &markets[mi];
            let s = supply[ri][g];
            let l = &mut cleared.regions[ri][si];
            l.sell = fill(
                cleared.sold_here[ri][si] * s + cleared.leftover[ri][si] * m.sell_ratio[g],
                s,
            );
            d_total[mi] += demand[ri][g];
            s_total[mi] += s;
            weighted[mi] += demand[ri][g] * l.price;
        }
        for (mi, m) in markets.iter_mut().enumerate() {
            if !cleared.markets[mi] || !applies(cat, national, mi, si) {
                continue;
            }
            // The market shows the whole country: its states' demand and the country-wide
            // buyers', all the supply.
            m.demand[g] += d_total[mi];
            m.supply[g] = s_total[mi];
            if d_total[mi] > Fixed::ZERO {
                m.price[g] = weighted[mi] / d_total[mi];
            }
        }
    }
}
