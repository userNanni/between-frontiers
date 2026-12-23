//! Switch `land_not_for_sale` (RV3, step 1, `docs/treaties.pt-BR.md`, "A terra na mesa"): in peace
//! the AI signs no treaty that gives away its land or renounces its claim, whatever it is paid. Off,
//! the account values both at nothing and any payment buys them.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use bf_sim::treaty::{Clause, ClauseCatalogue, ClauseKind, Proposal, Side, ValueTerm};
use bf_sim::treaty_table::{Outcome, ProposalAnswer, respond, week};
use bf_sim::war::crisis::War;
use laplace_schelling::{Date, Fixed};

const BASE: &str = "war,crisis,forces,relations,negotiation";

/// The data and the catalogue the table reads, with the rules set in it.
fn load(rules: &str) -> (GameData, std::sync::Arc<ClauseCatalogue>) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    let cat = d.rules().treaties.unwrap().clauses.clone().unwrap();
    (d, cat)
}

fn on() -> (GameData, std::sync::Arc<ClauseCatalogue>) {
    load(&format!("{BASE},land_not_for_sale"))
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

/// `buyer` pays 1000 for what `seller` gives.
fn sale(buyer: &str, seller: &str, kind: ClauseKind) -> Proposal {
    let amount = Fixed::from_int(1000);
    Proposal {
        side_a: vec![buyer.into()],
        side_b: vec![seller.into()],
        clauses: vec![
            clause(ClauseKind::Payment { amount }, Side::Senior, Side::Junior),
            clause(kind, Side::Junior, Side::Senior),
        ],
        term_years: None,
        notice_years: 0,
    }
}

fn cede(state: &str) -> ClauseKind {
    ClauseKind::CedeStates {
        states: vec![state.into()],
    }
}

const REFUSED: (ProposalAnswer, Option<ValueTerm>) =
    (ProposalAnswer::Refuse, Some(ValueTerm::Territory));

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

#[test]
fn in_peace_no_payment_buys_land() {
    let (d, cat) = on();
    let (_, off) = load(BASE);
    assert!(off.land_lock.is_none());
    let w = d.new_world();
    for kind in [
        cede("POL-POMORZE"),
        ClauseKind::ReleaseCountry {
            states: vec!["POL-POMORZE".into()],
            tag: "DNZ".into(),
            bundle: None,
        },
        ClauseKind::Union,
    ] {
        let p = sale("GER", "POL", kind);
        assert_eq!(
            respond(&w, &off, &p, "POL", true).0,
            ProposalAnswer::Accept,
            "off, any payment buys it"
        );
        assert_eq!(respond(&w, &cat, &p, "POL", true), REFUSED);
        // The buyer is not the one the lock speaks of: it weighs its own account.
        assert_ne!(
            respond(&w, &cat, &p, "GER", true).1,
            Some(ValueTerm::Territory)
        );
    }
}

/// The same answer in the weekly step: nothing is paid, nothing moves.
#[test]
fn the_week_refuses_the_sale() {
    let (d, cat) = on();
    let mut w = d.new_world();
    let date = Date::new(1925, 1, 5);
    let p = sale("GER", "POL", cede("POL-POMORZE"));
    w.treaties.table.propose("GER", "POL", p, date).unwrap();
    let pol = usize::from(index(&w, "POL"));
    let before = w.econ.markets[pol].treasury;
    week(&mut w, &cat, date);
    assert_eq!(
        w.treaties.table.closed[0].outcome,
        Outcome::Refused(Some(ValueTerm::Territory))
    );
    assert_eq!(w.econ.markets[pol].treasury, before);
}

#[test]
fn in_peace_no_payment_buys_a_claim() {
    let (d, cat) = on();
    let w = d.new_world();
    let border = |b| ClauseKind::Recognition { border: b };
    let answer = |buyer: &str, seller: &str, kind| {
        respond(&w, &cat, &sale(buyer, seller, kind), seller, true)
    };
    // Germany claims the Corridor from Poland; Poland claims nothing from Germany.
    assert_eq!(answer("POL", "GER", border(true)), REFUSED);
    assert_eq!(answer("GER", "POL", border(true)).0, ProposalAnswer::Accept);
    // To recognise the state, not its border, renounces nothing.
    assert_eq!(
        answer("POL", "GER", border(false)).0,
        ProposalAnswer::Accept
    );
}

/// A claim whose dates are over is no longer in the way of the border's recognition.
#[test]
fn an_ended_claim_is_free() {
    let (d, cat) = on();
    let mut w = d.new_world();
    let lock = cat.land_lock.as_ref().unwrap();
    let (a, b, until) = lock
        .claims
        .iter()
        .find_map(|(a, b, u)| {
            let same = |x: &&(String, String, Option<i32>)| x.0 == *a && x.1 == *b;
            (lock.claims.iter().filter(same).count() == 1).then_some((a, b, (*u)?))
        })
        .unwrap();
    let p = sale(b, a, ClauseKind::Recognition { border: true });
    let year = |w: &mut GameWorld, year: i32| {
        w.econ.history = vec![bf_sim::econ::YearRecord {
            year,
            market: 0,
            population: 0,
            gdp: Fixed::ZERO,
            literacy: Fixed::ZERO,
            urban: Fixed::ZERO,
            basic_needs: Fixed::ZERO,
        }]
    };
    year(&mut w, until - 1);
    assert_eq!(respond(&w, &cat, &p, a, true), REFUSED, "{a} {b} {until}");
    year(&mut w, until);
    assert_eq!(respond(&w, &cat, &p, a, true).0, ProposalAnswer::Accept);
}

/// Between two countries at war the lock is out: the peace may take land. A third country does not
/// buy it for that.
#[test]
fn at_war_the_lock_is_out() {
    let (d, cat) = on();
    let mut w = d.new_world();
    let (ger, pol) = (index(&w, "GER"), index(&w, "POL"));
    let p = sale("GER", "POL", cede("POL-POMORZE"));
    w.war.conflicts.wars.push(War {
        side_a: vec![ger],
        side_b: vec![pol],
        demand: p.clone(),
        id: 0,
        crisis: 0,
        since: (1925, 1, 1),
    });
    assert_eq!(respond(&w, &cat, &p, "POL", true).0, ProposalAnswer::Accept);
    let third = sale("FRA", "POL", cede("POL-POMORZE"));
    assert_eq!(respond(&w, &cat, &third, "POL", true), REFUSED);
}
