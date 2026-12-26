//! The mood of the share market (`econ::mood`, switch `market_mood`) with its chart, read for the
//! money tab: the player's country and the largest economies, to compare.

use bf_sim::econ::mood::MoodCause;
use bf_sim::econ::shares::ShareRule;
use bf_sim::game::GameWorld;

/// Countries offered to compare, the largest economies first.
const OTHERS: usize = 12;
/// The rise from the bottom, per cent, that ends a fall.
const RECOVERY: i64 = 20;

/// A point of the chart: a month, or a December before the last ten years.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoodAt {
    /// Months since the year zero.
    pub at: i32,
    /// −100 (all afraid) to 100 (all hopeful).
    pub mood: i32,
    /// The price of the shares over their value, per cent.
    pub price: u16,
    pub cause: MoodCause,
}

impl MoodAt {
    pub fn date(&self) -> (i32, u8) {
        (self.at.div_euclid(12), (self.at.rem_euclid(12) + 1) as u8)
    }
}

/// Months the news of a crash stays in the overview.
const NEWS_MONTHS: i32 = 12;

/// One country's chart, the oldest point first and never empty.
#[derive(Clone, Debug, PartialEq)]
pub struct MoodSeries {
    pub tag: String,
    pub points: Vec<MoodAt>,
    /// The months in which the price over the value completed a fall of [`MoodView::crash`].
    pub crises: Vec<i32>,
}

impl MoodSeries {
    pub fn last(&self) -> MoodAt {
        self.points[self.points.len() - 1]
    }

    /// The point closest to the month `at`.
    pub fn nearest(&self, at: i32) -> MoodAt {
        let i = self.points.partition_point(|p| p.at < at);
        let after = self.points.get(i);
        let before = i.checked_sub(1).map(|i| &self.points[i]);
        match (before, after) {
            (Some(b), Some(a)) if at - b.at <= a.at - at => *b,
            (_, Some(a)) => *a,
            _ => self.last(),
        }
    }

    /// Whether the chart's first crash completed in the last [`NEWS_MONTHS`]. A later crash is not
    /// the first, so its news comes once a campaign (the chart is saved with the world; ten years
    /// on it keeps only the Decembers, and a crash that recovered between two of them is lost).
    fn first_crash_is_news(&self) -> bool {
        self.crises
            .first()
            .is_some_and(|at| self.last().at - at < NEWS_MONTHS)
    }

    /// The first month kept one by one; the points before it are one a year.
    pub fn monthly_from(&self) -> i32 {
        let n = self.points.len();
        let mut i = n - 1;
        while i > 0 && self.points[i].at - self.points[i - 1].at == 1 {
            i -= 1;
        }
        self.points[i].at
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MoodView {
    /// The fall from the top that is marked, per cent.
    pub crash: i64,
    pub home: MoodSeries,
    pub others: Vec<MoodSeries>,
    /// The country of the largest exchange (the largest economy) in the year of its first crash:
    /// the overview tells of the crowd before a building. News only; nothing in the simulation
    /// knows of it.
    pub crowd: Option<String>,
}

/// The months in which the price completed a fall of `crash` per cent from its last top, one for
/// each fall: the price must rise by [`RECOVERY`] from the bottom before another counts.
/// `econ::shares::step` measures the price itself and starts again at each `crash`; the chart
/// keeps only the price over the value, so a long fall is one mark here and may be two there.
fn crises(points: &[MoodAt], crash: i64) -> Vec<i32> {
    let mut top = 0i64;
    // The lowest price of the fall under way, once it is marked.
    let mut bottom: Option<i64> = None;
    let mut out = Vec::new();
    for p in points {
        let price = i64::from(p.price);
        if let Some(low) = bottom {
            if price * 100 < low * (100 + RECOVERY) {
                bottom = Some(low.min(price));
                continue;
            }
            (bottom, top) = (None, price);
        }
        top = top.max(price);
        if price * 100 <= top * (100 - crash) {
            out.push(p.at);
            bottom = Some(price);
        }
    }
    out
}

fn series(world: &GameWorld, ci: usize, crash: i64) -> Option<MoodSeries> {
    let tag = world.countries.iter().nth(ci)?.1.tag.clone();
    let points: Vec<MoodAt> = world
        .mood
        .of(ci)?
        .chart
        .points()
        .into_iter()
        .map(|(year, month, p)| MoodAt {
            at: year * 12 + i32::from(month) - 1,
            mood: i32::from(p.mood),
            price: p.price,
            cause: p.cause,
        })
        .collect();
    (!points.is_empty()).then(|| MoodSeries {
        tag,
        crises: crises(&points, crash),
        points,
    })
}

/// The view of country `ci`; `None` with the switch off, or before the first month closes.
pub fn read(world: &GameWorld, ci: usize, rule: Option<&ShareRule>) -> Option<MoodView> {
    let crash = rule?.crash / 10;
    let home = series(world, ci, crash)?;
    let mut order: Vec<usize> = (0..world.countries.len().min(world.econ.markets.len())).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(world.econ.markets[i].gdp_last_year));
    let crowd = order
        .first()
        .and_then(|&i| series(world, i, crash))
        .filter(MoodSeries::first_crash_is_news)
        .map(|s| s.tag);
    order.retain(|&i| i != ci);
    let others = order
        .into_iter()
        .filter_map(|i| series(world, i, crash))
        .take(OTHERS)
        .collect();
    Some(MoodView {
        crash,
        home,
        others,
        crowd,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(months: &[(i32, u16)]) -> Vec<MoodAt> {
        months
            .iter()
            .map(|&(at, price)| MoodAt {
                at,
                mood: 0,
                price,
                cause: MoodCause::News,
            })
            .collect()
    }

    #[test]
    fn a_crisis_is_marked_once_when_the_fall_completes() {
        // The fall completes in month 3 and goes on until month 5.
        let p = at(&[(0, 100), (1, 200), (2, 121), (3, 120), (4, 90), (5, 50)]);
        assert_eq!(crises(&p, 40), [3]);
        // A small rise does not end it; one of a fifth does, and the next fall is another.
        let p = at(&[(0, 200), (1, 100), (2, 110), (3, 50), (4, 90), (5, 54)]);
        assert_eq!(crises(&p, 40), [1, 5]);
    }

    #[test]
    fn the_first_crash_is_news_for_a_year() {
        let news = |months: &[(i32, u16)]| {
            let points = at(months);
            MoodSeries {
                tag: "USA".into(),
                crises: crises(&points, 40),
                points,
            }
            .first_crash_is_news()
        };
        assert!(!news(&[(0, 200), (1, 121)]));
        assert!(news(&[(0, 200), (1, 120)]));
        assert!(news(&[(0, 200), (1, 120), (12, 130)]));
        assert!(!news(&[(0, 200), (1, 120), (13, 130)]));
        // The second crash is no news.
        assert!(!news(&[(0, 200), (1, 100), (20, 200), (21, 100)]));
    }

    #[test]
    fn the_nearest_point_and_the_start_of_the_months() {
        let s = MoodSeries {
            tag: "USA".into(),
            points: at(&[(11, 1), (23, 2), (24, 3), (25, 4)]),
            crises: Vec::new(),
        };
        assert_eq!(s.nearest(-5).at, 11);
        assert_eq!(s.nearest(16).at, 11);
        assert_eq!(s.nearest(19).at, 23);
        assert_eq!(s.nearest(99).at, 25);
        assert_eq!(s.monthly_from(), 23);
        assert_eq!(s.points[0].date(), (0, 12));
    }
}
