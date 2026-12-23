//! AE1 A (switch `no_army_no_orders`, off; docs/war.pt-BR.md, "Sem exército, sem encomenda (AE1
//! A)"): in peace a country without forces buys nothing for the depot. A country at war that lost
//! its last formation, and one that ordered a new one, still buy. AE1 C (switch
//! `no_army_no_purchases`, off) cuts the same purchases and leaves the AI's military target alone.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::public::military_room;
use bf_sim::game::{GameWorld, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use bf_sim::war::{ForceOrder, WarOn};
use laplace_schelling::{Date, Fixed};

const BASE: &str = "war,forces,ai_budget";

const NO_ORDERS: &str = "no_army_no_orders";
const NO_PURCHASES: &str = "no_army_no_purchases";

fn data(rule: Option<&str>) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let rules = match rule {
        Some(r) => format!("{BASE},{r}"),
        None => BASE.into(),
    };
    GameData::load_with(&root, &rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

fn run(d: &GameData, w: GameWorld, until: Date) -> Session {
    let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
    s.sim.run_until(until);
    s
}

fn bought(w: &GameWorld, ci: usize) -> Fixed {
    w.war.countries[ci].upgrade.iter().map(|(_, q)| *q).sum()
}

fn war_between(w: &mut GameWorld, a: usize, b: usize) {
    let tag = |i: usize| w.countries.iter().nth(i).unwrap().1.tag.clone();
    let demand = Proposal {
        side_a: vec![tag(a)],
        side_b: vec![tag(b)],
        clauses: vec![Clause {
            kind: ClauseKind::Payment {
                amount: Fixed::from_int(100_000_000),
            },
            giver: Side::Junior,
            receiver: Side::Senior,
            until: None,
            note: None,
        }],
        term_years: None,
        notice_years: 0,
    };
    w.war.conflicts.wars.push(WarOn {
        id: 0,
        side_a: vec![a as u16],
        side_b: vec![b as u16],
        crisis: u32::MAX,
        demand,
        since: (1925, 1, 1),
    });
}

/// The countries of 1925 without a formation stop buying; the others buy as before.
#[test]
fn only_the_armyless_stop_buying() {
    for rule in [NO_ORDERS, NO_PURCHASES] {
        only_the_armyless_stop_buying_with(rule);
    }
}

fn only_the_armyless_stop_buying_with(rule: &str) {
    let (off, on) = (data(None), data(Some(rule)));
    let until = Date::new(1925, 1, 12);
    let a = run(&off, off.new_world(), until);
    let b = run(&on, on.new_world(), until);
    let (a, b) = (a.world(), b.world());
    let mut armyless = 0;
    for (ci, (_, c)) in a.countries.iter().enumerate() {
        let (x, y) = (&a.war.countries[ci], &b.war.countries[ci]);
        if x.without_forces() {
            armyless += usize::from(bought(a, ci).is_positive());
            assert_eq!(bought(b, ci), Fixed::ZERO, "{} has nobody to arm", c.tag);
        } else {
            // The first week's orders are priced before any other country's purchases change.
            assert_eq!(x.formations, y.formations, "{}", c.tag);
            assert!(bought(b, ci).is_positive() || !bought(a, ci).is_positive());
        }
    }
    assert!(armyless > 20, "{armyless} armyless countries bought arms");
    for tag in ["NEP", "AFG", "GUA"] {
        assert!(b.war.countries[index(b, tag)].without_forces(), "{tag}");
    }
}

/// The AI's military ceiling of an armyless country goes to zero and stays there; with only the
/// purchases cut (AE1 C) it stays, and with both switches on it goes to zero.
#[test]
fn the_ceiling_of_the_armyless_goes_to_zero() {
    let share = |rule: Option<&str>| {
        let d = data(rule);
        let s = run(&d, d.new_world(), Date::new(1927, 1, 11));
        let w = s.world();
        let m = &w.econ.markets[index(w, "AFG")];
        military_room(m, &d.catalogue) * 52 / m.gdp_last_year
    };
    let both = format!("{NO_ORDERS},{NO_PURCHASES}");
    let (off, on) = (share(None), share(Some(NO_ORDERS)));
    let (purchases, both) = (share(Some(NO_PURCHASES)), share(Some(&both)));
    println!("AFG military ceiling over GDP: off {off}, A {on}, C {purchases}, both {both}");
    assert!(off > Fixed::from_ratio(5, 1000));
    assert!(on < Fixed::from_ratio(1, 1000));
    assert!(purchases > Fixed::from_ratio(5, 1000));
    assert!(both < Fixed::from_ratio(1, 1000));
}

/// A country that loses every formation in the middle of a war keeps buying arms, and the
/// formation it orders is raised and paid; in peace the same order opens the budget again.
#[test]
fn a_country_that_lost_its_army_rearms() {
    for rule in [NO_ORDERS, NO_PURCHASES] {
        a_country_that_lost_its_army_rearms_with(rule);
    }
}

fn a_country_that_lost_its_army_rearms_with(rule: &str) {
    let d = data(Some(rule));
    for at_war in [true, false] {
        let mut w = d.new_world();
        let (bel, fra) = (index(&w, "BEL"), index(&w, "FRA"));
        if at_war {
            war_between(&mut w, fra, bel);
        }
        let c = &mut w.war.countries[bel];
        let land = c.formations.iter().find(|f| !f.colonial).unwrap().unit;
        c.formations.clear();
        c.queue.clear();
        assert!(c.without_forces());
        let first = run(&d, w.clone(), Date::new(1925, 1, 12));
        assert_eq!(
            bought(first.world(), bel).is_positive(),
            at_war,
            "at war: {at_war}"
        );
        let key = d.war.as_ref().unwrap().military.types[land as usize]
            .key
            .clone();
        w.war.countries[bel].queue.push(ForceOrder {
            unit: key,
            generation: None,
            colonial: false,
            ordered: Fixed::from_int(4),
            delivered: Fixed::ZERO,
            built: Vec::new(),
            buying: Vec::new(),
            stalled: 0,
        });
        assert!(!w.war.countries[bel].without_forces());
        let after = run(&d, w, Date::new(1925, 2, 12));
        let c = &after.world().war.countries[bel];
        let raised: Fixed = c.formations.iter().map(|f| f.elements).sum();
        println!("at war {at_war}: raised {raised} elements");
        assert!(raised.is_positive(), "the order was raised");
        assert!(!c.without_forces());
    }
}
