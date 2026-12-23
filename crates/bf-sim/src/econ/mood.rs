//! The mood of the share market (`game::Switches::market_mood`, off; `docs/confidence.pt-BR.md`,
//! "O humor: medo que gera medo").
//!
//! How many of a market's buyers are hopeful and how many afraid, from −1 to 1, once a month, with
//! no draw. People change sides with the news and with the majority (Lux, 2009): the imitation is
//! weak in calm times, where the mood comes back to the centre, and strong after a fright, where
//! fear feeds fear. The fright fades by itself, so no market is held at an extreme for good.
//!
//! The mood acts only on the price of the shares ([`super::shares::Inputs::mood`]). The confidence
//! reads the loss the price makes and never the mood, so the same fear does not count twice.

use laplace_schelling::{Fixed, HashState, StateHasher};
use serde::{Deserialize, Serialize};

use super::shares::{ONE, part};

/// Months the chart keeps one by one; older ones keep the point of each December.
pub const MONTHS: usize = 120;

/// `data/economy/mood.ron`, per mille.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoodRule {
    /// The weight of the majority with no fright, and what it is with the largest.
    pub herd_calm: i64,
    pub herd_fright: i64,
    /// The month's move of the price over its value that is the largest fright.
    pub jolt: i64,
    /// The part of the fright that fades each month.
    pub fade: i64,
    /// The part of the people who think again in a month.
    pub speed: i64,
    /// The weight of the gain of twelve months above the interest, of the profit above its trend
    /// and of the other countries' mean mood.
    pub news_price: i64,
    pub news_profit: i64,
    pub others: i64,
    /// What a mood of 1 moves the price in a month, before the memory and the loans.
    pub push: i64,
}

/// What weighed most in a month's mood.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MoodCause {
    /// The gain of the shares against the interest, and the profit against its trend.
    #[default]
    News,
    /// The majority at home.
    Herd,
    /// The mood of the other countries.
    Others,
}

/// One market's mood, in parts per million.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarketMood {
    /// From minus one million (all afraid) to one million (all hopeful).
    pub mood: i64,
    /// The recent fright, from zero to one million.
    pub fright: i64,
    /// What weighed most this month. For the screen: no rule reads it.
    pub cause: MoodCause,
}

/// A point of the chart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoodPoint {
    /// The mood, −100 to 100.
    pub mood: i8,
    /// The price over the value, per cent.
    pub price: u16,
    pub cause: MoodCause,
}

/// The chart of a market: the last [`MONTHS`] months, and each December before them. A record only:
/// no rule reads it and the world's hash leaves it out.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoodChart {
    /// Year and month of the last point.
    pub until: (i32, u8),
    /// The oldest first.
    pub months: Vec<MoodPoint>,
    pub years: Vec<MoodPoint>,
}

impl MoodChart {
    pub fn push(&mut self, year: i32, month: u8, p: MoodPoint) {
        self.months.push(p);
        if self.months.len() > MONTHS {
            let old = self.months.remove(0);
            // The month that leaves is ten years before the one that enters.
            if month == 12 {
                self.years.push(old);
            }
        }
        self.until = (year, month);
    }

    /// The points with their year and month, oldest first.
    pub fn points(&self) -> Vec<(i32, u8, MoodPoint)> {
        let last = self.until.0 * 12 + i32::from(self.until.1) - 1;
        let first = last + 1 - self.months.len() as i32;
        let december = first.div_euclid(12) - self.years.len() as i32;
        let old = (december..).zip(&self.years).map(|(y, p)| (y, 12, *p));
        let new = (first..)
            .zip(&self.months)
            .map(|(at, p)| (at.div_euclid(12), (at.rem_euclid(12) + 1) as u8, *p));
        old.chain(new).collect()
    }
}

/// A market's mood and its chart.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoodRecord {
    pub now: MarketMood,
    pub chart: MoodChart,
}

/// Every market's mood; empty while the switch is off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoodState {
    pub markets: Vec<MoodRecord>,
}

impl MoodState {
    pub fn is_empty(&self) -> bool {
        self.markets.is_empty()
    }

    /// The mood of country `ci` and its chart, for the screen: read only. `None` while the switch
    /// is off.
    pub fn of(&self, ci: usize) -> Option<&MoodRecord> {
        self.markets.get(ci)
    }

    /// The month's moods, with their points in the charts.
    pub fn record(&mut self, year: i32, month: u8, moods: Vec<(MarketMood, MoodPoint)>) {
        self.markets.resize_with(moods.len(), Default::default);
        for (r, (now, p)) in self.markets.iter_mut().zip(moods) {
            r.now = now;
            r.chart.push(year, month, p);
        }
    }
}

impl HashState for MoodState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.markets.len());
        for m in &self.markets {
            h.write_i64(m.now.mood);
            h.write_i64(m.now.fright);
        }
    }
}

/// What a market measured this month, before the shares move.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Inputs {
    /// The month's gain the buyers expect and the month's cost of a loan, parts per million.
    pub hope: i64,
    pub cost: i64,
    /// The plants' profit and its trend.
    pub profit: Fixed,
    pub trend: Fixed,
    /// The mean mood of the world's markets last month, by GDP, parts per million.
    pub world: i64,
}

/// e^(k/8) in parts per million, k from −16 to 16: a table, so that every machine agrees.
const EXP: [i64; 33] = [
    135_335, 153_355, 173_774, 196_912, 223_130, 252_840, 286_505, 324_652, 367_879, 416_862,
    472_367, 535_261, 606_531, 687_289, 778_801, 882_497, 1_000_000, 1_133_148, 1_284_025,
    1_454_991, 1_648_721, 1_868_246, 2_117_000, 2_398_875, 2_718_282, 3_080_217, 3_490_343,
    3_955_077, 4_481_689, 5_078_419, 5_754_603, 6_520_819, 7_389_056,
];

/// e^u, `u` and the result in parts per million; `u` is held between −2 and 2.
fn exp(u: i64) -> i64 {
    const STEP: i64 = ONE / 8;
    let u = u.clamp(-2 * ONE, 2 * ONE) + 2 * ONE;
    let (k, rest) = ((u / STEP) as usize, u % STEP);
    if rest == 0 {
        EXP[k]
    } else {
        EXP[k] + (EXP[k + 1] - EXP[k]) * rest / STEP
    }
}

/// The mean mood of the markets, weighted by `gdp`.
pub fn mean(moods: &[MoodRecord], gdp: impl Iterator<Item = Fixed>) -> i64 {
    let (mut sum, mut all) = (0i128, 0i128);
    for (m, g) in moods.iter().zip(gdp) {
        let g = i128::from(g.raw().max(0));
        sum += i128::from(m.now.mood) * g;
        all += g;
    }
    if all > 0 { (sum / all) as i64 } else { 0 }
}

/// One month of one market's mood.
pub fn step(rule: &MoodRule, m: MarketMood, x: &Inputs) -> MarketMood {
    let gap = if x.trend > Fixed::ZERO {
        let (p, t) = (i128::from(x.profit.raw()), i128::from(x.trend.raw()));
        ((p - t) * i128::from(ONE) / t).clamp(i128::from(-ONE), i128::from(ONE)) as i64
    } else {
        0
    };
    let herd = rule.herd_calm * 1000 + part((rule.herd_fright - rule.herd_calm) * 1000, m.fright);
    let herd = part(herd, m.mood);
    let news = 12 * (x.hope - x.cost) * rule.news_price / 1000 + gap * rule.news_profit / 1000;
    let others = (x.world - m.mood) * rule.others / 1000;
    let u = herd + news + others;
    let turn = part(ONE - m.mood, exp(u)) - part(ONE + m.mood, exp(-u));
    let cause = [
        (news, MoodCause::News),
        (herd, MoodCause::Herd),
        (others, MoodCause::Others),
    ]
    .into_iter()
    .max_by_key(|(v, _)| v.abs())
    .map_or(MoodCause::News, |(_, c)| c);
    MarketMood {
        mood: (m.mood + turn * rule.speed / 1000).clamp(-ONE, ONE),
        fright: m.fright,
        cause,
    }
}

/// The fright after a month in which the price over the value went from `before` to `now`.
pub fn frighten(rule: &MoodRule, m: MarketMood, before: i64, now: i64) -> MarketMood {
    let moved = (now - before).abs() * 1000 / (before.max(1) * rule.jolt.max(1) / 1000).max(1);
    let left = m.fright - m.fright * rule.fade / 1000;
    MarketMood {
        fright: left.max(moved * 1000).min(ONE),
        ..m
    }
}

/// The push of a mood on the price in a month, parts per million, before the memory and the loans.
pub fn push(rule: &MoodRule, m: &MarketMood) -> i64 {
    m.mood * rule.push / 1000
}

/// The chart's point of a market.
pub fn point(m: &MarketMood, price: i64) -> MoodPoint {
    MoodPoint {
        mood: (m.mood * 100 / ONE) as i8,
        price: (price * 100 / ONE).clamp(0, i64::from(u16::MAX)) as u16,
        cause: m.cause,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule() -> MoodRule {
        ron::from_str(include_str!("../../../../data/economy/mood.ron")).unwrap()
    }

    fn after(m: MarketMood, months: usize, x: &Inputs) -> MarketMood {
        let r = rule();
        (0..months).fold(m, |m, _| frighten(&r, step(&r, m, x), ONE, ONE))
    }

    #[test]
    fn the_table_is_the_exponential() {
        for u in (-2 * ONE..=2 * ONE).step_by(7_919) {
            let real = (u as f64 / 1e6).exp();
            assert!((exp(u) as f64 / 1e6 / real - 1.0).abs() < 0.003, "{u}");
        }
        assert_eq!(exp(5 * ONE), EXP[32]);
    }

    #[test]
    fn with_no_news_a_centred_mood_stays() {
        let m = after(MarketMood::default(), 600, &Inputs::default());
        assert_eq!((m.mood, m.fright), (0, 0));
    }

    /// The largest fear and the largest hope, with the largest fright, end by themselves; the
    /// fright makes them last longer.
    #[test]
    fn an_extreme_always_lets_go_and_the_fright_holds_it_longer() {
        let months = |mood, fright| {
            let r = rule();
            let mut m = MarketMood {
                mood,
                fright,
                ..Default::default()
            };
            for n in 0..600 {
                if m.mood.abs() < ONE / 5 {
                    return n;
                }
                m = frighten(&r, step(&r, m, &Inputs::default()), ONE, ONE);
            }
            panic!("held at {m:?}");
        };
        for side in [-ONE, ONE] {
            let (calm, scared) = (months(side, 0), months(side, ONE));
            assert!(scared > calm, "{scared} against {calm}");
            assert!(scared < 120, "{scared}");
        }
    }

    #[test]
    fn bad_news_and_afraid_neighbours_lower_the_mood() {
        let bad = Inputs {
            hope: -20_000,
            cost: 4_000,
            ..Default::default()
        };
        let m = after(MarketMood::default(), 12, &bad);
        assert!(m.mood < -ONE / 5 && m.mood >= -ONE, "{m:?}");
        let world = Inputs {
            world: -ONE,
            ..Default::default()
        };
        let one = after(MarketMood::default(), 1, &world);
        assert!(one.mood < 0 && one.cause == MoodCause::Others, "{one:?}");
    }

    #[test]
    fn the_extremes_hold() {
        let r = rule();
        let big = Fixed::from_raw(1 << 52);
        for mood in [-ONE, 0, ONE] {
            for hope in [-400_000, 400_000] {
                for (profit, trend) in [(big, Fixed::from_raw(1)), (-big, big), (big, -big)] {
                    let m = MarketMood {
                        mood,
                        fright: ONE,
                        ..Default::default()
                    };
                    let x = Inputs {
                        hope,
                        cost: 200_000,
                        profit,
                        trend,
                        world: -mood,
                    };
                    let n = frighten(&r, step(&r, m, &x), 100 * ONE, ONE / 100);
                    assert!((-ONE..=ONE).contains(&n.mood) && (0..=ONE).contains(&n.fright));
                    let p = point(&n, 100 * ONE);
                    assert!((-100..=100).contains(&p.mood) && p.price == 10_000);
                }
            }
        }
    }

    #[test]
    fn the_chart_keeps_ten_years_by_month_and_the_decembers_before() {
        let mut s = MoodChart::default();
        let at = |y: i32, m: u8| MoodPoint {
            price: (y - 1925) as u16 * 12 + u16::from(m),
            ..Default::default()
        };
        // From February, as a game of 1925 does.
        for k in 1..(101 * 12) {
            let (y, m) = (1925 + k / 12, (k % 12 + 1) as u8);
            s.push(y, m, at(y, m));
        }
        assert_eq!(s.months.len(), MONTHS);
        let all = s.points();
        assert!(all.iter().all(|&(y, m, p)| p == at(y, m)), "{all:?}");
        assert_eq!((all[0].0, all[0].1), (1925, 12));
        assert_eq!(all.len(), MONTHS + 91);
        assert!(all.windows(2).all(|w| (w[0].0, w[0].1) < (w[1].0, w[1].1)));
        assert!(MoodChart::default().points().is_empty());
    }
}
