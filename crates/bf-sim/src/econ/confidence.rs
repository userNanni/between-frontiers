//! Confidence: the market's fear (`Switches::confidence`; fatia C3 of
//! `docs/history-rails.pt-BR.md`, `docs/confidence.pt-BR.md`). Three confidences per market,
//! in thousandths from −1000 (panic) to +1000 (euphoria): the investors', the banks' and the
//! households'. Once a month, before the investment:
//!
//! - **signals**: the plants' profit against its two-year trend (investors), the private debt
//!   written off when its levels closed (banks) and unemployment against its trend
//!   (households);
//! - **fragility**: the share of the levels whose profit does not pay their part of the private
//!   debt's interest (Minsky's hedge to Ponzi; zero without `private_debt`);
//! - **calm**: in a month without a loss, a confidence walks 1/36 of the way to a ceiling that grows with the
//!   years since the last crisis (the memory);
//! - **loss**: with a loss, it falls at once by `λ × loss × (1 + fragility)`; a loss above
//!   `panic_loss × (1 − fragility)` drops it to `−λ × fragility` (the panic);
//! - **recovery**: below zero, it climbs back 1/60 of the range in a month without a loss;
//! - **bank run**: households below `run_at`, without deposit insurance nor a lender of last
//!   resort, run on the banks until they come back above `run_ends`; the first run that ends
//!   makes the central bank a lender of last resort (the lesson, measured, not dated);
//! - **contagion**: a creditor's panic pulls its debtors (the debts between states and the
//!   private claims), a debtor's its creditors at half the weight, and the world's mean pulls
//!   everyone a little (the narrative), all from last month's values. Each month the contagion
//!   adds the others' level; with `Switches::contagion_pull` it pulls a market toward the lower
//!   level instead, so a world all in panic recovers in the calm and −1000 is no longer a trap
//!   (`docs/confidence.pt-BR.md`, "O contágio que prende em −1000").
//! - **dead band**: with `Switches::confidence_deadband`, a month's loss up to `deadband` is the
//!   cycle's noise and counts as calm, and above it only the excess counts
//!   (`docs/confidence.pt-BR.md`, "A faixa morta").
//!
//! The effects ([`Effects`]) are multipliers on the economy's rules, neutral at zero confidence:
//! the hurdle of a new work, the banks' lending to the investment fund, the households' savings
//! that buy bonds, the savings lent abroad, the households' precautionary saving and, in a run,
//! the deposits that vanish with the banks. Integers and fixed point, no draw.

use laplace_schelling::Fixed;
use laplace_schelling::hash::{HashState, StateHasher};
use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use super::mood::{self, MarketMood, MoodPoint};
use super::shares::SharesState;
use super::state::{Economy, Market};
use crate::game::GameWorld;

/// `data/economy/confidence.ron`. DESIGN VALUES except `loss_aversion` (Tversky and Kahneman,
/// 1992), to calibrate against the targets of `docs/confidence.pt-BR.md`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfidenceRule {
    /// Months to fill the way to the ceiling in calm.
    pub rise_months: i32,
    /// Months to climb back from −1000 to zero.
    pub recover_months: i32,
    /// λ, per mille.
    pub loss_aversion: i32,
    /// A month's loss above this (per mille, times `1 − fragility`) panics.
    pub panic_loss: i32,
    /// A month's fall of the investors' confidence above this is a crisis for the memory.
    pub crisis_drop: i32,
    /// Years after a crisis for the ceiling to reach half the range.
    pub memory_half_years: i32,
    /// The last crisis before the start (the slump of 1920–21).
    pub last_crisis: i32,
    /// Months of the signals' trend (an exponential mean).
    pub trend_months: i64,
    /// A private default of 1 per mille of the stock is this loss for the banks, per mille
    /// (the banks' leverage).
    pub bank_leverage: i32,
    /// A point of unemployment above its trend is this loss for the households, per mille.
    pub idle_weight: i32,
    /// Points of hurdle at −1000 and at +1000 (tenths of a point).
    pub fear_hurdle: i64,
    pub euphoria_hurdle: i64,
    /// Precautionary saving at −1000, per mille of income.
    pub precaution: i64,
    /// The savings lent abroad at +1000, per mille of the rule's.
    pub foreign_max: i64,
    /// Households' confidence that opens and closes a run.
    pub run_at: i32,
    pub run_ends: i32,
    /// Idle deposits lost each week of a run, per hundred thousand.
    pub run_loss: i64,
    /// Contagion weights, per mille: through the debts and through the world's mean.
    pub contagion_debt: i64,
    pub contagion_narrative: i64,
    /// With `Switches::confidence_deadband`: a month's loss up to this, per mille, takes nothing
    /// away.
    pub deadband: i32,
}

/// What the confidence does to the economy's rules this month: copied to each market
/// (`Market::confidence`), neutral at zero confidence.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Effects {
    /// Added to the hurdle of a new work (`monthly::hurdle`), a fraction.
    pub hurdle: Fixed,
    /// Times the banks' lending to the fund (`money::BANK_LENDING`): 0 to 2.
    pub lending: Fixed,
    /// Times the households' savings that buy bonds (`money::HOME_ABSORB`): 0 in a run.
    pub home_absorb: Fixed,
    /// Times the savings lent abroad (`money::FOREIGN_ABSORB`).
    pub foreign_absorb: Fixed,
    /// Added to every profession's saving rate (`SAVE_RATE`), a fraction.
    pub precaution: Fixed,
    /// Share of the idle savings lost each week with the banks that fail, a fraction.
    pub deposit_loss: Fixed,
}

impl Effects {
    pub const NEUTRAL: Self = Self {
        hurdle: Fixed::ZERO,
        lending: Fixed::ONE,
        home_absorb: Fixed::ONE,
        foreign_absorb: Fixed::ONE,
        precaution: Fixed::ZERO,
        deposit_loss: Fixed::ZERO,
    };

    /// Share of the fund's free money the investors put into new works
    /// (`Switches::fear_keeps_money`): all of it without fear, nothing at −1000. The same line as
    /// the savings lent abroad (`foreign_absorb`), without the euphoria's extra: the fund has no
    /// more than its money.
    pub fn fund_open(&self) -> Fixed {
        self.foreign_absorb.clamp(Fixed::ZERO, Fixed::ONE)
    }
}

/// A market's money for new works, `free`, less what the investors' fear holds in the fund
/// (`Switches::fear_keeps_money`; [`Effects::fund_open`]). What the fund already owes (`free`
/// below zero) stays owed.
pub fn open_to_works(confidence: Option<&Effects>, free: Fixed) -> Fixed {
    match confidence {
        Some(e) if free > Fixed::ZERO => free * e.fund_open(),
        _ => free,
    }
}

/// One market's confidence.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarketConfidence {
    pub investor: i32,
    pub bank: i32,
    pub household: i32,
    /// Per mille of the levels.
    pub fragility: i32,
    /// Trends of the plants' profit and of unemployment (`None` before the first month).
    pub trend_profit: Option<Fixed>,
    pub trend_idle: Option<Fixed>,
    /// Year of the last crisis.
    pub last_crisis: i32,
    pub run: bool,
    /// The country insures deposits; its central bank lends as a last resort.
    pub insured: bool,
    pub lender: bool,
    /// Private debt written off since the last month (`monthly::Investment`).
    pub defaulted: Fixed,
    /// The month's terms: the losses (per mille, a gain negative) and the contagion.
    pub loss: [i32; 3],
    pub contagion: i32,
    pub effects: Effects,
}

/// Every market's confidence; empty while the switch is off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfidenceState {
    pub markets: Vec<MarketConfidence>,
}

impl ConfidenceState {
    pub fn is_empty(&self) -> bool {
        self.markets.is_empty()
    }

    /// Copies the effects to the markets (after loading a world).
    pub fn sync(&self, markets: &mut [Market]) {
        for (m, c) in markets.iter_mut().zip(&self.markets) {
            m.confidence = Some(c.effects);
        }
    }

    /// Private debt of market `mi` written off by the investment's closures.
    pub fn defaulted(&mut self, mi: usize, amount: Fixed) {
        if let Some(c) = self.markets.get_mut(mi) {
            c.defaulted += amount;
        }
    }
}

impl HashState for ConfidenceState {
    fn hash_state(&self, h: &mut StateHasher) {
        h.write_len(self.markets.len());
        let opt = |h: &mut StateHasher, v: Option<Fixed>| match v {
            Some(v) => {
                h.write_u8(1);
                v.hash_state(h);
            }
            None => h.write_u8(0),
        };
        for c in &self.markets {
            for v in [c.investor, c.bank, c.household, c.fragility, c.last_crisis] {
                h.write_i64(i64::from(v));
            }
            opt(h, c.trend_profit);
            opt(h, c.trend_idle);
            h.write_u8(u8::from(c.run) | u8::from(c.insured) << 1 | u8::from(c.lender) << 2);
            c.defaulted.hash_state(h);
            let e = &c.effects;
            for v in [
                e.hurdle,
                e.lending,
                e.home_absorb,
                e.foreign_absorb,
                e.precaution,
                e.deposit_loss,
            ] {
                v.hash_state(h);
            }
        }
    }
}

/// What a market measured this month.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Inputs {
    /// The plants' profit in their last week.
    pub profit: Fixed,
    /// The idle share of the workforce, 0–1.
    pub idle: Fixed,
    /// Private debt stock, and the share of the levels that do not pay its interest (per mille).
    pub stock: Fixed,
    pub fragility: i32,
    /// GDP, for the world's mean.
    pub gdp: Fixed,
    /// The month's losses in the share market (`econ::shares`); none while its switch is off.
    pub shares: super::shares::Losses,
}

/// Debt links: `debtors[c]` are `(b, share)`, the share of b's debts owed to c, per mille.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Links {
    pub creditors_of: Vec<Vec<(usize, i64)>>,
}

/// The loss of a month against a trend, per mille of the trend (a gain negative).
fn loss_against(trend: Fixed, now: Fixed) -> i32 {
    let base = trend.abs().max(Fixed::from_raw(1));
    ((trend - now).raw().saturating_mul(1000) / base.raw()).clamp(-1000, 1000) as i32
}

fn ceiling(rule: &ConfidenceRule, year: i32, last: i32) -> i32 {
    let y = (year - last).max(0);
    1000 * y / (y + rule.memory_half_years.max(1))
}

/// One confidence's month. `band` (per mille, `Switches::confidence_deadband`, zero off): a
/// loss up to it is the cycle's noise and counts as calm; above it only the excess counts, so
/// the fall grows from nothing at the band's edge.
fn walk(rule: &ConfidenceRule, c: i32, loss: i32, fragility: i32, ceiling: i32, band: i32) -> i32 {
    let loss = if loss > 0 {
        (loss - band.max(0)).max(0)
    } else {
        loss
    };
    if loss > 0 {
        let step = i64::from(loss) * i64::from(rule.loss_aversion) / 1000
            * i64::from(1000 + fragility)
            / 1000;
        let mut next = (i64::from(c) - step).max(-1000) as i32;
        if loss > rule.panic_loss * (1000 - fragility) / 1000 {
            next = next.min(-rule.loss_aversion * fragility / 1000);
        }
        next.max(-1000)
    } else {
        // Nothing lost: the calm.
        if c < 0 {
            (c + 1000 / rule.recover_months.max(1)).min(0)
        } else if c < ceiling {
            c + ((ceiling - c) / rule.rise_months.max(1)).max(1)
        } else {
            c
        }
    }
}

fn trend(rule: &ConfidenceRule, t: Option<Fixed>, now: Fixed) -> Fixed {
    match t {
        Some(t) => t + (now - t) / rule.trend_months.max(1),
        None => now,
    }
}

/// The effects of one market's confidence.
pub fn effects(rule: &ConfidenceRule, c: &MarketConfidence) -> Effects {
    let per = |v: i32| Fixed::from_raw(i64::from(v));
    let tenths = |t: i64| Fixed::from_raw(t); // a tenth of a point is a thousandth
    let hurdle = if c.investor < 0 {
        tenths(rule.fear_hurdle) * per(-c.investor)
    } else {
        -(tenths(rule.euphoria_hurdle) * per(c.investor))
    };
    let foreign = if c.investor < 0 {
        Fixed::ONE + per(c.investor)
    } else {
        Fixed::ONE + Fixed::from_raw(rule.foreign_max - 1000) * per(c.investor)
    };
    Effects {
        hurdle,
        lending: if c.run {
            Fixed::ZERO
        } else {
            Fixed::ONE + per(c.bank)
        },
        home_absorb: if c.run { Fixed::ZERO } else { Fixed::ONE },
        foreign_absorb: foreign,
        precaution: Fixed::from_raw(rule.precaution) * per((-c.household).max(0)),
        deposit_loss: if c.run {
            Fixed::from_ratio(rule.run_loss, 100_000)
        } else {
            Fixed::ZERO
        },
    }
}

/// One month of every market: `prev` as last month left it, `inputs` measured now.
pub fn step(
    rule: &ConfidenceRule,
    prev: &[MarketConfidence],
    inputs: &[Inputs],
    links: &Links,
    year: i32,
) -> Vec<MarketConfidence> {
    step_with(rule, prev, inputs, links, year, Options::default())
}

/// The confidence's rule switches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// `Switches::contagion_pull`: the contagion pulls each market toward the lower confidence of
    /// its creditors, its debtors and the world's mean, by the same weights, instead of adding
    /// their level every month.
    pub pull: bool,
    /// `Switches::confidence_deadband`: a loss up to `ConfidenceRule::deadband` does not take
    /// confidence away, and only the excess above it does.
    pub deadband: bool,
}

/// [`step`], with the rule switches of `opts`.
pub fn step_with(
    rule: &ConfidenceRule,
    prev: &[MarketConfidence],
    inputs: &[Inputs],
    links: &Links,
    year: i32,
    opts: Options,
) -> Vec<MarketConfidence> {
    let pull = opts.pull;
    let band = if opts.deadband { rule.deadband } else { 0 };
    let n = inputs.len();
    let fresh = MarketConfidence {
        last_crisis: rule.last_crisis,
        ..Default::default()
    };
    // Last month's investors, for the contagion; the world's mean weighted by GDP.
    let before: Vec<i32> = (0..n)
        .map(|i| prev.get(i).map_or(0, |c| c.investor))
        .collect();
    let gdp: i128 = inputs.iter().map(|x| i128::from(x.gdp.raw().max(0))).sum();
    let mean = if gdp > 0 {
        (inputs
            .iter()
            .zip(&before)
            .map(|(x, &c)| i128::from(x.gdp.raw().max(0)) * i128::from(c))
            .sum::<i128>()
            / gdp) as i32
    } else {
        0
    };
    let mut debtors_of: Vec<Vec<(usize, i64)>> = vec![Vec::new(); n];
    for (b, cs) in links.creditors_of.iter().enumerate() {
        for &(c, share) in cs {
            if c < n {
                debtors_of[c].push((b, share));
            }
        }
    }
    (0..n)
        .map(|i| {
            let mut c = prev.get(i).cloned().unwrap_or_else(|| fresh.clone());
            let x = &inputs[i];
            let profit_loss = c.trend_profit.map_or(0, |t| loss_against(t, x.profit));
            let idle_loss = c.trend_idle.map_or(0, |t| {
                ((x.idle - t).raw() * i64::from(rule.idle_weight) / 10).clamp(-1000, 1000) as i32
            });
            let default_loss = if x.stock > Fixed::ZERO {
                (c.defaulted
                    .raw()
                    .saturating_mul(i64::from(rule.bank_leverage))
                    / x.stock.raw().max(1))
                .clamp(0, 1000) as i32
            } else {
                0
            };
            // The banks lose with their debtors; the households, with the banks.
            let bank_loss = (default_loss + profit_loss.max(0) / 2).min(1000);
            // A fall of the shares adds to the month's own losses; a gain elsewhere does not
            // hide it.
            let with_shares = |own: i32, shares: i32| {
                if shares > 0 {
                    (own.max(0) + shares).min(1000)
                } else {
                    own
                }
            };
            let profit_loss = with_shares(profit_loss, x.shares.investor);
            let bank_loss = with_shares(bank_loss, x.shares.bank);
            // Banks in panic fail, and the households see it.
            let bank_failing = if c.bank <= rule.run_at { 200 } else { 0 };
            let household_loss = (idle_loss + bank_failing).clamp(-1000, 1000);
            let household_loss = with_shares(household_loss, x.shares.household);
            c.fragility = x.fragility;
            let top = ceiling(rule, year, c.last_crisis);
            let investor = walk(rule, c.investor, profit_loss, c.fragility, top, band);
            // Contagion from last month: a creditor's panic calls the credit, a debtor's panic
            // is the creditors' loss at half the weight, and the world's mean. Each other's level
            // in panic; with `pull`, only how far it lies below this market's.
            let gap = |other: i32| {
                let other = i64::from(other.min(0));
                if pull {
                    (other - i64::from(investor)).min(0)
                } else {
                    other
                }
            };
            let from_creditors: i64 = links.creditors_of.get(i).map_or(0, |cs| {
                cs.iter()
                    .map(|&(k, s)| s * gap(before.get(k).copied().unwrap_or(0)))
                    .sum::<i64>()
                    / 1000
            });
            let from_debtors: i64 = debtors_of[i]
                .iter()
                .map(|&(k, s)| s * gap(before[k]))
                .sum::<i64>()
                / 2000;
            let contagion = ((from_creditors + from_debtors) * rule.contagion_debt / 1000
                + gap(mean) * rule.contagion_narrative / 1000)
                .clamp(-1000, 0) as i32;
            let investor = (investor + contagion).max(-1000);
            if c.investor - investor > rule.crisis_drop || x.shares.crash {
                c.last_crisis = year;
            }
            c.investor = investor;
            c.bank = walk(rule, c.bank, bank_loss, c.fragility, top, band);
            c.household = walk(rule, c.household, household_loss, 0, top, band);
            // The run, and the lesson when it ends.
            if c.run {
                if c.household > rule.run_ends || c.insured || c.lender {
                    c.run = false;
                    c.lender = true;
                }
            } else if c.household < rule.run_at && !c.insured && !c.lender {
                c.run = true;
            }
            // The trend starts at the first month with a profit: the first month of the game runs
            // before any week, and a trend born at zero would read every profit after it as a gain
            // for years (`docs/confidence.pt-BR.md`, "Por que 1929 não chega à confiança").
            c.trend_profit = if c.trend_profit.is_none() && x.profit == Fixed::ZERO {
                None
            } else {
                Some(trend(rule, c.trend_profit, x.profit))
            };
            c.trend_idle = Some(trend(rule, c.trend_idle, x.idle));
            c.loss = [profit_loss, bank_loss, household_loss];
            c.contagion = contagion;
            c.defaulted = Fixed::ZERO;
            c.effects = effects(rule, &c);
            c
        })
        .collect()
}

/// The month's measures of every market.
pub fn inputs(world: &GameWorld) -> Vec<Inputs> {
    let econ = &world.econ;
    let n = econ.markets.len();
    let mut out = vec![Inputs::default(); n];
    let mut levels = vec![0i64; n];
    for r in &econ.regions {
        let mi = usize::from(r.market);
        let Some(o) = out.get_mut(mi) else { continue };
        for p in &r.plants {
            o.profit += p.profit;
            levels[mi] += p.levels;
        }
    }
    let idle = super::gold::unemployment(&econ.regions, n);
    // The week's interest due on the private debt, per level.
    let due: Vec<Fixed> = (0..n)
        .map(|mi| {
            world
                .private_debt
                .paid
                .get(mi)
                .map_or(Fixed::ZERO, |&(i, _, a)| i + a)
        })
        .collect();
    let mut fragile = vec![0i64; n];
    for r in &econ.regions {
        let mi = usize::from(r.market);
        if mi >= n || due[mi] <= Fixed::ZERO || levels[mi] == 0 {
            continue;
        }
        for p in &r.plants {
            // The plant's part of the interest: its levels' share.
            if p.levels > 0
                && p.profit
                    < due[mi].mul_div(Fixed::from_int(p.levels), Fixed::from_int(levels[mi]))
            {
                fragile[mi] += p.levels;
            }
        }
    }
    for (mi, o) in out.iter_mut().enumerate() {
        o.idle = idle.get(mi).copied().unwrap_or(Fixed::ZERO);
        o.stock = world
            .private_debt
            .stock
            .get(mi)
            .copied()
            .unwrap_or(Fixed::ZERO);
        o.fragility = if levels[mi] > 0 {
            (fragile[mi] * 1000 / levels[mi]) as i32
        } else {
            0
        };
        o.gdp = econ.markets[mi].gdp_last_year;
    }
    out
}

/// The debt links: the debts between states (`treaty::Ledger`) and the private claims
/// (`econ::capital`), each borrower's debts shared among its creditors.
pub fn links(econ: &Economy, capital: &super::capital::CapitalState) -> Links {
    let n = econ.markets.len();
    let mut owed: Vec<Vec<(usize, i128)>> = vec![Vec::new(); n];
    let mut add = |b: usize, c: usize, v: Fixed| {
        if b < n && c < n && b != c && v > Fixed::ZERO {
            match owed[b].iter_mut().find(|(k, _)| *k == c) {
                Some(e) => e.1 += i128::from(v.raw()),
                None => owed[b].push((c, i128::from(v.raw()))),
            }
        }
    };
    for d in &econ.ledger.debts {
        add(usize::from(d.debtor), usize::from(d.creditor), d.principal);
    }
    let k = capital.n as usize;
    for lender in 0..k {
        for borrower in 0..k {
            let at = lender * k + borrower;
            let v = capital.long.get(at).copied().unwrap_or(Fixed::ZERO)
                + capital.short.get(at).copied().unwrap_or(Fixed::ZERO);
            add(borrower, lender, v);
        }
    }
    Links {
        creditors_of: owed
            .into_iter()
            .map(|mut cs| {
                cs.sort_by_key(|&(c, _)| c);
                let total: i128 = cs.iter().map(|&(_, v)| v).sum();
                cs.into_iter()
                    .map(|(c, v)| (c, (v * 1000 / total.max(1)) as i64))
                    .collect()
            })
            .collect(),
    }
}

/// Whose panic pulls a market's investors ([`contagion_from`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContagionSource {
    /// A market it owes to.
    Creditor(usize),
    /// A market that owes it.
    Debtor(usize),
    /// The world's mean.
    World,
}

/// What each source would take from the investors of market `i` with the levels as they stand,
/// in thousandths of a point: the terms of the contagion in [`step_with`], one by one and before
/// its rounding. The month reads its own market after the month's losses, so with
/// [`Options::pull`] the real pull can differ a little. For the screen.
pub fn contagion_from(
    rule: &ConfidenceRule,
    markets: &[MarketConfidence],
    gdp: &[Fixed],
    links: &Links,
    i: usize,
    pull: bool,
) -> Vec<(ContagionSource, i64)> {
    let level = |k: usize| markets.get(k).map_or(0, |c| i64::from(c.investor));
    let gap = |other: i64| {
        let other = other.min(0);
        if pull {
            (other - level(i)).min(0)
        } else {
            other
        }
    };
    let weight = |k: usize| i128::from(gdp[k].raw().max(0));
    let total: i128 = (0..gdp.len()).map(weight).sum();
    let mean = (0..gdp.len())
        .map(|k| weight(k) * i128::from(level(k)))
        .sum::<i128>()
        / total.max(1);
    let owed = |b: usize| links.creditors_of.get(b).map_or(&[][..], Vec::as_slice);
    let creditors = owed(i).iter().map(|&(k, share)| {
        let taken = share * gap(level(k)) * rule.contagion_debt / 1000;
        (ContagionSource::Creditor(k), taken)
    });
    let debtors = (0..links.creditors_of.len()).flat_map(|b| {
        let ours = owed(b).iter().filter(|&&(c, _)| c == i);
        ours.map(move |&(_, share)| (b, share))
    });
    let debtors = debtors.map(|(b, share)| {
        let taken = share * gap(level(b)) * rule.contagion_debt / 2000;
        (ContagionSource::Debtor(b), taken)
    });
    let world = gap(mean as i64) * rule.contagion_narrative;
    creditors
        .chain(debtors)
        .chain(std::iter::once((ContagionSource::World, world)))
        .filter(|&(_, taken)| taken < 0)
        .collect()
}

/// The monthly system, on the 1st (before the investment of the 8th).
pub struct ConfidenceMonth {
    pub rule: Arc<ConfidenceRule>,
    /// C3a (`Switches::banking_law`): the politics catalogue, to read whether each country's
    /// banking law insures its deposits. `None`: no country insures them.
    pub insurance: Option<Arc<crate::politics::Politics>>,
    /// The rule switches (`contagion_pull`, `confidence_deadband`; [`Options`]).
    pub opts: Options,
    /// The share market (`Switches::share_market`); `None`: off.
    pub shares: Option<Arc<super::shares::ShareRule>>,
    /// The mood of the share market (`Switches::market_mood`), read only with `shares`; `None`:
    /// off.
    pub mood: Option<Arc<super::mood::MoodRule>>,
}

impl ConfidenceMonth {
    /// The month of the share market: the new shares, with each market's losses put in `inputs`,
    /// and the moods with their points of the chart (none without their switch). Reads last
    /// month's trend, memory, private debt and moods.
    fn shares(
        &self,
        rule: &super::shares::ShareRule,
        world: &GameWorld,
        prev: &[MarketConfidence],
        inputs: &mut [Inputs],
        year: i32,
    ) -> (SharesState, Vec<(MarketMood, MoodPoint)>) {
        let world_mood = mood::mean(&world.mood.markets, inputs.iter().map(|x| x.gdp));
        let mut moods = Vec::new();
        let markets = inputs
            .iter_mut()
            .enumerate()
            .map(|(i, x)| {
                let tag = world
                    .countries
                    .iter()
                    .nth(i)
                    .map_or("", |(_, c)| c.tag.as_str());
                let s = world
                    .shares
                    .markets
                    .get(i)
                    .copied()
                    .unwrap_or_else(|| super::shares::start(rule, tag));
                let c = prev.get(i);
                let before = c.and_then(|c| c.trend_profit).unwrap_or(Fixed::ZERO);
                let last = c.map_or(self.rule.last_crisis, |c| c.last_crisis);
                let rate = world.econ.markets[i].money.policy_rate;
                let felt = self.mood.as_deref().map(|r| {
                    let old = world.mood.markets.get(i).map(|m| m.now).unwrap_or_default();
                    let x = mood::Inputs {
                        hope: s.hope,
                        cost: super::shares::month_cost(rate),
                        profit: x.profit,
                        trend: before,
                        world: world_mood,
                    };
                    (r, mood::step(r, old, &x))
                });
                let price = s.price;
                let (s, losses) = super::shares::step(
                    rule,
                    s,
                    &super::shares::Inputs {
                        value_before: before,
                        value: trend(&self.rule, c.and_then(|c| c.trend_profit), x.profit),
                        rate,
                        memory: i64::from(ceiling(&self.rule, year, last)),
                        debt: x.stock,
                        holders: super::shares::holders(rule, tag),
                        mood: felt.map_or(0, |(r, m)| mood::push(r, &m)),
                    },
                );
                if let Some((r, m)) = felt {
                    let m = mood::frighten(r, m, price, s.price);
                    moods.push((m, mood::point(&m, s.price)));
                }
                x.shares = losses;
                s
            })
            .collect();
        (SharesState { markets }, moods)
    }
}

/// Whether the laws `laws` (one country's, by group) insure the deposits: the effect
/// `deposit_insurance` of the metropole's laws above zero (C3a).
pub fn insures(politics: &crate::politics::Politics, laws: &[Option<u16>]) -> bool {
    crate::politics::effect_index("deposit_insurance").is_some_and(|i| {
        politics
            .declared_one(laws, crate::politics::Scope::Metropole, i)
            .is_some_and(|v| v > 0)
    })
}

impl System<GameWorld> for ConfidenceMonth {
    type Changes = (
        Vec<MarketConfidence>,
        SharesState,
        Vec<(MarketMood, MoodPoint)>,
        Vec<Vec<(ContagionSource, i64)>>,
    );

    fn name(&self) -> &'static str {
        "confidence"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 1 }
    }

    fn access(&self) -> Access {
        let a = Access::new()
            .read(super::week::ECON)
            .write(super::week::ECON);
        if self.insurance.is_some() {
            a.read(crate::polity::POLITY)
        } else {
            a
        }
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        // C3a: the deposits each country's banking law insures this month.
        let insured;
        let prev = match &self.insurance {
            Some(p) => {
                let mut v = world.confidence.markets.clone();
                for (i, c) in v.iter_mut().enumerate() {
                    c.insured = world
                        .politics
                        .laws
                        .get(i)
                        .is_some_and(|laws| insures(p, laws));
                }
                insured = v;
                &insured
            }
            None => &world.confidence.markets,
        };
        let year = ctx.date.year;
        let mut inputs = inputs(world);
        let (shares, moods) = self.shares.as_ref().map_or_else(Default::default, |rule| {
            self.shares(rule, world, prev, &mut inputs, year)
        });
        let links = links(&world.econ, &world.capital);
        let markets = step_with(&self.rule, prev, &inputs, &links, year, self.opts);
        // Who the month's contagion came from, for the records.
        let gdp: Vec<Fixed> = inputs.iter().map(|x| x.gdp).collect();
        let from = (0..markets.len())
            .map(|i| {
                let mut from = contagion_from(&self.rule, prev, &gdp, &links, i, self.opts.pull);
                from.sort_by_key(|x| x.1);
                from.truncate(crate::records::SOURCES);
                from
            })
            .collect();
        (markets, shares, moods, from)
    }

    fn apply(&self, ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        let moods;
        (
            world.confidence.markets,
            world.shares,
            moods,
            world.records.contagion,
        ) = changes;
        let small = |v: i32| v.clamp(i16::MIN.into(), i16::MAX.into()) as i16;
        let levels = world
            .confidence
            .markets
            .iter()
            .map(|c| [c.investor, c.bank, c.household].map(small))
            .collect();
        world.records.level(ctx.date.year, ctx.date.month, levels);
        world.mood.record(ctx.date.year, ctx.date.month, moods);
        world.confidence.sync(&mut world.econ.markets);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn rule() -> ConfidenceRule {
        ron::from_str(include_str!("../../../../data/economy/confidence.ron")).unwrap()
    }

    #[test]
    fn neutral_confidence_is_neutral() {
        let r = rule();
        assert_eq!(effects(&r, &MarketConfidence::default()), Effects::NEUTRAL);
    }

    /// The sources read apart add up to the contagion the month takes.
    #[test]
    fn the_sources_add_up_to_the_contagion() {
        let r = rule();
        let level = |investor| MarketConfidence {
            investor,
            last_crisis: 1900,
            ..Default::default()
        };
        let markets = [level(0), level(-600), level(-400), level(300)];
        let gdp = [100, 200, 50, 50].map(Fixed::from_int);
        // 0 owes 70 % to 1 and 30 % to 3; 2 owes all to 0.
        let links = Links {
            creditors_of: vec![
                vec![(1, 700), (3, 300)],
                Vec::new(),
                vec![(0, 1000)],
                Vec::new(),
            ],
        };
        let inputs = gdp.map(|gdp| Inputs {
            gdp,
            ..Default::default()
        });
        for pull in [false, true] {
            let opts = Options {
                pull,
                ..Default::default()
            };
            let from = contagion_from(&r, &markets, &gdp, &links, 0, pull);
            let who: Vec<_> = from.iter().map(|x| x.0).collect();
            assert_eq!(
                who,
                [
                    ContagionSource::Creditor(1),
                    ContagionSource::Debtor(2),
                    ContagionSource::World
                ]
            );
            let sum = from.iter().map(|x| x.1).sum::<i64>() as f64 / 1000.0;
            let month = &step_with(&r, &markets, &inputs, &links, 1930, opts)[0];
            // The pull reads the investors after the month's walk, some points up at most.
            let slack = if pull { 10.0 } else { 2.0 };
            assert!(
                (sum - f64::from(month.contagion)).abs() <= slack,
                "{pull}: {sum} against {}",
                month.contagion
            );
        }
    }

    #[test]
    fn the_ceiling_grows_with_the_memory() {
        let r = rule();
        assert_eq!(ceiling(&r, 1930, 1930), 0);
        assert!(ceiling(&r, 1945, 1930) >= 499 && ceiling(&r, 1945, 1930) <= 500);
    }
}
