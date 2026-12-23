//! Prints of the borders up close, drawn from `provinces.arcs` and, beside each, from the image
//! as before: Belgium and the Rhineland, near and halfway.
//! `cargo test -p bf-client --release --test shots_borders -- --ignored`; images in
//! `target/screenshots/borders/`. `frame_cost` prints what a frame costs either way.

#[path = "common/shots.rs"]
mod shots;

use bf_client::map::{Camera, lens::Lens};
use laplace_schelling::calendar::Date;
use shots::*;

const THEME: &str = "borders";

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

fn look(h: &mut App<'_>, at: egui::Pos2, zoom: f32, vector: bool) {
    let view = h.state_mut().shared.map_view.as_mut().expect("the map");
    view.camera = Some(Camera { center: at, zoom });
    view.vector = vector;
}

fn game(user: &std::path::Path, size: egui::Vec2) -> App<'static> {
    let s = session(
        "BEL",
        Date::new(1925, 1, 8),
        bf_sim::data::GameData::load(&root())
            .expect("game data")
            .switches,
    );
    let save = write_campaign(user, &s, "Divisas", "BEL");
    let mut h = harness(user.to_owned(), "pt-BR", size);
    open(&mut h, save);
    settle(&mut h);
    h
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn borders() {
    let user = std::env::temp_dir().join(format!("bf-shots-borders-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut h = game(&user, egui::vec2(1920.0, 1080.0));
    for (name, at, zoom, lens) in [
        ("279-rhineland-near", texel(6.2, 50.4), 6.0, Lens::Political),
        (
            "280-belgium-halfway",
            texel(5.0, 50.0),
            2.5,
            Lens::Political,
        ),
        ("281-aegean-near", texel(25.0, 38.5), 6.0, Lens::Political),
        ("282-climate-near", texel(6.2, 50.4), 6.0, Lens::Climate),
    ] {
        {
            let shared = &mut h.state_mut().shared;
            if let (Some(view), Some(world)) = (&mut shared.map_view, &shared.world) {
                bf_client::screens::lens_panel::choose(view, world, lens, 1925);
            }
        }
        for (vector, tag) in [(false, "before"), (true, "after")] {
            look(&mut h, at, zoom, vector);
            settle(&mut h);
            shot(&mut h, THEME, &format!("{name}-{tag}"));
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// Each frame is drawn and read back, so the figures count the reading too: what matters is the
/// difference between the two ways.
#[test]
#[ignore = "a measurement, not a check"]
fn frame_cost() {
    let user = std::env::temp_dir().join(format!("bf-borders-cost-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut h = game(&user, egui::vec2(1920.0, 1080.0));
    let europe = texel(8.0, 50.0);
    for (name, zoom) in [
        ("far", 0.3),
        ("just near", 1.05),
        ("near", 2.5),
        ("closest", 6.0),
    ] {
        for moving in [false, true] {
            let mut line = format!(
                "{name} ({zoom}), {}",
                if moving { "moving" } else { "still" }
            );
            // One way and the other in turns, so that a busy machine weighs on both alike.
            let mut times = [Vec::new(), Vec::new()];
            for round in 0..5 {
                for vector in [false, true] {
                    for i in 0..12 {
                        let step = if moving {
                            (round * 12 + i) as f32 * 0.7
                        } else {
                            0.0
                        };
                        look(&mut h, europe + egui::vec2(step, 0.0), zoom, vector);
                        let t = std::time::Instant::now();
                        h.run_steps(1);
                        h.render().expect("render");
                        // The first frames after a change of way fill the textures.
                        if i >= 2 {
                            times[usize::from(vector)].push(t.elapsed().as_secs_f64() * 1e3);
                        }
                    }
                }
            }
            for (t, way) in times.iter_mut().zip(["image", "vector"]) {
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
