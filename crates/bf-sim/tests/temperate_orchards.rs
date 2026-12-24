//! The orchards of temperate climate in 1925 (switch `temperate_orchards`, off;
//! docs/land-people.pt-BR.md, "O pomar de clima temperado").

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use bf_sim::resources::FARMS;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn fruit() -> u8 {
    FARMS.iter().position(|f| *f == "fruit_plantation").unwrap() as u8
}

/// Levels the land of a country's states holds of fruit, and the levels sown in 1925.
fn orchards(d: &GameData, w: &GameWorld, tag: &str) -> (i64, i64) {
    let mi = w.country_by_tag(tag).unwrap().index();
    let (mut room, mut sown) = (0, 0);
    for r in &w.econ.regions {
        if usize::from(r.market) == mi {
            room += r
                .land
                .iter()
                .filter(|l| l.0 == fruit())
                .map(|l| l.1)
                .sum::<i64>();
            for p in &r.plants {
                if d.catalogue.buildings[usize::from(p.kind)].key == "fruit_plantation" {
                    sown += p.levels;
                }
            }
        }
    }
    (room, sown)
}

/// Off, Germany and Poland have no land for fruit. On, they have it and sow it in 1925; no state
/// loses land for fruit, and the land of every other farm is the same.
#[test]
fn the_north_of_europe_sows_its_own_fruit() {
    let (d_off, d_on) = (data(""), data("temperate_orchards"));
    let (off, on) = (d_off.new_world(), d_on.new_world());
    for tag in ["GER", "POL"] {
        assert_eq!(orchards(&d_off, &off, tag), (0, 0), "{tag} off");
        let (room, sown) = orchards(&d_on, &on, tag);
        assert!(room > 0 && sown > 0, "{tag} on: room {room}, sown {sown}");
    }
    assert_eq!(off.econ.regions.len(), on.econ.regions.len());
    for (a, b) in off.econ.regions.iter().zip(&on.econ.regions) {
        let split = |land: &[(u8, i64)]| {
            let of_fruit: i64 = land.iter().filter(|l| l.0 == fruit()).map(|l| l.1).sum();
            let rest: Vec<_> = land.iter().copied().filter(|l| l.0 != fruit()).collect();
            (of_fruit, rest)
        };
        let ((fruit_off, rest_off), (fruit_on, rest_on)) = (split(&a.land), split(&b.land));
        assert_eq!(rest_off, rest_on);
        assert!(fruit_on >= fruit_off);
    }
}
