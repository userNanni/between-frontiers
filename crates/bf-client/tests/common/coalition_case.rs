//! The peace of two coalitions on the table (FN9; `tests/coalition_peace_layout.rs`,
//! `tests/shots_coalition_peace.rs`): France, played, and Belgium at war with Czechoslovakia from
//! February 1925, put in by hand as `bf-sim`'s `tests/coalition_peace.rs` does. Czechoslovakia
//! offers the peace of both sides: its war's payment to France, and Belgium paying Czechoslovakia
//! three times what the war's end is worth to it, so Belgium refuses its part. The data must be
//! loaded with [`RULES`].
#![allow(dead_code)]

use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use bf_sim::treaty_table::{Pending, war_end};
use laplace_schelling::Fixed;
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str = "war,crisis,forces,negotiation,coalition_peace";

/// The proposal's id on the table.
pub const ID: u32 = 900;

fn idx(w: &GameWorld, t: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == t).unwrap() as u16
}

fn payment(giver: Side, receiver: Side, amount: Fixed) -> Clause {
    Clause {
        kind: ClauseKind::Payment { amount },
        giver,
        receiver,
        until: None,
        note: None,
    }
}

/// France played, at war with Czechoslovakia beside Belgium, the offer on the table.
pub fn offered(d: &bf_sim::data::GameData) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "FRA".into() });
    s.sim.run_until(Date::new(1925, 2, 3));
    let w = s.sim.world_mut();
    let demand = Proposal {
        side_a: vec!["FRA".into()],
        side_b: vec!["CZE".into()],
        clauses: vec![payment(Side::Junior, Side::Senior, Fixed::from_int(1000))],
        term_years: None,
        notice_years: 0,
    };
    let war = bf_sim::war::WarOn {
        id: 0,
        side_a: vec![idx(w, "FRA"), idx(w, "BEL")],
        side_b: vec![idx(w, "CZE")],
        crisis: u32::MAX,
        demand: demand.clone(),
        since: (1925, 1, 1),
    };
    let tag = |m: u16| {
        w.countries
            .iter()
            .nth(usize::from(m))
            .map(|(_, c)| c.tag.clone())
    };
    let mut peace = bf_sim::war::support::coalition(&demand, &war, &tag);
    w.war.conflicts.wars.push(war);
    let bel = war_end(w, &peace, "BEL", 1000);
    peace.clauses.push(payment(
        Side::Parties(vec!["BEL".into()]),
        Side::Parties(vec!["CZE".into()]),
        bel * 3,
    ));
    w.treaties.table.open.push(Pending {
        id: ID,
        from: "CZE".into(),
        to: "FRA".into(),
        proposal: peace,
        sent: Date::new(1925, 2, 3),
        deadline: Date::new(1925, 3, 3),
        round: 1,
    });
    s
}
