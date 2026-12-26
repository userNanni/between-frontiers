//! Prints of the trade by sea on the sea lens, over the `rd1` profile, and what a frame costs with
//! it. `cargo test -p bf-client --release --test shots_sea_routes -- --ignored`; images in
//! `target/screenshots/sea-routes/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use std::time::{Duration, Instant};

use bf_client::map::lens::Lens;
use bf_client::map::trade_routes::TradeRoutes;
use bf_sim::game::{GameCommand, Session};
use laplace_schelling::calendar::Date;
use shots::*;

const THEME: &str = "sea-routes";
const TAG: &str = "BRA";

type App<'a> = egui_kittest::Harness<'a, bf_client::App>;

/// The places of the criterion: a name, the middle of the view and the zoom at 1280.
const PLACES: [(&str, (f64, f64), f32); 6] = [
    ("channel", (1.5, 52.5), 4.0),
    ("suez", (33.0, 29.0), 2.0),
    ("caribbean", (-76.0, 18.0), 2.0),
    ("malacca", (104.0, 4.0), 2.5),
    // The two sides of the edge of the map.
    ("pacific-west", (172.0, 35.0), 0.8),
    ("pacific-east", (-168.0, 35.0), 0.8),
];

fn switches(env: &rules_env::RulesEnv) -> bf_sim::game::Switches {
    let data = root().join("data");
    env.set(&bf_sim::data::GameData::profile(&data, "rd1").expect("rd1"));
    bf_sim::data::GameData::switches_in(&data).expect("switches")
}

fn user(name: &str) -> std::path::PathBuf {
    let user = std::env::temp_dir().join(format!("bf-sea-routes-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    user
}

fn routes<'a>(h: &'a App<'_>) -> &'a TradeRoutes {
    h.state().shared.trade_routes.as_ref().expect("the routes")
}

/// Runs frames until every line asked for is in; says how long it took.
fn settle(h: &mut App<'_>) -> Duration {
    let start = Instant::now();
    h.run_steps(2);
    while routes(h).waiting() {
        assert!(start.elapsed() < Duration::from_secs(300), "no routes");
        std::thread::sleep(Duration::from_millis(20));
        h.run_steps(1);
    }
    let took = start.elapsed();
    h.run_steps(4);
    took
}

/// The campaign on the sea lens, with its lines.
fn game(user: &std::path::Path, s: &Session, locale: &str, size: egui::Vec2) -> App<'static> {
    let year = s.clock().date.year;
    let save = write_campaign(user, s, &format!("Rotas {year}"), TAG);
    let mut h = harness(user.to_owned(), locale, size);
    open(&mut h, save);
    let shared = &mut h.state_mut().shared;
    if let (Some(view), Some(world)) = (&mut shared.map_view, &shared.world) {
        bf_client::screens::lens_panel::choose(view, world, Lens::Sea, year);
    }
    let took = settle(&mut h);
    println!("{year}, {} x {}: lines in {took:?}", size.x, size.y);
    h
}

fn look(h: &mut App<'_>, (lon, lat): (f64, f64), zoom: f32) {
    let shared = &mut h.state_mut().shared;
    let world = shared.world.as_ref().expect("the world");
    let (x, y) = bf_client::world::project(&world.map.meta, lon, lat).expect("on the map");
    let view = shared.map_view.as_mut().expect("the map");
    let camera = view.camera.as_mut().expect("a camera");
    camera.look_at(egui::pos2(x, y), zoom);
    h.run_steps(4);
}

/// The whole world in view again.
fn away(h: &mut App<'_>) {
    h.state_mut()
        .shared
        .map_view
        .as_mut()
        .expect("the map")
        .camera = None;
    h.run_steps(4);
}

/// Puts the pointer on a line: down the view, off its middle, until it meets one.
fn point(h: &mut App<'_>, size: egui::Vec2) {
    let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
    let shared = &h.state().shared;
    let camera = shared.map_view.as_ref().expect("the map").camera;
    let camera = camera.expect("a camera");
    let sea = shared.sea.as_ref().and_then(|s| s.as_ref().ok());
    let width = sea.expect("the seas").width as f32;
    let on = (230..640)
        .map(|y| egui::pos2(size.x * 0.6, y as f32))
        .find(|p| {
            let at = camera.to_texel(rect, *p);
            !routes(h).under(at, &camera, rect, width).is_empty()
        });
    h.hover_at(on.expect("a line in view"));
    h.run_steps(8);
}

/// The pairs with a line, the share of each step, and the quartiles of the stretches by length.
fn figures(h: &App<'_>) {
    let world = h.state().shared.world.as_ref().expect("the world");
    let routes = routes(h);
    for p in routes.pairs() {
        let [a, b] = p.countries.map(|c| world.countries[c].tag().to_owned());
        println!("pair {a}-{b} {:.4e}", p.value);
    }
    let mut stretches = routes.stretches();
    stretches.sort_by(|a, b| a.1.total_cmp(&b.1));
    let all: f32 = stretches.iter().map(|s| s.0).sum();
    for part in [0.1, 0.25, 0.5, 0.75, 0.9, 1.0] {
        let mut sum = 0.0;
        let at = stretches.iter().find(|s| {
            sum += s.0;
            sum >= all * part * 0.9999
        });
        println!(
            "stretches: {part} of the length up to {:.4e}",
            at.map_or(0.0, |s| s.1)
        );
    }
}

/// The world and the places of the criterion in 1925, and the world again thirty years on.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn sea_routes() {
    let env = rules_env::rules_env();
    let mut s = session(TAG, Date::new(1926, 2, 1), switches(&env));
    let user = user("prints");
    for (until, places) in [(1926, &PLACES[..]), (1955, &[])] {
        while s.clock().date < Date::new(until, 2, 1) {
            s.sim.step();
        }
        for (locale, size) in [
            ("pt-BR", egui::vec2(1280.0, 720.0)),
            ("en", egui::vec2(1920.0, 1080.0)),
        ] {
            let home = user.join(format!("{until}-{}", size.x));
            let mut h = game(&home, &s, locale, size);
            if size.x < 1300.0 {
                figures(&h);
            }
            let date = s.clock().date;
            let tag = format!("{:04}-{:02}-{}", date.year, date.month, size.x);
            shot(&mut h, THEME, &format!("world-{tag}"));
            for (name, at, zoom) in places {
                look(&mut h, *at, zoom * size.x / 1280.0);
                shot(&mut h, THEME, &format!("{name}-{tag}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// The tip of the largest line of the North Atlantic, and the same view with the trade of that
/// pair under embargo: its line is gone in the first reading.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn a_closed_pair_loses_its_line() {
    let env = rules_env::rules_env();
    let mut s = session(TAG, Date::new(1926, 2, 1), switches(&env));
    let user = user("closed");
    let size = egui::vec2(1280.0, 720.0);
    let mut first = None;
    for (n, name) in ["open", "closed"].into_iter().enumerate() {
        let mut h = game(&user.join(name), &s, "pt-BR", size);
        let world = h.state().shared.world.as_ref().expect("the world");
        let tags: Vec<[String; 2]> = routes(&h)
            .pairs()
            .iter()
            .map(|p| p.countries.map(|c| world.countries[c].tag().to_owned()))
            .collect();
        let pair = first.get_or_insert_with(|| tags[0].clone()).clone();
        assert_eq!(tags.contains(&pair), n == 0, "{pair:?} in {tags:?}");
        if n == 0 {
            // Poland trades by the Baltic alone: the zones that cut its trade are lit.
            look(&mut h, (16.4, 54.6), 3.0);
            point(&mut h, size);
            shot(&mut h, THEME, "baltic-cut-1926-02-1280");
            look(&mut h, (-35.0, 42.0), 1.2);
            point(&mut h, size);
            let [tag, target] = pair;
            s.submit(GameCommand::Embargo {
                tag,
                target,
                on: true,
            });
            for _ in 0..7 {
                s.sim.step();
            }
        } else {
            look(&mut h, (-35.0, 42.0), 1.2);
        }
        shot(&mut h, THEME, &format!("atlantic-{name}-1926-02-1280"));
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// What a frame costs with the lines and without them: `--ignored --nocapture --exact route_cost`.
#[test]
#[ignore = "a measurement, not a check"]
fn route_cost() {
    let env = rules_env::rules_env();
    let s = session(TAG, Date::new(1926, 2, 1), switches(&env));
    let user = user("cost");
    for size in [egui::vec2(1280.0, 720.0), egui::vec2(1920.0, 1080.0)] {
        let mut h = game(&user.join(format!("{}", size.x)), &s, "pt-BR", size);
        away(&mut h);
        let world = ("world", (0.0, 20.0), 0.0);
        for (name, at, zoom) in std::iter::once(&world).chain(&PLACES) {
            // One way and the other in turns, each first in every other round.
            let mut times = [Vec::new(), Vec::new()];
            for round in 0..5 {
                for with in [round % 2, 1 - round % 2] {
                    let shared = &mut h.state_mut().shared;
                    shared.trade_routes.as_mut().expect("the routes").hidden = with == 0;
                    for i in 0..14 {
                        if *zoom > 0.0 {
                            let zoom = zoom * size.x / 1280.0;
                            look(&mut h, (at.0 + f64::from(i) * 0.05, at.1), zoom);
                        }
                        let t = Instant::now();
                        h.run_steps(1);
                        h.render().expect("render");
                        if round > 0 && i >= 2 {
                            times[with].push(t.elapsed().as_secs_f64() * 1e3);
                        }
                    }
                }
            }
            let mut line = format!("{name}, {} x {}", size.x, size.y);
            for (t, way) in times.iter_mut().zip(["without", "with"]) {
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
