//! C3, the confidence (`econ::confidence`, switch `confidence`), with the last monthly reading
//! of its series (C1, `econ::confidence_series`), read for the money tab.

use bf_sim::econ::confidence::{ConfidenceRule, ContagionSource};
use bf_sim::econ::confidence_series::{ConfidenceSeries, Reading};
use bf_sim::game::GameWorld;
use laplace_schelling::Fixed;

fn f(x: Fixed) -> f64 {
    x.to_f64_lossy()
}

/// The last monthly reading of the series (C1) the confidence reads.
#[derive(Clone, Debug, PartialEq)]
pub struct ReadingView {
    pub year: i32,
    pub month: u8,
    pub profit: f64,
    pub losing_levels: i64,
    pub credit: f64,
    pub pool: f64,
    /// Percent a year.
    pub bond_rate: f64,
    pub policy_rate: f64,
    /// 0–1.
    pub utilization: f64,
    pub price_level: f64,
    /// 0–1.
    pub unemployment: f64,
    pub reserves: f64,
}

/// One country's confidence.
#[derive(Clone, Debug, PartialEq)]
pub struct ConfidenceView {
    /// −1000 (panic) to +1000 (euphoria): investors, banks, households.
    pub levels: [i32; 3],
    /// Per mille of the levels whose profit does not pay their interest.
    pub fragility: i32,
    /// The two-year trends the month's signals are measured against.
    pub trend_profit: Option<f64>,
    pub trend_idle: Option<f64>,
    pub last_crisis: i32,
    pub run: bool,
    pub insured: bool,
    pub lender: bool,
    /// The month's losses (per mille, a gain negative), by the same three, and the contagion.
    pub loss: [i32; 3],
    pub contagion: i32,
    /// The effects in force: points of hurdle (a fraction), the banks' lending and the savings
    /// that buy bonds at home and abroad (multipliers), the precautionary saving (a fraction of
    /// income) and the deposits lost each week of a run (a fraction).
    pub hurdle: f64,
    pub lending: f64,
    pub home_absorb: f64,
    pub foreign_absorb: f64,
    pub precaution: f64,
    pub deposit_loss: f64,
    /// The last monthly reading.
    pub reading: Option<ReadingView>,
    /// The readings kept, up to two years of months, the last one included.
    pub months: Vec<ReadingView>,
    /// The closed years, each with the reading of the January that closed it.
    pub years: Vec<ReadingView>,
    /// The level (`ConfidenceRule::run_at`) at and below which the banks fail and, for the
    /// households, a run opens: the panic.
    pub panic_at: i32,
    /// `Switches::confidence_deadband`: the band, per mille; a loss up to it is the cycle's
    /// noise and only the excess counts. `None` off.
    pub deadband: Option<i32>,
    /// `Switches::contagion_pull`: the contagion pulls toward the others' lower level instead of
    /// adding their level each month.
    pub pull: bool,
    /// Whose panic the next month takes from the investors, with the levels as they stand
    /// ([`contagion_sources`]).
    pub sources: Vec<PanicSource>,
}

/// One source of the contagion.
#[derive(Clone, Debug, PartialEq)]
pub struct PanicSource {
    /// The country's tag; `None` for the world's mean.
    pub tag: Option<String>,
    /// It owes the player's country; otherwise it is owed.
    pub debtor: bool,
    /// Points it takes, negative.
    pub points: f64,
}

/// The sources of the contagion of country `ci` that take a tenth of a point or more, the
/// heaviest first. Apart from [`read`] because it needs the rule switch `contagion_pull`.
pub fn contagion_sources(
    world: &GameWorld,
    ci: usize,
    rule: &ConfidenceRule,
    pull: bool,
) -> Vec<PanicSource> {
    use bf_sim::econ::confidence::{contagion_from, links};
    let gdp: Vec<Fixed> = world.econ.markets.iter().map(|m| m.gdp_last_year).collect();
    let links = links(&world.econ, &world.capital);
    let tag = |k: usize| world.countries.iter().nth(k).map(|(_, c)| c.tag.clone());
    let from = contagion_from(rule, &world.confidence.markets, &gdp, &links, ci, pull);
    let mut out: Vec<PanicSource> = from
        .into_iter()
        .filter(|&(_, taken)| taken <= -100)
        .map(|(source, taken)| PanicSource {
            tag: match source {
                ContagionSource::Creditor(k) | ContagionSource::Debtor(k) => tag(k),
                ContagionSource::World => None,
            },
            debtor: matches!(source, ContagionSource::Debtor(_)),
            points: taken as f64 / 1000.0,
        })
        .collect();
    out.sort_by(|a, b| a.points.total_cmp(&b.points));
    out
}

impl ConfidenceView {
    /// The part of each month's loss the confidence counted (`econ::confidence::walk`): with
    /// the band, the excess over it; a gain as it is.
    pub fn counted(&self) -> Option<[i32; 3]> {
        let band = self.deadband?.max(0);
        Some(self.loss.map(|l| if l > 0 { (l - band).max(0) } else { l }))
    }
}

/// The view of country `ci`; `None` with the switch off (no rule or an empty state).
pub fn read(world: &GameWorld, ci: usize, rule: Option<&ConfidenceRule>) -> Option<ConfidenceView> {
    let rule = rule?;
    let c = world.confidence.markets.get(ci)?;
    let e = &c.effects;
    let (months, years) = kept(&world.confidence_series, ci);
    Some(ConfidenceView {
        levels: [c.investor, c.bank, c.household],
        fragility: c.fragility,
        trend_profit: c.trend_profit.map(f),
        trend_idle: c.trend_idle.map(f),
        last_crisis: c.last_crisis,
        run: c.run,
        insured: c.insured,
        lender: c.lender,
        loss: c.loss,
        contagion: c.contagion,
        hurdle: f(e.hurdle),
        lending: f(e.lending),
        home_absorb: f(e.home_absorb),
        foreign_absorb: f(e.foreign_absorb),
        precaution: f(e.precaution),
        deposit_loss: f(e.deposit_loss),
        reading: months.last().cloned(),
        months,
        years,
        panic_at: rule.run_at,
        deadband: None,
        pull: false,
        sources: Vec::new(),
    })
}

/// The months and the closed years the series keeps of market `ci`, each in order.
fn kept(series: &ConfidenceSeries, ci: usize) -> (Vec<ReadingView>, Vec<ReadingView>) {
    let mut months: Vec<ReadingView> = series
        .months
        .iter()
        .filter(|m| usize::from(m.market) == ci)
        .map(|m| reading_view(m.year, m.month, &m.reading))
        .collect();
    months.sort_by_key(|m| (m.year, m.month));
    let mut years: Vec<ReadingView> = series
        .years
        .iter()
        .filter(|y| usize::from(y.market) == ci)
        .map(|y| reading_view(y.year, 12, &y.reading))
        .collect();
    years.sort_by_key(|y| y.year);
    (months, years)
}

fn reading_view(year: i32, month: u8, r: &Reading) -> ReadingView {
    ReadingView {
        year,
        month,
        profit: f(r.profit),
        losing_levels: r.losing_levels,
        credit: f(r.credit),
        pool: f(r.pool),
        bond_rate: f(r.bond_rate),
        policy_rate: f(r.policy_rate),
        utilization: f(r.utilization),
        price_level: f(r.price_level),
        unemployment: f(r.unemployment),
        reserves: f(r.reserves),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(loss: [i32; 3], deadband: Option<i32>) -> ConfidenceView {
        ConfidenceView {
            levels: [0; 3],
            fragility: 0,
            trend_profit: None,
            trend_idle: None,
            last_crisis: 0,
            run: false,
            insured: false,
            lender: false,
            loss,
            contagion: 0,
            hurdle: 0.0,
            lending: 1.0,
            home_absorb: 1.0,
            foreign_absorb: 1.0,
            precaution: 0.0,
            deposit_loss: 0.0,
            reading: None,
            months: Vec::new(),
            years: Vec::new(),
            panic_at: -600,
            deadband,
            pull: false,
            sources: Vec::new(),
        }
    }

    /// The band takes its width off a loss, nothing off a gain, and a loss inside it is zero.
    #[test]
    fn the_band_counts_only_the_excess() {
        assert_eq!(view([80, 30, -20], Some(50)).counted(), Some([30, 0, -20]));
        assert_eq!(view([50, 51, 0], Some(50)).counted(), Some([0, 1, 0]));
        assert_eq!(view([80, 30, -20], None).counted(), None);
    }

    /// The months and the years of one market only, in order, whatever the series' order.
    #[test]
    fn the_readings_kept_are_the_markets_own_in_order() {
        use bf_sim::econ::confidence_series::{ConfidenceMonth, ConfidenceYear};
        let mut series = ConfidenceSeries::default();
        for (year, month, market) in [(1926, 1, 0), (1925, 12, 1), (1925, 12, 0), (1925, 11, 0)] {
            series.months.push(ConfidenceMonth {
                year,
                month,
                market,
                ..Default::default()
            });
        }
        for (year, market) in [(1926, 0), (1925, 0), (1925, 1)] {
            series.years.push(ConfidenceYear {
                year,
                market,
                ..Default::default()
            });
        }
        let (months, years) = kept(&series, 0);
        let at: Vec<_> = months.iter().map(|m| (m.year, m.month)).collect();
        assert_eq!(at, [(1925, 11), (1925, 12), (1926, 1)]);
        let at: Vec<_> = years.iter().map(|y| y.year).collect();
        assert_eq!(at, [1925, 1926]);
        assert!(kept(&series, 2).0.is_empty());
    }
}
