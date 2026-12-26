//! Prints of the cities and the landmarks up close, and what a frame costs with them.
//! `cargo test -p bf-client --release --test shots_cities -- --ignored`; images in
//! `target/screenshots/cities/`.

#[path = "common/shots.rs"]
mod shots;

use bf_client::map::Camera;
use bf_client::map::landmark::{MonumentDef, MonumentsFile, Name, Origin};
use laplace_schelling::calendar::Date;
use shots::*;

const THEME: &str = "cities";

type App<'a> = egui_kittest::Harness<'a, bf_client::App>;

fn settle(h: &mut App<'_>) {
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(25));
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

fn game(user: &std::path::Path, size: egui::Vec2) -> App<'static> {
    game_in(user, size, "pt-BR")
}

fn game_in(user: &std::path::Path, size: egui::Vec2, locale: &str) -> App<'static> {
    let s = session(
        "BEL",
        Date::new(1925, 1, 8),
        bf_sim::data::GameData::load(&root())
            .expect("game data")
            .switches,
    );
    let save = write_campaign(user, &s, "Cidades", "BEL");
    let mut h = harness(user.to_owned(), locale, size);
    open(&mut h, save);
    settle(&mut h);
    h
}

fn user(name: &str) -> std::path::PathBuf {
    let user = std::env::temp_dir().join(format!("bf-cities-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    user
}

/// The tips of the map up close, in both languages: the monuments of 1925, the ground beside one,
/// and the trade zones.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn tips() {
    let user = user(&format!("tips-{}", std::process::id()));
    let (wide, small) = (egui::vec2(1920.0, 1080.0), egui::vec2(1280.0, 720.0));
    for (size, tag) in [(wide, "1920"), (small, "1280")] {
        // `BF_SIZE` takes one of the two, so that both can run at the same time.
        if std::env::var("BF_SIZE").is_ok_and(|only| only != tag) {
            continue;
        }
        for locale in ["pt-BR", "en"] {
            let mut h = game_in(&user, size, locale);
            for (name, at, zoom, off) in [
                ("500-eiffel", PARIS, 40.0, (0.0, 0.0)),
                ("501-colosseum", (12.49, 41.89), 40.0, (0.0, 0.0)),
                ("502-giza", (31.19, 30.01), 40.0, (0.0, 0.0)),
                ("503-beside-the-tower", PARIS, 40.0, (0.0, 90.0)),
                ("504-zone-london", (-1.0, 51.8), 6.0, (0.0, 0.0)),
                ("505-zone-ruhr", (7.0, 51.4), 6.0, (0.0, 0.0)),
                ("506-zone-new-york", (-75.5, 41.0), 6.0, (0.0, 0.0)),
                ("507-corner", (7.0, 51.4), 6.0, (0.0, 0.0)),
                // It sells nothing beyond itself: the tip has one line less.
                ("508-zone-budapest", (19.4, 47.2), 6.0, (0.0, 0.0)),
            ] {
                look(&mut h, at, zoom);
                settle(&mut h);
                let shared = &h.state().shared;
                let view = shared.map_view.as_ref().expect("the map");
                let world = shared.world.as_ref().expect("the world");
                let key = match name {
                    "500-eiffel" | "503-beside-the-tower" => "eiffel_tower",
                    "501-colosseum" => "colosseum",
                    "502-giza" => "giza_pyramids",
                    _ => "",
                };
                let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
                let camera = view.camera.expect("a camera");
                let mut on = screen.center();
                if let Some(foot) = view.cities.drawn_at(key) {
                    on = camera.to_screen(screen, foot) - egui::vec2(0.0, 6.0);
                }
                assert!(!world.live_traded.is_empty());
                if name == "507-corner" {
                    on = screen.max - egui::vec2(60.0, 60.0);
                }
                h.hover_at(on + egui::vec2(off.0, off.1));
                settle(&mut h);
                shot(&mut h, THEME, &format!("{name}-{locale}-{tag}"));
                h.event(egui::Event::PointerGone);
            }
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// The switch of the smooth borders in the settings, and the map at the closest with it on and
/// off: turned off, the camera comes back to the limit at once.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn smooth_borders() {
    use egui_kittest::kittest::Queryable;
    let user = user("smooth");
    for (size, tag) in [
        (egui::vec2(960.0, 540.0), "960"),
        (egui::vec2(1280.0, 720.0), "1280"),
    ] {
        for (locale, open, label) in [
            (
                "pt-BR",
                "Configurações",
                "Divisas lisas no mapa visto de perto",
            ),
            ("en", "Settings", "Smooth borders on the map up close"),
        ] {
            let mut h = harness(user.join(format!("{tag}-{locale}")), locale, size);
            h.run_steps(4);
            h.get_by_label(open).click();
            h.run_steps(4);
            h.get_by_label(label).scroll_to_me();
            h.run_steps(20);
            shot(&mut h, THEME, &format!("510-switch-{locale}-{tag}"));
        }
    }
    let mut h = game(&user, egui::vec2(1280.0, 720.0));
    for (name, at) in [("511-paris", PARIS), ("512-nile", (31.19, 30.01))] {
        for (on, tag) in [(true, "on"), (false, "off")] {
            let view = h.state_mut().shared.map_view.as_mut().expect("the map");
            view.vector = on;
            // As close as each allows.
            look(&mut h, at, 40.0);
            settle(&mut h);
            let view = h.state().shared.map_view.as_ref().expect("the map");
            let zoom = view.camera.expect("a camera").zoom;
            assert_eq!(zoom, if on { 40.0 } else { 6.0 });
            shot(&mut h, THEME, &format!("{name}-{tag}"));
        }
        // The same distance with them on, to compare.
        let view = h.state_mut().shared.map_view.as_mut().expect("the map");
        view.vector = true;
        look(&mut h, at, 6.0);
        settle(&mut h);
        shot(&mut h, THEME, &format!("{name}-on-at-6"));
    }
    let _ = std::fs::remove_dir_all(&user);
}

const PARIS: (f64, f64) = (2.32, 48.87);
const LONDON: (f64, f64) = (-0.10, 51.50);
const TOKYO: (f64, f64) = (139.75, 35.68);
const AGRA: (f64, f64) = (78.042, 27.175);

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn cities() {
    let user = user("shots");
    for (size, tag) in [
        (egui::vec2(1920.0, 1080.0), "1920"),
        (egui::vec2(1280.0, 720.0), "1280"),
    ] {
        let mut h = game(&user, size);
        {
            // An example out of the date rule: built in 1958, it shows only by a decision.
            let shared = &mut h.state_mut().shared;
            let world = shared.world.as_ref().expect("the world");
            let tower = MonumentDef {
                key: "tokyo_tower".into(),
                name: Name {
                    pt: "Torre de Tóquio".into(),
                    en: "Tokyo Tower".into(),
                },
                state: "JPN-TOKYO".into(),
                position: (139.74556, 35.65861),
                model: "tokyo_tower".into(),
                origin: Origin::Existing,
                finished: None,
                town: None,
                source: String::new(),
            };
            let view = shared.map_view.as_mut().expect("the map");
            view.cities
                .add(&tower, world, bf_client::state_view::Stage::Done);
        }
        for (name, at) in [
            ("470-paris", PARIS),
            ("471-london", LONDON),
            ("472-tokyo-example-out-of-date", TOKYO),
            ("473-agra", AGRA),
        ] {
            for (how, zoom) in [("near", 40.0), ("middle", 16.0), ("far", 6.0)] {
                look(&mut h, at, zoom);
                settle(&mut h);
                shot(&mut h, THEME, &format!("{name}-{how}-{tag}"));
            }
        }
        for (name, at) in [
            ("480-new-york", (-74.02, 40.71)),
            ("481-rome", (12.49, 41.89)),
            ("482-giza", (31.19, 30.01)),
            ("483-moscow", (37.62, 55.75)),
            ("484-berlin", (13.38, 52.52)),
            ("485-peking", (116.40, 39.90)),
        ] {
            for (how, zoom) in [("near", 40.0), ("middle", 16.0)] {
                look(&mut h, at, zoom);
                settle(&mut h);
                shot(&mut h, THEME, &format!("{name}-{how}-{tag}"));
            }
        }
        // New York once the game has built the Empire State beside the statue of 1886.
        {
            let text = std::fs::read_to_string(root().join("data/history/monuments.ron"))
                .expect("the monuments");
            let file: MonumentsFile = ron::from_str(&text).expect("the monuments");
            let empire = file.monuments.iter().find(|m| m.key == "empire_state");
            let shared = &mut h.state_mut().shared;
            let world = shared.world.as_ref().expect("the world");
            let view = shared.map_view.as_mut().expect("the map");
            let done = bf_client::state_view::Stage::Done;
            view.cities.add(empire.expect("in the list"), world, done);
        }
        for (how, zoom) in [("near", 40.0), ("middle", 16.0)] {
            look(&mut h, (-74.02, 40.71), zoom);
            settle(&mut h);
            shot(
                &mut h,
                THEME,
                &format!("486-new-york-empire-state-{how}-{tag}"),
            );
        }
        // Away from any city: whether the ground, the borders and the coast hold that close.
        for (name, at) in [
            ("474-border-spain-portugal", (-6.95, 38.4)),
            ("475-coast-brittany", (-4.65, 48.15)),
            ("476-border-rhine", (7.58, 48.15)),
            ("477-many-cities", (5.8, 51.2)),
        ] {
            for zoom in [16.0, 40.0] {
                look(&mut h, at, zoom);
                settle(&mut h);
                shot(&mut h, THEME, &format!("{name}-{zoom}-{tag}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// The river through its cities, and two cities that have none on the map.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn river_cities() {
    let user = user("rivers");
    for (size, tag) in [
        (egui::vec2(1920.0, 1080.0), "1920"),
        (egui::vec2(1280.0, 720.0), "1280"),
    ] {
        let mut h = game(&user, size);
        for (name, at) in [
            ("490-paris", PARIS),
            ("491-london", LONDON),
            ("492-cairo", (31.25, 30.05)),
            ("493-shanghai", (121.43, 31.22)),
            ("494-wuhan", (114.27, 30.58)),
            ("499-rome", (12.49, 41.89)),
            ("495-berlin-no-river", (13.38, 52.52)),
            ("496-madrid-no-river", (-3.70, 40.42)),
        ] {
            for (how, zoom) in [("near", 40.0), ("middle", 16.0)] {
                look(&mut h, at, zoom);
                settle(&mut h);
                shot(&mut h, THEME, &format!("{name}-{how}-{tag}"));
            }
        }
        // The farms along the rivers, whose edge must not look like a string of beads.
        for (name, at) in [
            ("497-punjab", (72.0, 31.0)),
            ("498-upper-nile", (31.4, 26.8)),
        ] {
            for zoom in [3.0, 8.0] {
                look(&mut h, at, zoom);
                settle(&mut h);
                shot(&mut h, THEME, &format!("{name}-{zoom}-{tag}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// The ships off the cities by the sea, and the one in the river of London.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn ships() {
    let user = user("ships");
    for (size, tag) in [
        (egui::vec2(1920.0, 1080.0), "1920"),
        (egui::vec2(1280.0, 720.0), "1280"),
    ] {
        let mut h = game(&user, size);
        for (name, at) in [
            ("500-new-york", NEW_YORK),
            ("501-tokyo", TOKYO),
            ("502-osaka", (135.50, 34.69)),
            ("503-istanbul", (28.98, 41.01)),
            ("504-london", LONDON),
            ("505-nagoya", (136.91, 35.15)),
            ("506-gothenburg", (11.97, 57.70)),
        ] {
            for (how, zoom) in [("near", 40.0), ("middle", 16.0), ("far", 8.0)] {
                look(&mut h, at, zoom);
                settle(&mut h);
                shot(&mut h, THEME, &format!("{name}-{how}-{tag}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// The freighter in the river of each port far from the sea: `--ignored --exact river_ports`.
#[test]
#[ignore = "draws pictures to be looked at"]
fn river_ports() {
    let user = user("river-ports");
    for (size, tag) in [
        (egui::vec2(1920.0, 1080.0), "1920"),
        (egui::vec2(1280.0, 720.0), "1280"),
    ] {
        let mut h = game(&user, size);
        for (name, at) in [
            ("520-london", LONDON),
            ("521-hamburg", (10.0, 53.55)),
            ("522-bremen", (8.80, 53.08)),
            ("523-rotterdam", (4.48, 51.92)),
            ("524-antwerp", (4.41, 51.22)),
            ("525-rouen", (1.08, 49.43)),
            ("526-bordeaux", (-0.60, 44.85)),
            ("527-shanghai", (121.43, 31.22)),
            ("528-bangkok", (100.51, 13.75)),
            ("529-amsterdam", (4.91, 52.36)),
        ] {
            for (how, zoom) in [("near", 40.0), ("middle", 16.0)] {
                look(&mut h, at, zoom);
                settle(&mut h);
                shot(&mut h, THEME, &format!("{name}-{how}-{tag}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

const CANALS: [(&str, (f64, f64)); 6] = [
    ("540-north-sea", (4.75, 52.42)),
    ("541-kiel", (9.65, 54.15)),
    ("542-kiel-east", (10.12, 54.35)),
    ("543-corinth", (22.98, 37.93)),
    ("544-suez", (32.45, 30.55)),
    ("545-panama", (-79.75, 9.13)),
];

/// The canals from sea to sea: `--ignored --exact canals`.
#[test]
#[ignore = "draws pictures to be looked at"]
fn canals() {
    let user = user("canals");
    for (size, tag) in [
        (egui::vec2(1920.0, 1080.0), "1920"),
        (egui::vec2(1280.0, 720.0), "1280"),
    ] {
        let mut h = game(&user, size);
        for (name, at) in CANALS {
            for (how, zoom) in [("near", 40.0), ("middle", 16.0)] {
                look(&mut h, at, zoom);
                settle(&mut h);
                shot(&mut h, THEME, &format!("{name}-{how}-{tag}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// What a frame costs over the canals, the camera moving: to be run with `data/map/canals.ron` and
/// with an empty list in its place, in turns. `--ignored --nocapture --exact canal_cost`.
#[test]
#[ignore = "a measurement, not a check"]
fn canal_cost() {
    let user = user("canal-cost");
    for size in [egui::vec2(1280.0, 720.0), egui::vec2(1920.0, 1080.0)] {
        let mut h = game(&user, size);
        for (name, at) in &CANALS[..4] {
            for zoom in [16.0_f32, 40.0] {
                let mut times = Vec::new();
                for i in 0..50 {
                    let step = f64::from(i) * 0.05 / f64::from(zoom);
                    look(&mut h, (at.0 + step, at.1), zoom);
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
                    "{name}, {} x {}, zoom {zoom}, {:.2} ms (p90 {:.2})",
                    size.x,
                    size.y,
                    times[times.len() / 2],
                    times[times.len() * 9 / 10]
                );
            }
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

const NEW_YORK: (f64, f64) = (-74.02, 40.71);

/// What a frame costs with the ships and without them, the camera moving over New York, Tokyo and
/// the coast of Belgium: `--ignored --nocapture --exact ship_cost`.
#[test]
#[ignore = "a measurement, not a check"]
fn ship_cost() {
    use bf_client::map::cities::{Cities, CityDef, Rivers};
    let user = user("ship-cost");
    let text = |path: &str| std::fs::read_to_string(root().join(path)).expect(path);
    for size in [egui::vec2(1280.0, 720.0), egui::vec2(1920.0, 1080.0)] {
        let mut h = game(&user, size);
        // The same cities, none of them by the sea nor up a river ships come up.
        let mut other = {
            let mut defs: Vec<CityDef> =
                ron::from_str(&text("data/map/cities.ron")).expect("the cities");
            for c in &mut defs {
                (c.sea, c.river) = (false, false);
            }
            let bytes = std::fs::read(root().join("assets/map/rivers.arcs")).expect("the rivers");
            let rivers = Rivers::new(&bf_map::Arcs::from_bytes(&bytes).expect("the rivers"));
            let models = bf_client::map::landmark::Models::load(&root().join("assets/map/models"));
            let world = h.state().shared.world.as_ref().expect("the world");
            let mut cities = Cities::new(defs, rivers, models.0, world);
            let list: MonumentsFile =
                ron::from_str(&text("data/history/monuments.ron")).expect("the monuments");
            cities.add_all(list.monuments, world);
            cities
        };
        for (city, at, zoom) in [
            ("New York", NEW_YORK, 40.0),
            ("New York", NEW_YORK, 16.0),
            ("Tokyo", TOKYO, 40.0),
            ("Belgium", (3.2, 51.3), 8.0),
        ] {
            // One way and the other in turns, so that a busy machine weighs on both alike.
            let mut times = [Vec::new(), Vec::new()];
            for round in 0..6 {
                for with in [1, 0] {
                    for i in 0..12 {
                        let step = f64::from(i) * 0.05 / f64::from(zoom);
                        look(&mut h, (at.0 + step, at.1), zoom);
                        let t = std::time::Instant::now();
                        h.run_steps(1);
                        h.render().expect("render");
                        // The first round builds the cities.
                        if round > 0 && i >= 2 {
                            times[with].push(t.elapsed().as_secs_f64() * 1e3);
                        }
                    }
                    let view = h.state_mut().shared.map_view.as_mut().expect("the map");
                    std::mem::swap(&mut view.cities, &mut other);
                }
            }
            let mut line = format!("{city}, {} x {}, zoom {zoom}", size.x, size.y);
            for (t, way) in times.iter_mut().zip(["without", "with ships"]) {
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

/// Each frame is drawn and read back, so the figures count the reading too: what matters is the
/// difference between the zooms, and between the map with its cities and without.
#[test]
#[ignore = "a measurement, not a check"]
fn frame_cost() {
    let user = user("cost");
    for size in [egui::vec2(1280.0, 720.0), egui::vec2(1920.0, 1080.0)] {
        let mut h = game(&user, size);
        let mut other = bf_client::map::cities::Cities::default();
        let views = [1.0, 3.0, 6.0, 16.0, 40.0].map(|zoom| ("Paris", PARIS, zoom));
        let london = [16.0, 40.0].map(|zoom| ("London", LONDON, zoom));
        for (city, at, zoom) in views.into_iter().chain(london) {
            // One way and the other in turns, so that a busy machine weighs on both alike.
            let mut times = [Vec::new(), Vec::new()];
            for round in 0..4 {
                for with in [1, 0] {
                    for i in 0..12 {
                        // Moving by the same share of the screen at every zoom.
                        let step = f64::from(round * 12 + i) * 0.05 / f64::from(zoom);
                        look(&mut h, (at.0 + step, at.1), zoom);
                        let t = std::time::Instant::now();
                        h.run_steps(1);
                        h.render().expect("render");
                        if i >= 2 {
                            times[with].push(t.elapsed().as_secs_f64() * 1e3);
                        }
                    }
                    let view = h.state_mut().shared.map_view.as_mut().expect("the map");
                    std::mem::swap(&mut view.cities, &mut other);
                }
            }
            let mut line = format!("{city}, {} x {}, zoom {zoom}", size.x, size.y);
            for (t, way) in times.iter_mut().zip(["without", "with cities"]) {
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

/// What a frame costs with the pointer still over a monument and over a trade zone, and with it
/// off the map: `--ignored --nocapture --exact pointer_cost`.
#[test]
#[ignore = "a measurement, not a check"]
fn pointer_cost() {
    let user = user("pointer");
    for size in [egui::vec2(1280.0, 720.0), egui::vec2(1920.0, 1080.0)] {
        let mut h = game(&user, size);
        let centre = egui::pos2(size.x * 0.5, size.y * 0.5);
        for (name, at, zoom, on) in [
            ("tower", PARIS, 40.0, centre + egui::vec2(-4.0, 36.0)),
            ("zone", (-1.0, 51.8), 6.0, centre),
        ] {
            look(&mut h, at, zoom);
            settle(&mut h);
            // Off and on in turns, so that a busy machine weighs on both alike.
            let mut times = [Vec::new(), Vec::new()];
            for _ in 0..6 {
                for (over, times) in times.iter_mut().enumerate() {
                    if over == 1 {
                        h.hover_at(on);
                    } else {
                        h.event(egui::Event::PointerGone);
                    }
                    for i in 0..14 {
                        let t = std::time::Instant::now();
                        h.run_steps(1);
                        h.render().expect("render");
                        if i >= 4 {
                            times.push(t.elapsed().as_secs_f64() * 1e3);
                        }
                    }
                }
            }
            let [off, over] = times.map(|mut t| {
                t.sort_by(f64::total_cmp);
                (t[t.len() / 2], t[t.len() * 9 / 10])
            });
            println!(
                "{} {name}: off {:.2} ms (p90 {:.2}), over {:.2} ms (p90 {:.2})",
                size.x, off.0, off.1, over.0, over.1
            );
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}
