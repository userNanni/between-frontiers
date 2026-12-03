//! An occupation with its resistance and its memory (FN7 and FN8, `tests/occupation_layout.rs`,
//! `tests/shots_occupation.rs`): Poland, played, demands a payment of Czechoslovakia, hears the
//! refusal and declares on 20 March 1925 (the war thread's recipe, `bf-sim`'s
//! `tests/war_resistance.rs`, with its support overrun at 2000 so the war goes on); an ally of
//! Czechoslovakia takes Polish land, and half a year later the occupied people back a
//! resistance and Poland remembers them. The data must be loaded with [`RULES`].
#![allow(dead_code)]

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use laplace_schelling::Fixed;
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str = "forces,crisis,war,relations,war_memory,occupation_resistance";

fn later(d: Date, days: i64) -> Date {
    Date::from_days(d.to_days() + days)
}

fn pol(w: &GameWorld) -> u16 {
    w.countries
        .iter()
        .position(|(_, c)| c.tag == "POL")
        .unwrap() as u16
}

fn occupied(w: &GameWorld) -> bool {
    let p = pol(w);
    w.war
        .fighting
        .control
        .iter()
        .any(|(r, by)| *by != p && w.econ.regions[*r as usize].market == p)
}

pub fn resisting(d: &mut GameData) -> Session {
    let c = d.war.as_mut().unwrap().conduct.as_mut().unwrap();
    c.support.overrun = 2000;
    c.support.capital_overrun = 2000;
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "POL".into() });
    s.sim.run_until(Date::new(1925, 3, 2));
    s.submit(GameCommand::Demand {
        tag: "POL".into(),
        target: "CZE".into(),
        demand: Proposal {
            side_a: vec!["POL".into()],
            side_b: vec!["CZE".into()],
            clauses: vec![Clause {
                kind: ClauseKind::Payment {
                    amount: Fixed::from_int(100),
                },
                giver: Side::Junior,
                receiver: Side::Senior,
                until: None,
                note: None,
            }],
            term_years: None,
            notice_years: 0,
        },
        weeks: None,
    });
    s.sim.run_until(Date::new(1925, 3, 20));
    let id = s.world().war.conflicts.crises[0].id;
    s.submit(GameCommand::Declare {
        tag: "POL".into(),
        crisis: id,
        war: true,
    });
    for _ in 0..80 {
        let now = s.sim.clock().date;
        s.sim.run_until(later(now, 7));
        if occupied(s.world()) {
            break;
        }
    }
    assert!(occupied(s.world()), "no Polish land is occupied");
    let t = s.sim.clock().date;
    s.sim.run_until(later(t, 182));
    assert!(!s.world().occupation_resistance.is_empty(), "no resistance");
    assert!(!s.world().war_memory.is_empty(), "no memory");
    s
}

/// The map state (`World::states` index) of the occupied region with the most armed fighters.
pub fn resisting_state(s: &Session) -> usize {
    let w = s.world();
    let x = w
        .occupation_resistance
        .regions
        .iter()
        .max_by_key(|x| (x.armed, std::cmp::Reverse(x.region)))
        .expect("a resistance");
    usize::from(w.econ.regions[x.region as usize].state) - 1
}
