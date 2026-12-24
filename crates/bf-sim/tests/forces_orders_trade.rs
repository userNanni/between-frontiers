//! The forces' orders sought abroad (switch `forces_orders_trade`, docs/war.pt-BR.md, "A
//! encomenda das forças lá fora"): arms reach a country that makes none; without trade by pair, or
//! with `market_orders_trade` on, the switch changes nothing; the warhead's goods stay home; and a
//! war that opens in the middle of the month closes the pair in its own week.

use std::path::PathBuf;
use std::sync::OnceLock;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session, Switches};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use bf_sim::war::fight::war_pairs;
use bf_sim::war::{state_purchases, state_purchases_fixed};
use laplace_schelling::{Date, Fixed, Weekday};

fn load() -> GameData {
    GameData::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
}

fn data() -> &'static GameData {
    static DATA: OnceLock<GameData> = OnceLock::new();
    DATA.get_or_init(load)
}

/// Two months of 1925 with the shipped rules and `change`.
fn run(change: impl Fn(&mut Switches)) -> Session {
    let mut switches = Switches::shipped();
    change(&mut switches);
    let d = data();
    let rules = d.rules_with(switches);
    let mut s = Session::new(d.new_world(), 1925, Date::new(1925, 1, 1), 2, Some(rules));
    s.sim.run_until(Date::new(1925, 3, 1));
    s
}

/// The arms imported this week: the pairs of country and good, and their value at base prices.
fn arms_imported(w: &GameWorld) -> (usize, Fixed) {
    let cat = &data().catalogue;
    let (mut n, mut value) = (0, Fixed::ZERO);
    for m in &w.econ.markets {
        for (gi, good) in cat.goods.iter().enumerate() {
            if cat.military[gi] && m.net_import[gi].is_positive() {
                n += 1;
                value += m.net_import[gi] * good.base_price;
            }
        }
    }
    (n, value)
}

#[test]
fn arms_come_from_abroad_only_with_the_switch() {
    assert!(!data().rules().switches.forces_orders_trade, "ships off");
    let off = run(|_| {});
    let on = run(|s| s.forces_orders_trade = true);
    let (before, after) = (arms_imported(off.world()), arms_imported(on.world()));
    println!("arms imported in the week, off {before:?}, on {after:?}");
    assert!(after.0 > before.0 && after.1 > before.1);
    // Some country that makes none of a good receives it.
    let cat = &data().catalogue;
    let bought = on.world().econ.markets.iter().any(|m| {
        (0..cat.goods.len()).any(|gi| {
            cat.military[gi] && m.net_import[gi].is_positive() && m.supply[gi] == m.net_import[gi]
        })
    });
    assert!(bought, "no country without its own arms imports any");
    for m in &on.world().econ.markets {
        for (gi, good) in cat.goods.iter().enumerate() {
            assert!(
                good.tradable || m.net_import[gi] == Fixed::ZERO,
                "{} crosses a border",
                good.key
            );
        }
    }
}

#[test]
fn it_needs_trade_by_pair_and_adds_nothing_to_market_orders_trade() {
    let pool = |on| {
        run(|s| {
            s.trade_by_pair = false;
            s.forces_orders_trade = on;
        })
        .state_hash()
    };
    assert_eq!(pool(false), pool(true), "without trade by pair");
    let all = |on| {
        run(|s| {
            s.market_orders_trade = true;
            s.forces_orders_trade = on;
        })
        .state_hash()
    };
    assert_eq!(all(false), all(true), "with market_orders_trade");
}

#[test]
fn the_goods_of_the_warhead_stay_home() {
    let cat = &data().catalogue;
    for key in ["weapon_cores", "weapon_assemblies"] {
        let good = cat.goods.iter().find(|g| g.key == key).unwrap();
        assert!(!good.tradable, "{key}");
    }
}

/// Both lists of the state's purchases say where the forces' orders start, and hold them there as
/// the money cuts them.
#[test]
fn the_forces_orders_are_the_tail_the_budget_cut() {
    let cat = &data().catalogue;
    let price: Vec<Fixed> = cat.goods.iter().map(|g| g.base_price).collect();
    let good = |key: &str| cat.goods.iter().position(|g| g.key == key).unwrap() as u16;
    let (fuel, guns, tools) = (good("fuel"), good("artillery"), good("tools"));
    // Fuel is in both parts: only the forces' line of it is in the tail.
    let asked = [
        (fuel, Fixed::from_int(100)),
        (guns, Fixed::from_int(100)),
        (tools, Fixed::ZERO),
    ];
    let cost: Fixed = asked.iter().map(|(g, q)| *q * price[*g as usize]).sum();
    let budget = cost;
    let check = |(list, from): (Vec<(u16, Fixed)>, usize), room: Fixed| {
        assert_eq!(from, 1, "one civilian line");
        assert_eq!(list[0].0, fuel);
        let tail = &list[from..];
        assert_eq!(tail.iter().map(|t| t.0).collect::<Vec<_>>(), [fuel, guns]);
        let spent: Fixed = tail.iter().map(|(g, q)| *q * price[*g as usize]).sum();
        assert!(spent <= room && spent > room.mul_ratio(99, 100));
        assert!(tail.iter().all(|(_, q)| *q < Fixed::from_int(100)));
    };
    let half = budget.mul_ratio(1, 2);
    let basket = [(fuel, 500_i64)];
    check(
        state_purchases(cat, basket.iter(), &asked, budget, &price),
        half,
    );
    let basket = [(fuel, 500_000_i64)].into_iter();
    check(
        state_purchases_fixed(cat, basket, &asked, budget, half, &price),
        half,
    );
}

/// The trade of the year so far between `a` and `b`, both ways.
fn traded(w: &GameWorld, a: usize, b: usize) -> Fixed {
    let (t, n) = (&w.econ.trade.year, w.econ.markets.len());
    t[a * n + b] + t[b * n + a]
}

#[test]
fn a_war_in_the_middle_of_the_month_closes_the_pair_that_week() {
    let mut d = load();
    d.enable_crisis();
    d.switches.war = true;
    // The overrun rule off, or Hungary is out of the war in days.
    let conduct = d.war.as_mut().unwrap().conduct.as_mut().unwrap();
    conduct.support.overrun = 2000;
    conduct.support.capital_overrun = 2000;
    d.switches.forces_orders_trade = true;
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    let index = |w: &GameWorld, tag: &str| w.countries.iter().position(|(_, c)| c.tag == tag);
    let hun = index(s.world(), "HUN").unwrap();
    let cze = index(s.world(), "CZE").unwrap();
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
    let before = traded(s.world(), hun, cze);
    // The refusal has come by then, and two weeks of March are still to trade.
    s.sim.run_until(Date::new(1925, 3, 20));
    let open = traded(s.world(), hun, cze);
    assert!(open > before, "the two trade in peace");
    let id = s.world().war.conflicts.crises[0].id;
    s.submit(GameCommand::Declare {
        tag: "HUN".into(),
        crisis: id,
        war: true,
    });
    s.sim.step();
    assert!(!s.world().war.conflicts.wars.is_empty(), "the war is on");
    // Day by day while the pair is at war: the trade settles on Mondays, and the first one falls in
    // the middle of March.
    let pair = (hun.min(cze) as u16, hun.max(cze) as u16);
    let mut mondays = Vec::new();
    while s.clock().date < Date::new(1925, 4, 7) && war_pairs(s.world()).contains(&pair) {
        let date = s.clock().date;
        s.sim.step();
        println!(
            "{date}: {:?}, still at war {}",
            traded(s.world(), hun, cze) - open,
            war_pairs(s.world()).contains(&pair)
        );
        assert_eq!(traded(s.world(), hun, cze), open, "traded at war on {date}");
        if date.weekday() == Weekday::Monday {
            mondays.push(date);
        }
    }
    println!("at war until {}", s.clock().date);
    let first = mondays.first().expect("a Monday at war");
    assert!((8..=28).contains(&first.day), "{first}");
}
