//! The loop of the committed fund (`docs/economy.pt-BR.md`, "A causa medida"; switch
//! `construction_loop_fix`): with a construction good short and dear, the fund's committed money
//! counts it at base price, and the maker of that good is not held back by the money promised.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::monthly::{committed, short_maker};
use laplace_schelling::Fixed;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn a_short_dear_good_neither_swells_the_committed_nor_holds_back_its_maker() {
    let data = GameData::load(&root()).unwrap();
    let rules = data.rules();
    let cat = &rules.catalogue;
    let w = data.new_world();
    let usa = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "USA")
        .expect("USA");
    let mut m = w.econ.markets[usa].clone();
    let g = cat
        .goods
        .iter()
        .position(|x| x.key == "explosives")
        .unwrap();
    let maker = cat
        .buildings
        .iter()
        .position(|b| b.key == "explosives_plant")
        .unwrap() as u16;
    let base = cat.goods[g].base_price;
    // A hundred units still to buy, at four times the base price (the ceiling of the 1965 run).
    m.construction.fill(Fixed::ZERO);
    m.construction[g] = Fixed::from_int(100);
    m.price[g] = base * 4;
    let today = committed(cat, &m, false);
    let fixed = committed(cat, &m, true);
    assert_eq!(today - fixed, Fixed::from_int(100) * (base * 4 - base));
    // Short: the demand passes twice the supply while works still owe the good.
    m.supply[g] = Fixed::from_int(10);
    m.demand[g] = Fixed::from_int(50);
    assert!(short_maker(cat, &m, maker));
    // Not short: supply meets half the demand.
    m.demand[g] = Fixed::from_int(20);
    assert!(!short_maker(cat, &m, maker));
    // Nothing owed: no shortage of a construction good.
    m.demand[g] = Fixed::from_int(50);
    m.construction[g] = Fixed::ZERO;
    assert!(!short_maker(cat, &m, maker));
}
