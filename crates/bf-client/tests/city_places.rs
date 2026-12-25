//! Each city of `data/map/cities.ron` stands in its state, and each landmark the map shows has its
//! drawing.

use bf_client::map::cities::CityDef;
use bf_client::map::landmark::{Models, MonumentsFile, Origin};
use bf_client::world::World;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read<T: serde::de::DeserializeOwned>(path: &str) -> T {
    let text = std::fs::read_to_string(root().join(path)).expect(path);
    ron::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn each_place_is_in_its_state() {
    let world = World::load(
        &root().join("assets/map/provinces.ron"),
        &root().join("data/scenario/1925/countries.ron"),
    )
    .expect("the world");
    let (w, h, ids) =
        bf_client::map::read_ids(&root().join("assets/map/provinces.png")).expect("the map");
    let state_of: std::collections::HashMap<u16, u16> = world
        .map
        .provinces
        .iter()
        .map(|p| (p.id, p.state))
        .collect();
    // The coast of the map may leave a port in the water by a few texels.
    let beside = |(lon, lat): (f64, f64), key: &str| {
        let (x, y) = bf_client::world::project(&world.map.meta, lon, lat).expect("on the map");
        let (x, y) = (i64::from(x as u32), i64::from(y as u32));
        (-3..=3)
            .flat_map(|dy| (-3..=3).map(move |dx| (x + dx, y + dy)))
            .filter(|&(x, y)| (0..i64::from(w)).contains(&x) && (0..i64::from(h)).contains(&y))
            .filter_map(|(x, y)| state_of.get(&ids[(y * i64::from(w) + x) as usize]))
            .any(|&s| {
                world
                    .states
                    .iter()
                    .any(|state| state.def.id == s && state.def.key == key)
            })
    };
    let cities: Vec<CityDef> = read("data/map/cities.ron");
    let astray: Vec<&str> = cities
        .iter()
        .filter(|c| !beside(c.at, &c.state))
        .map(|c| c.state.as_str())
        .collect();
    assert!(astray.is_empty(), "outside their states: {astray:?}");
    let mut keys: Vec<&str> = cities.iter().map(|c| c.state.as_str()).collect();
    keys.dedup();
    assert_eq!(
        keys.len(),
        cities.len(),
        "one city a state, in order of key"
    );

    let file: MonumentsFile = read("data/history/monuments.ron");
    let (models, wrong) = Models::load(&root().join("assets/map/models"));
    assert!(wrong.is_empty(), "{wrong:?}");
    for m in &file.monuments {
        assert!(
            beside(m.position, &m.state),
            "{} is not in {}",
            m.key,
            m.state
        );
        assert!(models.has(&m.model), "{} has no drawing", m.key);
        // What stood already in 1925 says when it was done; the others have the dates of the works.
        let stood = m.origin == Origin::Existing;
        assert_eq!(m.finished.is_some(), stood, "{}: the year", m.key);
        assert!(m.finished.is_none_or(|y| y != 0 && y <= 1925), "{}", m.key);
    }
}
