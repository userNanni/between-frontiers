//! Prints of the table around the map and of the map leaning away. `cargo test -p bf-client --release --test
//! shots_table -- --ignored`; images in `target/screenshots/table/`. `BF_YEAR` runs the
//! simulation to that year first.

mod common;
#[path = "common/pen_case.rs"]
mod pen_case;
#[path = "common/shots.rs"]
mod shots;

use bf_client::app::Transition;
use bf_client::map::Camera;
use bf_client::map::lens::Lens;
use bf_client::pen::Tool;
use bf_client::screens::Screen;
use bf_client::screens::lens_panel::choose;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use pen_case::drag;
use shots::*;

const THEME: &str = "table";

/// Map ids of the states at the ends of the route.
const BOMBAY: u16 = 358;
const LONDON: u16 = 276;

type App<'a> = egui_kittest::Harness<'a, bf_client::App>;

fn year() -> i32 {
    std::env::var("BF_YEAR").map_or(1925, |y| y.parse().expect("a year"))
}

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
    view.camera = Some(Camera::at(at, zoom));
    view.ground = true;
}

fn game(user: &std::path::Path, size: egui::Vec2) -> App<'static> {
    let s = session(
        "BEL",
        Date::new(year(), 2, 8),
        bf_sim::data::GameData::load(&root())
            .expect("game data")
            .switches,
    );
    let save = write_campaign(user, &s, "Mesa", "BEL");
    let mut h = harness(user.to_owned(), "pt-BR", size);
    open(&mut h, save);
    settle(&mut h);
    h
}

fn user(name: &str) -> std::path::PathBuf {
    let user = std::env::temp_dir().join(format!("bf-table-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    user
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn table() {
    let user = user("shots");
    let year = year();
    for (size, tag) in [
        (egui::vec2(1280.0, 720.0), "1280"),
        (egui::vec2(1920.0, 1080.0), "1920"),
    ] {
        let mut h = game(&user, size);
        let whole = size.x / 8192.0;
        let middle = egui::pos2(4096.0, 2051.0);
        for (name, at, zoom) in [
            ("500-whole", middle, whole),
            ("501-table", middle, 0.0),
            ("502-corner", egui::pos2(8300.0, 4200.0), whole * 2.2),
            ("503-corner", egui::pos2(-100.0, -100.0), whole * 2.2),
        ] {
            look(&mut h, at, zoom);
            settle(&mut h);
            shot(&mut h, THEME, &format!("{name}-{tag}-{year}"));
        }
        if year != 1925 {
            continue;
        }
        for (name, at, zooms) in [
            ("504-europe", texel(9.0, 48.0), &[0.6, 1.5, 4.0, 16.0][..]),
            ("505-paris", texel(2.35, 48.8), &[40.0]),
            ("506-rio", texel(-43.4, -22.8), &[6.0, 24.0]),
        ] {
            for &zoom in zooms {
                for tilt in [false, true] {
                    look(&mut h, at, zoom);
                    h.state_mut()
                        .shared
                        .map_view
                        .as_mut()
                        .expect("the map")
                        .tilt = tilt;
                    settle(&mut h);
                    let way = if tilt { "leaning" } else { "flat" };
                    shot(&mut h, THEME, &format!("{name}-{zoom}-{way}-{tag}"));
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// The sea lens at the map's edge: its colours stay under what lies on the table.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn sea_lens_edge() {
    let user = user("sea");
    for (size, tag) in [
        (egui::vec2(1280.0, 720.0), "1280"),
        (egui::vec2(1920.0, 1080.0), "1920"),
    ] {
        let mut h = game(&user, size);
        let shared = &mut h.state_mut().shared;
        let view = shared.map_view.as_mut().expect("the map");
        let world = shared.world.as_ref().expect("the world");
        choose(view, world, Lens::Sea, 1925);
        let whole = size.x / 8192.0;
        for (name, at, zoom) in [
            ("508-sea-table", egui::pos2(4096.0, 2051.0), 0.0),
            ("509-sea-corner", egui::pos2(8300.0, 4200.0), whole * 2.2),
            ("510-sea-corner", egui::pos2(-100.0, -100.0), whole * 2.2),
        ] {
            look(&mut h, at, zoom);
            settle(&mut h);
            shot(&mut h, THEME, &format!("{name}-{tag}"));
        }
        // The player's pen from the map to the table, and the panel of a route over both.
        look(&mut h, egui::pos2(4096.0, 2051.0), 0.0);
        let Screen::Game(g) = &mut h.state_mut().screen else {
            panic!("not in a campaign");
        };
        (g.sea_view_mut().from, g.sea_view_mut().to) = (Some(BOMBAY), Some(LONDON));
        g.pen_mut().pick(Tool::Pen);
        g.pen_mut().on = true;
        settle(&mut h);
        // From the telegram, down behind the panel, and up to the folders.
        let corners = [(0.95, 0.5), (0.5, 0.82), (0.08, 0.6)].map(|(x, y)| size * egui::vec2(x, y));
        let stroke: Vec<_> = corners
            .windows(2)
            .flat_map(|w| (0..=20).map(|i| (w[0] + (w[1] - w[0]) * (i as f32 / 20.0)).to_pos2()))
            .collect();
        drag(&mut h, &stroke);
        settle(&mut h);
        shot(&mut h, THEME, &format!("511-sea-pen-route-{tag}"));
        // With the map mode picker open, and then without the pen.
        h.state_mut().shared.hud.layout.map_modes_open = true;
        settle(&mut h);
        shot(&mut h, THEME, &format!("515-sea-route-modes-pen-{tag}"));
        let Screen::Game(g) = &mut h.state_mut().screen else {
            panic!("not in a campaign");
        };
        g.pen_mut().on = false;
        settle(&mut h);
        shot(&mut h, THEME, &format!("516-sea-route-modes-{tag}"));
        h.state_mut().shared.hud.layout.map_modes_open = false;
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// What the table and the leaning cost, in milliseconds of a frame with the camera moving.
#[test]
#[ignore = "needs a GPU and the generated map; run with --ignored --nocapture"]
fn table_cost() {
    let user = user("cost");
    for size in [egui::vec2(1280.0, 720.0), egui::vec2(1920.0, 1080.0)] {
        let mut h = game(&user, size);
        for zoom in [0.0, 1.0, 6.0, 16.0, 40.0] {
            let mut times = [Vec::new(), Vec::new()];
            for round in 0..8 {
                for with in [1, 0] {
                    for i in 0..12 {
                        let shift = f64::from(round * 12 + i) * 0.05 / f64::from(zoom).max(0.2);
                        look(&mut h, texel(2.35 + shift, 48.8), zoom);
                        let view = h.state_mut().shared.map_view.as_mut().expect("the map");
                        (view.table, view.tilt) = (with == 1, with == 1);
                        let t = std::time::Instant::now();
                        h.run_steps(1);
                        h.render().expect("render");
                        if i >= 2 {
                            times[with].push(t.elapsed().as_secs_f64() * 1e3);
                        }
                    }
                }
            }
            let mut line = format!("{} x {}, zoom {zoom}", size.x, size.y);
            for (t, way) in times.iter_mut().zip(["flat, no table", "leaning, table"]) {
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

/// The switches of the table and of the leaning, in the settings, in both languages.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn switches() {
    let user = user("switches");
    for (size, tag) in [
        (egui::vec2(1280.0, 720.0), "1280"),
        (egui::vec2(1920.0, 1080.0), "1920"),
    ] {
        for (locale, label) in [
            ("pt-BR", "Inclinar o mapa ao aproximar"),
            ("en", "Lean the map when zooming in"),
        ] {
            let mut h = harness(user.clone(), locale, size);
            let ctx = h.ctx.clone();
            h.state_mut().apply(Transition::Settings, &ctx);
            h.run_steps(4);
            h.get_by_label(label).scroll_to_me();
            h.run_steps(6);
            shot(&mut h, THEME, &format!("507-switches-{locale}-{tag}"));
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}
