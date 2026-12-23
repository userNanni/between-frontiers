//! Switch `land_price` (RV3, step 2, `docs/treaties.pt-BR.md`, "O preço da terra"): in peace the AI
//! sells and buys colonies at `years` of what they produce, and asks for what is missing. Off, no
//! land is for sale.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use bf_sim::treaty::{Clause, ClauseCatalogue, ClauseKind, Proposal, Side, ValueTerm};
use bf_sim::treaty_table::{ProposalAnswer, account, land_worth, respond};
use bf_sim::war::crisis::War;
use laplace_schelling::Fixed;

const BASE: &str = "war,crisis,forces,relations,negotiation,land_not_for_sale";
/// A British colony, with plants in it.
const COLONY: &str = "JAM";

fn load(rules: &str) -> (GameData, std::sync::Arc<ClauseCatalogue>) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    let cat = d.rules().treaties.unwrap().clauses.clone().unwrap();
    (d, cat)
}

fn on() -> (GameData, std::sync::Arc<ClauseCatalogue>) {
    load(&format!("{BASE},land_price"))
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

/// `buyer` pays `amount` for `state` of `seller`; nothing paid at zero.
fn sale(buyer: &str, seller: &str, state: &str, amount: Fixed) -> Proposal {
    let states = vec![state.into()];
    let mut clauses = vec![clause(
        ClauseKind::CedeStates { states },
        Side::Junior,
        Side::Senior,
    )];
    if amount > Fixed::ZERO {
        clauses.push(clause(
            ClauseKind::Payment { amount },
            Side::Senior,
            Side::Junior,
        ));
    }
    Proposal {
        side_a: vec![buyer.into()],
        side_b: vec![seller.into()],
        clauses,
        term_years: None,
        notice_years: 0,
    }
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

fn paid(p: &Proposal) -> Fixed {
    p.clauses
        .iter()
        .find_map(|c| match c.kind {
            ClauseKind::Payment { amount } => Some(amount),
            _ => None,
        })
        .unwrap_or_default()
}

const REFUSED: (ProposalAnswer, Option<ValueTerm>) =
    (ProposalAnswer::Refuse, Some(ValueTerm::Territory));

/// The seller signs above the price, and below it asks for the price with the land still in.
#[test]
fn the_seller_asks_for_the_price() {
    let (d, cat) = on();
    let w = d.new_world();
    let gbr = index(&w, "GBR");
    let price = land_worth(&w, &cat, gbr, COLONY).unwrap();
    assert!(price > Fixed::ZERO);
    let above = sale("USA", "GBR", COLONY, price.mul_ratio(21, 20));
    assert_eq!(
        respond(&w, &cat, &above, "GBR", true).0,
        ProposalAnswer::Accept
    );
    for offer in [price.mul_ratio(19, 20), Fixed::from_int(1), Fixed::ZERO] {
        let p = sale("USA", "GBR", COLONY, offer);
        assert_eq!(
            respond(&w, &cat, &p, "GBR", false),
            REFUSED,
            "no counter left, no sale"
        );
        let (ProposalAnswer::Counter(q), _) = respond(&w, &cat, &p, "GBR", true) else {
            panic!("no counter to {offer:?}");
        };
        assert_eq!(q.clauses[0], p.clauses[0], "the land stays in");
        assert!(paid(&q) > price && paid(&q) < price.mul_ratio(1001, 1000));
        assert_eq!(respond(&w, &cat, &q, "GBR", true).0, ProposalAnswer::Accept);
    }
}

/// The buyer signs below the price, and above it offers the price.
#[test]
fn the_buyer_pays_the_price_at_most() {
    let (d, cat) = on();
    let w = d.new_world();
    let price = land_worth(&w, &cat, index(&w, "GBR"), COLONY).unwrap();
    let below = sale("USA", "GBR", COLONY, price.mul_ratio(19, 20));
    assert_eq!(
        respond(&w, &cat, &below, "USA", true).0,
        ProposalAnswer::Accept
    );
    let above = sale("USA", "GBR", COLONY, price.mul_ratio(3, 2));
    let (ProposalAnswer::Counter(q), _) = respond(&w, &cat, &above, "USA", true) else {
        panic!("no counter");
    };
    assert_eq!(q.clauses[0], above.clauses[0]);
    assert!(paid(&q) < price && paid(&q) > price.mul_ratio(999, 1000));
}

/// RV3a: what is for sale, and what no payment buys.
#[test]
fn only_the_list_is_for_sale() {
    let (d, cat) = on();
    let w = d.new_world();
    let worth = |tag: &str, key: &str| land_worth(&w, &cat, index(&w, tag), key);
    for (tag, key) in [
        ("USA", "USA-AK"),
        ("USA", "USA-HI"),
        ("FRA", "DZA-SUD"),
        ("GBR", "HKG"),
    ] {
        assert!(worth(tag, key).is_some(), "{key}");
    }
    let rich = Fixed::from_int(1_000_000_000);
    for (tag, key) in [
        ("POL", "POL-POMORZE"),
        ("FRA", "DZA-ALGER"),
        ("FRA", "LBN"),
        ("GBR", "TZA"),
        ("JAP", "CHN-KWANTUNG"),
    ] {
        assert_eq!(worth(tag, key), None, "{key}");
        let p = sale("USA", tag, key, rich);
        assert_eq!(respond(&w, &cat, &p, tag, true), REFUSED, "{key}");
    }
    // Another's land has no price for who does not hold it.
    assert_eq!(worth("FRA", COLONY), None);
}

/// Every key of the file is a state of the map.
#[test]
fn the_list_names_states_of_the_map() {
    let (d, _) = on();
    let f = d.land_sales.as_ref().unwrap();
    for k in f.also.iter().chain(&f.never) {
        assert!(d.border_rules.state_ids.contains_key(k), "{k}");
    }
}

/// Off, and between countries at war, the account of the land is what it was.
#[test]
fn off_and_at_war_the_account_is_the_old_one() {
    let (d, cat) = on();
    let (_, off) = load(BASE);
    assert!(off.land_lock.as_ref().unwrap().sale.is_none());
    let mut w = d.new_world();
    let p = sale("USA", "GBR", COLONY, Fixed::from_int(1000));
    assert_eq!(respond(&w, &off, &p, "GBR", true), REFUSED);
    let (gbr, usa) = (index(&w, "GBR"), index(&w, "USA"));
    w.war.conflicts.wars.push(War {
        side_a: vec![usa],
        side_b: vec![gbr],
        demand: p.clone(),
        id: 0,
        crisis: 0,
        since: (1925, 1, 1),
    });
    assert_eq!(account(&w, &cat, &p, "GBR"), account(&w, &off, &p, "GBR"));
}
