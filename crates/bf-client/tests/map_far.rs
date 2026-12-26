//! From afar the pointer means the country: a click selects it whole and the tip names it. Up
//! close, the state, as always.

mod common;
#[path = "common/pick_case.rs"]
mod pick_case;

use common::layout::{app, root};
use egui::{Event, PointerButton, Pos2};
use laplace_schelling::calendar::Date;
use pick_case::*;

/// How many times `text` is painted, tips drawn straight on a layer included.
fn painted(h: &H, text: &str) -> usize {
    fn count(shape: &egui::Shape, text: &str) -> usize {
        match shape {
            egui::Shape::Text(t) => usize::from(t.galley.text() == text),
            egui::Shape::Vec(v) => v.iter().map(|s| count(s, text)).sum(),
            _ => 0,
        }
    }
    let shapes = &h.output().shapes;
    shapes.iter().map(|s| count(&s.shape, text)).sum()
}

/// The pointer on `texel` with the camera at `texels` per pixel, and a click there.
fn click_from(h: &mut H, texel: Pos2, texels: f32) {
    let rect = h.ctx.content_rect();
    let v = h.state_mut().shared.map_view.as_mut().unwrap();
    v.camera
        .as_mut()
        .unwrap()
        .look_at(texel - egui::vec2(0.0, 40.0) * texels, 1.0 / texels);
    h.run_steps(2);
    let at = view(h).1.to_screen(rect, texel);
    h.event(Event::PointerMoved(at));
    h.run_steps(2);
    button(h, at, PointerButton::Primary, true);
    button(h, at, PointerButton::Primary, false);
    h.run_steps(2);
}

#[test]
fn far_the_country_near_the_state() {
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
    let user = std::env::temp_dir().join(format!("bf-far-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut h = app(user.clone(), "en", egui::vec2(1600.0, 900.0));
    open(&mut h, &user, &session, "GBR");
    let (france, state, id, name) = {
        let s = &h.state().shared;
        let world = s.world.as_ref().unwrap();
        let c = world
            .countries
            .iter()
            .position(|c| c.tag() == "FRA")
            .unwrap();
        let state = world.countries[c].states[0];
        let def = &world.states[state].def;
        (c, state, def.id, bf_client::text::state_name(&s.i18n, def))
    };
    let texel = inside(&h, id);
    // Just past the cut and well past it, and on this side of it; the last one again from afar,
    // so that the state left open does not stay.
    for (texels, whole) in [
        (3.0, true),
        (2.3, true),
        (2.1, false),
        (0.5, false),
        (3.0, true),
    ] {
        click_from(&mut h, texel, texels);
        let g = game(&h);
        let country = h.state().shared.map_view.as_ref().unwrap().selected_owner;
        let case = format!("{texels} texels per pixel");
        assert_eq!(country, Some(france), "{case}");
        assert_eq!(g.selected_state(), (!whole).then_some(state), "{case}");
        let tips = painted(&h, &name);
        if whole {
            assert_eq!(tips, 0, "{case}: the state is named");
        } else {
            assert!(tips > 0, "{case}: the state is not named");
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}
