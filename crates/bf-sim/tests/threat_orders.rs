//! FN17 (switch `threat_orders`, with `ai_budget`): each January a country without a player
//! orders new ships and aircraft with `threat_share` of a year's room over its needs times its
//! threat ratio, that room over the IA5 peace ceiling's money, in place of the fixed `share`.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, Session};
use bf_sim::war::ai_orders::AiOrderRule;
use bf_sim::war::catalogue::Domain;
use laplace_schelling::{Date, Fixed};

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn rule(rules: &str) -> AiOrderRule {
    data(rules)
        .rules()
        .war
        .and_then(|(_, p)| p.ai_orders.clone())
        .unwrap()
}

#[test]
fn off_the_share_is_fixed() {
    assert_eq!(rule("war,ai_budget").by_threat, None);
    assert_eq!(rule("war,threat_orders").by_threat, None, "needs ai_budget");
    let on = rule("war,ai_budget,threat_orders");
    let cap = data("war")
        .war
        .unwrap()
        .peace
        .unwrap()
        .ai_budget
        .unwrap()
        .peace_cap;
    assert_eq!(on.by_threat, Some(cap));
}

/// The share by the threat ratio: a GDP of 1,000 and a ceiling of 50 per mille (50 a year);
/// a room of 25 is half the ratio, a room of 50 or more all of it.
#[test]
fn the_share_follows_the_ratio() {
    let mut r = rule("war,ai_budget,threat_orders");
    r.threat_share = 500;
    r.by_threat = Some(50);
    let gdp = Fixed::from_int(1000);
    assert_eq!(r.share_of(Fixed::from_int(25), gdp), 250);
    assert_eq!(r.share_of(Fixed::from_int(50), gdp), 500);
    assert_eq!(r.share_of(Fixed::from_int(80), gdp), 500);
    assert_eq!(r.share_of(Fixed::ZERO, gdp), 0);
    r.by_threat = None;
    assert_eq!(r.share_of(Fixed::from_int(25), gdp), r.share);
}

/// IU2: the player's government orders by the threat only when it asks
/// (`GameCommand::SetThreatOrders`), and only with the switch on: the orders in its queue after
/// the January of 1926, off, on and on without the switch.
#[test]
fn the_player_orders_by_the_threat_when_it_asks() {
    let queue = |rules: &str, on: bool| {
        let d = data(rules);
        let mut s = Session::new(
            d.new_world(),
            1925,
            Date::new(1925, 1, 1),
            2,
            Some(d.rules()),
        );
        s.submit(GameCommand::ChoosePlayer { tag: "GBR".into() });
        if on {
            s.submit(GameCommand::SetThreatOrders {
                tag: "GBR".into(),
                on: true,
            });
        }
        s.sim.run_until(Date::new(1926, 1, 15));
        let w = s.world();
        let ci = w
            .countries
            .iter()
            .position(|(_, c)| c.tag == "GBR")
            .unwrap();
        assert_eq!(w.war_levers.orders_by_threat(ci as u16), on);
        w.war.countries[ci].queue.len()
    };
    let rules = "war,forces,ai_budget,threat_orders";
    let (off, on) = (queue(rules, false), queue(rules, true));
    println!("GBR's queue in January 1926: off {off}, on {on}");
    assert!(
        on > off,
        "the orders by the threat add to the queue: {on} vs {off}"
    );
    let without = "war,forces,ai_budget";
    assert_eq!(
        queue(without, true),
        queue(without, false),
        "without the switch"
    );
}

/// The conference: the great powers in 1925, 1930, 1935 and 1939, with `ai_budget` and without
/// and with the switch: aircraft, naval tonnage (capital ships, carriers), open orders and the
/// military spending over GDP. `BF_EXTRA` adds rules.
#[test]
#[ignore = "two runs of 15 years; run in the slot"]
fn orders_by_the_threat_1925_to_1939() {
    let extra = std::env::var("BF_EXTRA").unwrap_or_default();
    for on in [false, true] {
        let rules = format!(
            "war,crisis,forces,ai_budget{}{extra}",
            if on { ",threat_orders" } else { "" }
        );
        println!("== rules: {rules}");
        let d = data(&rules);
        let mil = d.war.as_ref().unwrap().military.clone();
        let mut s = Session::new(
            d.new_world(),
            1925,
            Date::new(1925, 1, 1),
            2,
            Some(d.rules()),
        );
        for year in [1925, 1930, 1935, 1939] {
            s.sim.run_until(Date::new(year, 6, 1));
            let w = s.world();
            for tag in ["GBR", "USA", "FRA", "JAP", "GER", "ITA", "SOV"] {
                let Some(ci) = w.countries.iter().position(|(_, c)| c.tag == tag) else {
                    continue;
                };
                let c = &w.war.countries[ci];
                let m = &w.econ.markets[ci];
                let (mut aircraft, mut tons, mut capital, mut carriers) = (0.0, 0.0, 0.0, 0.0);
                for f in c.formations.iter().filter(|f| !f.colonial) {
                    let ty = &mil.types[f.unit as usize];
                    let n = f.elements.to_f64_lossy();
                    match ty.domain {
                        Domain::Air => aircraft += n,
                        Domain::Sea => {
                            let t =
                                n * f64::from(mil.spec(f.unit, usize::from(f.generation)).tonnage);
                            tons += t;
                            match ty.key.as_str() {
                                "battleship" => capital += t,
                                "carrier" => carriers += t,
                                _ => {}
                            }
                        }
                        _ => {}
                    }
                }
                let gdp = m.gdp_last_year.to_f64_lossy().max(1.0);
                let spend: f64 = c
                    .orders
                    .iter()
                    .map(|(g, q)| (*q * m.price[usize::from(*g)]).to_f64_lossy())
                    .sum();
                let open: f64 = c
                    .queue
                    .iter()
                    .map(|o| (o.ordered - o.delivered).to_f64_lossy())
                    .sum();
                println!(
                    "{year} {tag}: aircraft {aircraft:.0} | naval {:.0} kt (capital {:.0}, carriers {:.0}) | open orders {open:.0} elements | military spending {:.2} % of GDP",
                    tons / 1000.0,
                    capital / 1000.0,
                    carriers / 1000.0,
                    spend * 52.0 * 100.0 / gdp
                );
            }
        }
    }
}
