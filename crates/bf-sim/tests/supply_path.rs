//! FN1 (switch `supply_path`): what reaches each front is what the route from the capital (or a
//! port overseas) through the states the country controls carries, by the transport of each
//! state (`war::supply_path`, `calc::supply`). The Soviet Union, played, declares on Poland, as
//! in `war_fronts.rs`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use bf_sim::war::supply_path::{fills, routes_of};
use laplace_schelling::{Date, Fixed};

fn data(on: bool) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let rules = if on { "war,supply_path" } else { "war" };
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

/// `me`, played, demands `foe` whole, hears the refusal and declares.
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
    s.sim.run_until(Date::new(1925, 4, 1));
    s
}

/// The states `c` controls.
fn held(w: &GameWorld, c: u16) -> BTreeSet<u16> {
    w.econ
        .regions
        .iter()
        .enumerate()
        .filter(|(ri, r)| w.war.fighting.controller(*ri as u32, r.market) == c)
        .map(|(_, r)| r.state)
        .collect()
}

/// The states `c` holds that touch a state `e` holds.
fn border(d: &GameData, w: &GameWorld, c: u16, e: u16) -> BTreeSet<u16> {
    let fight = d.rules().fight.unwrap();
    let theirs = held(w, e);
    held(w, c)
        .into_iter()
        .filter(|s| {
            fight
                .neighbours
                .get(s)
                .is_some_and(|n| n.iter().any(|x| theirs.contains(x)))
        })
        .collect()
}

#[test]
fn off_there_is_no_setup() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let with = |r: &str| GameData::load_with(&root, r).unwrap_or_else(|e| panic!("{e}"));
    assert!(with("war").rules().fight.unwrap().supply_path.is_none());
    assert!(with("supply_path").rules().fight.is_none());
    assert!(
        with("war,supply_path")
            .rules()
            .fight
            .unwrap()
            .supply_path
            .is_some()
    );
}

/// Paris reaches the German border by land; Algeria only by sea, from a port.
#[test]
fn the_route_runs_from_the_capital_or_a_port() {
    let d = data(true);
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.sim.run_until(Date::new(1925, 1, 15));
    let w = s.world();
    let fight = d.rules().fight.unwrap();
    let sp = fight.supply_path.clone().unwrap();
    let (fra, ger) = (index(w, "FRA"), index(w, "GER"));
    let h = held(w, fra);
    let capital = fight.capitals.get("FRA").copied();
    let rhine = border(&d, w, fra, ger);
    let algeria: BTreeSet<u16> = d
        .border_rules
        .state_ids
        .iter()
        .filter(|(k, _)| k.starts_with("DZA") || k.contains("algier"))
        .map(|(_, v)| *v)
        .filter(|v| h.contains(v))
        .take(1)
        .collect();
    let fronts: BTreeSet<u16> = rhine.iter().chain(&algeria).copied().collect();
    let r = routes_of(&sp, &fight, &h, capital, &fronts);
    for (st, route) in &r {
        println!("FRA front state {st}: {route:?}");
    }
    assert!(!rhine.is_empty());
    for s in &rhine {
        let route = r[s].as_ref().expect("the border is reached by land");
        assert!(route.sea_km.is_none());
    }
    for s in &algeria {
        let route = r[s].as_ref().expect("Algeria is reached by sea");
        assert!(route.sea_km.is_some());
    }
}

/// More men on the same route get no larger share of their need; a front cut off gets
/// `cut_off`.
#[test]
fn more_men_ask_more_of_the_same_rails() {
    let d = data(true);
    let s = at_war(&d, "SOV", "POL");
    let w = s.world();
    let fight = d.rules().fight.unwrap();
    let sp = fight.supply_path.clone().unwrap();
    let mil = &d.rules().war.unwrap().0;
    let (sov, pol) = (index(w, "SOV"), index(w, "POL"));
    let front = border(&d, w, sov, pol);
    assert!(!front.is_empty());
    let men =
        |n: u64| -> BTreeMap<(u16, u16), u64> { front.iter().map(|&s| ((sov, s), n)).collect() };
    let capital = fight.capitals.get("SOV").copied();
    for (st, r) in routes_of(&sp, &fight, &held(w, sov), capital, &front) {
        let lots: Vec<String> = r
            .iter()
            .flat_map(|r| &r.legs)
            .map(|(s, _)| {
                let l: Fixed = w
                    .econ
                    .regions
                    .iter()
                    .filter(|x| x.state == *s)
                    .filter_map(|x| x.local.get(sp.transport))
                    .map(|l| l.demand * l.buy)
                    .fold(Fixed::ZERO, |a, b| a + b);
                format!("{s}:{}", l.to_int_floor())
            })
            .collect();
        println!("SOV front state {st}: {r:?}; transport lots used: {lots:?}");
    }
    let few = fills(&sp, &mil.rules, &fight, w, &men(10_000)).fill;
    let many = fills(&sp, &mil.rules, &fight, w, &men(1_000_000)).fill;
    let show = |f: &BTreeMap<(u16, u16), Fixed>| -> Vec<(u16, i64)> {
        f.iter()
            .map(|(k, v)| (k.1, (*v * Fixed::from_int(1000)).to_int_floor()))
            .collect()
    };
    println!(
        "SOV fill by front state, per mille, 10,000 men: {:?}",
        show(&few)
    );
    println!(
        "SOV fill by front state, per mille, 1,000,000 men: {:?}",
        show(&many)
    );
    for k in few.keys() {
        assert!(many[k] <= few[k]);
    }
    // A state Poland holds, asked by the Soviet Union: no route through its own land.
    let pol_state = *held(w, pol).iter().next().unwrap();
    let cut = fills(
        &sp,
        &mil.rules,
        &fight,
        w,
        &BTreeMap::from([((sov, pol_state), 1000)]),
    )
    .fill;
    assert_eq!(
        cut[&(sov, pol_state)],
        Fixed::from_ratio(i64::from(sp.rules.cut_off), 1000)
    );
}

/// The conference: the Soviet war on Poland, the Hungarian on Czechoslovakia and the Italian on
/// Ethiopia for `BF_WEEKS` (26) weeks, the attacker on the attack, with and without the switch, a line every four weeks: the share of its need each
/// side's front states get (with the side's land men spread evenly over them), the regions each
/// holds of the other and the land men of each side.
#[test]
#[ignore = "long: the FN1 conference, run in the slot"]
fn wars_with_the_supply_path() {
    let weeks: i32 = std::env::var("BF_WEEKS")
        .ok()
        .and_then(|y| y.parse().ok())
        .unwrap_or(26);
    let probe = data(true);
    let fight = probe.rules().fight.unwrap();
    let sp = fight.supply_path.clone().unwrap();
    for (me, foe) in [("SOV", "POL"), ("HUN", "CZE"), ("ITA", "ETH")] {
        for on in [false, true] {
            let d = data(on);
            let mil = d.rules().war.unwrap().0;
            let mut s = at_war(&d, me, foe);
            println!("== {me} on {foe}, supply_path {on}");
            let start = Date::new(1925, 4, 1);
            for k in 0..=weeks / 4 {
                let at = Date::from_days(start.to_days() + 28 * i64::from(k));
                s.sim.run_until(at);
                let w = s.world();
                let (a, b) = (index(w, me), index(w, foe));
                let land = |c: u16| -> u64 {
                    bf_sim::war::crisis::land_men(&mil, &w.war, usize::from(c)).max(0) as u64
                };
                let lost_men = |c: u16| {
                    w.war
                        .fighting
                        .losses
                        .iter()
                        .find(|(k, _)| *k == c)
                        .map_or(0, |(_, l)| *l)
                };
                let mean = |c: u16, e: u16| -> String {
                    let front = border(&d, w, c, e);
                    if front.is_empty() {
                        return "-".into();
                    }
                    let per = land(c) / front.len() as u64;
                    let men: BTreeMap<(u16, u16), u64> =
                        front.iter().map(|&s| ((c, s), per)).collect();
                    let f = fills(&sp, &mil.rules, &fight, w, &men).fill;
                    let v: Vec<i64> = f
                        .values()
                        .map(|x| (*x * Fixed::from_int(1000)).to_int_floor())
                        .collect();
                    format!(
                        "mean {} min {} over {} states",
                        v.iter().sum::<i64>() / v.len() as i64,
                        v.iter().min().unwrap(),
                        v.len()
                    )
                };
                let taken = w
                    .econ
                    .regions
                    .iter()
                    .enumerate()
                    .filter(|(ri, r)| {
                        r.market == b && w.war.fighting.controller(*ri as u32, r.market) == a
                    })
                    .count();
                let lost = w
                    .econ
                    .regions
                    .iter()
                    .enumerate()
                    .filter(|(ri, r)| {
                        r.market == a && w.war.fighting.controller(*ri as u32, r.market) == b
                    })
                    .count();
                println!(
                    "{} (wars {}, segments {}): {me} route {} | {foe} route {} | {foe} regions held by {me} {taken}, {me} by {foe} {lost} | land men {me} {} {foe} {} | losses {me} {} {foe} {}",
                    at,
                    w.war.conflicts.wars.len(),
                    w.war.fighting.last_week.len(),
                    mean(a, b),
                    mean(b, a),
                    land(a),
                    land(b),
                    lost_men(a),
                    lost_men(b)
                );
            }
        }
    }
}
