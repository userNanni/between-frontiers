//! Switch `claim_treaty` (RV1, `docs/relations.pt-BR.md`, "Reivindicações"): while the claimant
//! recognises the target's border by an agreement in force, its claim does not weigh; it returns
//! when the agreement ends or either breaks it against the other. Off, the clause does not touch
//! the claim.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use bf_sim::treaty::{Agreement, AgreementStatus, BreachCause, Clause, ClauseKind, Side};
use bf_sim::war::casus_belli::{Source, gather};
use laplace_schelling::{Date, Fixed};

const BASE: &str = "war,crisis,forces,reputation,casus_belli";

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

/// Germany's claim on the Polish Corridor in 1926: (the claim's term of the pair's hostility,
/// whether it is a casus belli).
fn weighs(d: &GameData, w: &GameWorld) -> (i32, bool) {
    let (ger, pol) = (index(w, "GER"), index(w, "POL"));
    let s = d.relations_setup().unwrap();
    let rel = bf_sim::relations::measure(&s, &d.catalogue, w, d.community_table.as_deref(), 1926);
    let open = gather(&d.rules().casus_belli.unwrap(), w, Date::new(1926, 1, 1));
    (
        rel.pair(ger, pol).map_or(0, |p| p.terms.claim),
        open.contains(&(ger, pol, Source::Claim)),
    )
}

/// `giver` recognises `receiver`, with or without the border, in a treaty of 1925.
fn recognise(w: &mut GameWorld, giver: &str, receiver: &str, border: bool, until: bool) -> u32 {
    w.treaties.sign(Agreement {
        id: 0,
        key: "test".into(),
        side_a: vec![giver.into()],
        side_b: vec![receiver.into()],
        signed: 1925,
        term_years: None,
        notice_years: 0,
        kept: vec![Clause {
            kind: ClauseKind::Recognition { border },
            giver: Side::Senior,
            receiver: Side::Junior,
            until: until.then(|| "1935-01-01".into()),
            note: None,
        }],
        status: AgreementStatus::InForce,
    })
}

#[test]
fn a_recognised_border_ends_the_claim_until_the_treaty_ends() {
    let on = data(&format!("{BASE},claim_treaty"));
    let off = data(BASE);
    let mut w = on.new_world();
    assert_eq!(weighs(&on, &w), (1000, true));
    let id = recognise(&mut w, "GER", "POL", true, false);
    assert_eq!(weighs(&on, &w), (0, false));
    assert_eq!(
        weighs(&off, &w),
        (1000, true),
        "off, the clause does nothing"
    );
    w.treaties.end(id, 1926);
    assert_eq!(weighs(&on, &w), (1000, true));
}

/// A breach by either against the other brings the claim back, with the agreement still there.
#[test]
fn a_breach_by_either_brings_the_claim_back() {
    let d = data(&format!("{BASE},claim_treaty"));
    let mut w = d.new_world();
    let id = recognise(&mut w, "GER", "POL", true, false);
    assert_eq!(weighs(&d, &w).0, 0);
    let at = Date::new(1926, 1, 1);
    w.treaties
        .record_breach(id, 0, "GER", Fixed::ONE, at, BreachCause::TestFailed)
        .unwrap();
    assert!(w.treaties.in_force(id).is_some());
    assert_eq!(weighs(&d, &w).0, 1000);
}

/// Only the claimant's own recognition of the border, without an end, renounces the claim.
#[test]
fn other_recognitions_leave_the_claim() {
    let d = data(&format!("{BASE},claim_treaty"));
    for (giver, receiver, border, until) in [
        ("POL", "GER", true, false),
        ("GER", "POL", false, false),
        ("GER", "POL", true, true),
        ("GER", "CZE", true, false),
    ] {
        let mut w = d.new_world();
        recognise(&mut w, giver, receiver, border, until);
        assert_eq!(weighs(&d, &w), (1000, true), "{giver} {receiver} {border}");
    }
}

/// No treaty of 1925 renounces a claim of `claims.ron`: the switch silences none at the start.
#[test]
fn no_treaty_of_1925_renounces_a_claim() {
    let d = data(&format!("{BASE},claim_treaty"));
    let w = d.new_world();
    let s = d.relations_setup().unwrap();
    assert!(s.claim_land.treaty && !s.claims.is_empty());
    for &(a, b, _, _) in &s.claims {
        assert!(s.claim_land.weighs(&w, a, b), "{a} {b}");
    }
}
