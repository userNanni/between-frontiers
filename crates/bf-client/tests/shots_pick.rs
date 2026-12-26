//! Prints of choosing on the map and of the right-click menu: a demand's states far and near, the
//! zones of a task force with one lit, and the menu on an enemy state and on a subject's. Britain
//! at war with Italy, in Portuguese at 1280 × 720 and 1920 × 1080 and in English at 1280 × 720.
//! `cargo test -p bf-client --release --test shots_pick -- --ignored`; images in
//! `target/screenshots/pick/`.

#[path = "common/pick_case.rs"]
mod pick_case;
#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/sea_case.rs"]
mod sea_case;
#[path = "common/shots.rs"]
mod shots;

use bf_client::screens::map_pick::{Purpose, Request};
use bf_client::screens::{fleet, journal, war};
use egui::{Event, Key, PointerButton};
use pick_case::{H, click_state, click_texel, game, game_mut, inside, inside_zone, start, until};
use shots::{harness, root, shot};

const THEME: &str = "pick";

fn settle(h: &mut H) {
    for _ in 0..20 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

fn first_state(h: &H, tag: &str) -> u16 {
    h.state().shared.world.as_ref().unwrap().states_of(tag)[0]
        .def
        .id
}

fn zoom(h: &mut H, texel: egui::Pos2, zoom: f32) {
    let v = h.state_mut().shared.map_view.as_mut().unwrap();
    v.camera.as_mut().unwrap().look_at(texel, zoom);
    h.run_steps(2);
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn choosing_and_the_menu() {
    let env = rules_env::rules_env();
    env.set(&format!("{},negotiation", sea_case::RULES));
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let session = sea_case::at_sea(&data);
    let user = std::env::temp_dir().join(format!("bf-shots-pick-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    for (locale, size, name) in [
        ("pt-BR", egui::vec2(1280.0, 720.0), "pt-1280"),
        ("pt-BR", egui::vec2(1920.0, 1080.0), "pt-1920"),
        ("en", egui::vec2(1280.0, 720.0), "en-1280"),
    ] {
        let home = user.join(name);
        let mut h = harness(home.clone(), locale, size);
        pick_case::open(&mut h, &home, &session, "GBR");
        assert!(until(&mut h, |h| {
            let s = game(h).snapshot();
            s.fleet.is_some() && s.tariffs.is_some() && s.treaty_table.is_some()
        }));

        // The states of a demand, one chosen: far, then near.
        let france = first_state(&h, "FRA");
        game_mut(&mut h).journal_window_mut().picked = Some(journal::CRISIS_DEMAND.into());
        h.run_steps(4);
        start(&mut h, Request::new(Purpose::DemandStates("FRA".into())));
        click_state(&mut h, france);
        let texel = inside(&h, france);
        for (n, z, what) in [(490, 0.6, "far"), (491, 6.0, "near")] {
            zoom(&mut h, texel, z);
            h.event(Event::PointerGone);
            settle(&mut h);
            shot(&mut h, THEME, &format!("{n}-{what}-{name}"));
        }
        h.key_press(Key::Escape);
        h.run_steps(4);
        h.key_press(Key::Escape);
        h.run_steps(4);

        // The zones a task force may be sent to, with the one under the pointer lit.
        let v = game(&h).snapshot().fleet.unwrap();
        let w = game_mut(&mut h).war_window_mut();
        w.tab = war::Tab::Fleet;
        w.fleet.draft = Some(fleet::Draft {
            kind: fleet::Kind::Control,
            ..fleet::Draft::new(&v)
        });
        h.run_steps(4);
        start(&mut h, Request::new(Purpose::Zone));
        let texel = inside_zone(&h, v.zones[0]);
        zoom(&mut h, texel, 0.8);
        let rect = h.ctx.content_rect();
        let at = pick_case::view(&h).1.to_screen(rect, texel);
        h.event(Event::PointerMoved(at));
        settle(&mut h);
        shot(&mut h, THEME, &format!("492-zone-{name}"));
        // The whole table: its papers lie over the light.
        zoom(&mut h, egui::pos2(4096.0, 2051.0), 0.0);
        settle(&mut h);
        shot(&mut h, THEME, &format!("495-zone-table-{name}"));
        h.key_press(Key::Escape);
        h.run_steps(4);
        h.key_press(Key::Escape);
        h.run_steps(4);

        // The menu: an enemy's state, with greyed lines, and a subject's, with the warning.
        for (n, tag, what) in [(493, "ITA", "enemy"), (494, "IRL", "subject")] {
            let state = first_state(&h, tag);
            let texel = inside(&h, state);
            click_texel(&mut h, texel, PointerButton::Secondary);
            settle(&mut h);
            shot(&mut h, THEME, &format!("{n}-menu-{what}-{name}"));
            h.key_press(Key::Escape);
            h.run_steps(4);
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}
