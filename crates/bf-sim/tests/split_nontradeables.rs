//! NLD1, the goods that do not travel settle apart (`econ::split`,
//! `Switches::split_nontradeables`): off, the world holds no part's figures; on, every state of a
//! market with colonies sees the price of its part, the metropole's states one and the colonies'
//! another, a market without colonies keeps clearing as one, and the world saves and loads with
//! the same hash.

use std::path::PathBuf;
use std::sync::OnceLock;

use bf_sim::data::GameData;
use bf_sim::game::{Session, Switches};
use laplace_schelling::hash::hash_of;
use laplace_schelling::{Date, Fixed};

fn data() -> &'static GameData {
    static DATA: OnceLock<GameData> = OnceLock::new();
    DATA.get_or_init(|| {
        GameData::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
    })
}

fn session(switches: Switches) -> Session {
    let d = data();
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules_with(switches)),
    );
    s.sim.run_until(Date::new(1925, 4, 1));
    s
}

#[test]
fn off_no_state_holds_a_part() {
    let s = session(Switches::shipped());
    assert!(s.world().split_goods.is_empty());
}

#[test]
fn on_the_metropole_and_the_colonies_settle_apart() {
    settle_apart(Switches::shipped().with("split_nontradeables").unwrap());
}

/// NLD1b: with the country-wide buyers shared by part too, the parts still settle apart, and
/// the world runs and saves the same way.
#[test]
fn with_the_state_buyers_the_parts_still_settle_apart() {
    settle_apart(
        Switches::shipped()
            .with("split_nontradeables")
            .unwrap()
            .with("split_state_buyers")
            .unwrap(),
    );
}

fn settle_apart(switches: Switches) {
    let s = session(switches);
    let w = s.world();
    let cat = &data().catalogue;
    let services = usize::from(cat.good("services").unwrap());
    let si = cat
        .split
        .iter()
        .position(|&g| usize::from(g) == services)
        .expect("services settle apart");
    let split = bf_sim::econ::split::split_markets(&w.econ);
    assert!(split.iter().any(|&s| s), "some market has colonies");
    assert!(!split.iter().all(|&s| s), "some market has none");
    let mut differ = 0;
    for (mi, &splits) in split.iter().enumerate() {
        let regions: Vec<_> = w
            .econ
            .regions
            .iter()
            .enumerate()
            .filter(|(_, r)| r.market as usize == mi)
            .collect();
        if !splits {
            assert!(regions.iter().all(|(ri, _)| w.split_goods[*ri].is_empty()));
            continue;
        }
        let mut price = [None; 2];
        for (ri, r) in &regions {
            let split = &w.split_goods[*ri];
            assert_eq!(split.len(), cat.split.len());
            let l = &split[si];
            assert!(l.price > Fixed::ZERO, "services always settle apart");
            for v in [l.buy, l.sell] {
                assert!(v >= Fixed::ZERO && v <= Fixed::ONE);
            }
            let p = &mut price[usize::from(r.colony)];
            match p {
                None => *p = Some(l.price),
                Some(q) => assert_eq!(*q, l.price, "one price by part"),
            }
        }
        if price[0] != price[1] {
            differ += 1;
        }
    }
    assert!(differ > 0, "the parts' prices part ways");
    let bytes = bf_sim::save_format::encode_world(w, None).unwrap();
    let back = bf_sim::save_format::decode_world(&bytes).unwrap();
    assert_eq!(hash_of(&back), hash_of(w));
}
