//! FN8 (switch `war_memory`): the memory of occupation. Poland, played, demands a payment of
//! Czechoslovakia, hears the refusal and declares; an ally of Czechoslovakia takes Polish land.
//! Poland remembers its people under the enemy; the memory falls with its deaths after the war.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use laplace_schelling::{Date, Fixed};

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    d.enable_crisis();
    d.switches.war = true;
    let c = d.war.as_mut().unwrap().conduct.as_mut().unwrap();
    c.support.overrun = 2000;
    c.support.capital_overrun = 2000;
    d
}

fn later(d: Date, days: i64) -> Date {
    Date::from_days(d.to_days() + days)
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

/// Polish people under a foreign controller, per mille, and that controller.
fn occupied(w: &GameWorld) -> Option<u16> {
    let pol = index(w, "POL");
    w.war
        .fighting
        .control
        .iter()
        .find(|(r, by)| *by != pol && w.econ.regions[*r as usize].market == pol)
        .map(|&(_, by)| by)
}

/// Poland declares on Czechoslovakia (as `occupier_works.rs`), run week by week until a foreign
/// country holds Polish land.
fn at_war(d: &GameData) -> Session {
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
        if occupied(s.world()).is_some() {
            break;
        }
    }
    s
}

/// Two months after Polish land is taken, Poland remembers its people under the enemy, against
/// Czechoslovakia (the other side's leader); off, nothing.
#[test]
fn an_occupation_leaves_its_memory() {
    let d = data("war_memory");
    let mut s = at_war(&d);
    assert!(occupied(s.world()).is_some(), "no Polish land is occupied");
    let t = s.sim.clock().date;
    s.sim.run_until(later(t, 62));
    let w = s.world();
    let (pol, cze) = (index(w, "POL"), index(w, "CZE"));
    let m = *w.war_memory.of(pol, cze).expect("Poland remembers");
    eprintln!("{:?}: Poland {m:?}", s.sim.clock().date);
    assert!(m.occupation > 0);
    assert_eq!(w.war_memory.occupation(pol), (m.occupation / 1000) as i32);
    let off = data("");
    let mut s = at_war(&off);
    s.sim.run_until(later(s.sim.clock().date, 62));
    assert!(s.world().war_memory.is_empty());
}

/// FN8, the measure of occupation: the war, then the peace (forced: the war ends and the land
/// goes back) and twenty years after, a line a year: Poland's memory against Czechoslovakia
/// (losses, occupation, per mille), its deaths per million a month, and its revisionism.
#[test]
#[ignore = "long: FN8's measure of occupation, run in the slot"]
fn occupation_measure() {
    let d = data("war_memory");
    let rev = d
        .politics
        .as_ref()
        .unwrap()
        .movements
        .iter()
        .position(|m| m.key == "revisionism")
        .unwrap();
    let mut s = at_war(&d);
    let line = |s: &Session| {
        let w = s.world();
        let (pol, cze) = (index(w, "POL"), index(w, "CZE"));
        let m = w
            .war_memory
            .of(pol, cze)
            .map_or((0, 0), |m| (m.losses / 1000, m.occupation / 1000));
        let deaths = bf_sim::war::memory::deaths_per_million(w);
        let mv = w
            .politics
            .movements
            .get(pol as usize)
            .and_then(|v| v.get(rev))
            .map_or((0, 0), |m| (m.support, m.pressure));
        eprintln!(
            "{:?} | at war {} | POL→CZE {:?} | term {} | deaths {} | revisionism {:?}",
            s.sim.clock().date,
            w.war.conflicts.at_war(pol, cze),
            m,
            w.war_memory.term(pol, cze),
            deaths[pol as usize],
            mv
        );
    };
    for _ in 0..6 {
        let t = s.sim.clock().date;
        s.sim.run_until(later(t, 30));
        line(&s);
    }
    {
        let w = s.sim.world_mut();
        w.war.conflicts.wars.clear();
        w.war.fighting.control.clear();
    }
    for _ in 0..20 {
        let t = s.sim.clock().date;
        s.sim.run_until(later(t, 365));
        line(&s);
    }
}
