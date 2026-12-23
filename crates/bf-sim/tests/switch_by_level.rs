//! TM1, a plant changes method level by level as its equipment comes (switch `switch_by_level`,
//! off; docs/trades-1925.pt-BR.md, "A troca nível a nível").

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::switching::{Switching, SwitchingState, week};
use bf_sim::game::GameWorld;
use bf_sim::save_format::{decode_world, encode_world};
use laplace_schelling::Fixed;

fn data() -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, "switch_by_level").unwrap_or_else(|e| panic!("{e}"))
}

/// A state with a plant of at least ten levels whose building has another method and equipment,
/// and the order that changes ten of them.
fn order(d: &GameData, w: &GameWorld) -> Switching {
    for (ri, r) in w.econ.regions.iter().enumerate() {
        for p in r.plants.iter().filter(|p| p.levels >= 10) {
            let b = &d.catalogue.buildings[usize::from(p.kind)];
            if b.methods.len() > 1 && b.construction.iter().any(|(_, _, work)| !work) {
                return Switching {
                    region: ri as u32,
                    kind: p.kind,
                    from: p.method,
                    to: u8::from(p.method == 0),
                    levels: 10,
                    done: 0,
                    left: Fixed::ONE,
                };
            }
        }
    }
    panic!("no plant to switch");
}

fn delivered(w: &GameWorld, d: &GameData, share: Fixed) -> Vec<Vec<Fixed>> {
    vec![vec![share; d.catalogue.goods.len()]; w.econ.markets.len()]
}

/// Levels of the order's plant on its old and on its new method.
fn levels(w: &GameWorld, o: &Switching) -> (i64, i64) {
    let on = |m: u8| {
        let r = &w.econ.regions[o.region as usize];
        let of = r
            .plants
            .iter()
            .filter(|p| p.kind == o.kind && p.method == m);
        of.map(|p| p.levels).sum::<i64>()
    };
    (on(o.from), on(o.to))
}

#[test]
fn a_level_changes_only_when_its_machines_come() {
    let d = data();
    let mut w = d.new_world();
    let o = order(&d, &w);
    let (old, new) = levels(&w, &o);
    let mut s = SwitchingState {
        orders: vec![o.clone()],
    };

    // Nothing delivered: nothing changes.
    let none = delivered(&w, &d, Fixed::ZERO);
    week(&d.catalogue, &mut w.econ, &mut s, &none);
    assert_eq!(levels(&w, &o), (old, new));

    // Half the order: half the levels, and the state keeps as many in all.
    let half = delivered(&w, &d, Fixed::from_ratio(1, 2));
    week(&d.catalogue, &mut w.econ, &mut s, &half);
    assert_eq!(levels(&w, &o), (old - 5, new + 5));
    assert_eq!(s.waiting(o.region as usize, o.kind, o.from), 5);

    // The two plants stand side by side, in the order of the kinds.
    let r = &w.econ.regions[o.region as usize];
    assert!(r.plants.is_sorted_by_key(|p| p.kind));
    assert_eq!(r.levels_of(o.kind), old + new);

    // The rest comes: the order closes.
    let all = delivered(&w, &d, Fixed::ONE);
    week(&d.catalogue, &mut w.econ, &mut s, &all);
    assert_eq!(levels(&w, &o), (old - 10, new + 10));
    assert!(s.is_empty());
}

#[test]
fn an_order_ends_at_an_ordinary_pace_of_delivery() {
    let d = data();
    let mut w = d.new_world();
    let o = order(&d, &w);
    let mut s = SwitchingState {
        orders: vec![o.clone()],
    };
    // An eighth of what is left a week, the most the orders are filled.
    let eighth = delivered(&w, &d, Fixed::from_ratio(1, 8));
    let mut weeks = 0;
    while !s.is_empty() {
        week(&d.catalogue, &mut w.econ, &mut s, &eighth);
        weeks += 1;
        assert!(weeks < 60, "still waiting for {:?}", s.orders);
    }
    assert!(weeks > 20, "{weeks} weeks");
}

#[test]
fn levels_lost_while_waiting_do_not_come_back() {
    let d = data();
    let mut w = d.new_world();
    let o = order(&d, &w);
    let before = levels(&w, &o);
    let r = &mut w.econ.regions[o.region as usize];
    r.leave_method(o.kind, o.from, before.0 - 3);
    let mut s = SwitchingState {
        orders: vec![o.clone()],
    };
    let all = delivered(&w, &d, Fixed::ONE);
    week(&d.catalogue, &mut w.econ, &mut s, &all);
    assert_eq!(levels(&w, &o), (0, before.1 + 3));
    // The empty plant is gone, and the state still has one of the kind.
    let r = &w.econ.regions[o.region as usize];
    assert_eq!(r.plants.iter().filter(|p| p.kind == o.kind).count(), 1);
}

#[test]
fn a_save_keeps_the_orders() {
    let d = data();
    let mut w = d.new_world();
    let o = order(&d, &w);
    w.switching.orders.push(o);
    let back = decode_world(&encode_world(&w, None).unwrap()).unwrap();
    assert_eq!(back.switching, w.switching);
}
