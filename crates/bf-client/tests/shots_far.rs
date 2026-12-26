//! Prints of the pointer on France: from afar the country is selected and named, up close the
//! state. In Portuguese at 1280 × 720 and 1920 × 1080.
//! `cargo test -p bf-client --release --test shots_far -- --ignored`; images in
//! `target/screenshots/far/`.

#[path = "common/pick_case.rs"]
mod pick_case;
#[path = "common/shots.rs"]
mod shots;

use egui::{Event, PointerButton};
use laplace_schelling::calendar::Date;
use pick_case::{button, inside, view};
use shots::{harness, root, shot};

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn the_pointer_far_and_near() {
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let mut session = bf_sim::game::Session::new(
        data.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(data.rules()),
    );
    session.submit(bf_sim::game::GameCommand::ChoosePlayer { tag: "GBR".into() });
    session.sim.run_until(Date::new(1925, 1, 3));
    let user = std::env::temp_dir().join(format!("bf-shots-far-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    for (size, name) in [
        (egui::vec2(1280.0, 720.0), "1280"),
        (egui::vec2(1920.0, 1080.0), "1920"),
    ] {
        let home = user.join(name);
        let mut h = harness(home.clone(), "pt-BR", size);
        pick_case::open(&mut h, &home, &session, "GBR");
        let state = {
            let world = h.state().shared.world.as_ref().unwrap();
            world.states_of("FRA")[0].def.id
        };
        let texel = inside(&h, state);
        for (n, what, texels) in [(546, "far", 2.5), (547, "near", 1.0)] {
            let rect = h.ctx.content_rect();
            let v = h.state_mut().shared.map_view.as_mut().unwrap();
            v.camera.as_mut().unwrap().look_at(texel, 1.0 / texels);
            h.run_steps(2);
            let at = view(&h).1.to_screen(rect, texel);
            h.event(Event::PointerMoved(at));
            h.run_steps(2);
            button(&mut h, at, PointerButton::Primary, true);
            button(&mut h, at, PointerButton::Primary, false);
            for _ in 0..20 {
                std::thread::sleep(std::time::Duration::from_millis(25));
                h.run_steps(1);
            }
            shot(&mut h, "far", &format!("{n}-{what}-{name}"));
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}
