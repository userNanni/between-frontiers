//! The occupier's works (switch `occupier_works`, the owner's OC1): in the foreign regions it
//! holds, an occupier builds railways and roads, paid by its treasury with its construction
//! points; the finished levels are the land's. The case of `war_occupied_works`: Poland,
//! played, declares on Czechoslovakia and loses a region, which Czechoslovakia holds.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use laplace_schelling::{Date, Fixed};

fn data(occupier: bool) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = GameData::load(&root).unwrap_or_else(|e| panic!("{e}"));
    d.enable_crisis();
    d.switches.war = true;
    d.switches.occupied_works = true;
    d.switches.occupier_works = occupier;
    let c = d.war.as_mut().unwrap().conduct.as_mut().unwrap();
    c.support.overrun = 2000;
    c.support.capital_overrun = 2000;
    d
}

fn later(d: Date, days: i64) -> Date {
    Date::from_days(d.to_days() + days)
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

/// Poland, played, demands a payment of Czechoslovakia, hears the refusal and declares; run
/// week by week until a foreign country holds some Polish land.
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
    println!(
        "{:?}: occupied {:?}",
        s.sim.clock().date,
        occupied(s.world())
    );
    s
}

/// The first Polish region a foreign country holds, and the occupier's tag (Czechoslovakia or
/// an ally: in this war Romania takes it).
fn occupied(w: &GameWorld) -> Option<(u32, String)> {
    let pol = index(w, "POL") as u16;
    w.war
        .fighting
        .control
        .iter()
        .find(|(r, by)| *by != pol && w.econ.regions[*r as usize].market == pol)
        .map(|&(r, by)| {
            (
                r,
                w.countries
                    .iter()
                    .nth(usize::from(by))
                    .unwrap()
                    .1
                    .tag
                    .clone(),
            )
        })
}

/// The occupier's works on foreign land: kind key, region, points and points left.
fn abroad(d: &GameData, w: &GameWorld, tag: &str) -> Vec<(String, u32, Fixed, Fixed)> {
    let cze = index(w, tag);
    w.econ.markets[cze]
        .queue
        .iter()
        .filter(|p| usize::from(w.econ.regions[p.region as usize].market) != cze)
        .map(|p| {
            (
                d.catalogue.buildings[usize::from(p.kind)].key.clone(),
                p.region,
                p.points,
                p.left,
            )
        })
        .collect()
}

#[test]
fn off_the_occupier_builds_nothing_on_the_land_it_holds() {
    let d = data(false);
    let mut s = at_war(&d);
    let (region, tag) = occupied(s.world()).expect("no Polish land is occupied");
    let rail = d.catalogue.building("railway").unwrap() as u16;
    s.submit(GameCommand::AddWork {
        tag: tag.clone(),
        region,
        kind: rail,
    });
    let t = s.sim.clock().date;
    s.sim.run_until(later(t, 60));
    assert!(abroad(&d, s.world(), &tag).is_empty());
}

#[test]
fn the_occupier_builds_a_railway_it_pays_for_and_the_land_keeps_it() {
    let d = data(true);
    let mut s = at_war(&d);
    let (region, tag) = occupied(s.world()).expect("no Polish land is occupied");
    let rail = d.catalogue.building("railway").unwrap();
    let school = d.catalogue.building("school").unwrap();
    // What the screen lists there is what the order accepts: no school, a railway.
    let rules = d.rules();
    let listed = bf_sim::econ::occupier::buildable(
        &d.catalogue,
        s.world(),
        rules.tree.as_deref(),
        s.sim.clock().date.year,
        index(s.world(), &tag),
    );
    let (_, kinds) = listed.iter().find(|(r, _)| *r == region).unwrap();
    assert!(kinds.iter().any(|(k, _)| usize::from(*k) == rail));
    assert!(kinds.iter().all(|(k, _)| usize::from(*k) != school));
    // A school is not one the occupier builds; a railway is.
    for kind in [school, rail] {
        s.submit(GameCommand::AddWork {
            tag: tag.clone(),
            region,
            kind: kind as u16,
        });
    }
    let t = s.sim.clock().date;
    s.sim.run_until(later(t, 2));
    let w = s.world();
    let works = abroad(&d, w, &tag);
    println!("the occupier's works on Polish land: {works:?}");
    assert!(
        works
            .iter()
            .any(|(k, r, ..)| k == "railway" && *r == region),
        "the railway asked for joins the occupier's queue"
    );
    assert!(
        works
            .iter()
            .all(|(k, ..)| k == "railway" || k == "road_transport")
    );
    // The occupier's builders work on it, and its treasury pays. Romania buys about half the
    // points its queue asks for, and the queue goes in order: the work goes to the front, as
    // the government's order of works (D8) would put it.
    {
        let occ = index(s.world(), &tag);
        let q = &mut s.sim.world_mut().econ.markets[occ].queue;
        let i = q.iter().position(|p| p.region == region).unwrap();
        let p = q.remove(i);
        q.insert(0, p);
    }
    s.sim.run_until(later(t, 30));
    let w = s.world();
    let after = abroad(&d, w, &tag);
    let progressed = after
        .iter()
        .any(|(k, r, points, left)| k == "railway" && *r == region && left < points);
    println!("a month later: {after:?}");
    assert!(
        progressed,
        "the occupier's construction points reach the work"
    );
    let occ = index(w, &tag);
    assert!(w.econ.markets[occ].budget.works.is_positive());
    // The month's rule: railways and roads where transport is short (printed, not asserted:
    // it depends on the prices of the land).
    let rail = rail as u16;
    let levels = |w: &GameWorld| {
        w.econ.regions[region as usize]
            .plants
            .iter()
            .filter(|p| p.kind == rail)
            .map(|p| p.levels)
            .sum::<i64>()
    };
    let before = levels(s.world());
    let mut done = None;
    for k in 1..=40 {
        s.sim.run_until(later(t, 30 + 7 * k));
        let w = s.world();
        if !abroad(&d, w, &tag)
            .iter()
            .any(|(k, r, ..)| k == "railway" && *r == region)
        {
            done = Some(w.econ.regions[region as usize].market);
            break;
        }
    }
    println!(
        "{:?}: the railway is done; the occupier's works on Polish land now {:?}",
        s.sim.clock().date,
        abroad(&d, s.world(), &tag)
    );
    // The finished level is the land's: it is in the region's plant, and the region is still
    // Poland's.
    let pol = index(s.world(), "POL") as u16;
    assert_eq!(done, Some(pol), "the railway is finished on Polish land");
    assert_eq!(levels(s.world()), before + 1);
}

#[test]
fn a_work_on_land_the_peace_leaves_to_another_leaves_the_queue() {
    let d = data(true);
    let mut s = at_war(&d);
    let (region, tag) = occupied(s.world()).expect("no Polish land is occupied");
    let rail = d.catalogue.building("railway").unwrap() as u16;
    s.submit(GameCommand::AddWork {
        tag: tag.clone(),
        region,
        kind: rail,
    });
    let t = s.sim.clock().date;
    s.sim.run_until(later(t, 2));
    assert!(!abroad(&d, s.world(), &tag).is_empty());
    // The peace: the war ends and the land goes back to Poland.
    {
        let w = s.sim.world_mut();
        w.war.conflicts.wars.clear();
        w.war.fighting.control.clear();
    }
    s.sim.run_until(later(t, 40));
    assert!(
        abroad(&d, s.world(), &tag).is_empty(),
        "the unfinished work leaves the occupier's queue"
    );
}

/// Why the month's rule queues what it queues: the occupier's money for works and the
/// transport the occupied region lacks. Run with `--ignored why --nocapture`.
#[test]
#[ignore = "a diagnosis"]
fn why_the_rule_builds() {
    let d = data(true);
    let mut s = at_war(&d);
    let (region, tag) = occupied(s.world()).expect("no Polish land is occupied");
    let t = s.sim.clock().date;
    for k in 0..6 {
        s.sim.run_until(later(t, 30 * k));
        let w = s.world();
        let m = &w.econ.markets[index(w, &tag)];
        let cg = d.catalogue.construction.unwrap() as usize;
        let committed: Fixed = m
            .queue
            .iter()
            .filter(|p| p.public)
            .map(|p| p.left * m.price[cg])
            .sum();
        let reserve = m.budget.revenue_avg * m.levers.reserve_weeks();
        let room = bf_sim::econ::money::borrowing_room(m);
        let r = &w.econ.regions[region as usize];
        let owner = &w.econ.markets[usize::from(r.market)];
        let tr = d.catalogue.good("transportation").unwrap();
        let li = bf_sim::econ::local::local_index(&d.catalogue, tr);
        let local = li.and_then(|li| r.local.get(li)).map(|l| (l.demand, l.buy));
        println!(
            "{:?}: {tag} treasury {:.3e}, reserve {:.3e}, committed {:.3e}, room {:.3e}; \
             transport local index {li:?} (demand, bought) {local:?}, owner's price {:.2} of base; \
             works abroad {:?}",
            s.sim.clock().date,
            m.treasury.to_f64_lossy(),
            reserve.to_f64_lossy(),
            committed.to_f64_lossy(),
            room.to_f64_lossy(),
            (owner.price[tr as usize] / d.catalogue.goods[tr as usize].base_price).to_f64_lossy(),
            abroad(&d, w, &tag)
        );
    }
}
