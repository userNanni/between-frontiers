//! Switch `land_price` (RV3, step 2, `docs/treaties.pt-BR.md`, "O preço da terra"): in peace the AI
//! sells and buys colonies at `years` of what they produce, and asks for what is missing. Off, no
//! land is for sale.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use bf_sim::land_offers::{Why, offers, why};
use bf_sim::treaty::{Clause, ClauseCatalogue, ClauseKind, Proposal, Side, ValueTerm};
use bf_sim::treaty_table::{Outcome, ProposalAnswer, account, land_worth, respond, week_with};
use bf_sim::war::crisis::War;
use laplace_schelling::{Date, Fixed};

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

fn month(year: i32, month: u8) -> Date {
    Date::new(year, month, 7)
}

fn arrears(w: &mut GameWorld, debtor: &str, amount: Fixed) {
    let i = index(w, debtor);
    let debts = &mut w.econ.ledger.debts;
    // In 1925 only Germany and the United Kingdom owe: another debtor takes a copy.
    let at = debts.iter().position(|d| d.debtor == i).unwrap_or_else(|| {
        let mut d = debts[0].clone();
        d.debtor = i;
        d.creditor = if d.creditor == i { 0 } else { d.creditor };
        debts.push(d);
        debts.len() - 1
    });
    debts[at].arrears = amount;
}

/// Land without people has no price, from the first day: the map's plant there has no hands yet.
#[test]
fn empty_land_is_not_for_sale() {
    let (d, cat) = on();
    let w = d.new_world();
    let sale = cat.land_lock.as_ref().unwrap().sale.as_ref().unwrap();
    let listed = |k: &str| sale.rule.also.iter().any(|x| x == k);
    let empty = w.econ.regions.iter().filter(|r| {
        let key = sale.ids.iter().find(|(_, id)| **id == r.state).unwrap().0;
        (r.colony || listed(key))
            && !sale.rule.never.contains(key)
            && land_worth(&w, &cat, r.market, key).is_none()
    });
    // docs/treaties.pt-BR.md, "Sem produto, não está à venda".
    assert_eq!(empty.count(), 23);
    assert_eq!(land_worth(&w, &cat, index(&w, "GBR"), "GIB"), None);
}

/// RV3c: each case comes in its month only, at a price its seller could sign.
#[test]
fn the_cases_come_once_and_at_the_price() {
    let (d, cat) = on();
    let w = d.new_world();
    for (y, m, from, to, land) in [
        (1929, 10, "USA", "GBR", vec!["BLZ", "TTO"]),
        (1936, 9, "GUA", "GBR", vec!["BLZ"]),
        (1946, 12, "USA", "DEN", vec!["GRL"]),
    ] {
        let o = offers(&w, &cat, month(y, m));
        assert_eq!(o.len(), 1, "{y}");
        assert_eq!((o[0].0, o[0].1), (index(&w, from), index(&w, to)));
        let ClauseKind::CedeStates { states } = &o[0].2.clauses[0].kind else {
            panic!("no land");
        };
        assert_eq!(*states, land);
        assert_eq!(
            respond(&w, &cat, &o[0].2, to, false).0,
            ProposalAnswer::Accept
        );
        assert!(offers(&w, &cat, month(y, m - 1)).is_empty());
        assert_eq!(
            why(&w, &cat, &o[0].2, from, month(y, m)),
            Some(Why::History)
        );
    }
}

/// PG1 on: no offer asks at sight for more than the buyer can pay.
#[test]
fn the_buyer_has_the_cash() {
    let (d, cat) = load(&format!("{BASE},land_price,payment_within_cash"));
    let mut w = d.new_world();
    let brought = |w: &GameWorld| -> Vec<i32> {
        let months = [(1929, 10), (1936, 9), (1946, 12)];
        let came = months
            .iter()
            .filter(|(y, m)| !offers(w, &cat, month(*y, *m)).is_empty());
        came.map(|(y, _)| *y).collect()
    };
    let as_is = brought(&w);
    println!("cases with the limit: {as_is:?}");
    // The relief of the debt takes no cash.
    assert!(as_is.contains(&1929), "{as_is:?}");
    for m in &mut w.econ.markets {
        m.treasury = Fixed::ZERO;
        m.gdp_last_year = Fixed::ZERO;
    }
    assert!(!brought(&w).contains(&1936));
    assert!(!brought(&w).contains(&1946));
}

/// The case does not come from a player, nor between countries at war.
#[test]
fn a_changed_world_drops_the_case() {
    let (d, cat) = on();
    let mut w = d.new_world();
    w.player = w
        .countries
        .iter()
        .find(|(_, c)| c.tag == "USA")
        .map(|(id, _)| id);
    assert!(offers(&w, &cat, month(1946, 12)).is_empty());
    let mut w = d.new_world();
    let (usa, den) = (index(&w, "USA"), index(&w, "DEN"));
    w.war.conflicts.wars.push(War {
        side_a: vec![usa],
        side_b: vec![den],
        demand: sale("USA", "DEN", "GRL", Fixed::ONE),
        id: 0,
        crisis: 0,
        since: (1946, 1, 1),
    });
    assert!(offers(&w, &cat, month(1946, 12)).is_empty());
}

/// The brakes, over the century: five years between two offers of a country, ten for the same
/// land, one a year to a player, and only one's own land.
#[test]
fn the_offers_are_rare() {
    let (d, cat) = on();
    let mut w = d.new_world();
    w.player = w
        .countries
        .iter()
        .find(|(_, c)| c.tag == "GBR")
        .map(|(id, _)| id);
    for t in ["FRA", "ITA", "BEL"] {
        arrears(&mut w, t, Fixed::from_int(100));
    }
    let gbr = index(&w, "GBR");
    let mut all: Vec<(i32, u16, u16, String)> = Vec::new();
    for y in 1925..2026 {
        for m in 1..=12 {
            for (from, to, p) in offers(&w, &cat, month(y, m)) {
                let ClauseKind::CedeStates { states } = &p.clauses[0].kind else {
                    panic!("no land");
                };
                let holder = index(&w, &p.side_b[0]);
                assert!(from == holder || to == holder);
                for s in states {
                    assert!(land_worth(&w, &cat, holder, s).is_some());
                    all.push((y, from, to, s.clone()));
                }
            }
        }
    }
    assert!(
        all.iter().any(|(_, f, ..)| *f == index(&w, "FRA")),
        "{all:?}"
    );
    assert!(
        all.iter().any(|(_, f, ..)| *f == index(&w, "ARG")),
        "{all:?}"
    );
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            let years = b.0 - a.0;
            assert!(a.1 != b.1 || years == 0 || years >= 5, "{a:?} {b:?}");
            assert!((a.1, &a.3) != (b.1, &b.3) || years >= 10, "{a:?} {b:?}");
            assert!(
                a.2 != gbr || b.2 != gbr || a.1 == b.1 || years >= 1,
                "{a:?} {b:?}"
            );
        }
    }
}

/// RV3d: between AIs the full price buys land only from who is in arrears.
#[test]
fn an_ai_sells_to_another_only_in_arrears() {
    let (d, cat) = on();
    for (owes, player) in [(false, false), (true, false), (false, true)] {
        let mut w = d.new_world();
        if owes {
            arrears(&mut w, "GBR", Fixed::from_int(1));
        }
        if player {
            w.player = w
                .countries
                .iter()
                .find(|(_, c)| c.tag == "USA")
                .map(|(id, _)| id);
        }
        let price = land_worth(&w, &cat, index(&w, "GBR"), COLONY).unwrap();
        let p = sale("USA", "GBR", COLONY, price.mul_ratio(21, 20));
        let day = month(1930, 6);
        let id = w.treaties.table.propose("USA", "GBR", p, day).unwrap();
        week_with(&mut w, &cat, day, false);
        let out = &w
            .treaties
            .table
            .closed
            .iter()
            .find(|c| c.id == id)
            .unwrap()
            .outcome;
        assert_eq!(matches!(out, Outcome::Signed(_)), owes || player, "{out:?}");
    }
}
