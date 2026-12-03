//! FN9, the peace between coalitions (switch `coalition_peace`, off; docs/treaties.pt-BR.md, "A
//! paz entre coalizões"): the losing leader proposes for its whole side, every member of the
//! other side without a player answers its own part, and the AI counts the end of its war's cost
//! in the account of a proposal with an enemy.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use bf_sim::treaty_table::{Outcome, Pending, war_end, week_full};
use laplace_schelling::{Date, Fixed};

fn load(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn idx(w: &GameWorld, t: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == t).unwrap() as u16
}

fn payment(giver: Side, receiver: Side, amount: i64) -> Clause {
    Clause {
        kind: ClauseKind::Payment {
            amount: Fixed::from_int(amount),
        },
        giver,
        receiver,
        until: None,
        note: None,
    }
}

/// France demands a payment of Czechoslovakia.
fn demand(amount: i64) -> Proposal {
    Proposal {
        side_a: vec!["FRA".into()],
        side_b: vec!["CZE".into()],
        clauses: vec![payment(Side::Junior, Side::Senior, amount)],
        term_years: None,
        notice_years: 0,
    }
}

fn war(w: &GameWorld, a: &[&str], b: &[&str], amount: i64) -> bf_sim::war::WarOn {
    bf_sim::war::WarOn {
        id: 0,
        side_a: a.iter().map(|t| idx(w, t)).collect(),
        side_b: b.iter().map(|t| idx(w, t)).collect(),
        crisis: u32::MAX,
        demand: demand(amount),
        since: (1925, 1, 1),
    }
}

fn tag_of(w: &GameWorld) -> impl Fn(u16) -> Option<String> + '_ {
    |m| {
        w.countries
            .iter()
            .nth(usize::from(m))
            .map(|(_, c)| c.tag.clone())
    }
}

/// The demand as the peace of both sides: every member a party, each clause naming its leader.
/// A war with one country a side keeps the demand.
#[test]
fn the_demand_as_the_peace_of_both_sides() {
    let d = load("war,crisis,forces,negotiation");
    let w = d.new_world();
    let two = war(&w, &["FRA", "BEL"], &["CZE"], 1000);
    let q = bf_sim::war::support::coalition(&two.demand, &two, &tag_of(&w));
    assert_eq!(q.side_a, vec!["FRA".to_string(), "BEL".to_string()]);
    assert_eq!(q.side_b, vec!["CZE".to_string()]);
    assert_eq!(q.clauses[0].giver, Side::Parties(vec!["CZE".into()]));
    assert_eq!(q.clauses[0].receiver, Side::Parties(vec!["FRA".into()]));
    let one = war(&w, &["FRA"], &["CZE"], 1000);
    assert_eq!(
        bf_sim::war::support::coalition(&one.demand, &one, &tag_of(&w)),
        one.demand
    );
}

/// A month of the forces, then France and Belgium at war with Czechoslovakia.
fn at_war(d: &GameData) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.sim.run_until(Date::new(1925, 2, 3));
    let w = s.sim.world_mut();
    let x = war(w, &["FRA", "BEL"], &["CZE"], 1000);
    w.war.conflicts.wars.push(x);
    s
}

/// Czechoslovakia's offer to France, answered by the table this week; the outcome.
fn answer(s: &mut Session, p: Proposal, end_years: u32, d: &GameData) -> Outcome {
    let cat = d.clauses.clone().expect("the clauses' catalogue");
    let w = s.sim.world_mut();
    w.treaties.table.open.push(Pending {
        id: 900,
        from: "CZE".into(),
        to: "FRA".into(),
        proposal: p,
        sent: Date::new(1925, 2, 3),
        deadline: Date::new(1925, 3, 3),
        round: 3,
    });
    week_full(w, &cat, Date::new(1925, 2, 3), false, end_years);
    w.treaties
        .table
        .closed
        .iter()
        .rev()
        .find(|c| c.id == 900)
        .map(|c| c.outcome.clone())
        .expect("answered")
}

/// The end of the war counts: France at war values a peace by its forces' cost for a year, and
/// accepts a white peace with a small payment of its own that the clauses alone refuse.
#[test]
fn the_end_of_the_war_counts_in_the_account() {
    let d = load("war,crisis,forces,negotiation");
    let mut s = at_war(&d);
    let w = s.world();
    let gain = war_end(w, &demand(1), "FRA", 1000);
    let none = war_end(w, &demand(1), "GBR", 1000);
    println!("France's end of the war: {gain:?}; Britain, at peace: {none:?}");
    assert!(gain > Fixed::ZERO, "France's forces cost something");
    assert_eq!(none, Fixed::ZERO, "not at war, nothing");
    // France pays a token to end it.
    let token = Proposal {
        clauses: vec![payment(Side::Senior, Side::Junior, 1_000)],
        ..demand(0)
    };
    let off = answer(&mut s, token.clone(), 0, &d);
    let on = answer(&mut s, token, 1000, &d);
    println!("a token paid by France: off {off:?}, on {on:?}");
    assert!(!matches!(off, Outcome::Signed(_)));
    assert!(matches!(on, Outcome::Signed(_)));
}

/// Every member answers its part: Belgium, named by no clause, accepts by the war's end; made to
/// pay a fortune, it refuses and the peace is not signed though France accepts.
#[test]
fn every_member_answers_its_part() {
    let d = load("war,crisis,forces,negotiation");
    let mut s = at_war(&d);
    let w = s.world();
    let x = w.war.conflicts.wars[0].clone();
    let peace = bf_sim::war::support::coalition(&x.demand, &x, &tag_of(w));
    let signed = answer(&mut s, peace.clone(), 1000, &d);
    assert!(matches!(signed, Outcome::Signed(_)), "{signed:?}");
    let mut s = at_war(&d);
    // Three times what the war's end is worth to Belgium.
    let bel = war_end(s.world(), &peace, "BEL", 1000);
    println!("Belgium's end of the war: {bel:?}");
    let mut costly = peace;
    costly.clauses.push(Clause {
        kind: ClauseKind::Payment { amount: bel * 3 },
        ..payment(
            Side::Parties(vec!["BEL".into()]),
            Side::Parties(vec!["CZE".into()]),
            0,
        )
    });
    let refused = answer(&mut s, costly, 1000, &d);
    println!("Belgium pays a fortune: {refused:?}");
    assert!(matches!(refused, Outcome::Refused(_)));
}

/// The losing leader proposes for its whole side: Czechoslovakia, far below a third of the
/// power of France and Belgium, asks for the peace of both sides, and the war ends.
#[test]
fn the_loser_proposes_for_both_sides() {
    let run = |rules: &str| -> (Vec<Proposal>, bool) {
        let d = load(rules);
        let mut s = at_war(&d);
        s.sim.run_until(Date::new(1925, 5, 1));
        let w = s.world();
        let t = &w.treaties.table;
        let asked: Vec<Proposal> = t
            .open
            .iter()
            .filter(|p| p.from == "CZE")
            .map(|p| p.proposal.clone())
            .chain(
                t.closed
                    .iter()
                    .filter(|p| p.from == "CZE")
                    .map(|p| p.proposal.clone()),
            )
            .collect();
        let over = !w
            .war
            .conflicts
            .wars
            .iter()
            .any(|x| x.side_b.contains(&idx(w, "CZE")));
        (asked, over)
    };
    let (off, off_over) = run("war,crisis,forces,negotiation,ai_peace");
    let (on, on_over) = run("war,crisis,forces,negotiation,ai_peace,coalition_peace");
    println!(
        "off: {} proposals, over {off_over}; on: {} proposals, over {on_over}",
        off.len(),
        on.len()
    );
    assert!(off.iter().all(|p| p.side_a == vec!["FRA".to_string()]));
    assert!(!on.is_empty());
    assert!(
        on.iter().all(|p| p.side_a.contains(&"BEL".to_string())),
        "the peace of both sides"
    );
    assert!(on_over, "the war ended");
}
