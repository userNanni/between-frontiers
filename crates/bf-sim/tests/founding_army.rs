//! AE1a (switch `founding_army`, off; docs/war.pt-BR.md, "O exército do país novo (AE1a)"): a
//! colony that leaves by agreement takes its share of the metropole's colonial troops, and a
//! country born during the campaign raises its army a class each January. The countries of 1925
//! keep theirs as before.

use std::path::PathBuf;

use bf_sim::borders::independence::{Answer, How, units_of};
use bf_sim::borders::op::{ChangeRecord, Operation};
use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::war::CountryWar;
use laplace_schelling::{Date, Fixed};

const BASE: &str = "war,forces,independence,equip_abroad";

fn data(on: bool) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let rules = if on {
        format!("{BASE},founding_army")
    } else {
        BASE.into()
    };
    GameData::load_with(&root, &rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

/// `w` from late November (the men by age are counted at a turn of the month) to the 9th of January of `year`.
fn january(d: &GameData, w: GameWorld, year: i32) -> GameWorld {
    let mut s = Session::new(w, 1925, Date::new(year - 1, 11, 25), 2, Some(d.rules()));
    s.sim.run_until(Date::new(year, 1, 9));
    s.world().clone()
}

fn men(d: &GameData, c: &CountryWar) -> i64 {
    let mil = &d.war.as_ref().unwrap().military;
    c.formations
        .iter()
        .map(|f| bf_sim::war::state::men(mil, f))
        .sum()
}

/// The elements and the equipment of the colonial formations, and of every one in `also`.
fn colonial(c: &CountryWar, also: bool) -> (Fixed, Fixed) {
    let mine = c.formations.iter().filter(|f| also || f.colonial);
    mine.fold((Fixed::ZERO, Fixed::ZERO), |a, f| {
        let kit: Fixed = f.equipment.iter().map(|e| e.1).sum();
        (a.0 + f.elements, a.1 + kit)
    })
}

/// Nigeria leaves the United Kingdom by agreement.
fn nigeria_leaves(d: &GameData) -> GameWorld {
    let mut w = d.new_world();
    let setup = d.rules().independence.expect("independence rules");
    let mut units = units_of(&setup, &w, &[]);
    let u = units.iter_mut().find(|u| u.key == "NGA").unwrap();
    u.movement.support = 1000;
    u.mobilized = 1000;
    w.independence.units = units;
    let mut s = Session::new(w, 1925, Date::new(1926, 1, 1), 2, Some(d.rules()));
    s.submit(GameCommand::ChoosePlayer { tag: "GBR".into() });
    s.sim.run_until(Date::new(1926, 1, 3));
    s.submit(GameCommand::AnswerDemand {
        unit: "NGA".into(),
        answer: Answer::Independence,
    });
    s.sim.run_until(Date::new(1926, 1, 14));
    let w = s.world().clone();
    let r = w.independence.history.iter().find(|r| r.unit == "NGA");
    assert_eq!(r.expect("Nigeria left").how, How::Agreement);
    w
}

#[test]
fn a_colony_that_leaves_in_peace_takes_its_troops() {
    let (off, on) = (data(false), data(true));
    let (a, b) = (nigeria_leaves(&off), nigeria_leaves(&on));
    let (gbr, nga) = (index(&b, "GBR"), index(&b, "NGA"));
    assert_eq!(men(&off, &a.war.countries[index(&a, "NGA")]), 0);
    let new = &b.war.countries[nga];
    assert!(men(&on, new) > 0);
    assert!(new.formations.iter().all(|f| !f.colonial && !f.raised));
    // What it took is what the metropole no longer has, men and equipment.
    let before = colonial(&a.war.countries[gbr], false);
    let (left, took) = (colonial(&b.war.countries[gbr], false), colonial(new, true));
    let near = |x: Fixed, y: Fixed| (x - y).abs() <= y.abs() / 1000;
    assert!(took.0.is_positive() && took.0 < before.0 / 2, "{took:?}");
    assert!(
        near(left.0 + took.0, before.0),
        "{left:?} {took:?} {before:?}"
    );
    assert!(
        near(left.1 + took.1, before.1),
        "{left:?} {took:?} {before:?}"
    );
}

/// Nepal, without an army in 1925, taken as born in the campaign; Afghanistan, without one
/// either, as it is.
#[test]
fn a_new_country_raises_its_army_a_class_each_january() {
    let (off, on) = (data(false), data(true));
    let start = |d: &GameData| {
        let mut w = d.new_world();
        let npl = index(&w, "NEP");
        w.borders.changes.push(ChangeRecord {
            date: Date::new(1925, 6, 1),
            op: Operation::Status {
                tag: "NEP".into(),
                overlord: None,
            },
            born: Some(npl as u16),
            ended: None,
            repatriated: (0, 0),
        });
        w
    };
    let a = january(&off, start(&off), 1926);
    let b = january(&on, start(&on), 1926);
    let (npl, afg) = (index(&b, "NEP"), index(&b, "AFG"));
    assert_eq!(men(&off, &a.war.countries[npl]), 0);
    let first = men(&on, &b.war.countries[npl]);
    let c = &b.war.countries[npl];
    assert!(first > 0, "{c:?}");
    // Recruits: untrained, and their equipment is still to be bought.
    assert!(
        c.formations
            .iter()
            .all(|f| f.training < Fixed::from_ratio(1, 10))
    );
    // Nobody else's army changed.
    for (ci, (x, y)) in a.war.countries.iter().zip(&b.war.countries).enumerate() {
        assert!(ci == npl || men(&off, x) == men(&on, y), "{ci}");
    }
    assert_eq!(men(&on, &b.war.countries[afg]), 0);
    // The second class adds to the first; the goal is still far.
    let share = c.peace_share;
    let w = january(&on, b, 1927);
    let c = &w.war.countries[npl];
    let second = men(&on, c);
    assert!(second > first && second < 3 * first, "{first} {second}");
    assert_eq!(c.peace_share, share, "the goal is set once");
}
