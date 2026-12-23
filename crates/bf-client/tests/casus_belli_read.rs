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

/// The claim by name and deadline, and the peace of the treaties signed at the table.
#[test]
fn the_causes_and_the_peace_read_by_name() {
    use bf_client::crisis_view::{CauseLine, causes};
    use bf_sim::treaty::{Agreement, AgreementStatus};
    let (mut s, r) = draft("forces,crisis,relations,reputation,casus_belli");
    let date = s.clock().date;
    let index = |s: &Session, tag: &str| {
        let mut all = s.world().countries.iter();
        all.position(|(_, c)| c.tag == tag).expect("the country") as u16
    };
    let (pol, den) = (index(&s, "POL"), index(&s, "DEN"));
    let all = causes(s.world(), r.casus_belli.as_deref(), date, "GER");
    let claim = all.iter().find(|(to, _)| *to == pol).map(|(_, c)| c);
    let Some(CauseLine::Claim { until, states }) = claim else {
        panic!("no claim on Poland: {all:?}");
    };
    assert_eq!((*until, states.len()), (Some(1934), 1));
    assert!(all.iter().all(|(to, _)| *to != den));
    // One treaty in force, one ended in 1924: held for sixty months, to November 1929
    // (`AgreementLine::peace_until`).
    let (jap, sov) = (index(&s, "JAP"), index(&s, "SOV"));
    let treaty = |id: u32, other: &str, status| Agreement {
        id,
        key: format!("agreement-{id}"),
        side_a: vec![other.into()],
        side_b: vec!["GER".into()],
        signed: 1922,
        term_years: None,
        notice_years: 0,
        kept: Vec::new(),
        status,
    };
    let t = &mut s.sim.world_mut().treaties;
    t.agreements = vec![treaty(9001, "JAP", AgreementStatus::InForce)];
    t.ended = vec![treaty(9002, "SOV", AgreementStatus::Ended { year: 1924 })];
    let held = bf_client::agreements_view::held_pairs(s.world(), "GER", date, 60);
    assert_eq!(held.len(), 2);
    assert!(held.contains(&(jap, None)));
    assert!(held.contains(&(sov, Some((1929, 11)))), "{held:?}");
}
