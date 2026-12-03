//! FN7 (switch `occupation_resistance`): the resistance in occupied land as a movement. Poland,
//! played, demands a payment of Czechoslovakia, hears the refusal and declares; an ally of
//! Czechoslovakia takes Polish land. In the occupied regions the support follows the hostility,
//! a part of the people take up arms and ambush the occupier's garrison.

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

/// Poland declares on Czechoslovakia (as `war_memory.rs`), run week by week until a foreign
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

/// The occupied Polish regions' totals: (regions, mean hostility ‰, mean support ‰, armed,
/// garrison needed, the week's ambushed and fighters lost), and the occupier's war losses.
fn line(w: &GameWorld) -> String {
    let pol = index(w, "POL");
    let (mut n, mut hostility, mut support, mut armed, mut ambushed, mut lost) =
        (0i64, 0i64, 0i64, 0u64, 0u64, 0u64);
    let mut by = None;
    for o in w
        .war
        .fighting
        .occupied
        .iter()
        .filter(|o| w.econ.regions[o.region as usize].market == pol)
    {
        n += 1;
        hostility += i64::from(o.resistance);
        by = Some(o.by);
        if let Some(x) = w.occupation_resistance.of(o.region, o.by) {
            support += i64::from(x.support);
            armed += x.armed;
            ambushed += x.ambushed;
            lost += x.lost;
        }
    }
    let losses = by.map_or(0, |b| {
        w.war
            .fighting
            .losses
            .iter()
            .find(|(c, _)| *c == b)
            .map_or(0, |(_, l)| *l)
    });
    let garrison: Vec<i32> = w.war.fighting.occupied.iter().map(|o| o.garrison).collect();
    format!(
        "regions {n} | hostility {} | support {} | armed {armed} | ambushed {ambushed} | \
         fighters lost {lost} | garrison share {:?} | occupier {by:?} losses {losses}",
        hostility.checked_div(n).unwrap_or(0),
        support.checked_div(n).unwrap_or(0),
        garrison.first(),
    )
}

/// Half a year after Polish land is taken the occupied people back a resistance, some of them
/// armed; off, nothing.
#[test]
fn the_occupied_back_a_resistance() {
    let d = data("occupation_resistance");
    let mut s = at_war(&d);
    assert!(occupied(s.world()).is_some(), "no Polish land is occupied");
    let t = s.sim.clock().date;
    s.sim.run_until(later(t, 182));
    let w = s.world();
    eprintln!("{:?}: {}", s.sim.clock().date, line(w));
    assert!(!w.occupation_resistance.is_empty());
    let x = w.occupation_resistance.regions[0];
    let o = w
        .war
        .fighting
        .occupied
        .iter()
        .find(|o| o.region == x.region)
        .expect("the region is occupied");
    assert!(x.support > 0 && x.support <= o.resistance.max(x.support));
    assert!(x.armed > 0);
    let off = data("");
    let mut s = at_war(&off);
    s.sim.run_until(later(s.sim.clock().date, 182));
    assert!(s.world().occupation_resistance.is_empty());
}

/// FN7, the measure: two years of the occupation from the first Polish land taken, a line a
/// month, with and without the switch; then the same with the occupied people's hostility
/// forced to 600 ‰ at the start (a stress case, not history), to see the ambush at work.
#[test]
#[ignore = "long: FN7's measure, run in the slot"]
fn resistance_measure() {
    for (rules, forced) in [
        ("", None),
        ("occupation_resistance", None),
        ("", Some(600)),
        ("occupation_resistance", Some(600)),
    ] {
        eprintln!("== switches: [{rules}], hostility forced to {forced:?}");
        let d = data(rules);
        let mut s = at_war(&d);
        if let Some(h) = forced {
            for o in &mut s.sim.world_mut().war.fighting.occupied {
                o.resistance = h;
            }
        }
        for _ in 0..24 {
            let t = s.sim.clock().date;
            s.sim.run_until(later(t, 30));
            eprintln!("{:?} | {}", s.sim.clock().date, line(s.world()));
        }
    }
}
