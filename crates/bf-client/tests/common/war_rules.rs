//! The scenario of the three war rules in the forces tab (`conscript_payroll`, `essential_men`,
//! `depot_ammunition`): the Soviet Union, played, attacks Poland in 1925 and mobilizes. The
//! reserve, the depot's ammunition and what the market delivers are put in for the screen, not
//! results of the game. Included with `#[path = "common/war_rules.rs"] mod war_rules;`.
#![allow(dead_code)]

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use laplace_schelling::Fixed;
use laplace_schelling::calendar::Date;

pub const TAG: &str = "SOV";
pub const OFF: &str = "war,forces,crisis";
pub const ON: &str =
    "war,forces,crisis,call_up_from_all,conscript_payroll,essential_men,depot_ammunition";

/// The Soviet Union at war with `rules`, months into a mobilization that the reserve does not
/// stop.
pub fn at_war(rules: &str) -> Session {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    // The war has to last until the date read.
    if let Some(c) = d.war.as_mut().and_then(|w| w.conduct.as_mut()) {
        c.support.overrun = 2000;
        c.support.capital_overrun = 2000;
        c.support.collapse = 0;
        c.support.peace = 0;
    }
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: TAG.into() });
    s.sim.run_until(Date::new(1925, 3, 2));
    s.submit(GameCommand::Demand {
        tag: TAG.into(),
        target: "POL".into(),
        demand: Proposal {
            side_a: vec![TAG.into()],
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
    let crisis = s.world().war.conflicts.crises[0].id;
    s.submit(GameCommand::Declare {
        tag: TAG.into(),
        crisis,
        war: true,
    });
    s.sim.step();
    let me = index(&s);
    let c = &mut s.sim.world_mut().war.countries[me];
    c.mobilized = true;
    c.reserve = 24_000_000;
    s.sim.run_until(Date::new(1925, 6, 9));
    assert!(
        bf_sim::war::budget::at_war(s.world(), me),
        "the war goes on"
    );
    s
}

fn index(s: &Session) -> usize {
    let mut all = s.world().countries.iter();
    all.position(|(_, c)| c.tag == TAG).expect("the country")
}

/// Puts `mille` thousandths of a week of combat in the depot, the market delivering `market`
/// per mille of the front's order.
pub fn ammunition(s: &mut Session, mille: i64, market: i64) {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = GameData::load(&root).expect("game data");
    let ammo = d.war.expect("war data").military.rules.ammunition;
    let me = index(s);
    let w = s.sim.world_mut();
    let sum = |l: &[(u16, Fixed)]| -> Fixed {
        let mine = l.iter().filter(|(g, _)| *g == ammo);
        mine.map(|(_, q)| *q).sum()
    };
    let c = &mut w.war.countries[me];
    let asked = sum(&c.orders) - sum(&c.upgrade);
    assert!(asked.is_positive(), "the front asks for ammunition");
    c.upgrade.retain(|(g, _)| *g != ammo);
    for o in c.orders.iter_mut().filter(|(g, _)| *g == ammo) {
        o.1 = asked;
    }
    c.depot.retain(|(g, _)| *g != ammo);
    c.depot.push((ammo, asked * Fixed::from_ratio(mille, 1000)));
    c.depot.sort_by_key(|e| e.0);
    w.econ.markets[me].buy_ratio[usize::from(ammo)] = Fixed::from_ratio(market, 1000);
}
