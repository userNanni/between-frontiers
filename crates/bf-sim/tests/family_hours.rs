//! TR1, the farm family's hours are no saving (switch `family_hours_unpaid`, off;
//! docs/trades-1925.pt-BR.md, "A hora da família").

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::prof;
use laplace_schelling::Fixed;

fn data() -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load(&root).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_wage_rise_moves_the_family_farm_less() {
    let d = data();
    let cat = &d.catalogue;
    let price: Vec<Fixed> = cat.goods.iter().map(|g| g.base_price).collect();
    let farm = &cat.buildings[cat.building("grain_farm").unwrap()];
    let (hand, tractor) = (&farm.methods[0], &farm.methods[1]);
    let family = hand.family_hands();
    assert!(family > 0);
    assert_eq!(tractor.family_hands(), 0);

    // What the tractor is worth over the hand method, at a wage.
    let gain = |wage: i64, family: i64| {
        let w = Fixed::from_int(wage);
        tractor.profit_with_family(&price, Fixed::ONE, w, family)
            - hand.profit_with_family(&price, Fixed::ONE, w, family)
    };
    // Without a wage the family makes no difference.
    assert_eq!(gain(0, 0), gain(0, family));
    // With one, all hands count without the rule, and only the paid ones with it.
    let saved = |family| gain(100, family) - gain(0, family);
    assert_eq!(
        saved(0),
        Fixed::from_int(100 * (hand.workers - tractor.workers))
    );
    let paid = |m: &bf_sim::econ::catalogue::Method| (m.workers - family).max(0);
    assert_eq!(
        saved(family),
        Fixed::from_int(100 * (paid(hand) - paid(tractor)))
    );
    assert!(saved(family) < saved(0));
}

#[test]
fn only_farms_have_family_hands() {
    let d = data();
    for b in &d.catalogue.buildings {
        for m in &b.methods {
            let peasants = m.jobs.iter().any(|(p, _)| usize::from(*p) == prof::PEASANT);
            assert_eq!(m.family_hands() > 0, peasants);
            assert!(!peasants || b.agriculture, "{}.{}", b.key, m.key);
        }
    }
}
