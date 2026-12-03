//! The late deaths of the fallout to show the war window with (N11, `tests/late_layout.rs`,
//! `tests/shots_late.rs`): Germany, played, at war with Poland from March 1925, launches one
//! counterforce warhead (as `bf-sim`'s `tests/war_nuclear_use.rs`) and the war runs on to
//! January `until`: the fallout commits deaths each January, and from the second the committed
//! begin to die. The data must be loaded with `RULES`; the session also turns
//! `treaties_in_force` off and `reputation` on, as the simulation's test.
#![allow(dead_code)]

use bf_sim::game::{GameCommand, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use bf_sim::war::Formation;
use bf_sim::war::nuclear_use::Mode;
use laplace_schelling::Fixed;
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str = "forces,crisis,war,reputation,fallout_deaths";

pub fn struck(d: &mut bf_sim::data::GameData, until: Date) -> Session {
    d.switches.treaties_in_force = false;
    d.switches.reputation = true;
    let mil = &d.war.as_ref().expect("war data").military;
    let mut w = d.new_world();
    let ger = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "GER")
        .expect("Germany");
    for (key, generation) in [("nuclear_warhead", 1u8), ("strategic_bomber", 0)] {
        w.war.countries[ger].formations.push(Formation {
            unit: mil.unit(key).expect("unit"),
            generation,
            elements: Fixed::from_int(4),
            colonial: false,
            called_up: false,
            equipment: Vec::new(),
            training: Fixed::ONE,
            raised: true,
        });
    }
    let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
    s.submit(GameCommand::ChoosePlayer { tag: "GER".into() });
    s.sim.run_until(Date::new(1925, 3, 2));
    s.submit(GameCommand::Demand {
        tag: "GER".into(),
        target: "POL".into(),
        demand: Proposal {
            side_a: vec!["GER".into()],
            side_b: vec!["POL".into()],
            clauses: vec![Clause {
                kind: ClauseKind::Union,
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
        tag: "GER".into(),
        crisis: id,
        war: true,
    });
    s.sim.run_until(Date::new(1925, 3, 27));
    assert_eq!(s.world().war.conflicts.wars.len(), 1, "at war");
    s.submit(GameCommand::NuclearUse {
        tag: "GER".into(),
        target: "POL".into(),
        mode: Mode::Counterforce,
        warheads: 1,
    });
    s.sim.run_until(until);
    s
}

/// The map state (its index in `World::states`, the id less one) of the region the warhead hit,
/// the one with the most fallout.
pub fn hit_state(s: &Session) -> usize {
    let w = s.world();
    let (r, _) = *w
        .war
        .nuclear
        .fallout
        .iter()
        .max_by_key(|(r, l)| (*l, std::cmp::Reverse(*r)))
        .expect("fallout");
    usize::from(w.econ.regions[r as usize].state) - 1
}

/// The war still on in April 1925, with the deaths of a January written in by hand (the war of
/// this case ends in October, before the first January commits any): each region of fallout
/// committed to its people × fallout × 100 µSv × 57 per thousand per sievert, as the rule's
/// first year gives, and a tenth of Poland's dead already. Only to lay the war window out.
pub fn at_war_with_late(d: &mut bf_sim::data::GameData) -> Session {
    let s = struck(d, Date::new(1925, 4, 10));
    assert_eq!(s.world().war.conflicts.wars.len(), 1, "at war");
    let mut w = s.world().clone();
    let pol = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "POL")
        .unwrap() as u16;
    let mut committed: Vec<(u32, u64)> = w
        .war
        .nuclear
        .fallout
        .iter()
        .map(|&(r, l)| {
            let people = w.econ.regions[r as usize].population().max(0) as u64;
            (r, people * u64::from(l) * 100 * 57 / 1_000_000_000)
        })
        .filter(|(_, n)| *n > 0)
        .collect();
    committed.sort_unstable();
    let total: u64 = committed.iter().map(|(_, n)| n).sum();
    w.war.late.committed = committed;
    w.war.late.dead = vec![(pol, total / 10)];
    Session::new(w, 1925, Date::new(1925, 4, 10), 2, Some(d.rules()))
}
