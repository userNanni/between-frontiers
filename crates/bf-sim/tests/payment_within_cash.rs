//! PG1, a payment at sight within the cash (switch `payment_within_cash`, off;
//! docs/treaties.pt-BR.md, "À vista até onde o caixa vai"): a treaty signed at the table moves at
//! most the payer's cash plus a year of the deficit the budget rule allows it, except between
//! countries at war with each other (PG1a).

use std::path::PathBuf;
use std::sync::OnceLock;

use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use bf_sim::treaty::{Clause, ClauseCatalogue, ClauseKind, Proposal, Side, ValueTerm};
use bf_sim::treaty_table::{
    Outcome, ProposalAnswer, at_sight, pays_at_sight, respond, unpaid, week,
};
use bf_sim::war::WarOn;
use laplace_schelling::{Date, Fixed};

const D0: Date = Date::new(1925, 1, 5);

fn data() -> &'static GameData {
    static D: OnceLock<GameData> = OnceLock::new();
    D.get_or_init(|| {
        GameData::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
    })
}

fn cat(on: bool) -> ClauseCatalogue {
    let mut c = data().clauses.clone().unwrap();
    c.within_cash = on;
    c
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

fn pay(giver: Side, receiver: Side, amount: Fixed) -> Clause {
    Clause {
        kind: ClauseKind::Payment { amount },
        giver,
        receiver,
        until: None,
        note: None,
    }
}

fn proposal(clauses: Vec<Clause>) -> Proposal {
    Proposal {
        side_a: vec!["GBR".into()],
        side_b: vec!["FRA".into()],
        clauses,
        term_years: None,
        notice_years: 0,
    }
}

/// Britain pays France `amount`, sent and answered in the week.
fn britain_pays(w: &mut GameWorld, cat: &ClauseCatalogue, amount: Fixed) -> Outcome {
    let p = proposal(vec![pay(Side::Senior, Side::Junior, amount)]);
    let id = w.treaties.table.propose("GBR", "FRA", p, D0).unwrap();
    week(w, cat, D0);
    let closed = &w.treaties.table.closed;
    closed.iter().find(|c| c.id == id).unwrap().outcome.clone()
}

/// The limit is the cash and the year's deficit: 5 % of GDP without debt, nothing at 150 % of GDP,
/// and a treasury in the red has no cash.
#[test]
fn the_limit_is_the_cash_and_a_years_deficit() {
    let mut w = data().new_world();
    let g = index(&w, "GBR");
    let gdp = Fixed::from_int(1_000_000);
    let m = &mut w.econ.markets[g];
    m.gdp_last_year = gdp;
    m.treasury = Fixed::from_int(300);
    m.money = Default::default();
    let free = at_sight(&w, "GBR");
    assert_eq!(free.cash, Fixed::from_int(300));
    assert_eq!(free.credit, Fixed::from_int(50_000));
    w.econ.markets[g].money.debt_home = Fixed::from_int(750_000);
    assert_eq!(at_sight(&w, "GBR").credit, Fixed::from_int(25_000));
    w.econ.markets[g].money.debt_home = Fixed::from_int(2_000_000);
    w.econ.markets[g].treasury = Fixed::from_int(-300);
    assert_eq!(at_sight(&w, "GBR").total(), Fixed::ZERO);
}

/// Off, any amount leaves the treasury; on, up to the limit is signed, and past it nothing moves.
#[test]
fn past_the_limit_nothing_is_signed() {
    let start = data().new_world();
    let g = index(&start, "GBR");
    let limit = at_sight(&start, "GBR").total();
    assert!(limit > Fixed::ONE);
    let past = limit + Fixed::ONE;

    let mut w = start.clone();
    let before = w.econ.markets[g].treasury;
    assert!(matches!(
        britain_pays(&mut w, &cat(false), past),
        Outcome::Signed(_)
    ));
    assert_eq!(w.econ.markets[g].treasury, before - past);

    let mut w = start.clone();
    assert!(matches!(
        britain_pays(&mut w, &cat(true), past),
        Outcome::Failed(_)
    ));
    assert_eq!(w.econ.markets[g].treasury, before);

    let mut w = start.clone();
    assert!(matches!(
        britain_pays(&mut w, &cat(true), limit),
        Outcome::Signed(_)
    ));
    assert_eq!(w.econ.markets[g].treasury, before - limit);

    let p = proposal(vec![pay(Side::Senior, Side::Junior, past)]);
    assert_eq!(
        unpaid(&start, &cat(true), &p),
        Some(("GBR".to_string(), Fixed::ONE))
    );
    assert_eq!(unpaid(&start, &cat(false), &p), None);
}

/// Two payments of the same country count together.
#[test]
fn the_whole_treaty_counts() {
    let w = data().new_world();
    let part = at_sight(&w, "GBR").total().mul_ratio(3, 4);
    let one = pay(Side::Senior, Side::Junior, part);
    let c = cat(true);
    assert_eq!(unpaid(&w, &c, &proposal(vec![one.clone()])), None);
    assert!(unpaid(&w, &c, &proposal(vec![one.clone(), one])).is_some());
}

/// The AI asked for more than it has offers what it can pay, and only that.
#[test]
fn the_ai_offers_what_it_can_pay() {
    let mut w = data().new_world();
    let limit = at_sight(&w, "FRA").total();
    let g = index(&w, "GBR");
    w.econ.markets[g].treasury = limit * 10;
    let p = proposal(vec![
        pay(Side::Senior, Side::Junior, limit * 3),
        pay(Side::Junior, Side::Senior, limit * 2),
    ]);
    assert_eq!(
        respond(&w, &cat(false), &p, "FRA", true).0,
        ProposalAnswer::Accept
    );
    let (ProposalAnswer::Counter(q), _) = respond(&w, &cat(true), &p, "FRA", true) else {
        panic!("France does not counter");
    };
    let asked: Fixed = pays_at_sight(&w, &q, "FRA").iter().map(|(_, x)| *x).sum();
    assert!(asked <= limit && asked > limit - Fixed::ONE, "{asked:?}");
    assert_eq!(unpaid(&w, &cat(true), &q), None);
    // With no counterproposal left, it refuses for the money.
    assert_eq!(
        respond(&w, &cat(true), &p, "FRA", false),
        (ProposalAnswer::Refuse, Some(ValueTerm::Money))
    );
}

/// PG1a: what is paid to an enemy has no limit; what is paid to a third country still has.
#[test]
fn at_war_there_is_no_limit() {
    let mut w = data().new_world();
    let (gbr, fra) = (index(&w, "GBR") as u16, index(&w, "FRA") as u16);
    let past = at_sight(&w, "GBR").total() * 2;
    let p = proposal(vec![pay(Side::Senior, Side::Junior, past)]);
    let c = cat(true);
    assert!(unpaid(&w, &c, &p).is_some());
    w.war.conflicts.wars.push(WarOn {
        side_a: vec![gbr],
        side_b: vec![fra],
        demand: p.clone(),
        id: 0,
        crisis: 0,
        since: (1925, 1, 1),
    });
    assert_eq!(unpaid(&w, &c, &p), None);
    let mut third = p;
    third.side_b = vec!["ITA".into()];
    assert!(unpaid(&w, &c, &third).is_some());
}
