//! TG1 (switch `rival_aid`): the metropole's rival helps the new country of a colonial war with
//! arms from its stocks and presses the metropole's war support, without joining the war.
//! Algeria revolts against France by hand, as in `war_colonial.rs`.

use std::collections::BTreeSet;
use std::path::PathBuf;

use bf_sim::borders::Operation;
use bf_sim::borders::Terms;
use bf_sim::borders::independence::{How, Record};
use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::war::colonial;
use laplace_schelling::Date;

fn load(rival_aid: bool, tweak: impl FnOnce(&mut GameData)) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let rules = if rival_aid { "war,rival_aid" } else { "war" };
    let mut d = GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    d.enable_crisis();
    tweak(&mut d);
    d
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

fn tag(w: &GameWorld, i: u16) -> String {
    w.countries
        .iter()
        .nth(usize::from(i))
        .unwrap()
        .1
        .tag
        .clone()
}

/// A month in, Algeria revolts: the garrison's states stay French, the rest secede as DZA.
fn revolt(d: &GameData) -> Session {
    revolt_of(d, "DZA", "FRA")
}

/// A month in, candidate `unit` revolts against `owner_tag`: the garrison's states stay, the
/// rest secede.
fn revolt_of(d: &GameData, unit: &str, owner_tag: &str) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    let date = Date::new(1925, 2, 3);
    s.sim.run_until(date);
    let k = d.rules().fight.as_ref().unwrap().colonial.clone().unwrap();
    let w = s.world();
    let owner = index(w, owner_tag);
    let states: BTreeSet<u16> = k.candidates[unit].iter().copied().collect();
    let regions: Vec<u32> = w
        .econ
        .regions
        .iter()
        .enumerate()
        .filter(|(_, r)| states.contains(&r.state) && r.market == owner)
        .map(|(i, _)| i as u32)
        .collect();
    let (_, released) = colonial::partition(w, &regions, &k.coastal, k.rules.garrison, false);
    let names: Vec<String> = released
        .iter()
        .map(|&r| {
            let id = w.econ.regions[r as usize].state;
            d.border_rules
                .state_ids
                .iter()
                .find(|(_, v)| **v == id)
                .map(|(k, _)| k.clone())
                .unwrap()
        })
        .collect();
    s.submit(GameCommand::Borders {
        op: Operation::Secede {
            from: owner_tag.into(),
            states: names,
            tag: unit.into(),
            overlord: None,
            signatories: Vec::new(),
            terms: Terms::default(),
        },
    });
    s.sim.step();
    s.sim.world_mut().independence.history.push(Record {
        date: Date::from_days(date.to_days() + 1),
        unit: unit.into(),
        owner,
        how: How::Revolt,
    });
    s
}

#[test]
fn off_there_is_no_system_and_it_needs_the_war() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let with = |r: &str| GameData::load_with(&root, r).unwrap_or_else(|e| panic!("{e}"));
    assert!(with("").rules().rival_aid.is_none());
    assert!(with("rival_aid").rules().rival_aid.is_none());
    assert!(with("war").rules().rival_aid.is_none());
    assert!(with("war,rival_aid").rules().rival_aid.is_some());
}

/// Half a year of the Algerian revolt with and without the switch: with it a rival arms the
/// irregulars and France's war support stands lower; the rival never joins the war.
#[test]
fn the_rival_arms_the_colony_and_presses_the_metropole() {
    // The rung at the lowest, so that France has a rival in 1925 whatever the relations say.
    let on = load(true, |d| {
        let c = d.war.as_mut().unwrap().conduct.as_mut().unwrap();
        let r = c.colonial.as_mut().unwrap().rival_aid.as_mut().unwrap();
        r.hostility_min = -1000;
    });
    let off = load(false, |_| {});
    let mil = &on.war.as_ref().unwrap().military;
    let ty = mil.unit("irregular");
    let mut a = revolt(&on);
    let mut b = revolt(&off);
    let end = Date::new(1925, 8, 20);
    a.sim.run_until(end);
    b.sim.run_until(end);
    let (wa, wb) = (a.world(), b.world());
    let (fra, dza) = (index(wa, "FRA"), index(wa, "DZA"));
    let armed = |w: &GameWorld| {
        w.war
            .countries
            .get(usize::from(dza))
            .map_or((0, 0), |c| colonial::irregulars(mil, ty, c))
    };
    // The value of the arms the new country holds, in its formations and its depot.
    let arms = |w: &GameWorld| {
        w.war.countries.get(usize::from(dza)).map_or(0, |c| {
            let lots: Vec<_> = c
                .formations
                .iter()
                .flat_map(|f| f.equipment.iter().copied())
                .chain(c.depot.iter().copied())
                .collect();
            mil.value_lots(&lots).to_int_floor()
        })
    };
    let support = |w: &GameWorld| w.war.fighting.support_of(fra).map_or(-1, |s| s.value);
    let k = wa.war.colonial.iter().find(|k| k.colony == dza).unwrap();
    let war = wa
        .war
        .conflicts
        .wars
        .iter()
        .find(|w| w.id == k.war)
        .unwrap();
    let sides: Vec<String> = war
        .side_a
        .iter()
        .chain(&war.side_b)
        .map(|&m| tag(wa, m))
        .collect();
    println!(
        "irregulars (armed): on {:?}, off {:?}; arms: on {}, off {}; FRA support: on {}, off {}; sides {sides:?}",
        armed(wa),
        armed(wb),
        arms(wa),
        arms(wb),
        support(wa),
        support(wb)
    );
    assert!(armed(wa).1 >= armed(wb).1);
    assert!(
        arms(wa) > arms(wb),
        "the rival's arms reach the new country"
    );
    assert!(
        support(wa) < support(wb),
        "the pressure lowers France's support"
    );
    assert_eq!(sides.len(), 2, "nobody else joins the war");
}

/// Who would be France's rival in 1925 at the data's rung, and how hostile each is.
#[test]
fn the_rival_at_the_data_rung() {
    let d = load(true, |_| {});
    let setup = d.rules().rival_aid.unwrap();
    let mut s = revolt(&d);
    // A week, for the forces to open the colonial war.
    s.sim.run_until(Date::new(1925, 2, 12));
    let w = s.world();
    assert!(w.war.colonial.iter().any(|k| !k.peace));
    let rel = bf_sim::relations::measure(
        &setup.relations,
        &setup.cat,
        w,
        setup.table.as_deref(),
        1925,
    );
    let fra = index(w, "FRA");
    let gdp = |m: u16| w.econ.markets[usize::from(m)].gdp_last_year;
    let floor =
        gdp(fra) * laplace_schelling::Fixed::from_ratio(i64::from(setup.rules.gdp_min), 1000);
    let mut h: Vec<(i32, String)> = rel
        .countries
        .iter()
        .filter(|m| m.country != fra && gdp(m.country) >= floor)
        .filter_map(|m| Some((rel.pair(m.country, fra)?.hostility, tag(w, m.country))))
        .collect();
    h.sort();
    h.reverse();
    println!(
        "hostility to FRA of those above the GDP floor: {:?}",
        &h[..h.len().min(8)]
    );
    let aid = bf_sim::war::rival_aid::aid(&setup, w, &rel);
    for x in &aid {
        println!("rival of {}: {}", tag(w, x.owner), tag(w, x.rival));
    }
    // The rival is the most hostile one above the rung, if any.
    let first = h
        .iter()
        .find(|(v, t)| *v >= setup.rules.hostility_min && t != "DZA");
    assert_eq!(
        aid.first().map(|x| tag(w, x.rival)),
        first.map(|(_, t)| t.clone())
    );
}

/// The conference: Algeria (FRA) and Malaya (GBR) revolt in 1925 and run `BF_YEARS` (8) years,
/// with and without the switch, a line a year: the rival, the irregulars (armed), the value of
/// the new country's arms, the metropole's support and whether the war goes on. `BF_RIVAL_MIN`
/// sets `hostility_min`.
#[test]
#[ignore = "long: the TG1 conference, run in the slot"]
fn a_colonial_war_with_the_rival() {
    let years: i32 = std::env::var("BF_YEARS")
        .ok()
        .and_then(|y| y.parse().ok())
        .unwrap_or(8);
    let rung: Option<i32> = std::env::var("BF_RIVAL_MIN")
        .ok()
        .and_then(|y| y.parse().ok());
    for (unit, owner) in [("DZA", "FRA"), ("MYS", "GBR")] {
        for on in [false, true] {
            let d = load(on, |d| {
                if let Some(v) = rung {
                    let c = d.war.as_mut().unwrap().conduct.as_mut().unwrap();
                    c.colonial
                        .as_mut()
                        .unwrap()
                        .rival_aid
                        .as_mut()
                        .unwrap()
                        .hostility_min = v;
                }
            });
            let mil = &d.war.as_ref().unwrap().military;
            let ty = mil.unit("irregular");
            let mut s = revolt_of(&d, unit, owner);
            println!("== {unit} against {owner}, rival_aid {on}, rung {rung:?}");
            for y in 0..years {
                s.sim.run_until(Date::new(1926 + y, 2, 20));
                let w = s.world();
                let (o, c) = (index(w, owner), index(w, unit));
                let k = w.war.colonial.iter().find(|k| k.colony == c);
                let going = k.is_some_and(|k| !k.peace);
                let (men, armed) = w
                    .war
                    .countries
                    .get(usize::from(c))
                    .map_or((0, 0), |cw| colonial::irregulars(mil, ty, cw));
                let arms = w.war.countries.get(usize::from(c)).map_or(0, |cw| {
                    let lots: Vec<_> = cw
                        .formations
                        .iter()
                        .flat_map(|f| f.equipment.iter().copied())
                        .chain(cw.depot.iter().copied())
                        .collect();
                    mil.value_lots(&lots).to_int_floor()
                });
                let rival = d.rules().rival_aid.as_ref().and_then(|setup| {
                    let rel = bf_sim::relations::measure(
                        &setup.relations,
                        &setup.cat,
                        w,
                        setup.table.as_deref(),
                        1926 + y,
                    );
                    let a = bf_sim::war::rival_aid::aid(setup, w, &rel);
                    a.first().map(|x| tag(w, x.rival))
                });
                let sup = |m: u16| w.war.fighting.support_of(m).map_or(-1, |x| x.value);
                println!(
                    "{}: rival {} | irregulars {men} ({armed}) | arms {arms} | support {owner} {} {unit} {} | going {going}",
                    1926 + y,
                    rival.unwrap_or_else(|| "-".into()),
                    sup(o),
                    sup(c)
                );
                if !going {
                    break;
                }
            }
        }
    }
}
