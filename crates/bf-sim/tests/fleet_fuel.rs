//! CF1 (switch `fleet_fuel`): the first generation of the coal-fired ships burns part of its fuel
//! as coal, a navy at its station burns more the farther it is from its own ports, and short of
//! the fuel its market delivers it fights worse.

use std::collections::BTreeSet;
use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use bf_sim::sea::RouteOptions;
use bf_sim::war::sea::Fleet;
use laplace_schelling::{Date, Fixed};

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

fn session(d: &GameData) -> Session {
    Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    )
}

#[test]
fn off_nothing_is_resolved() {
    let off = data("war,forces").rules();
    assert!(off.war.as_ref().unwrap().1.fleet_fuel.is_none());
    assert!(
        off.fight
            .as_ref()
            .unwrap()
            .sea
            .as_ref()
            .unwrap()
            .fuel
            .is_none()
    );
    let on = data("war,forces,fleet_fuel").rules();
    assert!(on.war.as_ref().unwrap().1.fleet_fuel.is_some());
    assert!(
        on.fight
            .as_ref()
            .unwrap()
            .sea
            .as_ref()
            .unwrap()
            .fuel
            .is_some()
    );
}

/// France's needs of 1925: with the switch, part of the navy's oil is bought as coal, at more
/// tonnes than the oil it replaces.
#[test]
fn the_first_generation_burns_coal() {
    let (off, on) = (data("war,forces"), data("war,forces,fleet_fuel"));
    let s = session(&off);
    let w = s.world();
    let fra = usize::from(index(w, "FRA"));
    let cw = &w.war.countries[fra];
    let need = |d: &GameData| {
        let (mil, peace) = d.rules().war.unwrap();
        let (orders, _) = bf_sim::war::system::needs_of(&mil, &peace, cw, false, Some((w, fra)));
        let get = |g: u16| {
            orders
                .iter()
                .find(|(k, _)| *k == g)
                .map_or(Fixed::ZERO, |e| e.1)
        };
        let coal = d.catalogue.good("coal").unwrap();
        (get(mil.rules.fuel), get(coal))
    };
    let ((oil_off, coal_off), (oil_on, coal_on)) = (need(&off), need(&on));
    println!("FRA a week: oil {oil_off} coal {coal_off} off; oil {oil_on} coal {coal_on} on");
    assert_eq!(coal_off, Fixed::ZERO);
    assert!(coal_on.is_positive());
    assert!(oil_on < oil_off);
    // Coal takes more tonnes than the oil it replaces.
    assert!(oil_on + coal_on > oil_off);
}

/// A navy at a station far from its ports burns more, up to `far_max`; at its own port's zone,
/// the fuel of `units.ron`.
#[test]
fn far_from_the_ports_it_burns_more() {
    let d = data("war,forces,fleet_fuel");
    let r = d.rules();
    let x = r.war.as_ref().unwrap().1.fleet_fuel.clone().unwrap();
    let mut s = session(&d);
    let w = s.world();
    let gbr = index(w, "GBR");
    let jap = index(w, "JAP");
    let ports = |c: u16| -> Vec<u16> {
        let mut z: Vec<u16> = w
            .econ
            .regions
            .iter()
            .filter(|r| r.market == c)
            .flat_map(|r| x.graph.ports_of(r.state).iter().map(|(z, _)| *z))
            .collect();
        z.sort_unstable();
        z.dedup();
        z
    };
    let home = ports(jap)[0];
    let (dist, _) = x.graph.reach(
        &ports(jap),
        &BTreeSet::new(),
        &RouteOptions::open("9999-12-31"),
    );
    // The zone farthest from Japan's ports that it reaches.
    let far = (0..dist.len())
        .filter(|&z| dist[z] != u32::MAX)
        .max_by_key(|&z| (dist[z], z))
        .unwrap() as u16;
    assert_eq!(x.far(w, jap), Fixed::ONE, "no station, no more fuel");
    let at = |s: &mut Session, zone: u16| {
        s.sim.world_mut().war.sea.fleets = vec![Fleet {
            country: jap,
            zone,
            ships: 10,
            against: Some(gbr),
        }];
        x.far(s.world(), jap)
    };
    let near = at(&mut s, home);
    let away = at(&mut s, far);
    println!(
        "JAP at {home}: {near}; at {far} ({} km): {away}",
        dist[usize::from(far)]
    );
    assert_eq!(near, Fixed::ONE);
    assert!(away > Fixed::ONE);
    assert!(away <= Fixed::from_ratio(i64::from(x.rules.far_max), 1000));
}

/// The navy's supply is the fuel and the coal its market delivered, weighted by what it burns.
#[test]
fn short_of_fuel_it_fights_worse() {
    let d = data("war,forces,fleet_fuel");
    let r = d.rules();
    let (mil, peace) = r.war.clone().unwrap();
    let x = peace.fleet_fuel.clone().unwrap();
    let mut s = session(&d);
    let gbr = index(s.world(), "GBR");
    let set = |s: &mut Session, oil: Fixed, coal: Fixed| {
        let m = &mut s.sim.world_mut().econ.markets[usize::from(gbr)];
        m.buy_ratio[usize::from(mil.rules.fuel)] = oil;
        m.buy_ratio[usize::from(x.coal)] = coal;
        x.fill(&mil, s.world(), gbr)
    };
    let full = set(&mut s, Fixed::ONE, Fixed::ONE);
    let no_oil = set(&mut s, Fixed::ZERO, Fixed::ONE);
    let no_coal = set(&mut s, Fixed::ONE, Fixed::ZERO);
    let none = set(&mut s, Fixed::ZERO, Fixed::ZERO);
    println!("GBR fill: full {full}, no oil {no_oil}, no coal {no_coal}, none {none}");
    assert_eq!(full, Fixed::ONE);
    assert_eq!(none, Fixed::ZERO);
    // Oil is most of the fuel: without it the navy is worse off than without coal.
    assert!(no_oil < no_coal && no_coal < full);
}

/// The conference: Britain declares on Germany and Japan on the United States in March 1925, a
/// year with and without the switch; every quarter, for each side, its stations (zone, ships),
/// the fuel factor of the distance, the fuel its market delivered and the ships left.
#[test]
#[ignore = "long: the CF1 conference, run in the slot"]
fn a_year_at_sea_with_the_fuel() {
    use bf_sim::game::GameCommand;
    use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
    let weeks: u32 = std::env::var("BF_WEEKS")
        .ok()
        .and_then(|y| y.parse().ok())
        .unwrap_or(52);
    for (by, target) in [("GBR", "GER"), ("JAP", "USA")] {
        for on in [false, true] {
            let mut d = data(if on {
                "war,forces,fleet_fuel"
            } else {
                "war,forces"
            });
            d.enable_crisis();
            // The sea, not the end of the war.
            if let Some(c) = d.war.as_mut().and_then(|w| w.conduct.as_mut()) {
                c.support.overrun = 2000;
                c.support.capital_overrun = 2000;
                c.support.peace = -1;
                c.support.collapse = -1;
            }
            let r = d.rules();
            let (mil, peace) = r.war.clone().unwrap();
            let mut s = session(&d);
            s.submit(GameCommand::ChoosePlayer { tag: by.into() });
            s.sim.run_until(Date::new(1925, 3, 2));
            s.submit(GameCommand::Demand {
                tag: by.into(),
                target: target.into(),
                demand: Proposal {
                    side_a: vec![by.into()],
                    side_b: vec![target.into()],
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
                tag: by.into(),
                crisis: id,
                war: true,
            });
            println!("== {by} on {target}, fleet_fuel {on}");
            for k in 1..=weeks {
                for _ in 0..7 {
                    s.sim.step();
                }
                if k % 13 != 0 {
                    continue;
                }
                let w = s.world();
                let mut line = format!("week {k}:");
                for t in [by, target] {
                    let c = index(w, t);
                    let stations: Vec<(u16, u64)> = w
                        .war
                        .sea
                        .fleets
                        .iter()
                        .filter(|f| f.country == c)
                        .map(|f| (f.zone, f.ships))
                        .collect();
                    let (far, fill) = peace
                        .fleet_fuel
                        .as_ref()
                        .map_or((Fixed::ONE, Fixed::ONE), |x| {
                            (x.far(w, c), x.fill(&mil, w, c))
                        });
                    let ships: i64 = w.war.countries[usize::from(c)]
                        .formations
                        .iter()
                        .filter(|f| mil.types[f.unit as usize].domain == bf_sim::war::Domain::Sea)
                        .map(|f| f.elements.to_int_floor())
                        .sum();
                    line += &format!(" {t} at {stations:?} far {far} fill {fill} ships {ships};");
                }
                println!("{line}");
            }
        }
    }
}
