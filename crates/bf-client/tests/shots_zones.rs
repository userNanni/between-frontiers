//! Prints of the trade zones, and which states they are. `cargo test -p bf-client --release --test
//! shots_zones -- --ignored --nocapture`; images in `target/screenshots/zones/`. `BF_YEAR` runs the
//! simulation to that year first.

#[path = "common/shots.rs"]
mod shots;

use bf_client::map::Camera;
use laplace_schelling::calendar::Date;
use shots::*;

const THEME: &str = "zones";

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
    game_in(user, "pt-BR", size)
}

fn game_in(user: &std::path::Path, locale: &str, size: egui::Vec2) -> App<'static> {
    let s = session(
        "BEL",
        Date::new(year(), 2, 8),
        bf_sim::data::GameData::load(&root())
            .expect("game data")
            .switches,
    );
    let save = write_campaign(user, &s, "Zonas", "BEL");
    let mut h = harness(user.to_owned(), locale, size);
    open(&mut h, save);
    settle(&mut h);
    h
}

fn user(name: &str) -> std::path::PathBuf {
    let user = std::env::temp_dir().join(format!("bf-zones-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    user
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn zones() {
    let user = user("shots");
    let year = year();
    for (size, tag) in [
        (egui::vec2(1280.0, 720.0), "1280"),
        (egui::vec2(1920.0, 1080.0), "1920"),
    ] {
        // `BF_SIZE` takes one of the two, so that both can run at the same time.
        if std::env::var("BF_SIZE").is_ok_and(|only| only != tag) {
            continue;
        }
        let mut h = game(&user, size);
        look(&mut h, texel(6.0, 51.0), 3.0);
        settle(&mut h);
        let shared = &h.state().shared;
        let world = shared.world.as_ref().expect("the world");
        let zones = shared.map_view.as_ref().expect("the map").zones.list();
        assert!(!zones.is_empty(), "no zone at all");
        for z in zones {
            let key = &world.states[z.states[0]].def.key;
            let states = z.states.len();
            let named = |goods: &[usize]| {
                let keys = goods.iter().map(|&g| world.live_traded.goods[g].as_str());
                keys.collect::<Vec<_>>().join(" ")
            };
            let (sells, buys) = (named(&z.sells), named(&z.buys));
            let share = z.share * 100.0;
            println!("{year} {key} {share:.2} %, {states} states | {sells} | {buys}");
        }
        if let Ok(to) = std::env::var("BF_TABLE") {
            // What each zone and the whole world sold and bought, by good.
            let t = &world.live_traded;
            let all: Vec<usize> = (0..t.of_states().len()).collect();
            let mut table = format!("zone,states,share,side,{}\n", t.goods.join(","));
            let zones = zones.iter().map(|z| {
                let key = world.states[z.states[0]].def.key.as_str();
                (key, z.share, &z.states[..])
            });
            for (key, share, states) in zones.chain([("WORLD", 1.0, &all[..])]) {
                for (side, row) in ["sold", "bought"].iter().zip(t.by_good(states)) {
                    let row: Vec<_> = row.iter().map(f64::to_string).collect();
                    let row = row.join(",");
                    table += &format!("{key},{},{share},{side},{row}\n", states.len());
                }
            }
            std::fs::write(to, table).expect("the table");
        }
        // The tip of a state in the zone of London that is not its heart.
        look(&mut h, texel(-1.0, 51.8), 6.0);
        settle(&mut h);
        h.hover_at(egui::pos2(size.x * 0.5, size.y * 0.5));
        settle(&mut h);
        shot(&mut h, THEME, &format!("513-tip-{tag}-{year}"));
        h.event(egui::Event::PointerGone);
        for (name, at, zooms) in [
            ("495-europe", texel(6.0, 51.0), &[3.0, 6.0, 16.0][..]),
            ("496-united-states", texel(-78.0, 40.5), &[3.0, 6.0]),
            ("497-east-asia", texel(128.0, 34.0), &[3.0, 6.0]),
            ("498-south-america", texel(-52.0, -26.0), &[3.0, 6.0]),
        ] {
            for &zoom in zooms {
                look(&mut h, at, zoom);
                settle(&mut h);
                shot(&mut h, THEME, &format!("{name}-{zoom}-{tag}-{year}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// The map modes kept open over a zone: the legend says what the glow is.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn legend() {
    let user = user("legend");
    for (locale, size, tag) in [
        ("pt-BR", egui::vec2(1280.0, 720.0), "pt-1280"),
        ("pt-BR", egui::vec2(1920.0, 1080.0), "pt-1920"),
        ("en", egui::vec2(1280.0, 720.0), "en-1280"),
    ] {
        let mut h = game_in(&user, locale, size);
        h.state_mut().shared.hud.layout.map_modes_open = true;
        look(&mut h, texel(2.0, 51.0), 3.0);
        settle(&mut h);
        shot(&mut h, THEME, &format!("514-legend-{tag}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// What a frame costs with the zones and without, read back as in `shots_cities`, and how long
/// the month's reading takes: `--ignored --nocapture --exact frame_cost`.
#[test]
#[ignore = "a measurement, not a check"]
fn frame_cost() {
    let user = user("cost");
    let europe = texel(6.0, 51.0);
    for size in [egui::vec2(1280.0, 720.0), egui::vec2(1920.0, 1080.0)] {
        let mut h = game(&user, size);
        let mut other = Default::default();
        for zoom in [1.0, 3.0, 6.0, 16.0, 40.0] {
            // One way and the other in turns, so that a busy machine weighs on both alike.
            let mut times = [Vec::new(), Vec::new()];
            for round in 0..4 {
                for with in [1, 0] {
                    for i in 0..12 {
                        let step = (round * 12 + i) as f32 * 0.6 / zoom;
                        look(&mut h, europe + egui::vec2(step, 0.0), zoom);
                        let t = std::time::Instant::now();
                        h.run_steps(1);
                        h.render().expect("render");
                        if i >= 2 {
                            times[with].push(t.elapsed().as_secs_f64() * 1e3);
                        }
                    }
                    let world = h.state_mut().shared.world.as_mut().expect("the world");
                    assert_eq!(world.live_traded.is_empty(), with == 0);
                    std::mem::swap(&mut world.live_traded, &mut other);
                }
            }
            let mut line = format!("{} x {}, zoom {zoom}", size.x, size.y);
            for (t, way) in times.iter_mut().zip(["without", "with zones"]) {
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
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = session("BEL", Date::new(year(), 2, 8), data.switches);
    let t = std::time::Instant::now();
    let traded = bf_client::map::zones::traded(s.world(), &data.catalogue);
    println!(
        "read in {:.2} ms, {} states",
        t.elapsed().as_secs_f64() * 1e3,
        traded.of_states().len()
    );
}
