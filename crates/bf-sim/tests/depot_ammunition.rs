//! MU1, the depot's ammunition (switch `depot_ammunition`, off; docs/war.pt-BR.md, "A munição do
//! depósito (MU1)"): Poland, attacked by the Soviet Union and with no ammunition on its market,
//! fights in full while its depot lasts and then weaker; without a depot it falls at once.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use laplace_schelling::{Date, Fixed};

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    d.enable_crisis();
    // The war has to last as long as the depot.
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

/// The Soviet Union, played, declares on Poland and attacks.
fn at_war(d: &GameData) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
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
    s.sim.step();
    s.submit(GameCommand::SetPosture {
        tag: "SOV".into(),
        enemy: "POL".into(),
        attack: true,
    });
    // Three Mondays: the orders are those of combat.
    s.sim.run_until(Date::new(1925, 4, 7));
    s
}

/// Poland blockaded, with `mille` thousandths of a week of combat in its depot: for each week, the ammunition
/// left in it (thousandths of a week's order) and the supply its front had.
fn blockaded(rules: &str, mille: i64) -> Vec<(i64, Fixed)> {
    let d = data(rules);
    let ammo = d.war.as_ref().unwrap().military.rules.ammunition;
    let mut s = at_war(&d);
    let pol = index(s.world(), "POL");
    let sum = |l: &[(u16, Fixed)]| -> Fixed {
        let mine = l.iter().filter(|(g, _)| *g == ammo);
        mine.map(|(_, q)| *q).sum()
    };
    let c = &mut s.sim.world_mut().war.countries[usize::from(pol)];
    let asked = sum(&c.orders) - sum(&c.upgrade);
    assert!(asked.is_positive());
    c.depot.retain(|(g, _)| *g != ammo);
    c.depot.push((ammo, asked * Fixed::from_ratio(mille, 1000)));
    c.depot.sort_by_key(|e| e.0);
    let mut out = Vec::new();
    let r = d.rules();
    let (mil, peace) = r.war.as_ref().unwrap();
    for _ in 0..8 {
        // The screen's reading of the week to come, with the market closed as below.
        let w = s.sim.world_mut();
        w.econ.markets[usize::from(pol)].buy_ratio[usize::from(ammo)] = Fixed::ZERO;
        let read = bf_sim::war::ammunition_reading(s.world(), mil, peace, usize::from(pol));
        assert_eq!(read.is_some(), rules.contains("depot_ammunition"));
        let before = sum(&s.world().war.countries[usize::from(pol)].depot);
        // A week, with nothing on the market whenever the forces read it.
        for _ in 0..7 {
            let m = &mut s.sim.world_mut().econ.markets[usize::from(pol)];
            m.buy_ratio[usize::from(ammo)] = Fixed::ZERO;
            s.sim.step();
        }
        let w = s.world();
        let left = sum(&w.war.countries[usize::from(pol)].depot);
        if let Some(x) = read {
            // What it says the depot gives is what leaves it, but for the week's wear.
            let gone = before - left - x.drawn;
            let wear = before * mil.rules.maintenance;
            assert!(
                gone >= Fixed::ZERO && gone <= wear,
                "{x:?}: {before:?} to {left:?}"
            );
            assert_eq!(x.rationed(), before < x.asked, "{x:?}");
        }
        let supply = w
            .war
            .fighting
            .last_week
            .iter()
            .filter(|g| g.outcome.engaged && (g.a == pol || g.b == pol))
            .map(|g| g.outcome.terms[usize::from(g.b == pol)].supply)
            .max()
            .expect("the front is engaged");
        out.push(((left / asked * 1000).to_int_round(), supply));
    }
    out
}

#[test]
fn a_blockaded_country_fights_on_its_depot() {
    let on = "war,forces,depot_ammunition";
    let (full, none, off) = std::thread::scope(|t| {
        let a = t.spawn(|| blockaded(on, 3_500));
        let b = t.spawn(|| blockaded(on, 0));
        let c = t.spawn(|| blockaded("war,forces", 3_500));
        (a.join().unwrap(), b.join().unwrap(), c.join().unwrap())
    });
    println!("depot {full:?}\nno depot {none:?}\noff {off:?}");
    // The floor of a front with no ammunition (`supply_floor`).
    let floor = none[0].1;
    assert!(floor < Fixed::from_ratio(3, 10), "{floor:?}");
    assert!(none.iter().all(|x| x.1 == floor), "{none:?}");
    // In full while a week is in stock, then less every week, down to the floor.
    assert_eq!(full[0].1, Fixed::ONE);
    assert_eq!(full[1].1, Fixed::ONE);
    assert!(full.windows(2).all(|w| w[1].1 <= w[0].1), "{full:?}");
    assert!(full.windows(2).all(|w| w[1].0 <= w[0].0), "{full:?}");
    assert!(
        full.iter().any(|x| x.1 < Fixed::ONE && x.1 > floor),
        "no step from full to nothing: {full:?}"
    );
    assert!(full[7].1 < Fixed::from_ratio(1, 2), "{full:?}");
    // Off, a full depot is no help and keeps its ammunition but for the wear.
    assert_eq!(off[0].1, floor);
    assert!(off[7].0 > 3_000, "{off:?}");
}
