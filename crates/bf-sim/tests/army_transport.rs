//! FN1b (switch `army_transport`, with `war` and `supply_path`): the army orders in each state
//! its routes cross the transport they ask; the order joins the state's demand, the state's
//! other buyers get less, the treasury pays, and the front gets what arrived. The Soviet Union,
//! played, declares on Poland and attacks, as in `supply_path.rs`.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use laplace_schelling::{Date, Fixed};

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    d.enable_crisis();
    if let Some(c) = d.war.as_mut().and_then(|w| w.conduct.as_mut()) {
        c.support.overrun = 2000;
        c.support.capital_overrun = 2000;
        c.support.collapse = 0;
        c.support.peace = 0;
    }
    d
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

/// `me`, played, demands `foe` whole, hears the refusal, declares and attacks.
fn at_war(d: &GameData, me: &str, foe: &str) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: me.into() });
    s.sim.run_until(Date::new(1925, 3, 2));
    s.submit(GameCommand::Demand {
        tag: me.into(),
        target: foe.into(),
        demand: Proposal {
            side_a: vec![me.into()],
            side_b: vec![foe.into()],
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
        tag: me.into(),
        crisis: id,
        war: true,
    });
    s.sim.step();
    s.submit(GameCommand::SetPosture {
        tag: me.into(),
        enemy: foe.into(),
        attack: true,
    });
    s
}

/// The transport good's local index.
fn transport(d: &GameData) -> usize {
    let g = d.catalogue.good("transportation").unwrap();
    bf_sim::econ::local::local_index(&d.catalogue, g).unwrap()
}

#[test]
fn off_the_army_orders_nothing() {
    let d = data("war,supply_path");
    assert!(!d.rules().fight.unwrap().supply_path.as_ref().unwrap().buys);
    let mut s = at_war(&d, "SOV", "POL");
    s.sim.run_until(Date::new(1925, 5, 1));
    assert!(s.world().army_transport.is_empty());
}

/// Six weeks of the war: with the switch the army orders transport in the states behind its
/// fronts, the other buyers there get a smaller share, and the treasury pays for it.
#[test]
fn the_army_takes_the_transport_of_the_states_behind_the_front() {
    let on = data("war,supply_path,army_transport");
    let off = data("war,supply_path");
    let end = Date::new(1925, 5, 4);
    let mut a = at_war(&on, "SOV", "POL");
    let mut b = at_war(&off, "SOV", "POL");
    a.sim.run_until(end);
    b.sim.run_until(end);
    let (wa, wb) = (a.world(), b.world());
    let li = transport(&on);
    let orders = &wa.army_transport.orders;
    println!("army transport orders (region, lots): {orders:?}");
    assert!(!orders.is_empty());
    let buy = |w: &GameWorld, r: u32| w.econ.regions[r as usize].local[li].buy;
    let mut lower = 0;
    for &(r, q) in orders {
        let (x, y) = (buy(wa, r), buy(wb, r));
        println!(
            "region {r} (market {}): order {q:?}, buy on {x:?}, off {y:?}",
            wa.econ.regions[r as usize].market
        );
        if x < y {
            lower += 1;
        }
    }
    assert!(lower > 0, "the order leaves the state's other buyers short");
    let sov = usize::from(index(wa, "SOV"));
    let (ga, gb) = (
        wa.econ.markets[sov].budget.goods,
        wb.econ.markets[sov].budget.goods,
    );
    println!("SOV goods bought last week: on {ga:?}, off {gb:?}");
    assert!(ga > gb, "the treasury pays for the army's transport");
}

/// IU1: the government fixes the share of each state's transport its army may take. At 1 %
/// in place of the rule's 30 % the army orders less in the states behind its fronts (at 10 %
/// the Soviet routes ask less than the share, and nothing changes), and the
/// command returns it to the rule with `None`.
#[test]
fn the_government_fixes_the_share_of_the_transport() {
    let d = data("war,supply_path,army_transport");
    let end = Date::new(1925, 5, 4);
    let total = |share: Option<u16>| {
        let mut s = at_war(&d, "SOV", "POL");
        if share.is_some() {
            s.submit(GameCommand::SetRequisition {
                tag: "SOV".into(),
                share,
            });
        }
        s.sim.run_until(end);
        let w = s.world();
        assert_eq!(w.war_levers.requisition_of(index(w, "SOV")), share);
        w.army_transport
            .orders
            .iter()
            .map(|(_, q)| *q)
            .sum::<Fixed>()
    };
    let (rule, low) = (total(None), total(Some(10)));
    println!("SOV transport ordered: rule {rule:?}, 1 % {low:?}");
    assert!(low.is_positive() && low < rule, "a lower share orders less");
    let mut s = at_war(&d, "SOV", "POL");
    s.submit(GameCommand::SetRequisition {
        tag: "SOV".into(),
        share: Some(100),
    });
    s.sim.step();
    s.submit(GameCommand::SetRequisition {
        tag: "SOV".into(),
        share: None,
    });
    s.sim.step();
    assert!(s.world().war_levers.is_empty(), "None returns to the rule");
}

/// The conference: the Soviet war on Poland and the Italian on Ethiopia for `BF_WEEKS` (52)
/// weeks with `supply_path`, without and with `army_transport`, a line every four weeks: the
/// army's orders (lots) and the share of the demand met in the states where it orders, the
/// attacker's GDP and treasury, and the front (regions held, losses).
#[test]
#[ignore = "long: the FN1b conference, run in the slot"]
fn wars_with_the_army_buying_transport() {
    let weeks: i64 = std::env::var("BF_WEEKS")
        .ok()
        .and_then(|y| y.parse().ok())
        .unwrap_or(52);
    for (me, foe) in [("SOV", "POL"), ("ITA", "ETH")] {
        let mut regions: Vec<u32> = Vec::new();
        for on in [true, false] {
            let rules = if on {
                "war,supply_path,army_transport"
            } else {
                "war,supply_path"
            };
            let d = data(rules);
            let li = transport(&d);
            let mut s = at_war(&d, me, foe);
            println!("== {me} on {foe}, army_transport {on}");
            let start = Date::new(1925, 3, 23);
            for k in 1..=weeks / 4 {
                let at = Date::from_days(start.to_days() + 28 * k);
                s.sim.run_until(at);
                let w = s.world();
                let (a, b) = (index(w, me), index(w, foe));
                if on {
                    for &(r, _) in &w.army_transport.orders {
                        if !regions.contains(&r) {
                            regions.push(r);
                        }
                    }
                }
                let lots: Fixed = w.army_transport.orders.iter().map(|(_, q)| *q).sum();
                let buys: Vec<i64> = regions
                    .iter()
                    .map(|&r| {
                        (w.econ.regions[r as usize].local[li].buy * Fixed::from_int(1000))
                            .to_int_floor()
                    })
                    .collect();
                let m = &w.econ.markets[usize::from(a)];
                let held = |x: u16, y: u16| {
                    w.econ
                        .regions
                        .iter()
                        .enumerate()
                        .filter(|(ri, r)| {
                            r.market == y && w.war.fighting.controller(*ri as u32, r.market) == x
                        })
                        .count()
                };
                let lost = |c: u16| {
                    w.war
                        .fighting
                        .losses
                        .iter()
                        .find(|(k, _)| *k == c)
                        .map_or(0, |(_, l)| *l)
                };
                println!(
                    "{at}: orders {} lots in {} regions | buy per mille in the ordering regions {buys:?} | {me} GDP {} treasury {} | {foe} regions held by {me} {} | losses {me} {} {foe} {}",
                    lots.to_int_floor(),
                    w.army_transport.orders.len(),
                    m.gdp_last_year.to_int_floor(),
                    m.treasury.to_int_floor(),
                    held(a, b),
                    lost(a),
                    lost(b)
                );
            }
        }
    }
}
