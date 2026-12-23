//! Prints of the woods up close. `cargo test -p bf-client --release --test shots_forest --
//! --ignored`; images in `target/screenshots/forest/`, named after `BF_WAY` when it is set, to tell
//! a run without `assets/map/forest.png` from one with it.

#[path = "common/shots.rs"]
mod shots;

use bf_client::map::Camera;
use laplace_schelling::calendar::Date;
use shots::*;

const THEME: &str = "forest";

type App<'a> = egui_kittest::Harness<'a, bf_client::App>;

fn settle(h: &mut App<'_>) {
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// The texel of a place on the map's Miller projection.
fn texel(lon: f64, lat: f64) -> egui::Pos2 {
    let per_radian = 8192.0 / std::f64::consts::TAU;
    let y = |lat: f64| {
        1.25 * (std::f64::consts::FRAC_PI_4 + 0.4 * lat.to_radians())
            .tan()
            .ln()
    };
    egui::pos2(
        ((lon + 180.0).to_radians() * per_radian) as f32,
        ((y(84.0) - y(lat)) * per_radian) as f32,
    )
}

fn look(h: &mut App<'_>, at: egui::Pos2, zoom: f32) {
    let view = h.state_mut().shared.map_view.as_mut().expect("the map");
    view.camera = Some(Camera { center: at, zoom });
    view.ground = true;
}

fn game(user: &std::path::Path, size: egui::Vec2) -> App<'static> {
    let s = session(
        "BEL",
        Date::new(1925, 1, 8),
        bf_sim::data::GameData::load(&root())
            .expect("game data")
            .switches,
    );
    let save = write_campaign(user, &s, "Mata", "BEL");
    let mut h = harness(user.to_owned(), "pt-BR", size);
    open(&mut h, save);
    settle(&mut h);
    h
}

fn user(name: &str) -> std::path::PathBuf {
    let user = std::env::temp_dir().join(format!("bf-forest-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    user
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn forest() {
    let user = user("shots");
    let way = std::env::var("BF_WAY").unwrap_or_else(|_| "woods".into());
    for (size, tag) in [
        (egui::vec2(1280.0, 720.0), "1280"),
        (egui::vec2(1920.0, 1080.0), "1920"),
    ] {
        let mut h = game(&user, size);
        for (name, at, zooms) in [
            (
                "484-atlantic-forest",
                texel(-50.5, -23.5),
                &[3.0, 6.0, 16.0][..],
            ),
            ("485-taiga", texel(42.0, 62.0), &[3.0, 6.0, 16.0]),
            ("486-central-europe", texel(15.5, 50.0), &[3.0, 6.0, 16.0]),
            ("487-black-forest", texel(8.25, 48.1), &[6.0, 16.0, 40.0]),
        ] {
            for &zoom in zooms {
                look(&mut h, at, zoom);
                settle(&mut h);
                shot(&mut h, THEME, &format!("{name}-{zoom}-{tag}-{way}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}
