//! Choosing on the map in the tests: the campaign, the choice, and clicks on a state or a zone
//! wherever the camera has to go for them.
#![allow(dead_code)]

use std::path::Path;
use std::time::{Duration, Instant};

use bf_client::app::Transition;
use bf_client::map::Camera;
use bf_client::map::lens::Lens;
use bf_client::screens::Screen;
use bf_client::screens::game::State;
use bf_client::screens::map_pick::{Pick, Request};
use bf_client::{App, saves};
use egui::{Event, Modifiers, PointerButton, Pos2};
use egui_kittest::Harness;
use egui_kittest::kittest::{Queryable, by};
use laplace_schelling::calendar::Date;

pub type H = Harness<'static, App>;

/// Steps until `ok`: the answers of the simulation's thread come when the machine lets them.
/// The limit only ends a test whose answer never comes.
pub fn until(h: &mut H, ok: impl Fn(&H) -> bool) -> bool {
    let started = Instant::now();
    while !ok(h) {
        if started.elapsed().as_secs() >= 120 {
            return false;
        }
        std::thread::sleep(Duration::from_millis(25));
        h.run_steps(1);
    }
    true
}

/// Opens `session` as a campaign of `tag` and waits for the map; the clock stands still.
pub fn open(h: &mut H, user: &Path, session: &bf_sim::game::Session, tag: &str) {
    let mut save = saves::create(&user.join("saves"), "Pick", 7, Date::new(1925, 1, 1)).unwrap();
    save.meta.player = Some(tag.into());
    std::fs::write(
        save.dir.join(saves::WORLD_FILE),
        session.save("test", "pick").unwrap(),
    )
    .unwrap();
    saves::write(&save).unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().apply(Transition::Game(save), &ctx);
    assert!(
        until(h, |h| {
            let s = &h.state().shared;
            s.world.is_some()
                && s.map.is_some()
                && s.map_view.as_ref().is_some_and(|v| v.camera.is_some())
        }),
        "the campaign did not open"
    );
    // The first campaign lights the key tips.
    h.state_mut().shared.keys.set_hint_mode(false);
    h.run_steps(4);
}

pub fn game(h: &H) -> &State {
    match &h.state().screen {
        Screen::Game(g) => g,
        _ => panic!("not in a campaign"),
    }
}

pub fn game_mut(h: &mut H) -> &mut State {
    match &mut h.state_mut().screen {
        Screen::Game(g) => g,
        _ => panic!("not in a campaign"),
    }
}

/// Starts a choice as the button of an open window does.
pub fn start(h: &mut H, r: Request) {
    let app = h.state_mut();
    match (&mut app.screen, &app.shared.world) {
        (Screen::Game(g), Some(world)) => g.start_pick(r, world),
        _ => panic!("not in a campaign"),
    }
    h.run_steps(3);
}

pub fn pick(h: &H) -> &Pick {
    game(h).map_pick().expect("a choice on the map")
}

/// The map's lens and camera.
pub fn view(h: &H) -> (Lens, Camera) {
    let v = h.state().shared.map_view.as_ref().unwrap();
    (v.lens, v.camera.unwrap())
}

/// Clicks what carries `part`, once it shows.
pub fn press(h: &mut H, part: &str) {
    let found = until(h, |h| {
        h.query_all(by().label_contains(part)).next().is_some()
    });
    assert!(found, "no \"{part}\"");
    h.query_all(by().label_contains(part))
        .next()
        .unwrap()
        .click();
    h.run_steps(4);
}

pub fn has(h: &H, part: &str) -> bool {
    h.query_all(by().label_contains(part)).next().is_some()
}

pub fn button(h: &mut H, pos: Pos2, button: PointerButton, pressed: bool) {
    h.event(Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: Modifiers::NONE,
    });
    h.run_steps(1);
}

/// Where the tests click: the camera goes there, off the panels and the bar.
fn clear_spot(h: &H) -> Pos2 {
    let r = h.ctx.content_rect();
    egui::pos2(r.center().x, r.top() + r.height() * 0.62)
}

/// Brings `texel` under the clear spot of the screen, and gives the spot.
pub fn bring(h: &mut H, texel: Pos2) -> Pos2 {
    let spot = clear_spot(h);
    let rect = h.ctx.content_rect();
    let v = h.state_mut().shared.map_view.as_mut().unwrap();
    let zoom = 4.0;
    v.camera
        .as_mut()
        .unwrap()
        .look_at(texel - (spot - rect.center()) / zoom, zoom);
    h.run_steps(2);
    // The camera stays on the map: near its edge the texel is elsewhere on the screen.
    view(h).1.to_screen(rect, texel)
}

pub fn click_texel(h: &mut H, texel: Pos2, with: PointerButton) {
    let at = bring(h, texel);
    h.event(Event::PointerMoved(at));
    h.run_steps(1);
    button(h, at, with, true);
    button(h, at, with, false);
    h.run_steps(2);
}

/// A texel inside the state of this map id.
pub fn inside(h: &H, id: u16) -> Pos2 {
    let shared = &h.state().shared;
    let (map, world) = (shared.map.as_ref().unwrap(), shared.world.as_ref().unwrap());
    let of = |p: Pos2| {
        let province = usize::from(map.id_at(p)).checked_sub(1)?;
        world.provinces[province].state
    };
    let want = Some(usize::from(id) - 1);
    let b = map
        .states_bounds(&std::collections::BTreeSet::from([id]))
        .expect("a state on the map");
    let n = 48;
    (0..n * n)
        .map(|i| {
            let (x, y) = ((i % n) as f32 + 0.5, (i / n) as f32 + 0.5);
            b.min + b.size() * egui::vec2(x, y) / n as f32
        })
        .filter(|p| of(*p) == want)
        .min_by(|a, c| {
            a.distance_sq(b.center())
                .total_cmp(&c.distance_sq(b.center()))
        })
        .expect("a texel in the state")
}

/// A texel inside this sea zone, near its middle.
pub fn inside_zone(h: &H, zone: u16) -> Pos2 {
    let shared = &h.state().shared;
    let layer = shared
        .sea
        .as_ref()
        .expect("the zones are read")
        .as_ref()
        .unwrap();
    let c = layer.graph.file.zones[usize::from(zone) - 1].center;
    let texel = egui::pos2(c.0, c.1);
    assert_eq!(u16::from(layer.zone_at(texel)), zone);
    texel
}

pub fn click_state(h: &mut H, id: u16) {
    let texel = inside(h, id);
    click_texel(h, texel, PointerButton::Primary);
}
