//! MC1, one road between the metropole and its colonies (switch `colony_one_road`, off;
//! docs/borders.pt-BR.md, "Uma estrada só"): the internal migration stops crossing between them,
//! and still moves people inside each side.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::migration::{Moves, plan};
use bf_sim::game::GameWorld;

fn world() -> (GameData, GameWorld) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = GameData::load(&root).unwrap_or_else(|e| panic!("{e}"));
    let w = d.new_world();
    (d, w)
}

/// People who cross between the metropole and a colony, and who move inside a side.
fn crossing(w: &GameWorld, moves: &[Moves]) -> (i64, i64) {
    let mut out = (0, 0);
    for (r, m) in w.econ.regions.iter().zip(moves) {
        for &(to, people, _) in &m.bound {
            let d = &w.econ.regions[to as usize];
            assert_eq!(d.market, r.market, "a move left the market");
            if d.colony == r.colony {
                out.1 += people;
            } else {
                out.0 += people;
            }
        }
    }
    out
}

#[test]
fn nobody_crosses_the_sea_by_the_internal_road() {
    let (d, w) = world();
    let off = plan(&d.catalogue, &w.econ, None, None, false);
    let on = plan(&d.catalogue, &w.econ, None, None, true);
    let ((sea_off, _), (sea_on, land_on)) = (crossing(&w, &off), crossing(&w, &on));
    assert!(
        sea_off > 0,
        "nobody crossed before: the test proves nothing"
    );
    assert_eq!(sea_on, 0);
    assert!(land_on > 0, "each side still moves inside");
    // Who leaves arrives: the month's moves keep every head.
    let sum = |f: fn(&Moves) -> i64| on.iter().map(f).sum::<i64>();
    assert_eq!(sum(|m| m.leaving), sum(|m| m.arriving));
    assert_eq!(sum(|m| m.settling_out), sum(|m| m.settling_in));
}

/// A country with no colonies keeps the same moves.
#[test]
fn a_country_without_colonies_does_not_change() {
    let (d, w) = world();
    let off = plan(&d.catalogue, &w.econ, None, None, false);
    let on = plan(&d.catalogue, &w.econ, None, None, true);
    let mut empire = vec![false; w.econ.markets.len()];
    for r in &w.econ.regions {
        empire[usize::from(r.market)] |= r.colony;
    }
    let mut seen = 0;
    for (ri, r) in w.econ.regions.iter().enumerate() {
        if !empire[usize::from(r.market)] {
            assert_eq!(off[ri].bound, on[ri].bound, "region {ri}");
            seen += off[ri].bound.len();
        }
    }
    assert!(seen > 0, "nobody moved: the test proves nothing");
}
