//! `Switches::method_by_input_loss` (CG1 b): a method is refused for the output its short
//! inputs would cost it, not for any input bought below half.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::Unlocks;
use bf_sim::econ::monthly::method_usable;
use laplace_schelling::Fixed;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn a_builder_short_of_tools_is_usable_by_the_loss() {
    let data = GameData::load(&root()).unwrap();
    let cat = &data.catalogue;
    let tools = usize::from(cat.good("tools").unwrap());
    let timber = usize::from(cat.good("timber").unwrap());
    let mut buy = vec![Fixed::ONE; cat.goods.len()];
    // France in 1980 with the wage by scarcity: a third of the tools asked for.
    buy[tools] = Fixed::from_ratio(34, 100);
    let builder = cat.building("construction_sector").unwrap();
    let off = Unlocks::by_year(cat, 1980);
    let on = Unlocks::by_year(cat, 1980).with_input_loss(true);
    // Tools are under a hundredth of the value of the building work: refused only by the old
    // rule.
    assert!(!method_usable(cat, builder, 0, &off, 0, &buy));
    assert!(method_usable(cat, builder, 0, &on, 0, &buy));
    // Without timber (an eighth of the value) the loss is over a twentieth: refused either way.
    buy[tools] = Fixed::ONE;
    buy[timber] = Fixed::ZERO;
    assert!(!method_usable(cat, builder, 0, &off, 0, &buy));
    assert!(!method_usable(cat, builder, 0, &on, 0, &buy));
    // With everything in supply, both rules take it.
    buy[timber] = Fixed::ONE;
    assert!(method_usable(cat, builder, 0, &off, 0, &buy));
    assert!(method_usable(cat, builder, 0, &on, 0, &buy));
}
