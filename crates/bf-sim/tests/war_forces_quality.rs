//! The quality of the armies of 1925 (switch `forces_1925_quality`, the owner's IA8): equipment by
//! expenditure per soldier (COW NMC v6.0), training by the men's literacy, and the peace treaties'
//! disarmed starting with no heavy material. The data is `data/local/forces_quality.ron`, made on
//! the machine from `BF_COW_DIR` by `tools/war/forces_quality_1925.py` and never committed (the
//! Correlates of War's terms forbid redistribution): without it these tests say so and pass.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use bf_sim::war::Domain;
use laplace_schelling::Fixed;

fn data(on: bool) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = GameData::load(&root).unwrap_or_else(|e| panic!("{e}"));
    d.switches.forces_1925_quality = on;
    d
}

/// Whether the local file of the quality of 1925 is there; prints why the test is skipped if not.
fn local() -> bool {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/local/forces_quality.ron");
    let ok = p.is_file();
    if !ok {
        println!(
            "{} missing: run tools/war/forces_quality_1925.py with BF_COW_DIR",
            p.display()
        );
    }
    ok
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

fn power(d: &GameData, w: &GameWorld, tag: &str) -> Fixed {
    bf_sim::war::crisis::combat_power(&d.war.as_ref().unwrap().military, &w.war, index(w, tag))
}

fn training(d: &GameData, w: &GameWorld, tag: &str) -> Fixed {
    let mil = &d.war.as_ref().unwrap().military;
    let c = &w.war.countries[index(w, tag)];
    let land: Vec<_> = c
        .formations
        .iter()
        .filter(|f| mil.types[f.unit as usize].domain == Domain::Land)
        .collect();
    land.iter().map(|f| f.training).sum::<Fixed>() / Fixed::from_int(land.len().max(1) as i64)
}

/// China's army of 1.6 million men, ill-armed and illiterate, falls below Japan's with the switch;
/// without it China's men outweigh Japan.
#[test]
fn china_falls_below_japan() {
    if !local() {
        return;
    }
    let (off, on) = (data(false), data(true));
    let (w0, w1) = (off.new_world(), on.new_world());
    assert!(power(&off, &w0, "CHN") > power(&off, &w0, "JAP"));
    assert!(power(&on, &w1, "CHN") < power(&on, &w1, "JAP"));
    assert!(training(&on, &w1, "CHN") < Fixed::from_ratio(1, 2));
    assert_eq!(training(&on, &w1, "GBR"), Fixed::ONE);
}

/// The disarmed of the peace treaties start with the infantry fully equipped and no armour or
/// aviation: only the stock of 1925.
#[test]
fn the_disarmed_start_without_heavy_material() {
    if !local() {
        return;
    }
    let d = data(true);
    let w = d.new_world();
    let mil = &d.war.as_ref().unwrap().military;
    for tag in ["GER", "AUT", "HUN", "BUL"] {
        let c = &w.war.countries[index(&w, tag)];
        for f in &c.formations {
            let key = &mil.types[f.unit as usize].key;
            assert!(
                !matches!(key.as_str(), "armor" | "fighter" | "attack" | "patrol"),
                "{tag} has {key}"
            );
        }
    }
    let off = data(false);
    let w0 = off.new_world();
    assert_eq!(
        w.war.countries[index(&w, "GER")].formations[0].equipment,
        w0.war.countries[index(&w0, "GER")].formations[0].equipment,
        "Germany's infantry fully equipped"
    );
}

/// The ten largest land powers of 1925 by combat power, off and on, for the doc.
#[test]
#[ignore]
fn the_order_of_the_land_powers() {
    if !local() {
        return;
    }
    for on in [false, true] {
        let d = data(on);
        let w = d.new_world();
        let mut v: Vec<(String, f64)> = w
            .countries
            .iter()
            .enumerate()
            .map(|(i, (_, c))| {
                let p =
                    bf_sim::war::crisis::combat_power(&d.war.as_ref().unwrap().military, &w.war, i);
                (c.tag.clone(), p.to_f64_lossy())
            })
            .collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        let top = v[0].1.max(1.0);
        let line: Vec<String> = v
            .iter()
            .take(12)
            .map(|(t, p)| format!("{t} {:.0}", p / top * 100.0))
            .collect();
        println!("{}: {}", if on { "on " } else { "off" }, line.join(", "));
    }
}
