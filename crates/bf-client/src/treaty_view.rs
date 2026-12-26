//! The negotiation table (`docs/treaties.pt-BR.md`, section 13) for the journal: the proposals
//! that involve the player, open and closed, and the weighing of a draft on the table, by the
//! same reading the simulation's answer uses (`treaty_table::account` and `respond`), the
//! cooldown of a refused proposal (`blocked`), the clauses that sleep (`dormant`), the
//! parameters outside the catalogue's limits (`treaty::limit_violations`) and the clauses that
//! recognition forbids (`treaty::recognition_conflicts`). Read off the tick, in the simulation's
//! thread, when the table or the draft changes.

use std::collections::BTreeMap;

use bf_sim::game::GameWorld;
use bf_sim::treaty::{ClauseCatalogue, ClauseKind, Front, Proposal, Side, Valuation, ValueTerm};
use bf_sim::treaty_table::{self, Outcome, ProposalAnswer};
use laplace_schelling::Fixed;
use laplace_schelling::calendar::Date;

/// One party's account of a proposal, in real dollars (the reference units of the treaties).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Account {
    pub total: f64,
    /// Each term that is not zero, in the order of `ValueTerm::ALL`.
    pub terms: Vec<(ValueTerm, f64)>,
    /// The value of each clause for the party, by clause index.
    pub clauses: Vec<f64>,
}

impl Account {
    fn of(v: &Valuation, clauses: usize) -> Self {
        let f = |x: Fixed| x.to_f64_lossy();
        let mut by_clause = vec![0.0; clauses];
        for l in &v.lines {
            if let Some(c) = by_clause.get_mut(l.clause) {
                *c += f(l.value);
            }
        }
        Account {
            total: f(v.total),
            terms: ValueTerm::ALL
                .iter()
                .map(|t| (*t, f(v.term(*t))))
                .filter(|(_, x)| *x != 0.0)
                .collect(),
            clauses: by_clause,
        }
    }
}

/// What the other side would answer, by the account it will make.
#[derive(Clone, Debug, PartialEq)]
pub enum Likely {
    Accept,
    /// It would counter with this proposal (in the orientation it was sent).
    Counter(Proposal),
    /// It would refuse, for the term that weighed most.
    Refuse(Option<ValueTerm>),
}

/// PG1 (`Switches::payment_within_cash`): what a country that pays can pay at sight, for a payment
/// clause; there is none between countries at war with each other, where the limit does not hold.
#[derive(Clone, Debug, PartialEq)]
pub struct AtSightNote {
    pub payer: String,
    pub cash: f64,
    pub credit: f64,
    /// What this clause asks beyond the limit, once the payments before it are paid.
    pub over: Fixed,
}

/// What the table says of one clause of a draft.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClauseNote {
    /// The front it waits for: signed, shown, without effect.
    pub dormant: Option<Front>,
    /// Its parameters outside the catalogue's limits.
    pub limits: Vec<&'static str>,
    /// Recognition forbids it: the giver and the receiver do not recognise each other.
    pub unrecognised: bool,
    /// Who pays it at sight, and how far each can.
    pub at_sight: Vec<AtSightNote>,
    /// What of the payment would have to be a debt for every payer to be within its limit. The
    /// treaty splits both clauses equally among the payers, so the shortest one sets it.
    pub to_debt: Fixed,
}

/// A proposal weighed for the player: the draft on the table, or one the player received.
#[derive(Clone, Debug, PartialEq)]
pub struct Weighed {
    /// The other party.
    pub other: String,
    pub proposal: Proposal,
    pub me: Account,
    pub other_account: Account,
    /// The other side's likely answer (for a draft the player sends).
    pub likely: Option<Likely>,
    /// An identical proposal was refused or lapsed: when, and when it may come back.
    pub blocked: Option<(Date, Date)>,
    pub notes: Vec<ClauseNote>,
    /// FN9 (`Switches::coalition_peace`): the peace of two coalitions, member by member; empty
    /// for a proposal with one country a side or with the switch off.
    pub members: Vec<MemberPart>,
}

/// FN9: one member's part of the peace of two coalitions.
#[derive(Clone, Debug, PartialEq)]
pub struct MemberPart {
    pub tag: String,
    /// On the player's side of the proposal.
    pub mine: bool,
    /// The clauses that name it as giver or receiver (its own part); none: the war's end alone.
    pub clauses: Vec<usize>,
    /// Its account of the proposal, and what the war's end is worth to it on top, real dollars.
    pub account: f64,
    pub war_end: f64,
    /// For a member of the player's side without a player: whether it accepts its part (the
    /// peace is signed only if every one does), and if not, the term that weighed most.
    pub accepts: Option<(bool, Option<ValueTerm>)>,
}

impl Weighed {
    /// PG1: a treasury cannot pay at sight what the proposal asks of it, and it is not signed.
    pub fn unpaid(&self) -> bool {
        let over = |n: &ClauseNote| n.at_sight.iter().any(|a| a.over > Fixed::ZERO);
        self.notes.iter().any(over)
    }

    /// Why the draft cannot go: a clause outside its limits or forbidden by recognition, or the
    /// cooldown of an identical refusal (the key in `treaties.ftl`).
    pub fn refusal(&self) -> Option<&'static str> {
        if self.proposal.clauses.is_empty() {
            Some("table-refusal-empty")
        } else if self.notes.iter().any(|n| n.unrecognised) {
            Some("table-refusal-recognition")
        } else if self.notes.iter().any(|n| !n.limits.is_empty()) {
            Some("table-refusal-limits")
        } else if self.unpaid() {
            Some("table-refusal-at-sight")
        } else if self.blocked.is_some() {
            Some("table-refusal-cooldown")
        } else {
            None
        }
    }
}

fn index_of(world: &GameWorld, tag: &str) -> Option<u16> {
    world
        .countries
        .iter()
        .position(|(_, c)| c.tag == tag)
        .map(|i| i as u16)
}

/// Weighs `proposal` between the player `me` and `other`. `sending`: a draft the player would
/// send (side A is the player), with the other side's likely answer and the cooldown.
pub fn weigh(
    world: &GameWorld,
    cat: &ClauseCatalogue,
    me: &str,
    other: &str,
    proposal: &Proposal,
    sending: bool,
) -> Weighed {
    let n = proposal.clauses.len();
    let treaty_table::Inputs { gdp, live, .. } = treaty_table::Inputs::with(world, cat);
    let mut notes: Vec<ClauseNote> = proposal
        .clauses
        .iter()
        .map(|c| ClauseNote {
            dormant: cat.dormant(c.kind.key(), &live),
            ..ClauseNote::default()
        })
        .collect();
    for (ci, param) in bf_sim::treaty::limit_violations(cat, proposal, &gdp) {
        if let Some(note) = notes.get_mut(ci) {
            note.limits.push(param);
        }
    }
    for (ci, _, _) in
        bf_sim::treaty::recognition_conflicts(proposal, &world.treaties.recognition, cat, |t| {
            index_of(world, t)
        })
    {
        if let Some(note) = notes.get_mut(ci) {
            note.unrecognised = true;
        }
    }
    if cat.within_cash {
        for t in proposal.side_a.iter().chain(&proposal.side_b) {
            let limit = treaty_table::at_sight(world, t);
            let mut left = limit.total();
            for (ci, asked) in treaty_table::pays_at_sight(world, proposal, t) {
                let paid = asked.min(left);
                left -= paid;
                if paid < asked
                    && let ClauseKind::Payment { amount } = &proposal.clauses[ci].kind
                {
                    // A hair more, so that the split's rounding does not pass the limit again.
                    let fits = amount.mul_div(paid, asked) - Fixed::from_raw(1);
                    let rest = *amount - fits.max(Fixed::ZERO);
                    notes[ci].to_debt = notes[ci].to_debt.max(rest);
                }
                notes[ci].at_sight.push(AtSightNote {
                    payer: t.clone(),
                    cash: limit.cash.to_f64_lossy(),
                    credit: limit.credit.to_f64_lossy(),
                    over: asked - paid,
                });
            }
        }
    }
    let likely = (sending && n > 0).then(|| {
        match treaty_table::respond(world, cat, proposal, other, true) {
            (ProposalAnswer::Accept, _) => Likely::Accept,
            (ProposalAnswer::Counter(q), _) => Likely::Counter(q),
            (ProposalAnswer::Refuse, why) => Likely::Refuse(why),
        }
    });
    Weighed {
        other: other.to_owned(),
        me: Account::of(&treaty_table::account(world, cat, proposal, me), n),
        other_account: Account::of(&treaty_table::account(world, cat, proposal, other), n),
        likely,
        blocked: if sending {
            treaty_table::blocked(world, me, other, proposal)
        } else {
            None
        },
        notes,
        members: Vec::new(),
        proposal: proposal.clone(),
    }
}

/// The parties a clause's side names in `p`.
fn named<'a>(p: &'a Proposal, s: &'a bf_sim::treaty::Side) -> &'a [String] {
    use bf_sim::treaty::Side;
    match s {
        Side::Senior => &p.side_a,
        Side::Junior => &p.side_b,
        Side::All => &[],
        Side::Parties(v) => v,
    }
}

/// FN9: each member's part of `p` as the player `me` reads it, with `end_years` (thousandths of a
/// year of the forces' cost, `support.end_years`) for the war's end; empty off or for a proposal
/// with one country a side.
pub fn members(
    world: &GameWorld,
    cat: &ClauseCatalogue,
    me: &str,
    p: &Proposal,
    end_years: u32,
) -> Vec<MemberPart> {
    if end_years == 0 || (p.side_a.len() < 2 && p.side_b.len() < 2) {
        return Vec::new();
    }
    let mine_a = p.side_a.iter().any(|t| t == me);
    let player = world
        .player
        .and_then(|id| world.countries.get(id))
        .map(|c| c.tag.clone());
    let f = |x: Fixed| x.to_f64_lossy();
    let mut out = Vec::new();
    for (in_a, side) in [(true, &p.side_a), (false, &p.side_b)] {
        for t in side {
            let mine = in_a == mine_a;
            let clauses = p
                .clauses
                .iter()
                .enumerate()
                .filter(|(_, c)| {
                    named(p, &c.giver).contains(t) || named(p, &c.receiver).contains(t)
                })
                .map(|(i, _)| i)
                .collect();
            let bonus = treaty_table::war_end(world, p, t, end_years);
            let accepts = (mine && Some(t) != player.as_ref()).then(|| {
                let (answer, why) = treaty_table::respond_with(world, cat, p, t, false, bonus);
                (answer == ProposalAnswer::Accept, why)
            });
            out.push(MemberPart {
                tag: t.clone(),
                mine,
                clauses,
                account: f(treaty_table::account(world, cat, p, t).total),
                war_end: f(bonus),
                accepts,
            });
        }
    }
    out
}

/// A proposal waiting for an answer, sent by the player or to it.
#[derive(Clone, Debug, PartialEq)]
pub struct OpenLine {
    pub id: u32,
    pub from: String,
    pub to: String,
    pub sent: Date,
    pub deadline: Date,
    /// 1 for a proposal, 2 and 3 for counterproposals.
    pub round: u8,
    /// Weighed for the player (no likely answer: the player answers, or the AI does next week).
    pub weighed: Weighed,
    /// The land bought or sold in peace, with its price (`Switches::land_price`).
    pub land: Option<LandSold>,
}

/// A sale of land on the table (RV3c), in real dollars.
#[derive(Clone, Debug, PartialEq)]
pub struct LandSold {
    /// State keys.
    pub states: Vec<String>,
    /// Whoever proposed is the buyer.
    pub buys: bool,
    /// What the land is worth by the rule of the price.
    pub price: f64,
    /// The years of the land's product the price is.
    pub years: u16,
    /// What is paid at once; 0 when it is paid otherwise.
    pub cash: f64,
    /// The player's treasury now.
    pub treasury: f64,
    pub why: Option<bf_sim::land_offers::Why>,
}

/// The land for sale that `p`, sent by `from`, moves in peace; `None` without a price.
fn land_sold(
    world: &GameWorld,
    cat: &ClauseCatalogue,
    me: &str,
    p: &treaty_table::Pending,
) -> Option<LandSold> {
    let index = |t: &str| world.countries.iter().position(|(_, c)| c.tag == t);
    let one = |s: &Side| match s {
        Side::Senior => p.proposal.side_a.first(),
        Side::Junior => p.proposal.side_b.first(),
        _ => None,
    };
    let (states, seller, buyer) = p.proposal.clauses.iter().find_map(|c| match &c.kind {
        ClauseKind::CedeStates { states } => Some((states, one(&c.giver)?, one(&c.receiver)?)),
        _ => None,
    })?;
    let (s, b) = (index(seller)? as u16, index(buyer)? as u16);
    if states.is_empty() || world.war.conflicts.at_war(s, b) {
        return None;
    }
    let price: Fixed = states
        .iter()
        .map(|k| treaty_table::land_worth(world, cat, s, k))
        .sum::<Option<Fixed>>()?;
    let cash: Fixed = p
        .proposal
        .clauses
        .iter()
        .filter_map(|c| match c.kind {
            ClauseKind::Payment { amount } if one(&c.giver) == Some(buyer) => Some(amount),
            _ => None,
        })
        .sum();
    Some(LandSold {
        states: states.clone(),
        buys: p.from == *buyer,
        price: price.to_f64_lossy(),
        years: cat.land_lock.as_ref()?.sale.as_ref()?.rule.years,
        cash: cash.to_f64_lossy(),
        treasury: world.econ.markets.get(index(me)?)?.treasury.to_f64_lossy(),
        why: bf_sim::land_offers::why(world, cat, &p.proposal, &p.from, p.sent),
    })
}

/// How long the journal lists a closed proposal: the simulation's cooldown, 30 days to the month.
const CLOSED_DAYS: i64 = treaty_table::COOLDOWN_MONTHS as i64 * 30;

/// A proposal of the player's closed in the last months.
#[derive(Clone, Debug, PartialEq)]
pub struct ClosedLine {
    pub id: u32,
    pub from: String,
    pub to: String,
    pub date: Date,
    pub outcome: Outcome,
}

/// The table as the journal shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct TableView {
    /// The country the table was read for (the one played now).
    pub me: String,
    /// Proposals to the player: it accepts, refuses or counters before the deadline.
    pub incoming: Vec<OpenLine>,
    /// Proposals of the player waiting for the other side (it answers on Monday).
    pub outgoing: Vec<OpenLine>,
    /// The player's proposals closed in the last months, the newest first.
    pub closed: Vec<ClosedLine>,
    /// Each country's GDP of the last year, real dollars: the base of the parameters given as a
    /// share of GDP.
    pub gdp: BTreeMap<String, f64>,
    /// Weeks the other side has to answer.
    pub deadline_weeks: u16,
    pub signature: Signature,
}

/// What the table looked like when read: the week, the ids handed out, the open and the closed.
pub type Signature = (i64, u32, usize, usize);

pub fn signature(world: &GameWorld, date: Date) -> Signature {
    let t = &world.treaties.table;
    (
        date.to_days().div_euclid(7),
        t.next_id,
        t.open.len(),
        t.closed.len(),
    )
}

/// The table of the player's country; `None` without a player.
/// `end_years`: FN9's war's end in the account (`support.end_years`; 0 with `coalition_peace`
/// off).
pub fn read(
    world: &GameWorld,
    me: &str,
    cat: &ClauseCatalogue,
    date: Date,
    end_years: u32,
) -> Option<TableView> {
    let t = &world.treaties.table;
    let line = |p: &treaty_table::Pending, other: &str| OpenLine {
        id: p.id,
        from: p.from.clone(),
        to: p.to.clone(),
        sent: p.sent,
        deadline: p.deadline,
        round: p.round,
        weighed: Weighed {
            members: members(world, cat, me, &p.proposal, end_years),
            ..weigh(world, cat, me, other, &p.proposal, false)
        },
        land: land_sold(world, cat, me, p),
    };
    let incoming = t
        .open
        .iter()
        .filter(|p| p.to == me)
        .map(|p| line(p, &p.from))
        .collect();
    let outgoing = t
        .open
        .iter()
        .filter(|p| p.from == me)
        .map(|p| line(p, &p.to))
        .collect();
    let closed = t
        .closed
        .iter()
        .rev()
        .filter(|c| c.from == me || c.to == me)
        // The simulation forgets them only in a week with something on the table.
        .filter(|c| date.to_days() - c.date.to_days() <= CLOSED_DAYS)
        .map(|c| ClosedLine {
            id: c.id,
            from: c.from.clone(),
            to: c.to.clone(),
            date: c.date,
            outcome: c.outcome.clone(),
        })
        .collect();
    Some(TableView {
        me: me.to_owned(),
        incoming,
        outgoing,
        closed,
        gdp: treaty_table::Inputs::of(world)
            .gdp
            .into_iter()
            .map(|(t, g)| (t, g.to_f64_lossy()))
            .collect(),
        deadline_weeks: treaty_table::DEADLINE_WEEKS,
        signature: signature(world, date),
    })
}
