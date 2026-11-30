//! The reach of the mass media (`game::Switches::media`, slice 1 of the media, the owner's
//! decision MD1: reach measured, never a fixed historical series; docs/politics.pt-BR.md,
//! "Mídia"): each country's newspapers, radio sets, television sets and internet users per
//! thousand people, as stocks that move a little every year, and the share of the people they
//! reach (the indicator `media_reach`). Nothing else reads it yet: which movements and which
//! support it moves is slice 2 (MD2–MD6, for the owner).
//!
//! - **Newspapers** follow the literate: copies per literate person rise with the GDP per head
//!   toward a ceiling (`MediaRules::copies_per_literate`, `copies_half_income`), and the stock
//!   closes a share of the gap each year (`MediaRules::news_pace`).
//! - **Sets and users** are bought with the households' consumer electronics
//!   (`MediaRules::electronics`): each year the market's purchases of it are split between the
//!   media its technologies allow (radio, then television, then the web), divided by what a set
//!   costs, and added to the stock, which wears out over the set's life.
//! - **Reach**: a copy is read by some people, a set heard or watched by a household, a user is
//!   one person; the reach is the share of the people at least one medium reaches.

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use serde::{Deserialize, Serialize};

/// The media in the order of `MediaState::markets`.
pub const MEDIA: [&str; 4] = ["newspapers", "radio", "television", "internet"];

/// What the rule reads (`data/politics/media.ron`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MediaRules {
    /// The good households buy their sets with, and the share of what they buy of it that is
    /// sets for the media (the rest is the other appliances).
    pub electronics: u16,
    pub sets_share: Fixed,
    /// For radio, television and internet: the technology that opens it (its industrial stage
    /// in the country), what one set or user costs in units of the good, and its life in years.
    pub sets: [(u16, Fixed, i64); 3],
    /// The share of the electronics bought that goes to each medium, by how many are open: with
    /// radio alone; with radio and television; with all three.
    pub split: [[Fixed; 3]; 3],
    /// Newspaper copies a literate person buys at most, and the GDP per head (1925 base prices,
    /// as `Economy::history`) at which he buys half of that; the share of the gap to that a year.
    pub copies_per_literate: Fixed,
    pub copies_half_income: Fixed,
    pub news_pace: Fixed,
    /// People one unit of each medium reaches.
    pub people_per_unit: [Fixed; 4],
    /// What the media do (slice 2, the owner's MD2, MD3 and MD6 at the recommended answers of
    /// 2026-11-28).
    pub effects: MediaEffects,
    /// Paid propaganda (MD4); `None` when the file has none.
    pub propaganda: Option<Propaganda>,
}

/// Paid propaganda (MD4, the owner's recommended answer of 2026-11-28): a line of the budget the
/// government may fix over the historical rule, which is nothing beyond the laws. Design values.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Propaganda {
    /// The most a government may fix, in millionths of GDP a year (5,000: 5 per mille).
    pub ceiling: u16,
    /// The spending, as a share of GDP a year, that buys the whole reach the state does not own.
    pub full_cost: Fixed,
    /// The share of the gap to what this week's spending buys that the stock closes each week.
    pub pace: Fixed,
    /// What the money buys, per mille: goods of the state's civilian basket.
    pub basket: Vec<(u16, i64)>,
}

/// What the media do (slice 2). Design values, per mille.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MediaEffects {
    /// A movement grows this much faster at full free reach (MD2).
    pub free_growth: i32,
    /// And this much slower at full official reach; what it loses feeds the movement for a
    /// change of regime (MD3: the pressure hidden comes out at the collapse).
    pub official_damp: i32,
    /// War support: the official media add this to the target at full official reach (MD3), and
    /// the free media make the support move this much faster at full free reach (MD2).
    pub propaganda: i32,
    pub free_speed: i32,
    /// Censorship loses this much of its force at full internet access (MD6).
    pub internet_censorship: i32,
}

/// The media of a country as the politics and the war read them, per mille of the people.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Channels {
    /// Reached by media the state does not own and does not censor.
    pub free: i32,
    /// Reached by the state's media.
    pub official: i32,
    /// The censorship of the laws after the internet's leak (MD6).
    pub censorship: i32,
}

/// The channels of market `mi`, under the laws' `state_media` and `censorship` (per mille).
pub fn channels(
    rules: &MediaRules,
    state: &MediaState,
    mi: usize,
    state_media: i32,
    censorship: i32,
) -> Channels {
    let reach = i64::from(state.reached.get(mi).copied().unwrap_or(0).clamp(0, 1000));
    let internet = state
        .markets
        .get(mi)
        .map_or(0, |m| m[3].to_int_floor().clamp(0, 1000));
    let cens = i64::from(censorship.clamp(0, 1000))
        * (1000 - i64::from(rules.effects.internet_censorship) * internet / 1000)
        / 1000;
    let owned = i64::from(state_media.clamp(0, 1000));
    let free = reach * (1000 - owned) / 1000 * (1000 - cens) / 1000;
    // Paid propaganda (MD4) turns part of the free reach into the state's.
    let bought = (Fixed::from_int(free) * state.paid(mi))
        .to_int_floor()
        .clamp(0, free);
    Channels {
        free: (free - bought) as i32,
        official: (reach * owned / 1000 + bought) as i32,
        censorship: cens as i32,
    }
}

/// The money a week of fixed propaganda asks for, out of the GDP of the last year, the share cut
/// to the rules' ceiling: `None` on the rule.
pub fn propaganda_want(
    rules: &Propaganda,
    state: &MediaState,
    mi: usize,
    gdp_last_year: Fixed,
) -> Option<Fixed> {
    let v = state.fixed(mi)?.min(rules.ceiling);
    Some(
        gdp_last_year
            .max(Fixed::ZERO)
            .mul_ratio(i64::from(v), 1_000_000)
            / 52,
    )
}

/// Turns up to `want` of the state's civilian orders of the week into propaganda (MD4): the
/// civilian goods shrink by what it takes, and its basket is bought with it, so the state spends
/// the same at the week's prices. Military goods (`military[g]`) are untouched. Returns the money
/// spent on propaganda: at most the civilian orders' worth.
pub fn buy_propaganda(
    orders: &mut Vec<(u16, Fixed)>,
    military: &[bool],
    basket: &[(u16, i64)],
    want: Fixed,
    price: &[Fixed],
    exists: &[bool],
) -> Fixed {
    let civil = |g: u16| !military.get(g as usize).copied().unwrap_or(false);
    let basket: Vec<(u16, i64)> = basket
        .iter()
        .copied()
        .filter(|(g, _)| exists.get(*g as usize).copied().unwrap_or(false))
        .filter(|(g, _)| price[*g as usize].is_positive())
        .collect();
    let weight: i64 = basket.iter().map(|(_, w)| *w).sum();
    let worth: Fixed = orders
        .iter()
        .filter(|(g, _)| civil(*g))
        .map(|(g, q)| *q * price[*g as usize])
        .sum();
    let spent = want.min(worth).max(Fixed::ZERO);
    if spent <= Fixed::ZERO || weight <= 0 {
        return Fixed::ZERO;
    }
    let keep = (worth - spent) / worth;
    for (g, q) in orders.iter_mut() {
        if civil(*g) {
            *q *= keep;
        }
    }
    orders.extend(
        basket
            .iter()
            .map(|&(g, w)| (g, spent.mul_ratio(w, weight) / price[g as usize])),
    );
    spent
}

/// `GameWorld::media`: by market, each medium per thousand people, and the consumer electronics
/// bought this year so far. Empty while `Switches::media` is off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaState {
    pub markets: Vec<[Fixed; 4]>,
    pub bought: Vec<Fixed>,
    /// The share of each market's people the media reached at the last year's end, per mille
    /// ([`MediaState::reach`]): what the indicator `media_reach` reads.
    pub reached: Vec<i32>,
    /// Paid propaganda (MD4) by market: what the government fixed, in millionths of GDP a year
    /// (`None`: the rule, nothing beyond the laws), and the share of the reach the state does not
    /// own that it has bought, a stock that moves toward what the week's spending buys. Empty
    /// while nobody has fixed it.
    pub propaganda: Vec<Option<u16>>,
    pub paid: Vec<Fixed>,
}

impl MediaState {
    pub fn is_empty(&self) -> bool {
        self.markets.is_empty()
    }

    /// The share of market `mi`'s people the media reach, per mille.
    pub fn reach(&self, rules: &MediaRules, mi: usize) -> i32 {
        let Some(per) = self.markets.get(mi) else {
            return 0;
        };
        let mut missed = Fixed::ONE;
        for (x, people) in per.iter().zip(&rules.people_per_unit) {
            let covered = (*x * *people / 1000).clamp(Fixed::ZERO, Fixed::ONE);
            missed *= Fixed::ONE - covered;
        }
        ((Fixed::ONE - missed) * 1000).to_int_round() as i32
    }

    /// The propaganda market `mi`'s government fixed, in millionths of GDP a year.
    pub fn fixed(&self, mi: usize) -> Option<u16> {
        self.propaganda.get(mi).copied().flatten()
    }

    /// The share of the free reach market `mi`'s propaganda has bought.
    pub fn paid(&self, mi: usize) -> Fixed {
        self.paid.get(mi).copied().unwrap_or(Fixed::ZERO)
    }

    /// Fixes market `mi`'s propaganda (`None`: back to the rule); the week cuts it to the
    /// ceiling ([`propaganda_want`]).
    pub fn set_propaganda(&mut self, mi: usize, v: Option<u16>) {
        if v.is_none() && self.fixed(mi).is_none() {
            return;
        }
        if self.propaganda.len() <= mi {
            self.propaganda.resize(mi + 1, None);
        }
        self.propaganda[mi] = v;
    }

    /// A week of propaganda: each market's stock moves `pace` of the way toward what `spent`
    /// (the money, by market) buys a year over `full_cost` of its GDP. Untouched while nothing
    /// was ever bought or fixed.
    pub fn propaganda_week(&mut self, rules: &Propaganda, spent: &[Fixed], gdp: &[Fixed]) {
        let any =
            spent.iter().any(|s| s.is_positive()) || self.paid.iter().any(|p| p.is_positive());
        if !any {
            return;
        }
        if self.paid.len() < spent.len() {
            self.paid.resize(spent.len(), Fixed::ZERO);
        }
        for (mi, p) in self.paid.iter_mut().enumerate() {
            let cost = gdp.get(mi).copied().unwrap_or(Fixed::ZERO) * rules.full_cost;
            let s = spent.get(mi).copied().unwrap_or(Fixed::ZERO);
            let target = if cost.is_positive() {
                (s * 52 / cost).clamp(Fixed::ZERO, Fixed::ONE)
            } else {
                Fixed::ZERO
            };
            // At least a thousandth a week, so that the stock reaches what is bought (the
            // pace of a small gap rounds to nothing).
            let gap = target - *p;
            let step = gap * rules.pace;
            *p += if step == Fixed::ZERO && gap != Fixed::ZERO {
                gap.clamp(-Fixed::from_ratio(1, 1000), Fixed::from_ratio(1, 1000))
            } else {
                step
            };
        }
    }

    /// Adds a week of each market's purchases of the electronics.
    pub fn add_week(&mut self, bought: &[Fixed]) {
        if self.bought.len() < bought.len() {
            self.bought.resize(bought.len(), Fixed::ZERO);
        }
        for (b, x) in self.bought.iter_mut().zip(bought) {
            *b += *x;
        }
    }
}

/// [`MediaState`] as versions 47 to 53 of the world wrote it, before paid propaganda (MD4).
#[derive(Default, Deserialize)]
pub(crate) struct MediaStateBeforePropaganda {
    markets: Vec<[Fixed; 4]>,
    bought: Vec<Fixed>,
    reached: Vec<i32>,
}

impl From<MediaStateBeforePropaganda> for MediaState {
    fn from(m: MediaStateBeforePropaganda) -> Self {
        Self {
            markets: m.markets,
            bought: m.bought,
            reached: m.reached,
            propaganda: Vec::new(),
            paid: Vec::new(),
        }
    }
}

impl HashState for MediaState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_u64(self.markets.len() as u64);
        for m in &self.markets {
            for x in m {
                x.hash_state(h);
            }
        }
        for b in &self.bought {
            b.hash_state(h);
        }
        for r in &self.reached {
            h.write_u32(*r as u32);
        }
        // Paid propaganda (MD4): nothing while nobody has fixed it.
        if !self.propaganda.is_empty() || !self.paid.is_empty() {
            h.write_u64(self.propaganda.len() as u64);
            for v in &self.propaganda {
                h.write_i64(v.map_or(-1, i64::from));
            }
            h.write_u64(self.paid.len() as u64);
            for p in &self.paid {
                p.hash_state(h);
            }
        }
    }
}

/// What a market is at the end of a year, for [`year`].
pub struct MarketYear {
    pub population: i64,
    pub literacy: Fixed,
    pub gdp_per_head: Fixed,
    /// Radio, television, internet open (their technology industrial in the country).
    pub open: [bool; 3],
}

/// The year closes: each market's stocks move, and this year's purchases start again.
pub fn year(rules: &MediaRules, state: &mut MediaState, markets: &[MarketYear]) {
    let n = markets.len();
    let first = state.markets.is_empty();
    if state.markets.len() < n {
        state.markets.resize(n, [Fixed::ZERO; 4]);
        state.bought.resize(n, Fixed::ZERO);
    }
    for (mi, m) in markets.iter().enumerate() {
        let per = &mut state.markets[mi];
        if m.population <= 0 {
            continue;
        }
        // Newspapers: toward the literate's copies; the first year starts at them (the 1925
        // press was there before the rule).
        let y = m.gdp_per_head.max(Fixed::ZERO);
        let copies = rules.copies_per_literate * y / (y + rules.copies_half_income).max(Fixed::ONE);
        let target = m.literacy * copies * 1000;
        if first {
            per[0] = target;
        } else {
            per[0] += (target - per[0]) * rules.news_pace;
        }
        // Sets: the year's electronics split among the open media, worn by their lives.
        let open = m.open.iter().filter(|o| **o).count();
        let per_thousand = state.bought[mi] * rules.sets_share * 1000 / m.population;
        for k in 0..3 {
            let (_, price, life) = rules.sets[k];
            let share = if open == 0 || !m.open[k] {
                Fixed::ZERO
            } else {
                rules.split[open - 1][k]
            };
            let new = if price > Fixed::ZERO {
                per_thousand * share / price
            } else {
                Fixed::ZERO
            };
            let worn = per[k + 1] / life.max(1);
            per[k + 1] = (per[k + 1] + new - worn).max(Fixed::ZERO);
        }
        state.bought[mi] = Fixed::ZERO;
    }
    state.reached = (0..n).map(|mi| state.reach(rules, mi)).collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> MediaRules {
        MediaRules {
            electronics: 0,
            sets_share: Fixed::ONE,
            sets: [
                (0, Fixed::ONE, 10),
                (1, Fixed::from_int(2), 10),
                (2, Fixed::ONE, 5),
            ],
            split: [
                [Fixed::ONE, Fixed::ZERO, Fixed::ZERO],
                [
                    Fixed::from_ratio(3, 10),
                    Fixed::from_ratio(7, 10),
                    Fixed::ZERO,
                ],
                [
                    Fixed::from_ratio(1, 10),
                    Fixed::from_ratio(4, 10),
                    Fixed::from_ratio(5, 10),
                ],
            ],
            copies_per_literate: Fixed::from_ratio(1, 2),
            copies_half_income: Fixed::from_int(1000),
            news_pace: Fixed::from_ratio(1, 10),
            people_per_unit: [
                Fixed::from_ratio(5, 2),
                Fixed::from_int(4),
                Fixed::from_int(4),
                Fixed::ONE,
            ],
            effects: MediaEffects {
                free_growth: 500,
                official_damp: 500,
                propaganda: 100,
                free_speed: 500,
                internet_censorship: 800,
            },
            propaganda: Some(Propaganda {
                ceiling: 5000,
                full_cost: Fixed::from_ratio(2, 1000),
                pace: Fixed::from_ratio(2, 100),
                basket: vec![(0, 750), (1, 250)],
            }),
        }
    }

    #[test]
    fn stocks_grow_with_literacy_and_purchases_and_wear_out() {
        let r = rules();
        let mut st = MediaState::default();
        st.add_week(&[Fixed::from_int(100)]);
        let m = MarketYear {
            population: 1000,
            literacy: Fixed::from_ratio(1, 2),
            gdp_per_head: Fixed::from_int(1000),
            open: [true, false, false],
        };
        year(&r, &mut st, std::slice::from_ref(&m));
        // Newspapers: the first year at 0.5 literate × 0.25 copies × 1000 = 125.
        assert_eq!(st.markets[0][0], Fixed::from_int(125));
        // 100 units bought by 1,000 people: 100 radios per thousand, nothing else.
        assert_eq!(st.markets[0][1], Fixed::from_int(100));
        assert_eq!(st.markets[0][2], Fixed::ZERO);
        assert_eq!(st.bought[0], Fixed::ZERO);
        // A year with nothing bought: a tenth of the radios wear out.
        year(&r, &mut st, std::slice::from_ref(&m));
        assert_eq!(st.markets[0][1], Fixed::from_int(90));
        // 90 radios × 4 people and 125 copies × 2.5 reach most of the 1,000.
        assert!(st.reach(&r, 0) > 380);
    }

    #[test]
    fn the_state_owns_part_censors_the_rest_and_the_internet_leaks() {
        let r = rules();
        let st = MediaState {
            markets: vec![[Fixed::ZERO, Fixed::ZERO, Fixed::ZERO, Fixed::from_int(500)]],
            bought: vec![Fixed::ZERO],
            reached: vec![800],
            ..Default::default()
        };
        // Half the media the state's, half the rest censored: 800 × 0.5 × 0.5 free, 400 official.
        let c = channels(&r, &st, 0, 500, 500);
        // Half the people online leak 0.8 × 0.5 of the censorship: 500 × 0.6 = 300.
        assert_eq!(c.censorship, 300);
        assert_eq!(c.official, 400);
        assert_eq!(c.free, 800 * 500 / 1000 * 700 / 1000);
    }

    #[test]
    fn paid_propaganda_turns_part_of_the_free_reach_into_the_state_s() {
        let r = rules();
        let mut st = MediaState {
            markets: vec![[Fixed::ZERO; 4]],
            bought: vec![Fixed::ZERO],
            reached: vec![800],
            ..Default::default()
        };
        let before = channels(&r, &st, 0, 500, 0);
        assert_eq!((before.free, before.official), (400, 400));
        st.paid = vec![Fixed::from_ratio(1, 2)];
        let after = channels(&r, &st, 0, 500, 0);
        assert_eq!((after.free, after.official), (200, 600));
    }

    #[test]
    fn propaganda_is_a_split_of_the_same_spending() {
        // Goods 0 and 1 (services, paper) and 2 civilian, 3 military; prices 1, 2, 4, 5.
        let price = [1, 2, 4, 5].map(Fixed::from_int);
        let military = [false, false, false, true];
        let exists = [true; 4];
        let base = vec![
            (0, Fixed::from_int(30)),
            (1, Fixed::from_int(10)),
            (2, Fixed::from_int(10)),
            (3, Fixed::from_int(4)),
        ];
        let worth =
            |o: &[(u16, Fixed)]| -> Fixed { o.iter().map(|(g, q)| *q * price[*g as usize]).sum() };
        let military_worth = |o: &[(u16, Fixed)]| -> Fixed {
            o.iter()
                .filter(|(g, _)| *g == 3)
                .map(|(g, q)| *q * price[*g as usize])
                .sum()
        };
        let basket = [(0, 750), (1, 250)];
        // Civilian orders worth 30 + 20 + 40 = 90; military 20.
        let mut orders = base.clone();
        let spent = buy_propaganda(
            &mut orders,
            &military,
            &basket,
            Fixed::from_int(18),
            &price,
            &exists,
        );
        assert_eq!(spent, Fixed::from_int(18));
        let diff = (worth(&orders) - worth(&base)).abs();
        assert!(
            diff <= Fixed::from_ratio(1, 100),
            "the same spending: {diff}"
        );
        assert_eq!(military_worth(&orders), military_worth(&base));
        // More than the civilian orders are worth: it takes them all, never the military.
        let mut orders = base.clone();
        let spent = buy_propaganda(
            &mut orders,
            &military,
            &basket,
            Fixed::from_int(500),
            &price,
            &exists,
        );
        assert_eq!(spent, Fixed::from_int(90));
        let diff = (worth(&orders) - worth(&base)).abs();
        assert!(
            diff <= Fixed::from_ratio(1, 100),
            "the same spending: {diff}"
        );
        assert_eq!(military_worth(&orders), military_worth(&base));
        // Nothing asked: the orders as they were.
        let mut orders = base.clone();
        assert_eq!(
            buy_propaganda(
                &mut orders,
                &military,
                &basket,
                Fixed::ZERO,
                &price,
                &exists
            ),
            Fixed::ZERO
        );
        assert_eq!(orders, base);
    }

    #[test]
    fn the_stock_of_propaganda_moves_by_weeks_both_ways() {
        let p = rules().propaganda.unwrap();
        let mut st = MediaState::default();
        let gdp = [Fixed::from_int(52_000)];
        // A year of spending of 2 per mille of GDP buys it all: 2 per mille × 52,000 / 52 = 2.
        st.propaganda_week(&p, &[Fixed::from_int(2)], &gdp);
        assert_eq!(st.paid(0), p.pace);
        for _ in 0..103 {
            st.propaganda_week(&p, &[Fixed::from_int(2)], &gdp);
        }
        let high = st.paid(0);
        assert!(
            high > Fixed::from_ratio(85, 100) && high < Fixed::ONE,
            "{high}"
        );
        // It reaches what is bought, not a step short of it.
        let mut full = st.clone();
        for _ in 0..200 {
            full.propaganda_week(&p, &[Fixed::from_int(2)], &gdp);
        }
        assert_eq!(full.paid(0), Fixed::ONE);
        // Stopped: it fades by the same pace.
        st.propaganda_week(&p, &[Fixed::ZERO], &gdp);
        assert!(st.paid(0) < high);
        // Never moved without spending.
        let mut quiet = MediaState::default();
        quiet.propaganda_week(&p, &[Fixed::ZERO], &gdp);
        assert!(quiet.paid.is_empty());
    }
}
