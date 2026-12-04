//! `Switches::own_input_fix`: a method short of an input it also makes stays usable.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::Unlocks;
use bf_sim::econ::monthly::method_usable;
use laplace_schelling::Fixed;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn tool_works_short_of_tools_is_usable_only_with_the_fix() {
    let data = GameData::load(&root()).unwrap();
    let cat = &data.catalogue;
    let tools = usize::from(cat.good("tools").unwrap());
    let mut buy = vec![Fixed::ONE; cat.goods.len()];
    // The United States in February 1932: a twelfth of the tools asked for.
    buy[tools] = Fixed::from_ratio(8, 100);
    let works = cat.building("tool_works").unwrap();
    let builder = cat.building("construction_sector").unwrap();
    let off = Unlocks::by_year(cat, 1932);
    let on = Unlocks::by_year(cat, 1932).with_own_input(true);
    // The tool works make tools: refused without the fix, usable with it.
    assert!(!method_usable(cat, works, 0, &off, 0, &buy));
    assert!(method_usable(cat, works, 0, &on, 0, &buy));
    // The building trade does not make tools: refused either way.
    assert!(!method_usable(cat, builder, 0, &off, 0, &buy));
    assert!(!method_usable(cat, builder, 0, &on, 0, &buy));
    // With tools in supply, nothing changes.
    buy[tools] = Fixed::ONE;
    assert!(method_usable(cat, works, 0, &off, 0, &buy));
    assert!(method_usable(cat, builder, 0, &off, 0, &buy));
}
