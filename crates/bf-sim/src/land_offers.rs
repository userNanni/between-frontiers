//! The AI that proposes to buy or sell land in peace (RV3c; switch `land_price`, with
//! `negotiation`; `docs/treaties.pt-BR.md`, "A IA que propõe compra e venda").
//!
//! - The historical cases of `data/diplomacy/land_sales.ron`: the buyer proposes once, in the
//!   month of the case, if both countries exist and are at peace with each other and the seller
//!   still holds the land. The case gives the proposal, never the answer.
//! - Outside them, on the AI's turn: a country in arrears with another government offers it land;
//!   one with an open claim on land for sale offers to buy it.
//!
//! The brakes hold by the calendar, with nothing kept in the world: a country has its turn every
//! [`TURN_YEARS`], a state every second turn, and a player gets the first offer of the year.
//! A proposal is always of the proposer's own land or for the holder's, never an ally's.

use std::sync::Arc;

use laplace_schelling::schedule::{Access, Cadence, System, TickCtx};
use laplace_schelling::{Date, Fixed};
use serde::{Deserialize, Serialize};

use crate::game::GameWorld;
use crate::scenario::Tag;
use crate::treaty::{
    Clause, ClauseCatalogue, ClauseKind, DebtTerms, InterstateDebt, LandSale, Obligation, Proposal,
    Side, limit_violations, present_value,
};
use crate::treaty_table::{Inputs, account, discount, land_worth};

/// DESIGN VALUE: years between two turns of a country to propose; a state comes up every second
/// turn at most.
pub const TURN_YEARS: i32 = 5;

/// How the buyer of a historical case pays.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pays {
    Cash,
    /// Less of what the seller owes it by this treaty.
    DebtRelief(String),
}

/// A historical offer of land (`cases` of `land_sales.ron`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LandCase {
    pub key: String,
    /// Tags of 1925.
    pub buyer: Tag,
    pub seller: Tag,
    pub states: Vec<String>,
    pub year: i32,
    pub month: u8,
    pub pays: Pays,
    /// With the page (HR12).
    pub source: String,
}

/// Why an offer of land is on the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// A historical case.
    History,
    /// The buyer claims the land.
    Claim,
    /// The seller is in arrears with the buyer.
    Arrears,
}

/// A proposal to put on the table: from, to, what.
type Offer = (u16, u16, Proposal);

fn index(world: &GameWorld, tag: &str) -> Option<u16> {
    let i = world.countries.iter().position(|(_, c)| c.tag == tag)?;
    Some(i as u16)
}

fn tag(world: &GameWorld, i: u16) -> Option<&Tag> {
    world
        .countries
        .iter()
        .nth(usize::from(i))
        .map(|(_, c)| &c.tag)
}

fn player(world: &GameWorld) -> Option<u16> {
    let i = world
        .countries
        .iter()
        .position(|(id, _)| Some(id) == world.player)?;
    Some(i as u16)
}

/// What `debtor` owes `creditor` and has not paid when due.
fn arrears(world: &GameWorld, debtor: u16, creditor: u16) -> Fixed {
    let of = |d: &&InterstateDebt| {
        d.debtor == debtor && d.creditor == creditor && d.status == Obligation::Open
    };
    world
        .econ
        .ledger
        .debts
        .iter()
        .filter(of)
        .map(|d| d.arrears)
        .sum()
}

/// RV3d (owner, 2026-12-23, option B): whether AI `seller` sells land to another AI at the
/// full price. Only in arrears with another government. The one place of this rule.
pub fn ai_sells_to_ai(world: &GameWorld, seller: u16) -> bool {
    world
        .econ
        .ledger
        .debts
        .iter()
        .any(|d| d.debtor == seller && d.status == Obligation::Open && d.arrears > Fixed::ZERO)
}

/// Who gives land for sale by `p`, in peace and by itself.
pub(crate) fn sellers(world: &GameWorld, cat: &ClauseCatalogue, p: &Proposal) -> Vec<u16> {
    (0..p.clauses.len())
        .filter(|&i| crate::treaty_table::land_sold(world, cat, p, i).is_some())
        .filter_map(|i| {
            let giver = crate::treaty::side_members(&p.clauses[i].giver, p);
            index(world, giver.first()?)
        })
        .collect()
}

/// `buyer` (side A) takes `states` of `seller` (side B) for `pay`.
fn proposal(buyer: &str, seller: &str, states: Vec<String>, pay: ClauseKind) -> Proposal {
    let clause = |kind, giver, receiver| Clause {
        kind,
        giver,
        receiver,
        until: None,
        note: None,
    };
    Proposal {
        side_a: vec![buyer.into()],
        side_b: vec![seller.into()],
        clauses: vec![
            clause(
                ClauseKind::CedeStates { states },
                Side::Junior,
                Side::Senior,
            ),
            clause(pay, Side::Senior, Side::Junior),
        ],
        term_years: None,
        notice_years: 0,
    }
}

/// The purchase paid at once, at the price of the land, with the hair of difference that lets
/// `signs`, the side that answers, sign. `None` outside the catalogue's limits.
fn in_cash(
    world: &GameWorld,
    cat: &ClauseCatalogue,
    (buyer, seller): (u16, u16),
    states: &[String],
    signs: u16,
) -> Option<Proposal> {
    let price: Fixed = states
        .iter()
        .map(|k| land_worth(world, cat, seller, k))
        .sum::<Option<Fixed>>()?;
    let (b, s, who) = (tag(world, buyer)?, tag(world, seller)?, tag(world, signs)?);
    let hair = if signs == seller { 1 } else { -1 };
    let pay = ClauseKind::Payment { amount: price };
    let mut p = proposal(b, s, states.to_vec(), pay);
    // The buyer's broken word discounts its payment: a few rounds close the seller's account.
    for _ in 0..8 {
        let total = account(world, cat, &p, who).total;
        if total > Fixed::ZERO {
            break;
        }
        if let ClauseKind::Payment { amount } = &mut p.clauses[1].kind {
            *amount += (Fixed::from_raw(1) - total) * Fixed::from_int(hair);
        }
    }
    closes(world, cat, p, who)
}

/// The purchase paid with less of the debt the seller owes the buyer by `treaty`.
fn by_relief(
    world: &GameWorld,
    cat: &ClauseCatalogue,
    (buyer, seller): (u16, u16),
    states: &[String],
    treaty: &str,
) -> Option<Proposal> {
    let mut lines = world.econ.ledger.debts.iter().filter(|d| {
        d.debtor == seller
            && d.creditor == buyer
            && d.treaty == treaty
            && d.status == Obligation::Open
            && d.years_left > 0
    });
    let (d, None) = (lines.next()?, lines.next()) else {
        return None;
    };
    let price: Fixed = states
        .iter()
        .map(|k| land_worth(world, cat, seller, k))
        .sum::<Option<Fixed>>()?;
    let (b, s) = (tag(world, buyer)?, tag(world, seller)?);
    // What one a year is worth for the years left.
    let one = present_value(Fixed::ONE, discount(), d.years_left);
    let cut = price / one;
    let terms = |annuity: Fixed| DebtTerms {
        principal: d.principal.mul_div(annuity, d.annuity),
        rate: d.rate,
        annuity,
        years: d.years_left,
        currency: d.currency,
        deferrable: d.deferrable,
        transfer_cap: d.transfer_cap,
        pledge: d.pledge,
        contingent: d.contingent,
        grace_years: 0,
    };
    let mut left = d.annuity - cut;
    for _ in 0..8 {
        if left <= Fixed::ZERO {
            return None;
        }
        let pay = ClauseKind::ReviseDebt {
            treaty: treaty.into(),
            terms: terms(left),
        };
        let p = proposal(b, s, states.to_vec(), pay);
        let total = account(world, cat, &p, s).total;
        if total > Fixed::ZERO {
            return closes(world, cat, p, s);
        }
        left -= Fixed::from_raw(1) - total / one;
    }
    None
}

/// `p` when `who` signs it, it is inside the catalogue's limits and the payer has the cash for it
/// (PG1, `payment_within_cash`).
fn closes(world: &GameWorld, cat: &ClauseCatalogue, p: Proposal, who: &str) -> Option<Proposal> {
    (account(world, cat, &p, who).total > Fixed::ZERO
        && limit_violations(cat, &p, &Inputs::of(world).gdp).is_empty()
        && crate::treaty_table::unpaid(world, cat, &p).is_none())
    .then_some(p)
}

/// The cases of this month.
fn cases(world: &GameWorld, cat: &ClauseCatalogue, sale: &LandSale, date: Date) -> Vec<Offer> {
    sale.rule
        .cases
        .iter()
        .filter(|c| (c.year, c.month) == (date.year, date.month))
        .filter_map(|c| {
            let (buyer, seller) = (index(world, &c.buyer)?, index(world, &c.seller)?);
            if player(world) == Some(buyer) || world.war.conflicts.at_war(buyer, seller) {
                return None;
            }
            let states: Vec<String> = c
                .states
                .iter()
                .filter(|k| land_worth(world, cat, seller, k).is_some())
                .cloned()
                .collect();
            if states.is_empty() {
                return None;
            }
            let p = match &c.pays {
                Pays::Cash => in_cash(world, cat, (buyer, seller), &states, seller),
                Pays::DebtRelief(t) => by_relief(world, cat, (buyer, seller), &states, t),
            }?;
            Some((buyer, seller, p))
        })
        .collect()
}

/// Whether a historical case of the same buyer is too near `year` for another offer, or one of
/// the same land.
fn near_a_case(sale: &LandSale, by: &str, key: &str, year: i32) -> bool {
    sale.rule.cases.iter().any(|c| {
        let years = (c.year - year).abs();
        (c.buyer == by && years < TURN_YEARS)
            || (c.states.iter().any(|k| k == key) && years < 2 * TURN_YEARS)
    })
}

/// The offers of the countries whose turn is `year`, at most one each, in country order.
fn turns(world: &GameWorld, cat: &ClauseCatalogue, sale: &LandSale, year: i32) -> Vec<Offer> {
    let me = player(world);
    let n = world.countries.iter().count() as u16;
    let mut out = Vec::new();
    for ci in (0..n).filter(|&c| Some(c) != me && (year + i32::from(c)) % TURN_YEARS == 0) {
        let Some(by) = tag(world, ci) else { continue };
        let turn = (year + i32::from(ci)) / TURN_YEARS;
        let up = |key: &str| {
            sale.ids
                .get(key)
                .is_some_and(|&id| (turn + i32::from(id)) % 2 == 0)
                && !near_a_case(sale, by, key, year)
        };
        if let Some(o) = sells(world, cat, sale, ci, &up).or_else(|| {
            // The first open claim on land for sale whose holder still has it.
            sale.claims
                .iter()
                .filter(|c| {
                    c.claimant == *by && c.from <= year && c.until.is_none_or(|u| u >= year)
                })
                .find_map(|c| {
                    let holder = index(world, &c.holder)?;
                    if holder == ci || world.war.conflicts.at_war(ci, holder) {
                        return None;
                    }
                    let key = c.states.iter().find(|k| up(k))?;
                    let states = std::slice::from_ref(key);
                    let p = in_cash(world, cat, (ci, holder), states, holder)?;
                    Some((ci, holder, p))
                })
        }) {
            out.push(o);
        }
    }
    out
}

/// What `seller`, in arrears, offers the government it owes most: the cheapest land that covers
/// the arrears, or the dearest it has.
fn sells(
    world: &GameWorld,
    cat: &ClauseCatalogue,
    sale: &LandSale,
    seller: u16,
    up: &dyn Fn(&str) -> bool,
) -> Option<Offer> {
    if !ai_sells_to_ai(world, seller) {
        return None;
    }
    let n = world.countries.iter().count() as u16;
    let (owed, buyer) = (0..n)
        .filter(|&c| c != seller && !world.war.conflicts.at_war(seller, c))
        .map(|c| (arrears(world, seller, c), c))
        .filter(|(a, _)| *a > Fixed::ZERO)
        .max_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)))?;
    let mut land: Vec<(Fixed, &String)> = sale
        .ids
        .keys()
        .filter(|k| up(k))
        .filter_map(|k| Some((land_worth(world, cat, seller, k)?, k)))
        .collect();
    land.sort();
    let (_, key) = land
        .iter()
        .find(|(v, _)| *v >= owed)
        .or_else(|| land.last())?;
    let states = std::slice::from_ref(*key);
    let p = in_cash(world, cat, (buyer, seller), states, buyer)?;
    Some((seller, buyer, p))
}

/// The offers of the month: the historical cases first, and in January the turns. A player gets
/// one a year at most, a case of any month of the year before the others.
pub fn offers(world: &GameWorld, cat: &ClauseCatalogue, date: Date) -> Vec<Offer> {
    let Some(sale) = cat.land_lock.as_ref().and_then(|l| l.sale.as_ref()) else {
        return Vec::new();
    };
    let mut out = cases(world, cat, sale, date);
    if date.month == 1 {
        let me = player(world);
        let to_me = |t: &str| me.and_then(|m| tag(world, m)).is_some_and(|x| x == t);
        let mut full = sale
            .rule
            .cases
            .iter()
            .any(|c| c.year == date.year && to_me(&c.seller));
        for o in turns(world, cat, sale, date.year) {
            if Some(o.1) == me && std::mem::replace(&mut full, true) {
                continue;
            }
            out.push(o);
        }
    }
    out
}

/// Why `p`, proposed by `from` in `date`, offers land: for the screen. `None` when it does not.
pub fn why(
    world: &GameWorld,
    cat: &ClauseCatalogue,
    p: &Proposal,
    from: &str,
    date: Date,
) -> Option<Why> {
    let sale = cat.land_lock.as_ref()?.sale.as_ref()?;
    let seller = *sellers(world, cat, p).first()?;
    let me = index(world, from)?;
    if me == seller {
        return ai_sells_to_ai(world, seller).then_some(Why::Arrears);
    }
    let keys: Vec<&String> = p
        .clauses
        .iter()
        .filter_map(|c| match &c.kind {
            ClauseKind::CedeStates { states } => Some(states),
            _ => None,
        })
        .flatten()
        .collect();
    let has = |states: &[String]| keys.iter().any(|k| states.contains(k));
    if sale
        .rule
        .cases
        .iter()
        .any(|c| c.buyer == from && (c.year, c.month) == (date.year, date.month) && has(&c.states))
    {
        return Some(Why::History);
    }
    sale.claims
        .iter()
        .any(|c| c.claimant == from && has(&c.states))
        .then_some(Why::Claim)
}

/// The monthly step, before the week's answers.
pub struct LandOffers {
    pub clauses: Arc<ClauseCatalogue>,
}

impl System<GameWorld> for LandOffers {
    type Changes = Vec<Offer>;

    fn name(&self) -> &'static str {
        "land_offers"
    }

    fn cadence(&self) -> Cadence {
        Cadence::Monthly { day: 7 }
    }

    fn access(&self) -> Access {
        Access::new()
            .read(crate::econ::week::ECON)
            .read(crate::war::state::WAR)
            .read(crate::treaty_system::TREATIES)
            .write(crate::treaty_system::TREATIES)
    }

    fn compute(&self, ctx: &TickCtx, world: &GameWorld) -> Self::Changes {
        offers(world, &self.clauses, ctx.date)
    }

    fn apply(&self, ctx: &TickCtx, changes: Self::Changes, world: &mut GameWorld) {
        for (from, to, p) in changes {
            let (Some(from), Some(to)) = (tag(world, from).cloned(), tag(world, to).cloned())
            else {
                continue;
            };
            world.treaties.table.propose(&from, &to, p, ctx.date);
        }
    }
}
