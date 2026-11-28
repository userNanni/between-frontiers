//! Equipment bought abroad (switch `equip_abroad`): a country equips a unit whose technology a
//! country it trades with makes, as the good is bought; an embargo of every maker, or war with
//! them, closes it. In 1925 no country holds the machine gun "diffused", so with the switch off 65
//! countries, Hungary among them, cannot equip even the infantry of 1925.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use bf_sim::war::system::{makers_abroad, newest_generation};
use laplace_schelling::Date;

fn data(on: bool) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = GameData::load(&root).unwrap_or_else(|e| panic!("{e}"));
    d.switches.equip_abroad = on;
    d
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

/// The catalogue as the tick reads it (the switch is set when the rules are built).
fn military(d: &GameData) -> std::sync::Arc<bf_sim::war::Military> {
    d.rules().war.expect("forces on").0
}

#[test]
fn hungary_buys_its_machine_guns_abroad_with_the_switch() {
    for on in [false, true] {
        let d = data(on);
        let w = d.new_world();
        let mil = military(&d);
        let ty = mil.unit("infantry").unwrap();
        let hun = index(&w, "HUN");
        let newest = newest_generation(&mil, &w, hun, ty);
        if on {
            assert_eq!(
                newest,
                Some(0),
                "with the switch Hungary equips the infantry of 1925"
            );
            let makers = makers_abroad(&mil, &w, hun, ty, 0);
            assert!(makers.contains(&(index(&w, "GBR") as u16)), "{makers:?}");
        } else {
            assert_eq!(
                newest, None,
                "without it, no one holds the machine gun diffused"
            );
        }
    }
}

/// An embargo of every maker closes the purchase: no one sells to Hungary.
#[test]
fn an_embargo_of_every_maker_closes_it() {
    let d = data(true);
    let mut w = d.new_world();
    let mil = military(&d);
    let ty = mil.unit("infantry").unwrap();
    let hun = index(&w, "HUN") as u16;
    let makers = makers_abroad(&mil, &w, hun as usize, ty, 0);
    assert!(!makers.is_empty());
    for m in makers {
        w.tariffs.embargoes.push((m, hun));
    }
    w.tariffs.embargoes.sort_unstable();
    assert!(makers_abroad(&mil, &w, hun as usize, ty, 0).is_empty());
    assert_eq!(newest_generation(&mil, &w, hun as usize, ty), None);
}

/// A maker the country is at war with does not sell to it: Czechoslovakia leaves Hungary's list
/// when Hungary declares on it.
#[test]
fn a_maker_at_war_does_not_sell() {
    let mut d = data(true);
    d.enable_crisis();
    let mil = military(&d);
    let ty = mil.unit("infantry").unwrap();
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    let (hun, cze) = (index(s.world(), "HUN"), index(s.world(), "CZE") as u16);
    assert!(makers_abroad(&mil, s.world(), hun, ty, 0).contains(&cze));
    s.submit(GameCommand::ChoosePlayer { tag: "HUN".into() });
    s.sim.run_until(Date::new(1925, 3, 2));
    s.submit(GameCommand::Demand {
        tag: "HUN".into(),
        target: "CZE".into(),
        demand: Proposal {
            side_a: vec!["HUN".into()],
            side_b: vec!["CZE".into()],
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
        tag: "HUN".into(),
        crisis: id,
        war: true,
    });
    s.sim.step();
    assert!(!makers_abroad(&mil, s.world(), hun, ty, 0).contains(&cze));
}

/// The switch's effect over ten years (the orchestrator's measure): how many countries can equip
/// generation 0 of each type in 1925, what the AI's orders become, and the military goods bought
/// over GDP. Run alone: `bf-cargo test --release -p bf-sim --test war_equip_abroad -- --ignored`.
#[test]
#[ignore]
fn ten_years_with_the_switch() {
    let run = |on: bool| {
        let d = data(on);
        let mil = military(&d);
        let mut s = Session::new(
            d.new_world(),
            1925,
            Date::new(1925, 1, 1),
            2,
            Some(d.rules()),
        );
        let w0 = s.world();
        let n = w0.countries.iter().count();
        let mut can: Vec<(String, usize)> = Vec::new();
        for (ty, u) in mil.types.iter().enumerate() {
            let k = (0..n)
                .filter(|&c| newest_generation(&mil, w0, c, ty as u16).is_some())
                .count();
            can.push((u.key.clone(), k));
        }
        s.sim.run_until(Date::new(1935, 1, 1));
        let w = s.world();
        let orders: usize = w.war.countries.iter().map(|c| c.queue.len()).sum();
        let raised: f64 = w
            .war
            .countries
            .iter()
            .flat_map(|c| c.formations.iter())
            .filter(|f| f.raised)
            .map(|f| f.elements.to_f64_lossy())
            .sum();
        let cat = &d.catalogue;
        let (mut mil_spend, mut gdp) = (0.0f64, 0.0f64);
        for m in &w.econ.markets {
            for (g, good) in cat.goods.iter().enumerate() {
                if good.category == "military" {
                    mil_spend += (m.demand[g] * m.price[g]).to_f64_lossy() * 52.0;
                }
            }
            gdp += m.gdp_last_year.to_f64_lossy();
        }
        (
            can,
            orders,
            raised,
            mil_spend / gdp.max(1.0),
            s.state_hash(),
        )
    };
    let (can_off, orders_off, raised_off, share_off, h_off) = run(false);
    let (can_on, orders_on, raised_on, share_on, h_on) = run(true);
    for ((k, a), (_, b)) in can_off.iter().zip(&can_on) {
        if a != b {
            println!("{k}: {a} countries can equip it in 1925 off, {b} on");
        }
    }
    println!(
        "1935: orders in the queues {orders_off} off, {orders_on} on; raised land elements {raised_off:.0} off, {raised_on:.0} on; military goods over GDP {:.2} % off, {:.2} % on",
        share_off * 100.0,
        share_on * 100.0
    );
    println!("hash off {h_off:?}, on {h_on:?}");
}
