//! Prints of the ground up close, off and on, and what a frame costs either way.
//! `cargo test -p bf-client --release --test shots_ground -- --ignored`; images in
//! `target/screenshots/ground/`.

#[path = "common/shots.rs"]
mod shots;

use bf_client::map::{Camera, lens::Lens};
use laplace_schelling::calendar::Date;
use shots::*;

const THEME: &str = "ground";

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

/// Islands all over: no sea of the view is far from a coast.
fn aegean() -> egui::Pos2 {
    texel(25.2, 37.3)
}

fn look(h: &mut App<'_>, at: egui::Pos2, zoom: f32, ground: bool) {
    let view = h.state_mut().shared.map_view.as_mut().expect("the map");
    view.camera = Some(Camera::at(at, zoom));
    view.ground = ground;
}

fn game(user: &std::path::Path, size: egui::Vec2) -> App<'static> {
    let s = session(
        "BEL",
        Date::new(1925, 1, 8),
        bf_sim::data::GameData::load(&root())
            .expect("game data")
            .switches,
    );
    let save = write_campaign(user, &s, "Terreno", "BEL");
    let mut h = harness(user.to_owned(), "pt-BR", size);
    open(&mut h, save);
    settle(&mut h);
    h
}

fn user(name: &str) -> std::path::PathBuf {
    let user = std::env::temp_dir().join(format!("bf-ground-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    user
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn ground() {
    let user = user("shots");
    for (size, tag) in [
        (egui::vec2(1280.0, 720.0), "1280"),
        (egui::vec2(1920.0, 1080.0), "1920"),
    ] {
        let mut h = game(&user, size);
        for (name, at, zoom) in [
            ("450-europe-far", texel(8.0, 50.0), 0.9),
            ("451-europe-halfway", texel(8.0, 50.0), 1.7),
            ("452-europe-near", texel(6.0, 48.5), 3.0),
            ("453-belgium-closest", texel(6.0, 50.2), 6.0),
            ("454-nile-near", texel(31.0, 27.0), 3.0),
            ("455-southeast-brazil-near", texel(-46.0, -21.0), 3.0),
            ("456-ganges-near", texel(83.0, 26.5), 3.0),
            ("458-nile-closest", texel(31.4, 26.8), 8.0),
            ("459-nile-delta", texel(31.0, 30.6), 6.0),
            ("460-mesopotamia-near", texel(44.5, 32.5), 3.0),
            ("461-indus-near", texel(69.5, 28.0), 3.0),
        ] {
            for (on, state) in [(false, "before"), (true, "after")] {
                look(&mut h, at, zoom, on);
                settle(&mut h);
                shot(&mut h, THEME, &format!("{name}-{tag}-{state}"));
            }
        }
        // Another lens keeps its colours.
        {
            let shared = &mut h.state_mut().shared;
            if let (Some(view), Some(world)) = (&mut shared.map_view, &shared.world) {
                bf_client::screens::lens_panel::choose(view, world, Lens::Climate, 1925);
            }
        }
        look(&mut h, texel(6.0, 48.5), 3.0, true);
        settle(&mut h);
        shot(&mut h, THEME, &format!("457-climate-near-{tag}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// The ripples along the coast, thin lines and not stairs: `--ignored --exact ripples`.
#[test]
#[ignore = "draws pictures to be looked at"]
fn ripples() {
    let user = user("ripples");
    for (size, tag) in [
        (egui::vec2(1280.0, 720.0), "1280"),
        (egui::vec2(1920.0, 1080.0), "1920"),
    ] {
        let mut h = game(&user, size);
        for (name, at) in [
            ("460-rotterdam", texel(3.6, 52.0)),
            ("461-shanghai", texel(122.3, 31.0)),
            ("462-aegean", aegean()),
        ] {
            for zoom in [2.5, 6.0, 16.0, 40.0] {
                look(&mut h, at, zoom, true);
                settle(&mut h);
                shot(&mut h, THEME, &format!("{name}-{zoom}-{tag}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// What a frame costs where the sea is all near a coast, the camera moving: to be run with the
/// shader of before and of after, in turns. `--ignored --nocapture --exact ripple_cost`.
#[test]
#[ignore = "a measurement, not a check"]
fn ripple_cost() {
    let user = user("ripple-cost");
    for size in [egui::vec2(1280.0, 720.0), egui::vec2(1920.0, 1080.0)] {
        let mut h = game(&user, size);
        for zoom in [2.5_f32, 6.0, 16.0, 40.0] {
            let mut times = Vec::new();
            for i in 0..50 {
                look(
                    &mut h,
                    aegean() + egui::vec2(i as f32 / zoom, 0.0),
                    zoom,
                    true,
                );
                let t = std::time::Instant::now();
                h.run_steps(1);
                h.render().expect("render");
                // The first frames build the cities.
                if i >= 10 {
                    times.push(t.elapsed().as_secs_f64() * 1e3);
                }
            }
            times.sort_by(f64::total_cmp);
            println!(
                "Aegean, {} x {}, zoom {zoom}, {:.2} ms (p90 {:.2})",
                size.x,
                size.y,
                times[times.len() / 2],
                times[times.len() * 9 / 10]
            );
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// Each frame is drawn and read back, so the figures count the reading too: what matters is the
/// difference between the two ways.
#[test]
#[ignore = "a measurement, not a check"]
fn frame_cost() {
    let user = user("cost");
    let mut h = game(&user, egui::vec2(1920.0, 1080.0));
    {
        let shared = &h.state().shared;
        let (map, world) = (
            shared.map.as_ref().expect("the map"),
            shared.world.as_ref().expect("the world"),
        );
        let mut times: Vec<f64> = (0..5)
            .map(|_| {
                let t = std::time::Instant::now();
                let g = bf_client::map::ground::Ground::build(
                    world,
                    map.width,
                    map.height,
                    &map.ids,
                    &map.state_of,
                    &[],
                );
                assert_eq!(g.colour.len(), map.ground.colour.len());
                t.elapsed().as_secs_f64() * 1e3
            })
            .collect();
        times.sort_by(f64::total_cmp);
        println!(
            "built in {:.1} ms, {} x {} cells, {} bytes",
            times[2],
            map.ground.width,
            map.ground.height,
            map.ground.colour.len() + map.ground.cover.len()
        );
    }
    // `BF_AT=nile` measures where the farms follow a river.
    let at = if std::env::var("BF_AT").is_ok_and(|v| v == "nile") {
        texel(31.4, 26.8)
    } else {
        texel(8.0, 50.0)
    };
    for (name, zoom) in [
        ("far", 0.3),
        ("just near", 1.05),
        ("halfway", 1.7),
        ("near", 2.5),
        ("closest", 6.0),
    ] {
        for moving in [false, true] {
            // One way and the other in turns, so that a busy machine weighs on both alike.
            let mut times = [Vec::new(), Vec::new()];
            for round in 0..8 {
                for on in [false, true] {
                    for i in 0..12 {
                        let step = if moving {
                            (round * 12 + i) as f32 * 0.7
                        } else {
                            0.0
                        };
                        look(&mut h, at + egui::vec2(step, 0.0), zoom, on);
                        let t = std::time::Instant::now();
                        h.run_steps(1);
                        h.render().expect("render");
                        if i >= 2 {
                            times[usize::from(on)].push(t.elapsed().as_secs_f64() * 1e3);
                        }
                    }
                }
            }
            let mut line = format!(
                "{name} ({zoom}), {}",
                if moving { "moving" } else { "still" }
            );
            for (t, way) in times.iter_mut().zip(["off", "on"]) {
                t.sort_by(f64::total_cmp);
                line += &format!(
                    ", {way} {:.2} ms (p90 {:.2})",
                    t[t.len() / 2],
                    t[t.len() * 9 / 10]
                );
            }
            println!("{line}");
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}
