//! The war economy (switch `war_economy`, the owner's EG1): civilian plants of goods close to a
//! military one convert to it through months in conversion, paid by the treasury, and come back.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use laplace_schelling::{Date, Fixed};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn data(rules: &str) -> GameData {
    GameData::load_with(&root(), rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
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

/// Levels of building `key` in market `ci`'s regions.
fn levels(d: &GameData, w: &GameWorld, ci: usize, key: &str) -> i64 {
    let k = d.catalogue.building(key).unwrap() as u16;
    w.econ
        .regions
        .iter()
        .filter(|r| r.market as usize == ci)
        .flat_map(|r| r.plants.iter().filter(move |p| p.kind == k))
        .map(|p| p.levels)
        .sum()
}

/// Levels of the pairs' civilian and military buildings in `ci`, plus those in conversion.
fn total(d: &GameData, w: &GameWorld, ci: usize) -> i64 {
    let keys = [
        "automobile_plant",
        "machinery_plant",
        "aircraft_plant",
        "shipyard",
        "tool_works",
        "appliance_factory",
        "household_goods_factory",
        "armor_plant",
        "artillery_foundry",
        "military_aircraft_plant",
        "naval_yard",
        "small_arms_factory",
        "munitions_plant",
    ];
    let here: i64 = keys.iter().map(|k| levels(d, w, ci, k)).sum();
    let market = |ri: u32| w.econ.regions[ri as usize].market;
    here + w.war_economy.in_conversion(market, ci as u16)
}

#[test]
fn off_nothing_converts_and_the_command_does_nothing() {
    let d = data("");
    let mut s = session(&d);
    s.submit(GameCommand::SetWarEconomy {
        tag: "USA".into(),
        share: Some(300),
    });
    s.sim.run_until(Date::new(1925, 3, 1));
    let w = s.world();
    assert!(w.war_economy.batches.is_empty());
    assert!(w.war_economy.converted.is_empty());
}

#[test]
fn a_fixed_share_converts_through_months_and_comes_back() {
    let d = data("war_economy");
    let mut s = session(&d);
    s.sim.run_until(Date::new(1925, 1, 2));
    let usa = index(s.world(), "USA");
    let before = total(&d, s.world(), usa);
    let cars = levels(&d, s.world(), usa, "automobile_plant");
    assert!(cars > 0);
    s.submit(GameCommand::SetWarEconomy {
        tag: "USA".into(),
        share: Some(300),
    });
    // The first month: a tenth of the sources leave for the conversion, idle.
    s.sim.run_until(Date::new(1925, 1, 10));
    let w = s.world();
    assert!(!w.war_economy.batches.is_empty(), "levels in conversion");
    assert!(levels(&d, w, usa, "automobile_plant") < cars);
    assert!(w.war_economy.converted.is_empty(), "none arrived yet");
    assert!(
        w.war_economy
            .retool
            .get(usa)
            .is_some_and(|r| r.is_positive()),
        "the treasury pays the retooling"
    );
    // Within the same week the levels only moved (the economy's own building and wear aside).
    let moved = total(&d, w, usa);
    assert!((moved - before).abs() <= 2, "{before} → {moved}");
    // Six months later the first batch arrives in the military plants.
    s.sim.run_until(Date::new(1925, 7, 10));
    let w = s.world();
    let arrived: i64 = w.war_economy.converted.iter().map(|c| c.levels).sum();
    assert!(arrived > 0, "the converted levels arrive");
    // Back on the rule, in peace: after three calm months the levels go back.
    s.submit(GameCommand::SetWarEconomy {
        tag: "USA".into(),
        share: Some(0),
    });
    s.sim.run_until(Date::new(1926, 6, 10));
    let w = s.world();
    let back: i64 = w
        .war_economy
        .batches
        .iter()
        .filter(|b| b.back)
        .map(|b| b.levels)
        .sum();
    let still: i64 = w.war_economy.converted.iter().map(|c| c.levels).sum();
    assert!(back > 0 || still < arrived, "the levels come back");
}

/// The year of war of the USSR against Poland (as in `war_ai_budget`), with and without the
/// war economy: each month the military goods ordered and bought, the levels in conversion and
/// converted, and the civilian sources' goods (price and the share not bought). Run:
/// `bf-cargo test --release -p bf-sim --test war_economy -- --ignored year --nocapture`.
#[test]
#[ignore]
fn a_year_of_war_with_and_without_the_war_economy() {
    for rules in ["ai_budget", "ai_budget,war_economy"] {
        println!("== {rules}");
        let mut d = data(rules);
        d.enable_crisis();
        d.switches.war = true;
        if let Some(c) = d.war.as_mut().and_then(|w| w.conduct.as_mut()) {
            c.support.overrun = 2000;
            c.support.capital_overrun = 2000;
            c.support.collapse = 0;
            c.support.peace = 0;
        }
        let mut s = session(&d);
        s.submit(GameCommand::ChoosePlayer { tag: "SOV".into() });
        s.sim.run_until(Date::new(1925, 3, 2));
        s.submit(GameCommand::Demand {
            tag: "SOV".into(),
            target: "POL".into(),
            demand: Proposal {
                side_a: vec!["SOV".into()],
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
            tag: "SOV".into(),
            crisis: id,
            war: true,
        });
        s.sim.run_until(Date::new(1925, 3, 27));
        s.submit(GameCommand::SwitchCountry { tag: "SWE".into() });
        let cat = d.catalogue.clone();
        let goods = [
            "automobiles",
            "machinery",
            "household_goods",
            "appliances",
            "tools",
        ];
        for month in 0..13 {
            let y = 1925 + (3 + month) / 12;
            let mo = (3 + month) % 12;
            s.sim.run_until(Date::new(y, mo as u8 + 1, 12));
            let w = s.world();
            let sov = index(w, "SOV");
            let m = &w.econ.markets[sov];
            let gdp = m.gdp_last_year.to_f64_lossy().max(1.0) / 52.0;
            let (ordered, bought) = w.war.orders(sov).map_or((0.0, 0.0), |o| {
                o.iter().fold((0.0, 0.0), |(a, b), (g, q)| {
                    let p = m.price[*g as usize];
                    (
                        a + (*q * p).to_f64_lossy(),
                        b + (*q * m.buy_ratio[*g as usize] * p).to_f64_lossy(),
                    )
                })
            });
            let market = |ri: u32| w.econ.regions[ri as usize].market;
            let converting = w.war_economy.in_conversion(market, sov as u16);
            let converted: i64 = w
                .war_economy
                .converted
                .iter()
                .filter(|c| market(c.region) as usize == sov)
                .map(|c| c.levels)
                .sum();
            let civil: Vec<String> = goods
                .iter()
                .filter_map(|k| {
                    let g = cat.good(k)? as usize;
                    Some(format!(
                        "{k} price {:.2}, not bought {:.0} %",
                        (m.price[g] / cat.goods[g].base_price).to_f64_lossy(),
                        (Fixed::ONE - m.buy_ratio[g]).to_f64_lossy() * 100.0
                    ))
                })
                .collect();
            println!(
                "{y}-{:02} SOV: military ordered {:.1} %, bought {:.1} % of GDP ({:.0} % of the orders); levels in conversion {converting}, converted {converted}; GDP {:.0}; {}",
                mo + 1,
                ordered / gdp * 100.0,
                bought / gdp * 100.0,
                bought / ordered.max(1e-9) * 100.0,
                m.gdp_last_year.to_f64_lossy(),
                civil.join("; ")
            );
        }
    }
}
