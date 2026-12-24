//! Prints of the monuments built in the game, in works and done.
//! `BF_RULES=monuments cargo test -p bf-client --release --test shots_monuments -- --ignored`; images in
//! `target/screenshots/monuments/`.

#[path = "common/shots.rs"]
mod shots;

use bf_client::map::Camera;
use bf_client::map::landmark::{MonumentsFile, Origin};
use bf_client::state_view::Stage;
use bf_sim::game::{GameCommand, Session};
use laplace_schelling::calendar::Date;
use shots::*;

const THEME: &str = "monuments";

type App<'a> = egui_kittest::Harness<'a, bf_client::App>;

fn settle(h: &mut App<'_>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.run_steps(1);
    }
}

fn look(h: &mut App<'_>, (lon, lat): (f64, f64), zoom: f32) {
    let shared = &mut h.state_mut().shared;
    let world = shared.world.as_ref().expect("the world");
    let (x, y) = bf_client::world::project(&world.map.meta, lon, lat).expect("on the map");
    let view = shared.map_view.as_mut().expect("the map");
    view.camera = Some(Camera::at(egui::pos2(x, y), zoom));
}

/// Brazil, when told to, orders the statue of Rio; the game goes on until `until`.
fn game(user: &std::path::Path, size: egui::Vec2, order: bool, until: Date) -> App<'static> {
    let data = bf_sim::data::GameData::load_with(&root(), "monuments").expect("game data");
    let start = Date::new(1925, 1, 1);
    let mut s = Session::new(data.new_world(), 1925, start, 2, Some(data.rules()));
    s.submit(GameCommand::ChoosePlayer { tag: "BRA".into() });
    s.sim.step();
    if order {
        s.submit(GameCommand::BuildMonument {
            tag: "BRA".into(),
            monument: "cristo_redentor".into(),
        });
    }
    while s.clock().date < until {
        s.sim.step();
    }
    let save = write_campaign(user, &s, "Monumentos", "BRA");
    let mut h = harness(user.to_owned(), "pt-BR", size);
    open(&mut h, save);
    settle(&mut h);
    h
}

fn user(name: &str) -> std::path::PathBuf {
    let user = std::env::temp_dir().join(format!("bf-monuments-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    user
}

const RIO: (f64, f64) = (-43.21, -22.95);
const SIZES: [(f32, f32, &str); 2] = [(1920.0, 1080.0, "1920"), (1280.0, 720.0, "1280")];

/// Every drawing of the list, done and half way.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn drawings() {
    let user = user("drawings");
    let text = std::fs::read_to_string(root().join("data/history/monuments.ron")).expect("read");
    let file: MonumentsFile = ron::from_str(&text).expect("the list");
    let only = std::env::var("BF_ONLY").unwrap_or_default();
    for (stage, how) in [(Stage::Works(2), "works"), (Stage::Done, "done")] {
        for (w, h, tag) in SIZES {
            let mut h = game(&user, egui::vec2(w, h), false, Date::new(1925, 1, 3));
            for m in file.monuments.iter().filter(|m| m.key.contains(&only)) {
                if m.origin == Origin::Existing {
                    continue;
                }
                let shared = &mut h.state_mut().shared;
                let world = shared.world.as_ref().expect("the world");
                let view = shared.map_view.as_mut().expect("the map");
                view.cities.add(m, world, stage);
                look(&mut h, m.position, 40.0);
                settle(&mut h);
                shot(&mut h, THEME, &format!("510-{}-{how}-{tag}", m.key));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// The order of the player, from the empty hill to the statue.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn ordered_in_the_game() {
    let user = user("ordered");
    for (w, h, tag) in SIZES {
        for (until, how) in [
            (Date::new(1925, 2, 3), "1925"),
            (Date::new(1928, 2, 3), "1928"),
            (Date::new(1932, 2, 3), "1932"),
        ] {
            let mut h = game(&user, egui::vec2(w, h), true, until);
            look(&mut h, RIO, 40.0);
            settle(&mut h);
            shot(&mut h, THEME, &format!("511-rio-{how}-{tag}"));
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// The decision in the Agendas: the list, the confirmation, and a work under way.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn the_decision() {
    let user = user("decision");
    for (locale, tag, lang) in [
        ("pt-BR", "USA", "pt"),
        ("pt-BR", "BRA", "pt"),
        ("en", "BRA", "en"),
    ] {
        for (w, hh, size) in SIZES {
            let data = bf_sim::data::GameData::load_with(&root(), "monuments").expect("game data");
            let start = Date::new(1925, 1, 1);
            let mut s = Session::new(data.new_world(), 1925, start, 2, Some(data.rules()));
            s.submit(GameCommand::ChoosePlayer { tag: tag.into() });
            s.sim.run_until(Date::new(1925, 1, 5));
            let save = write_campaign(&user, &s, "Monumentos", tag);
            let mut h = harness(user.clone(), locale, egui::vec2(w, hh));
            open(&mut h, save);
            settle(&mut h);
            h.key_press(egui::Key::J);
            settle(&mut h);
            shot(&mut h, THEME, &format!("512-{tag}-agendas-{lang}-{size}"));
            let (open_it, build, yes) = if locale == "en" {
                ("Monuments (", "Build…", "Build")
            } else {
                ("Monumentos (", "Construir…", "Construir")
            };
            assert!(click_containing(&mut h, open_it), "the button");
            settle(&mut h);
            shot(&mut h, THEME, &format!("512-{tag}-list-{lang}-{size}"));
            assert!(click_containing(&mut h, build), "build");
            settle(&mut h);
            shot(&mut h, THEME, &format!("512-{tag}-confirm-{lang}-{size}"));
            assert!(click_containing(&mut h, yes), "yes");
            settle(&mut h);
            shot(&mut h, THEME, &format!("512-{tag}-works-{lang}-{size}"));
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// What the monuments cost a frame: a game with every one of the list done, beside one with none.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn frame_cost() {
    let user = user("cost");
    let text = std::fs::read_to_string(root().join("data/history/monuments.ron")).expect("read");
    let file: MonumentsFile = ron::from_str(&text).expect("the list");
    for (w, hh, _) in SIZES {
        let mut games =
            [0, 1].map(|_| game(&user, egui::vec2(w, hh), false, Date::new(1925, 1, 3)));
        let shared = &mut games[1].state_mut().shared;
        let world = shared.world.as_ref().expect("the world");
        let view = shared.map_view.as_mut().expect("the map");
        for m in &file.monuments {
            if m.origin != Origin::Existing {
                view.cities.add(m, world, Stage::Done);
            }
        }
        for zoom in [1.0, 3.0, 6.0, 16.0, 40.0] {
            // One game and the other in turns, so that a busy machine weighs on both alike.
            let mut times = [Vec::new(), Vec::new()];
            for round in 0..4 {
                for (h, times) in games.iter_mut().zip(&mut times) {
                    for i in 0..12 {
                        // Moving by the same share of the screen at every zoom.
                        let step = f64::from(round * 12 + i) * 0.05 / f64::from(zoom);
                        look(h, (RIO.0 + step, RIO.1), zoom);
                        let t = std::time::Instant::now();
                        h.run_steps(1);
                        h.render().expect("render");
                        if i >= 2 {
                            times.push(t.elapsed().as_secs_f64() * 1e3);
                        }
                    }
                }
            }
            let mut line = format!("{w} x {hh}, zoom {zoom}");
            for (t, way) in times.iter_mut().zip(["without", "with monuments"]) {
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
