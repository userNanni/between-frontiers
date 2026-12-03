//! The clauses that need the war (`needs: [War]`) count on the negotiation table when
//! `Switches::war` is on (`ClauseCatalogue::war_live`, `treaty_table::Inputs::with`); off, they
//! stay dormant and are valued at zero, as before.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::treaty::{Clause, ClauseKind, Front, Proposal, Side};
use bf_sim::treaty_table::{account, dormant};
use laplace_schelling::Fixed;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn clause(kind: ClauseKind, giver: Side, receiver: Side) -> Clause {
    Clause {
        kind,
        giver,
        receiver,
        until: None,
        note: None,
    }
}

/// Germany asks the Soviet Union for a military cooperation clause and a defence pact (Rapallo
/// and after).
fn proposal() -> Proposal {
    Proposal {
        side_a: vec!["GER".into()],
        side_b: vec!["SOV".into()],
        clauses: vec![
            clause(ClauseKind::MilitaryCooperation, Side::Junior, Side::Senior),
            clause(ClauseKind::Defence, Side::Junior, Side::Senior),
        ],
        term_years: Some(10),
        notice_years: 1,
    }
}

#[test]
fn the_war_clauses_count_with_the_war() {
    let off = data("negotiation");
    let on = data("negotiation,war");
    let cat_off = off.rules().treaties.unwrap().clauses.clone().unwrap();
    let cat_on = on.rules().treaties.unwrap().clauses.clone().unwrap();
    assert!(!cat_off.war_live);
    assert!(cat_on.war_live);
    let (w_off, w_on) = (off.new_world(), on.new_world());
    let kind = ClauseKind::MilitaryCooperation;
    assert_eq!(dormant(&w_off, &cat_off, &kind), Some(Front::War));
    assert_eq!(dormant(&w_on, &cat_on, &kind), None);
    let p = proposal();
    // The Soviet Union gives both clauses: it yields points of sovereignty (the only term the
    // catalogue prices for them); Germany, the receiver, has no line either way.
    let a = account(&w_off, &cat_off, &p, "SOV");
    let b = account(&w_on, &cat_on, &p, "SOV");
    println!("SOV off: total {:?}, lines {:?}", a.total, a.lines);
    println!("SOV on: total {:?}, lines {:?}", b.total, b.lines);
    assert_eq!(a.lines.len(), 2);
    // Off, every line is dormant and worth nothing.
    assert!(
        a.lines
            .iter()
            .all(|l| l.dormant == Some(Front::War) && l.value == Fixed::ZERO)
    );
    assert_eq!(a.total, Fixed::ZERO);
    // On, none is dormant, and each costs the giver its sovereignty.
    assert!(
        b.lines
            .iter()
            .all(|l| l.dormant.is_none() && l.value < Fixed::ZERO)
    );
    assert!(b.total < Fixed::ZERO);
    let g = account(&w_on, &cat_on, &p, "GER");
    println!("GER on: total {:?}, lines {:?}", g.total, g.lines);
}

/// Off, the catalogue the rules carry has the war dormant: the table and its screen read as
/// before.
#[test]
fn off_the_war_stays_dormant() {
    let d = data("negotiation");
    let cat = d.rules().treaties.unwrap().clauses.clone().unwrap();
    let w = d.new_world();
    let i = bf_sim::treaty_table::Inputs::with(&w, &cat);
    assert_eq!(i.live, bf_sim::treaty_table::Inputs::of(&w).live);
}
