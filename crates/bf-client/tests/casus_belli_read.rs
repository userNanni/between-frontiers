//! The casus belli in a demand's draft (H4, `casus_belli`): Germany's draft of a demand of
//! Poland reads the claim on the Polish Corridor, its draft of Denmark reads none with the cost
//! of the rules; with the switch off, no cost is read.

use bf_sim::game::{GameCommand, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use bf_sim::war::casus_belli::Source;
use laplace_schelling::calendar::Date;

mod common;
use common::layout::root;

fn draft(rules: &str) -> (Session, bf_sim::game::Rules) {
    // The data read with the rules: the claims and the casus belli's setup load with them.
    let data = bf_sim::data::GameData::load_with(&root(), rules).expect("game data");
    let rules = data.rules();
    let mut s = Session::new(
        data.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(rules.clone()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "GER".into() });
    // The pairs are gathered once a month: a month in, as in the print.
    while s.clock().date < Date::new(1925, 2, 2) {
        s.sim.step();
    }
    (s, rules)
}

fn weigh(
    (s, r): &(Session, bf_sim::game::Rules),
    target: &str,
) -> bf_client::crisis_view::DraftWeighing {
    let demand = Proposal {
        side_a: vec!["GER".into()],
        side_b: vec![target.into()],
        clauses: vec![Clause {
            kind: ClauseKind::Payment {
                amount: laplace_schelling::Fixed::from_ratio(1, 1),
            },
            giver: Side::Junior,
            receiver: Side::Senior,
            until: None,
            note: None,
        }],
        term_years: None,
        notice_years: 0,
    };
    bf_client::crisis_view::weigh_draft(
        s.world(),
        "GER",
        r.crisis.as_deref(),
        r.war.as_ref().map(|(m, _)| m.as_ref()),
        r.casus_belli.as_deref(),
        target,
        &demand,
    )
    .expect("draft")
}

#[test]
fn the_draft_reads_the_claim_and_the_cost() {
    let s = draft("forces,crisis,relations,reputation,casus_belli");
    let pol = weigh(&s, "POL");
    assert_eq!(pol.source, Some(Source::Claim));
    assert!(pol.line.casus_belli);
    let den = weigh(&s, "DEN");
    assert_eq!(den.source, None);
    let (reputation, grudge, _) = den.cost.expect("the cost with the switch on");
    assert!(reputation > 0 && grudge > 0);
    let off = draft("forces,crisis");
    assert!(weigh(&off, "DEN").cost.is_none());
}
