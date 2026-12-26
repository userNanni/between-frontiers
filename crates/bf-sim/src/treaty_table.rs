//! The negotiation table (`docs/treaties.pt-BR.md`, section 13, "O fluxo, passo a passo"): a
//! proposal sent by a country waits in `TreatyState::proposals` until the other side answers,
//! within [`DEADLINE_WEEKS`]. A country no player governs answers in the first week by the
//! account of [`crate::treaty::evaluate`]: it accepts a positive balance, counters by touching
//! as little as it can, or refuses with the term that weighed most. An accepted proposal is
//! carried out by the bridge (`treaty_exec::settle` and `queue`). Behind
//! `Switches::negotiation`: without it the weekly step does not run.
//!
//! Not yet: ratification inside the country (section 8) passes always; the parameter limits of
//! the catalogue (`clauses.ron`) are the bounds of the counterproposal once they exist.

use std::collections::BTreeMap;

use laplace_schelling::Date;
use laplace_schelling::Fixed;
use laplace_schelling::calendar::Weekday;
use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use serde::{Deserialize, Serialize};

use crate::game::GameWorld;
use crate::scenario::Tag;
use crate::treaty::{
    ClauseCatalogue, ClauseKind, Currency, DebtTerms, EvalInputs, Front, Proposal, Side, Valuation,
    ValueLine, ValueTerm, evaluate,
};

/// Weeks the other side has to answer (design choice, as the demands of independence).
pub const DEADLINE_WEEKS: u16 = 4;
/// Counter rounds per proposal (section 8).
pub const MAX_ROUNDS: u8 = 3;
/// Changes a counterproposal makes at most.
pub const MAX_CHANGES: usize = 3;
/// Months an identical refused proposal stays refused (section 8, design choice).
pub const COOLDOWN_MONTHS: i32 = 6;
/// DESIGN CHOICE: the yearly rate the table discounts promised flows at.
pub fn discount() -> Fixed {
    Fixed::from_ratio(5, 100)
}

/// One proposal on the table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pending {
    pub id: u32,
    /// Who sent it (side A of the proposal) and who answers (side B).
    pub from: Tag,
    pub to: Tag,
    pub proposal: Proposal,
    pub sent: Date,
    pub deadline: Date,
    /// 1 for a proposal, 2 and 3 for counterproposals.
    pub round: u8,
}

/// How a proposal ended (kept for the cooldown and the record).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Closed {
    pub id: u32,
    pub from: Tag,
    pub to: Tag,
    pub proposal: Proposal,
    pub date: Date,
    pub outcome: Outcome,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    /// Signed: the agreement's id.
    Signed(u32),
    /// Refused, with the term that weighed most (`None`: refused by a player).
    Refused(Option<ValueTerm>),
    /// Answered by counterproposal `id`.
    Countered(u32),
    /// The deadline passed without an answer.
    Lapsed,
    /// The bridge could not carry it out (the reason).
    Failed(String),
}

/// The answer of a side to a proposal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProposalAnswer {
    Accept,
    Refuse,
    Counter(Proposal),
}

/// The table's state: in `TreatyState::table`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Table {
    pub open: Vec<Pending>,
    /// Closed in the last [`COOLDOWN_MONTHS`], oldest first.
    pub closed: Vec<Closed>,
    pub next_id: u32,
    /// Answers of players waiting for the weekly step: (proposal id, answering tag, answer).
    pub answers: Vec<(u32, Tag, ProposalAnswer)>,
    /// Denunciations waiting for the weekly step: (agreement, tag).
    pub denounce: Vec<(u32, Tag)>,
}

impl Table {
    pub fn is_empty(&self) -> bool {
        self.open.is_empty()
            && self.closed.is_empty()
            && self.next_id == 0
            && self.answers.is_empty()
            && self.denounce.is_empty()
    }

    /// Puts a proposal on the table; `None` when an identical one was refused in the cooldown.
    pub fn propose(&mut self, from: &str, to: &str, proposal: Proposal, date: Date) -> Option<u32> {
        if self.refused_recently(from, to, &proposal) {
            return None;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.open.push(Pending {
            id,
            from: from.to_owned(),
            to: to.to_owned(),
            proposal,
            sent: date,
            deadline: Date::from_days(date.to_days() + i64::from(DEADLINE_WEEKS) * 7),
            round: 1,
        });
        Some(id)
    }

    fn refused_recently(&self, from: &str, to: &str, p: &Proposal) -> bool {
        self.closed.iter().any(|c| {
            c.from == from
                && c.to == to
                && c.proposal == *p
                && matches!(c.outcome, Outcome::Refused(_) | Outcome::Lapsed)
        })
    }
}

/// What the account reads of the world for `evaluate`.
pub struct Inputs {
    pub gdp: BTreeMap<Tag, Fixed>,
    pub live: Vec<Front>,
    pub debts: Vec<crate::treaty::DebtView>,
    /// `Switches::debt_worth_by_flow`: what each debtor of the ledger earns and serves.
    pub purses: Option<BTreeMap<Tag, crate::debt_worth::Purse>>,
}

impl Inputs {
    pub fn of(world: &GameWorld) -> Self {
        let gdp = world
            .countries
            .iter()
            .zip(&world.econ.markets)
            .map(|((_, c), m)| (c.tag.clone(), m.gdp_last_year))
            .collect();
        let tags: Vec<Tag> = world.countries.iter().map(|(_, c)| c.tag.clone()).collect();
        Inputs {
            gdp,
            debts: crate::treaty::DebtView::of(&world.econ.ledger, &tags),
            live: vec![
                Front::Borders,
                Front::Ledger,
                Front::Recognition,
                Front::Politics,
            ],
            purses: None,
        }
    }

    /// The inputs, with the fronts the catalogue's rules make live: `Front::War` with
    /// `Switches::war` (`ClauseCatalogue::war_live`).
    pub fn with(world: &GameWorld, cat: &ClauseCatalogue) -> Self {
        let mut i = Self::of(world);
        if cat.war_live {
            i.live.push(Front::War);
        }
        if let Some(steps) = &cat.debt_flow {
            for d in &mut i.debts {
                d.line.steps = steps_ahead(steps, &d.treaty, d.annuity, world.econ.ledger.year);
            }
            let purses = i.debts.iter().filter_map(|d| {
                let at = world
                    .countries
                    .iter()
                    .position(|(_, c)| c.tag == d.debtor)?;
                let m = world.econ.markets.get(at)?;
                Some((d.debtor.clone(), crate::debt_worth::Purse::of(m)))
            });
            i.purses = Some(purses.collect());
        }
        i
    }
}

/// The payments `treaty` still has ahead for a line that pays `annuity` in `year`: (years from
/// now, payment). A step counts from the first whole year after its day.
fn steps_ahead(
    steps: &[crate::treaty::AnnuityStep],
    treaty: &str,
    annuity: Fixed,
    year: i32,
) -> Vec<(u16, Fixed)> {
    let mut now = annuity;
    let mut out = Vec::new();
    for s in steps.iter().filter(|s| s.treaty == treaty) {
        let from = s.from.get(..4).and_then(|y| y.parse::<i32>().ok());
        let (Some(from), true) = (from, s.before.contains(&now)) else {
            continue;
        };
        now = s.annuity;
        out.push(((from + 1 - year).max(0) as u16, now));
    }
    out
}

/// What one a year of the payment of `d` is worth for the time it has left.
pub fn worth_of_one(cat: &ClauseCatalogue, d: &crate::treaty::InterstateDebt) -> Fixed {
    if cat.debt_flow.is_some() && d.annuity > Fixed::ZERO {
        let line = crate::debt_worth::Line {
            principal: d.principal,
            rate: d.rate,
            annuity: d.annuity,
            years: d.years_left,
            ..Default::default()
        };
        let all = crate::debt_worth::worth(&[line], None, discount());
        return (all[0] / d.annuity).max(Fixed::EPSILON);
    }
    crate::treaty::present_value(Fixed::ONE, discount(), d.years_left)
}

/// The account of `party` for `p` in `world`.
pub fn account(world: &GameWorld, cat: &ClauseCatalogue, p: &Proposal, party: &str) -> Valuation {
    let i = Inputs::with(world, cat);
    let mut v = evaluate(
        cat,
        &EvalInputs {
            discount: discount(),
            gdp: &i.gdp,
            reputation: &world.treaties.reputation,
            live: &i.live,
            debts: &i.debts,
            purses: i.purses.as_ref(),
        },
        p,
        party,
    );
    // RV3, step 2: the land that has a price counts for both.
    for (clause, value) in land_lines(world, cat, p, party) {
        v.lines.push(ValueLine {
            clause,
            term: ValueTerm::Territory,
            value,
            dormant: None,
        });
        v.total += value;
    }
    v
}

/// RV3, step 2 (`Switches::land_price`): what state `key`, held by country `owner`, is worth at the
/// table in peace: `years` of its value added at base prices. `None` for land not for sale: a
/// state that is no colony nor in `also`, one in `never`, one `owner` does not hold, or one that
/// produces nothing.
pub fn land_worth(
    world: &GameWorld,
    cat: &ClauseCatalogue,
    owner: u16,
    key: &str,
) -> Option<Fixed> {
    let sale = cat.land_lock.as_ref()?.sale.as_ref()?;
    let has = |v: &[String]| v.iter().any(|k| k == key);
    let id = *sale.ids.get(key)?;
    let (ri, r) = world
        .econ
        .regions
        .iter()
        .enumerate()
        .find(|(_, r)| r.state == id)?;
    if r.market != owner || has(&sale.rule.never) || !(r.colony || has(&sale.rule.also)) {
        return None;
    }
    // Land where nothing is produced has no price: not for sale, instead of free. Without people
    // nothing is, although the map's plants count as staffed until the first week.
    if r.pops.iter().all(|p| p.size == 0) {
        return None;
    }
    let year = crate::borders::independence::value_added_year(&sale.goods, world, &[ri as u32]);
    (year > Fixed::ZERO).then(|| year * Fixed::from_int(i64::from(sale.rule.years)))
}

/// The states clause `i` of `p` cedes, with what they are worth together; `None` for another
/// clause, a cession with several givers or receivers, land not for sale, or two countries at war.
pub(crate) fn land_sold(
    world: &GameWorld,
    cat: &ClauseCatalogue,
    p: &Proposal,
    i: usize,
) -> Option<Fixed> {
    let c = &p.clauses[i];
    let ClauseKind::CedeStates { states } = &c.kind else {
        return None;
    };
    let one = |s| match crate::treaty::side_members(s, p)[..] {
        [t] => index_of(world, t),
        _ => None,
    };
    let (giver, receiver) = (one(&c.giver)?, one(&c.receiver)?);
    if giver == receiver || states.is_empty() || world.war.conflicts.at_war(giver, receiver) {
        return None;
    }
    states
        .iter()
        .map(|k| land_worth(world, cat, giver, k))
        .sum()
}

/// What each cession of land for sale is worth to `party`: less to who gives, more to who takes.
fn land_lines(
    world: &GameWorld,
    cat: &ClauseCatalogue,
    p: &Proposal,
    party: &str,
) -> Vec<(usize, Fixed)> {
    if cat.land_lock.as_ref().is_none_or(|l| l.sale.is_none()) {
        return Vec::new();
    }
    let on = |s| crate::treaty::side_members(s, p).contains(&party);
    p.clauses
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            let (gives, takes) = (on(&c.giver), on(&c.receiver));
            if gives == takes {
                return None;
            }
            let worth = land_sold(world, cat, p, i)?;
            Some((i, if gives { -worth } else { worth }))
        })
        .collect()
}

/// RV3, step 2: `p` with the payment `party`, who sells land by it, asks to sign: the other
/// side's payment raised by what the account is short of, or a payment added. `None` when `party`
/// sells no land, or the sum passes the catalogue's limits.
fn asks_price(
    world: &GameWorld,
    cat: &ClauseCatalogue,
    p: &Proposal,
    party: &str,
    bonus: Fixed,
) -> Option<Proposal> {
    let (giver, receiver) = p.clauses.iter().enumerate().find_map(|(i, c)| {
        let mine = crate::treaty::side_members(&c.giver, p) == [party];
        (mine && land_sold(world, cat, p, i).is_some())
            .then(|| (c.giver.clone(), c.receiver.clone()))
    })?;
    let mut q = p.clone();
    let paid = |c: &crate::treaty::Clause| {
        matches!(c.kind, ClauseKind::Payment { .. })
            && crate::treaty::side_members(&c.giver, p) == crate::treaty::side_members(&receiver, p)
            && crate::treaty::side_members(&c.receiver, p) == [party]
    };
    let at = q.clauses.iter().position(paid).unwrap_or_else(|| {
        q.clauses.push(crate::treaty::Clause {
            kind: ClauseKind::Payment {
                amount: Fixed::ZERO,
            },
            giver: receiver.clone(),
            receiver: giver.clone(),
            until: None,
            note: None,
        });
        p.clauses.len()
    });
    // The buyer's broken word discounts what it promises, its payment too: a few rounds close it.
    for _ in 0..8 {
        let total = account(world, cat, &q, party).total + bonus;
        if total > Fixed::ZERO {
            break;
        }
        if let ClauseKind::Payment { amount } = &mut q.clauses[at].kind {
            *amount += Fixed::from_raw(1) - total;
        }
    }
    let gdp = Inputs::of(world).gdp;
    (account(world, cat, &q, party).total + bonus > Fixed::ZERO
        && crate::treaty::limit_violations(cat, &q, &gdp).is_empty())
    .then_some(q)
}

/// Value of each clause for `party`, by clause index.
fn by_clause(v: &Valuation, n: usize) -> Vec<Fixed> {
    let mut out = vec![Fixed::ZERO; n];
    for l in &v.lines {
        if l.clause < n {
            out[l.clause] += l.value;
        }
    }
    out
}

/// The term that weighed most against `party`.
fn worst_term(v: &Valuation) -> Option<ValueTerm> {
    ValueTerm::ALL
        .iter()
        .copied()
        .filter(|t| v.term(*t) < Fixed::ZERO)
        .min_by_key(|t| v.term(*t))
}

/// A numeric amount of the clause the counterproposal can lower, if any.
fn amount(kind: &mut ClauseKind) -> Option<&mut Fixed> {
    match kind {
        ClauseKind::Payment { amount } => Some(amount),
        ClauseKind::Tribute { yearly } => Some(yearly),
        ClauseKind::Debt { terms: Some(t) } => Some(&mut t.principal),
        _ => None,
    }
}

/// RV3 (`Switches::land_not_for_sale`): the first clause of `p` that `party` does not sign in
/// peace, whatever it is paid: the account has no price for land yet, so any payment would buy it.
/// - Land it gives: its states ceded, a country released from them, its union with another.
/// - Its recognition of the border of a country it has a claim on (`claims.ron`), unless the
///   claim's dates are over; a claim still to open counts.
///
/// With `Switches::land_price`, the states for sale ([`land_worth`]) are out of the lock.
///
/// Between two countries at war the clause is the war's own business, and the lock is out.
pub fn locked(
    world: &GameWorld,
    cat: &ClauseCatalogue,
    p: &Proposal,
    party: &str,
) -> Option<usize> {
    let lock = cat.land_lock.as_ref()?;
    // The yearly record closes with the year: the year in course is the one after the last.
    let year = world.econ.history.last().map_or(i32::MIN, |h| h.year + 1);
    let me = index_of(world, party);
    p.clauses.iter().enumerate().position(|(i, c)| {
        if !crate::treaty::side_members(&c.giver, p).contains(&party)
            || land_sold(world, cat, p, i).is_some()
        {
            return false;
        }
        crate::treaty::side_members(&c.receiver, p)
            .into_iter()
            .filter(|r| *r != party)
            .any(|r| {
                let given = match &c.kind {
                    ClauseKind::CedeStates { .. }
                    | ClauseKind::ReleaseCountry { .. }
                    | ClauseKind::Union => true,
                    ClauseKind::Recognition { border: true } => {
                        lock.claims.iter().any(|(a, b, until)| {
                            a == party && b == r && until.is_none_or(|u| u >= year)
                        })
                    }
                    _ => false,
                };
                given
                    && !matches!((me, index_of(world, r)), (Some(a), Some(b))
                        if world.war.conflicts.at_war(a, b))
            })
    })
}

/// What a country can pay at sight (PG1): the treasury's cash, nothing if it is in the red, and a
/// year of the deficit the budget rule allows it, which the debt brakes to nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AtSight {
    pub cash: Fixed,
    pub credit: Fixed,
}

impl AtSight {
    pub fn total(&self) -> Fixed {
        self.cash + self.credit
    }
}

/// PG1: what `tag` can pay at sight today: its cash, and `DEFICIT_TARGET` of its GDP times the
/// room left to `DEBT_LIMIT`. The rule's target, not the cap a government fixed: a treaty is not
/// paid with a promise to spend more.
pub fn at_sight(world: &GameWorld, tag: &str) -> AtSight {
    use crate::econ::money::{DEBT_LIMIT, DEFICIT_TARGET};
    let Some(m) = index_of(world, tag).and_then(|i| world.econ.markets.get(usize::from(i))) else {
        return AtSight::default();
    };
    let gdp = m.gdp_last_year;
    let credit = if gdp > Fixed::ZERO {
        let room = Fixed::ONE - m.money.total_debt() / (gdp * DEBT_LIMIT);
        gdp * DEFICIT_TARGET * room.clamp(Fixed::ZERO, Fixed::ONE)
    } else {
        Fixed::ZERO
    };
    AtSight {
        cash: m.treasury.max(Fixed::ZERO),
        credit,
    }
}

/// PG1: what `payer` gives at sight by each payment clause of `p`, in clause order, split among
/// givers and receivers as the bridge splits it (`treaty_exec::settle`). A payment to a country
/// at war with the payer is left out: the limit does not hold there (PG1a).
pub fn pays_at_sight(world: &GameWorld, p: &Proposal, payer: &str) -> Vec<(usize, Fixed)> {
    let me = index_of(world, payer);
    let enemy = |r: &str| {
        matches!((me, index_of(world, r)), (Some(a), Some(b))
            if world.war.conflicts.at_war(a, b))
    };
    let mut out = Vec::new();
    for (i, c) in p.clauses.iter().enumerate() {
        let ClauseKind::Payment { amount } = &c.kind else {
            continue;
        };
        let givers = crate::treaty::side_members(&c.giver, p);
        if !givers.contains(&payer) {
            continue;
        }
        let receivers = crate::treaty::side_members(&c.receiver, p);
        let pairs = givers
            .iter()
            .flat_map(|g| receivers.iter().filter(move |r| *r != g))
            .count()
            .max(1);
        let mine = receivers
            .iter()
            .filter(|r| **r != payer && !enemy(r))
            .count();
        if mine > 0 {
            out.push((i, amount.mul_ratio(mine as i64, pairs as i64)));
        }
    }
    out
}

/// PG1b, the terms of what a demand leaves owed (the owner, 2026-12-23): twenty years, level
/// payments, 5 % a year.
pub const DEMAND_DEBT_YEARS: u16 = 20;
pub const DEMAND_DEBT_RATE: Fixed = Fixed::from_raw(50);

/// PG1b (`Switches::demand_rest_as_debt`): `p` with each payment cut to what its payer can pay at
/// sight ([`at_sight`]), clause by clause, and a debt to the same creditor for the rest. A payment
/// to an enemy stays whole (PG1a). `spent`: what each payer already gives at sight elsewhere this
/// week.
pub fn rest_as_debt(world: &GameWorld, p: &Proposal, mut spent: BTreeMap<Tag, Fixed>) -> Proposal {
    let mut out = Proposal {
        clauses: Vec::with_capacity(p.clauses.len()),
        ..p.clone()
    };
    for c in &p.clauses {
        let ClauseKind::Payment { amount } = &c.kind else {
            out.clauses.push(c.clone());
            continue;
        };
        let givers = crate::treaty::side_members(&c.giver, p);
        let receivers = crate::treaty::side_members(&c.receiver, p);
        let pairs: Vec<(&str, &str)> = givers
            .iter()
            .flat_map(|g| receivers.iter().map(move |r| (*g, *r)))
            .filter(|(g, r)| g != r)
            .collect();
        let share = amount.mul_ratio(1, pairs.len().max(1) as i64);
        let mut split = Vec::new();
        let mut short = false;
        for (g, r) in pairs {
            let enemies = matches!((index_of(world, g), index_of(world, r)), (Some(a), Some(b))
                if world.war.conflicts.at_war(a, b));
            let paid = if enemies {
                share
            } else {
                let before = spent.entry(g.to_owned()).or_default();
                let left = (at_sight(world, g).total() - *before).max(Fixed::ZERO);
                let paid = share.min(left);
                *before += paid;
                paid
            };
            let owed = share - paid;
            short |= owed > Fixed::ZERO;
            let clause = |kind| crate::treaty::Clause {
                kind,
                giver: Side::Parties(vec![g.to_owned()]),
                receiver: Side::Parties(vec![r.to_owned()]),
                until: c.until.clone(),
                note: c.note.clone(),
            };
            if paid > Fixed::ZERO {
                split.push(clause(ClauseKind::Payment { amount: paid }));
            }
            if owed > Fixed::ZERO {
                let annuity = crate::treaty::level_annuity(
                    owed.to_f64_lossy(),
                    DEMAND_DEBT_RATE.to_f64_lossy(),
                    DEMAND_DEBT_YEARS,
                );
                split.push(clause(ClauseKind::Debt {
                    terms: Some(DebtTerms {
                        principal: owed,
                        rate: DEMAND_DEBT_RATE,
                        annuity: Fixed::from_f64_lossy(annuity),
                        years: DEMAND_DEBT_YEARS,
                        currency: Currency::Reference,
                        deferrable: Fixed::ZERO,
                        transfer_cap: None,
                        pledge: None,
                        contingent: Fixed::ZERO,
                        grace_years: 0,
                    }),
                }));
            }
        }
        if short {
            out.clauses.extend(split);
        } else {
            out.clauses.push(c.clone());
        }
    }
    out
}

/// PG1 (`Switches::payment_within_cash`): the first country that `p` makes pay at sight more than
/// it can, and how much is missing; `None` with the switch off.
pub fn unpaid(world: &GameWorld, cat: &ClauseCatalogue, p: &Proposal) -> Option<(Tag, Fixed)> {
    if !cat.within_cash {
        return None;
    }
    let mut seen: Vec<&str> = Vec::new();
    for t in p.side_a.iter().chain(&p.side_b).map(String::as_str) {
        if seen.contains(&t) {
            continue;
        }
        seen.push(t);
        let asked: Fixed = pays_at_sight(world, p, t).iter().map(|(_, x)| *x).sum();
        if asked > Fixed::ZERO {
            let missing = asked - at_sight(world, t).total();
            if missing > Fixed::ZERO {
                return Some((t.to_owned(), missing));
            }
        }
    }
    None
}

/// PG1: `p` with what `payer` gives at sight brought down to what it can pay, the first clauses
/// first; a payment with nothing left goes. `None` when it can pay all of it, or the switch is
/// off.
fn within_cash(
    world: &GameWorld,
    cat: &ClauseCatalogue,
    p: &Proposal,
    payer: &str,
) -> Option<Proposal> {
    if !cat.within_cash {
        return None;
    }
    let pays = pays_at_sight(world, p, payer);
    let mut left = at_sight(world, payer).total();
    if pays.iter().map(|(_, x)| *x).sum::<Fixed>() <= left {
        return None;
    }
    let mut q = p.clone();
    for (i, mine) in pays {
        let paid = mine.min(left);
        left -= paid;
        if paid < mine
            && let ClauseKind::Payment { amount } = &mut q.clauses[i].kind
        {
            // A hair less, so that the split's rounding does not pass the limit again.
            *amount = (amount.mul_div(paid, mine) - Fixed::from_raw(1)).max(Fixed::ZERO);
        }
    }
    q.clauses
        .retain(|c| !matches!(&c.kind, ClauseKind::Payment { amount } if *amount <= Fixed::ZERO));
    Some(q)
}

/// How `party` answers `p`: accept when its balance is positive; else the smallest change
/// that closes it (lower the amount of its worst clause, or drop the clause; at most
/// [`MAX_CHANGES`], in the order of the worst value first, ties by clause order); else refuse.
/// Deterministic: the same proposal in the same world gets the same answer.
pub fn respond(
    world: &GameWorld,
    cat: &ClauseCatalogue,
    p: &Proposal,
    party: &str,
    may_counter: bool,
) -> (ProposalAnswer, Option<ValueTerm>) {
    respond_with(world, cat, p, party, may_counter, Fixed::ZERO)
}

/// [`respond`] with `bonus` added to every balance: FN9's end of the war ([`war_end`]).
pub fn respond_with(
    world: &GameWorld,
    cat: &ClauseCatalogue,
    p: &Proposal,
    party: &str,
    may_counter: bool,
    bonus: Fixed,
) -> (ProposalAnswer, Option<ValueTerm>) {
    if locked(world, cat, p, party).is_some() {
        return (ProposalAnswer::Refuse, Some(ValueTerm::Territory));
    }
    // PG1: more at sight than the treasury can pay is not signed. It offers what it can pay, if
    // the rest of the treaty still suits it.
    if let Some(q) = within_cash(world, cat, p, party) {
        let refuse = (ProposalAnswer::Refuse, Some(ValueTerm::Money));
        if !may_counter || q.clauses.is_empty() {
            return refuse;
        }
        return match respond_with(world, cat, &q, party, true, bonus) {
            (ProposalAnswer::Accept, _) => (ProposalAnswer::Counter(q), None),
            (ProposalAnswer::Refuse, _)
                if account(world, cat, p, party).total + bonus > Fixed::ZERO =>
            {
                refuse
            }
            other => other,
        };
    }
    let account = |world: &GameWorld, cat: &ClauseCatalogue, p: &Proposal, party: &str| {
        let mut v = account(world, cat, p, party);
        v.total += bonus;
        v
    };
    let v = account(world, cat, p, party);
    if v.total > Fixed::ZERO {
        return (ProposalAnswer::Accept, None);
    }
    let refuse = (ProposalAnswer::Refuse, worst_term(&v));
    if !may_counter {
        return refuse;
    }
    // RV3, step 2: who sells land asks for its price; it does not drop the land from the treaty.
    if land_lines(world, cat, p, party)
        .iter()
        .any(|(_, x)| *x < Fixed::ZERO)
    {
        return match asks_price(world, cat, p, party, bonus) {
            Some(q) => (ProposalAnswer::Counter(q), None),
            None => refuse,
        };
    }
    let mut q = p.clone();
    for _ in 0..MAX_CHANGES {
        let v = account(world, cat, &q, party);
        if v.total > Fixed::ZERO {
            break;
        }
        let values = by_clause(&v, q.clauses.len());
        let Some((worst, &value)) = values
            .iter()
            .enumerate()
            .filter(|(_, x)| **x < Fixed::ZERO)
            .min_by(|a, b| a.1.cmp(b.1).then(a.0.cmp(&b.0)))
        else {
            break;
        };
        // Lower the amount by the share that closes the balance; drop it if that is all of it.
        let deficit = -v.total;
        let lowered = amount(&mut q.clauses[worst].kind).map(|a| {
            // `a × deficit` passes the range with sums of billions: one rounding in `i128`.
            let cut = if -value > Fixed::ZERO {
                a.mul_div(deficit, -value).min(*a)
            } else {
                *a
            };
            // A hair more than the deficit, so the balance turns positive.
            *a = (*a - cut - Fixed::from_raw(1)).max(Fixed::ZERO);
            *a > Fixed::ZERO
        });
        // Lowering helps only the part of the clause that grows with its amount; when what is
        // left (sovereignty, say) still keeps the balance shut, the clause goes instead.
        let closes = lowered == Some(true) && account(world, cat, &q, party).total > Fixed::ZERO;
        if !closes {
            let before = by_clause(&account(world, cat, &q, party), q.clauses.len())[worst];
            if lowered != Some(true) || before < Fixed::ZERO {
                q.clauses.remove(worst);
            }
        }
        if q.clauses.is_empty() {
            return refuse;
        }
    }
    if account(world, cat, &q, party).total > Fixed::ZERO && q != *p {
        (ProposalAnswer::Counter(q), None)
    } else {
        refuse
    }
}

/// When `from` proposing `p` to `to` is blocked by an identical refusal: the date it was refused
/// (or lapsed) and the date it may come back. For the table's screen.
pub fn blocked(world: &GameWorld, from: &str, to: &str, p: &Proposal) -> Option<(Date, Date)> {
    world
        .treaties
        .table
        .closed
        .iter()
        .rev()
        .find(|c| {
            c.from == from
                && c.to == to
                && c.proposal == *p
                && matches!(c.outcome, Outcome::Refused(_) | Outcome::Lapsed)
        })
        .map(|c| {
            let back = Date::from_days(c.date.to_days() + i64::from(COOLDOWN_MONTHS) * 30);
            (c.date, back)
        })
}

/// The front a clause of kind `kind` waits for in `world` (`None`: it acts), the same reading
/// the account uses. For the "sem efeito até…" of the table's screen.
pub fn dormant(world: &GameWorld, cat: &ClauseCatalogue, kind: &ClauseKind) -> Option<Front> {
    cat.dormant(kind.key(), &Inputs::with(world, cat).live)
}

/// Whether `tag` is governed by a player (`GameWorld::player`).
fn is_player(world: &GameWorld, tag: &str) -> bool {
    world
        .player
        .and_then(|id| world.countries.get(id))
        .is_some_and(|c| c.tag == tag)
}

/// One week of the table (the apply half): answers, deadlines, signatures, denunciations.
/// IA14: whether `p` asks of its receiver, the side that declared a war in course, the war's own
/// demand or a part of it (`war::support::part_of`): the peace it fights for.
pub fn own_victory(world: &GameWorld, p: &Pending) -> bool {
    let index = |t: &str| {
        world
            .countries
            .iter()
            .position(|(_, c)| c.tag == t)
            .map(|i| i as u16)
    };
    let (Some(to), Some(from)) = (index(&p.to), index(&p.from)) else {
        return false;
    };
    let tag = |m: u16| {
        world
            .countries
            .iter()
            .nth(usize::from(m))
            .map(|(_, c)| c.tag.clone())
    };
    world.war.conflicts.wars.iter().any(|w| {
        w.side_a.contains(&to)
            && w.side_b.contains(&from)
            && crate::war::support::gives_demand(&p.proposal, w, &tag)
    })
}

pub fn week(world: &mut GameWorld, cat: &ClauseCatalogue, date: Date) {
    week_with(world, cat, date, false);
}

fn index_of(world: &GameWorld, t: &str) -> Option<u16> {
    world
        .countries
        .iter()
        .position(|(_, c)| c.tag == t)
        .map(|i| i as u16)
}

/// FN9: what `party` gains by a peace with the other side of `p`: if it is at war with a party
/// of the other side, its forces' cost (`war::third::forces_cost_year`) for `end_years`
/// thousandths of a year, the war that stops; else nothing.
pub fn war_end(world: &GameWorld, p: &Proposal, party: &str, end_years: u32) -> Fixed {
    if end_years == 0 {
        return Fixed::ZERO;
    }
    let Some(me) = index_of(world, party) else {
        return Fixed::ZERO;
    };
    let others: Vec<u16> = if p.side_a.iter().any(|t| t == party) {
        &p.side_b
    } else {
        &p.side_a
    }
    .iter()
    .filter_map(|t| index_of(world, t))
    .collect();
    let at_war = world.war.conflicts.wars.iter().any(|w| {
        let theirs = if w.side_a.contains(&me) {
            &w.side_b
        } else if w.side_b.contains(&me) {
            &w.side_a
        } else {
            return false;
        };
        others.iter().any(|o| theirs.contains(o))
    });
    if !at_war {
        return Fixed::ZERO;
    }
    crate::war::third::forces_cost_year(world, me).mul_ratio(i64::from(end_years), 1000)
}

/// FN9: the members of `to`'s side of `p` without a player, `to` left out, each answering its
/// own part: the first that refuses, with the term that weighed most; `None` when all accept.
fn members_refuse(
    world: &GameWorld,
    cat: &ClauseCatalogue,
    p: &Pending,
    end_years: u32,
) -> Option<Option<ValueTerm>> {
    let side = if p.proposal.side_a.contains(&p.to) {
        &p.proposal.side_a
    } else {
        &p.proposal.side_b
    };
    for m in side.iter().filter(|m| **m != p.to && !is_player(world, m)) {
        let bonus = war_end(world, &p.proposal, m, end_years);
        let (answer, why) = respond_with(world, cat, &p.proposal, m, false, bonus);
        if answer != ProposalAnswer::Accept {
            return Some(why);
        }
    }
    None
}

/// [`week`]; with `own_victory_accepted` (IA14, `Switches::ai_peace`), the AI accepts the peace
/// that gives it its war's demand, or part of it, whatever the clause's account.
pub fn week_with(
    world: &mut GameWorld,
    cat: &ClauseCatalogue,
    date: Date,
    own_victory_accepted: bool,
) {
    week_full(world, cat, date, own_victory_accepted, 0);
}

/// [`week_with`]; with `end_years` above 0 (FN9, `Switches::coalition_peace`), the AI adds the end
/// of its war to the account of a proposal with an enemy, and a proposal accepted by `to` is
/// signed only when every member of its side without a player accepts its own part.
pub fn week_full(
    world: &mut GameWorld,
    cat: &ClauseCatalogue,
    date: Date,
    own_victory_accepted: bool,
    end_years: u32,
) {
    // Players' answers first, in the order given.
    let answers = std::mem::take(&mut world.treaties.table.answers);
    for (id, tag, answer) in answers {
        if let Some(i) = world
            .treaties
            .table
            .open
            .iter()
            .position(|p| p.id == id && p.to == tag)
        {
            let p = world.treaties.table.open.remove(i);
            let (answer, why) = coalition_answer(world, cat, &p, answer, None, end_years);
            settle_answer(world, cat, p, answer, why, date);
        }
    }
    // The AI answers what is addressed to it; deadlines lapse. A proposal outside the
    // catalogue's limits is not carried out (the table's screen refuses it before sending).
    let open = std::mem::take(&mut world.treaties.table.open);
    let mut keep = Vec::new();
    let gdp = Inputs::of(world).gdp;
    for p in open {
        let out = crate::treaty::limit_violations(cat, &p.proposal, &gdp);
        if let Some((ci, param)) = out.first() {
            close(
                world,
                &p,
                Outcome::Failed(format!("clause {ci}: {param} outside its limits")),
                date,
            );
        } else if !is_player(world, &p.to) {
            let (answer, why) = if own_victory_accepted && own_victory(world, &p) {
                (ProposalAnswer::Accept, None)
            } else {
                let bonus = war_end(world, &p.proposal, &p.to, end_years);
                respond_with(world, cat, &p.proposal, &p.to, p.round < MAX_ROUNDS, bonus)
            };
            // RV3d: between two AIs, the full price is not enough to sell land.
            let (answer, why) = if answer != ProposalAnswer::Refuse
                && !is_player(world, &p.from)
                && crate::land_offers::sellers(world, cat, &p.proposal)
                    .into_iter()
                    .any(|s| !crate::land_offers::ai_sells_to_ai(world, s))
            {
                (ProposalAnswer::Refuse, Some(ValueTerm::Territory))
            } else {
                (answer, why)
            };
            let (answer, why) = coalition_answer(world, cat, &p, answer, why, end_years);
            settle_answer(world, cat, p, answer, why, date);
        } else if date >= p.deadline {
            close(world, &p, Outcome::Lapsed, date);
        } else {
            keep.push(p);
        }
    }
    let mut open = keep;
    open.append(&mut world.treaties.table.open);
    world.treaties.table.open = open;
    // Denunciations.
    let denounce = std::mem::take(&mut world.treaties.table.denounce);
    for (agreement, tag) in denounce {
        denounce_one(world, agreement, &tag, date);
    }
    // The cooldown forgets what is older than its months (30 days to the month).
    let limit = Date::from_days(date.to_days() - i64::from(COOLDOWN_MONTHS) * 30);
    world.treaties.table.closed.retain(|c| c.date >= limit);
}

/// FN9: an acceptance by `to` stands only if the other members of its side accept their parts.
fn coalition_answer(
    world: &GameWorld,
    cat: &ClauseCatalogue,
    p: &Pending,
    answer: ProposalAnswer,
    why: Option<ValueTerm>,
    end_years: u32,
) -> (ProposalAnswer, Option<ValueTerm>) {
    if end_years == 0 || answer != ProposalAnswer::Accept {
        return (answer, why);
    }
    match members_refuse(world, cat, p, end_years) {
        Some(w) => (ProposalAnswer::Refuse, w),
        None => (answer, why),
    }
}

fn close(world: &mut GameWorld, p: &Pending, outcome: Outcome, date: Date) {
    world.treaties.table.closed.push(Closed {
        id: p.id,
        from: p.from.clone(),
        to: p.to.clone(),
        proposal: p.proposal.clone(),
        date,
        outcome,
    });
}

/// Signs open proposal `id` at once, as if its receiver had accepted it this week (IA16: two AIs
/// that both weighed it by the honour account).
pub fn sign_now(world: &mut GameWorld, cat: &ClauseCatalogue, id: u32, date: Date) {
    if let Some(i) = world.treaties.table.open.iter().position(|p| p.id == id) {
        let p = world.treaties.table.open.remove(i);
        settle_answer(world, cat, p, ProposalAnswer::Accept, None, date);
    }
}

fn settle_answer(
    world: &mut GameWorld,
    cat: &ClauseCatalogue,
    p: Pending,
    answer: ProposalAnswer,
    why: Option<ValueTerm>,
    date: Date,
) {
    // PG1: the cash may have gone since the proposal was sent.
    if answer == ProposalAnswer::Accept
        && let Some((tag, _)) = unpaid(world, cat, &p.proposal)
    {
        let why = format!("{tag} cannot pay it at sight");
        close(world, &p, Outcome::Failed(why), date);
        return;
    }
    match answer {
        ProposalAnswer::Accept => {
            let key = format!("agreement-{}", p.id);
            match crate::treaty_exec::settle(cat, &p.proposal, &key) {
                Ok(s) => {
                    let id = crate::treaty_exec::queue(world, &s, date.year);
                    close(world, &p, Outcome::Signed(id.unwrap_or(u32::MAX)), date);
                }
                Err(e) => close(world, &p, Outcome::Failed(e), date),
            }
        }
        ProposalAnswer::Refuse => close(world, &p, Outcome::Refused(why), date),
        ProposalAnswer::Counter(mut q) if p.round < MAX_ROUNDS => {
            // The counterproposal goes back with the sides swapped: `to` now proposes.
            std::mem::swap(&mut q.side_a, &mut q.side_b);
            for c in &mut q.clauses {
                swap_side(&mut c.giver);
                swap_side(&mut c.receiver);
            }
            let id = world.treaties.table.next_id;
            world.treaties.table.next_id += 1;
            close(world, &p, Outcome::Countered(id), date);
            world.treaties.table.open.push(Pending {
                id,
                from: p.to.clone(),
                to: p.from.clone(),
                proposal: q,
                sent: date,
                deadline: Date::from_days(date.to_days() + i64::from(DEADLINE_WEEKS) * 7),
                round: p.round + 1,
            });
        }
        ProposalAnswer::Counter(_) => close(world, &p, Outcome::Refused(why), date),
    }
}

fn swap_side(s: &mut crate::treaty::Side) {
    use crate::treaty::Side;
    let swapped = match &*s {
        Side::Senior => Side::Junior,
        Side::Junior => Side::Senior,
        other => other.clone(),
    };
    *s = swapped;
}

/// `tag` denounces agreement `agreement` (section 13, "Denunciar"): with notice, the agreement
/// ends when the notice runs out, without a breach; without notice it ends now, a breach of
/// every clause `tag` gives (valued at zero until the table prices each clause for the harmed).
fn denounce_one(world: &mut GameWorld, agreement: u32, tag: &str, date: Date) {
    denounce_valued(world, agreement, tag, date, Fixed::ZERO);
}

/// [`denounce_one`] with the breach of each defence or border guarantee `tag` gives valued at
/// `value` when there is no notice (FN16, `denounce`: the AI's forces' cost for a year).
pub fn denounce_valued(world: &mut GameWorld, agreement: u32, tag: &str, date: Date, value: Fixed) {
    let Some(a) = world.treaties.in_force(agreement) else {
        return;
    };
    if !a.side_a.iter().chain(&a.side_b).any(|t| t == tag) {
        return;
    }
    let (signed, notice) = (a.signed, a.notice_years);
    if notice > 0 {
        let end = (date.year - signed + i32::from(notice)).clamp(0, i32::from(u16::MAX)) as u16;
        if let Some(a) = world
            .treaties
            .agreements
            .iter_mut()
            .find(|a| a.id == agreement)
        {
            a.term_years = Some(a.term_years.map_or(end, |t| t.min(end)));
        }
        return;
    }
    let given: Vec<(usize, Fixed)> = a
        .kept
        .iter()
        .enumerate()
        .filter(|(_, c)| a.side(&c.giver).contains(&tag))
        .map(|(i, c)| {
            let v = if matches!(
                c.kind,
                crate::treaty::ClauseKind::Defence | crate::treaty::ClauseKind::BorderGuarantee
            ) {
                value
            } else {
                Fixed::ZERO
            };
            (i, v)
        })
        .collect();
    for (i, v) in given {
        world.treaties.record_breach(
            agreement,
            i,
            tag,
            v,
            date,
            crate::treaty::BreachCause::Denounced,
        );
    }
    world.treaties.end(agreement, date.year);
}

/// The weekly step of the table, on Mondays.
pub struct TableWeek {
    pub cat: std::sync::Arc<ClauseCatalogue>,
    /// IA14 (`Switches::ai_peace`): the AI accepts its own victory ([`own_victory`]).
    pub own_victory: bool,
    /// FN9 (`Switches::coalition_peace`): the end of the war in the account, thousandths of a
    /// year of the forces' cost, and every member answers; 0 off.
    pub end_years: u32,
}

impl System<GameWorld> for TableWeek {
    type Changes = ();

    fn name(&self) -> &'static str {
        "treaty-table"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Weekly(Weekday::Monday)
    }

    fn access(&self) -> Access {
        Access::new()
            .write(crate::treaty_system::TREATIES)
            .write(crate::econ::week::ECON)
            .write(crate::borders::op::BORDERS)
    }

    fn compute(&self, _ctx: &TickCtx, _world: &GameWorld) {}

    fn apply(&self, ctx: &TickCtx, _changes: (), world: &mut GameWorld) {
        let t = &world.treaties.table;
        if t.open.is_empty() && t.answers.is_empty() && t.denounce.is_empty() {
            return;
        }
        week_full(world, &self.cat, ctx.date, self.own_victory, self.end_years);
    }
}
