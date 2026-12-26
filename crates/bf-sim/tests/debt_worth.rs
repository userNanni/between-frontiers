//! `Switches::debt_worth_by_flow` (docs/treaties.pt-BR.md, "Quanto vale a dívida"): the creditor
//! weighs a revision of the Dawes debt by what the ledger will pay.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use bf_sim::treaty::{Clause, ClauseCatalogue, ClauseKind, DebtTerms, Proposal, Side};
use bf_sim::treaty_table::account;
use laplace_schelling::Fixed;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

/// The start, in the first year of service.
fn start(d: &GameData) -> (GameWorld, ClauseCatalogue) {
    let mut w = d.new_world();
    w.econ.ledger.year = 1925;
    let cat = d.rules().treaties.unwrap().clauses.clone().unwrap();
    (w, (*cat).clone())
}

/// The terms Germany has with France today.
fn terms(w: &GameWorld) -> DebtTerms {
    let at = |t: &str| w.countries.iter().position(|(_, c)| c.tag == t).unwrap() as u16;
    let d = w
        .econ
        .ledger
        .debts
        .iter()
        .find(|d| d.debtor == at("GER") && d.creditor == at("FRA"))
        .unwrap();
    DebtTerms {
        principal: d.principal,
        rate: d.rate,
        annuity: d.annuity,
        years: d.years_left,
        currency: d.currency,
        deferrable: d.deferrable,
        transfer_cap: d.transfer_cap,
        pledge: d.pledge,
        contingent: d.contingent,
        grace_years: 0,
    }
}

/// What France counts for giving Germany `terms`.
fn france(w: &GameWorld, cat: &ClauseCatalogue, terms: DebtTerms) -> Fixed {
    let p = Proposal {
        side_a: vec!["GER".into()],
        side_b: vec!["FRA".into()],
        clauses: vec![Clause {
            kind: ClauseKind::ReviseDebt {
                treaty: "dawes_plan".into(),
                terms,
            },
            giver: Side::Junior,
            receiver: Side::Senior,
            until: None,
            note: None,
        }],
        term_years: None,
        notice_years: 0,
    };
    account(w, cat, &p, "FRA").total
}

#[test]
fn the_principal_counts_only_with_the_switch() {
    for (rules, counts) in [
        ("negotiation", false),
        ("negotiation,debt_worth_by_flow", true),
    ] {
        let (w, cat) = start(&data(rules));
        assert_eq!(
            france(&w, &cat, terms(&w)),
            Fixed::ZERO,
            "{rules}: no change"
        );
        let mut t = terms(&w);
        t.principal = t.principal / 10;
        assert_eq!(france(&w, &cat, t) < Fixed::ZERO, counts, "{rules}");
    }
}

#[test]
fn the_steps_ahead_make_the_first_payment_a_bad_price() {
    // Today's payment fixed for good, out of the schedule: even, without the steps ahead; a loss
    // with them. One thousandth more, so that the payment differs from the schedule's.
    let fixed = |rules: &str| {
        let (w, cat) = start(&data(rules));
        let mut t = terms(&w);
        t.annuity += t.annuity / 1000;
        france(&w, &cat, t)
    };
    assert!(fixed("negotiation,debt_worth_by_flow") > Fixed::ZERO);
    assert!(fixed("negotiation,debt_worth_by_flow,annuity_steps") < Fixed::ZERO);
}

#[test]
fn a_debtor_past_the_limit_gets_relief_and_one_far_from_it_does_not() {
    let (mut w, cat) = start(&data("negotiation,debt_worth_by_flow"));
    let ger = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "GER")
        .unwrap();
    let service = w.econ.ledger.yearly_service(ger as u16, 1925);
    let mut half = terms(&w);
    half.annuity = half.annuity / 2;
    // The service at a tenth of the revenue, then at two fifths: France's share is over half of
    // it, so that halving hers takes the whole under the limit of 30 %.
    w.econ.markets[ger].money.debt_fx = Fixed::ZERO;
    w.econ.markets[ger].money.exchange_rate = w.econ.markets[ger].money.parity;
    w.econ.markets[ger].budget.revenue_avg = service * 10 / 52;
    assert!(france(&w, &cat, half.clone()) < Fixed::ZERO);
    w.econ.markets[ger].budget.revenue_avg = service * 5 / 2 / 52;
    assert!(france(&w, &cat, half) > Fixed::ZERO);
}
