//! C3, the confidence (`econ::confidence`, switch `confidence`), with the last monthly reading
//! of its series (C1, `econ::confidence_series`), read for the money tab.

use bf_sim::econ::confidence::ConfidenceRule;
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
    pub reading: Option<ReadingView>,
    /// `Switches::confidence_deadband`: the band, per mille; a loss up to it is the cycle's
    /// noise and only the excess counts. `None` off.
    pub deadband: Option<i32>,
    /// `Switches::contagion_pull`: the contagion pulls toward the others' lower level instead of
    /// adding their level each month.
    pub pull: bool,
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
    rule?;
    let c = world.confidence.markets.get(ci)?;
    let e = &c.effects;
    let reading = world
        .confidence_series
        .months
        .iter()
        .filter(|m| usize::from(m.market) == ci)
        .max_by_key(|m| (m.year, m.month))
        .map(|m| {
            let r = &m.reading;
            ReadingView {
                year: m.year,
                month: m.month,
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
        });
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
        reading,
        deadband: None,
        pull: false,
    })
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
            deadband,
            pull: false,
        }
    }

    /// The band takes its width off a loss, nothing off a gain, and a loss inside it is zero.
    #[test]
    fn the_band_counts_only_the_excess() {
        assert_eq!(view([80, 30, -20], Some(50)).counted(), Some([30, 0, -20]));
        assert_eq!(view([50, 51, 0], Some(50)).counted(), Some([0, 1, 0]));
        assert_eq!(view([80, 30, -20], None).counted(), None);
    }
}
