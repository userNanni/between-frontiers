//! Drawing over the map: P turns it on, the tools answer to their own letters only while it is
//! on, drawing picks no country, the map still moves, and Escape leaves with the drawings kept.

mod common;
#[path = "common/pen_case.rs"]
mod pen_case;

use bf_client::map::lens::Lens;
use bf_client::pen::{Shape, Tool};
use bf_client::screens::Screen;
use bf_client::screens::lens_panel::choose;
use common::layout::{SIZES, app};
use egui::{Key, Modifiers, PointerButton, pos2};
use egui_kittest::kittest::Queryable;
use pen_case::*;

#[test]
fn the_map_is_drawn_on_and_still_moves() {
    let user = std::env::temp_dir().join(format!("bf-pen-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut h = app(user.clone(), "en", egui::vec2(1600.0, 900.0));
    h.ctx.options_mut(|o| o.warn_on_id_clash = true);
    h.run_steps(4);
    campaign(&mut h, &user);
    let camera = |h: &egui_kittest::Harness<'_, bf_client::App>| {
        h.state().shared.map_view.as_ref().unwrap().camera.unwrap()
    };
    let selected = |h: &egui_kittest::Harness<'_, bf_client::App>| {
        h.state().shared.map_view.as_ref().unwrap().selected_owner
    };

    h.key_press(Key::P);
    steps(&mut h);
    assert!(pen(&mut h).on, "P turns the drawing on");
    let before = (camera(&h), selected(&h));

    // A stroke: one drawing, the map where it was, nothing picked.
    let line = [
        pos2(700.0, 400.0),
        pos2(740.0, 420.0),
        pos2(790.0, 400.0),
        pos2(850.0, 440.0),
    ];
    drag(&mut h, &line);
    assert_eq!(pen(&mut h).items().len(), 1);
    drag(&mut h, &[pos2(700.0, 500.0)]);
    assert_eq!(pen(&mut h).items().len(), 2, "a click leaves a dot");
    assert_eq!((camera(&h), selected(&h)), before);

    // A slow frame: the way to the press, the press, the stroke and the release all at once.
    let press = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    // Straight into the input: `h.event` runs a frame for each.
    h.input_mut().events.extend([
        egui::Event::PointerMoved(pos2(500.0, 600.0)),
        egui::Event::PointerMoved(pos2(700.0, 550.0)),
        press(pos2(700.0, 550.0), true),
        egui::Event::PointerMoved(pos2(800.0, 560.0)),
        egui::Event::PointerMoved(pos2(900.0, 550.0)),
        press(pos2(900.0, 550.0), false),
    ]);
    steps(&mut h);
    assert_eq!(pen(&mut h).items().len(), 3, "the stroke of a slow frame");
    let Shape::Stroke { points, .. } = &pen(&mut h).items()[2].shape.clone() else {
        panic!("not a stroke");
    };
    let zoom = camera(&h).zoom;
    let wide = (points.last().unwrap().x - points[0].x) * zoom;
    assert!((wide - 200.0).abs() < 1.0, "{wide}");
    h.key_press_modifiers(Modifiers::CTRL, Key::Z);
    steps(&mut h);
    assert_eq!(pen(&mut h).items().len(), 2);

    // A is the arrow, not the pan to the left; T the text, not the forces.
    h.key_press(Key::A);
    steps(&mut h);
    assert_eq!(pen(&mut h).tool, Tool::Arrow);
    assert_eq!(camera(&h), before.0);
    drag(&mut h, &[pos2(700.0, 300.0), pos2(900.0, 320.0)]);
    h.key_press(Key::T);
    steps(&mut h);
    assert!(game(&h).open_windows().is_empty());
    drag(&mut h, &[pos2(800.0, 600.0)]);
    steps(&mut h);
    assert!(pen(&mut h).writing.is_some(), "the click opens a text");
    // Letters go to the text, not to the tools.
    h.event(egui::Event::Text("Plan K".into()));
    h.key_press(Key::K);
    steps(&mut h);
    assert_eq!(pen(&mut h).tool, Tool::Text);
    h.key_press(Key::Enter);
    steps(&mut h);
    let last = pen(&mut h).items().last().unwrap().clone();
    assert!(
        matches!(&last.shape, Shape::Text { text, wide, .. } if text == "Plan K" && *wide > 1.0),
        "{last:?}"
    );
    assert_eq!(pen(&mut h).items().len(), 4);
    h.key_press_modifiers(Modifiers::CTRL, Key::Z);
    steps(&mut h);
    assert_eq!(pen(&mut h).items().len(), 3);

    // Escape ends a text and stays in the mode.
    drag(&mut h, &[pos2(800.0, 600.0)]);
    steps(&mut h);
    h.key_press(Key::Escape);
    steps(&mut h);
    assert!(pen(&mut h).writing.is_none() && pen(&mut h).on);

    // The right button moves the map under any tool, and the drawings go with it.
    drag_with(
        &mut h,
        &[pos2(800.0, 500.0), pos2(780.0, 500.0), pos2(700.0, 500.0)],
        PointerButton::Secondary,
    );
    assert_ne!(camera(&h).center, before.0.center);
    assert_eq!(pen(&mut h).items().len(), 3);

    // A window over the map: the mode waits, its letters too, and Escape closes the window.
    h.key_press(Key::G);
    steps(&mut h);
    assert_eq!(game(&h).open_windows(), vec!["government"]);
    assert!(h.query_by_label_contains("Highlighter").is_none());
    h.key_press(Key::Escape);
    steps(&mut h);
    assert!(game(&h).open_windows().is_empty() && pen(&mut h).on);

    // Escape leaves; the drawings stay and the keys are the usual ones again.
    h.key_press(Key::Escape);
    steps(&mut h);
    assert!(!pen(&mut h).on);
    assert_eq!(pen(&mut h).items().len(), 3);
    h.key_press(Key::T);
    steps(&mut h);
    assert_eq!(game(&h).open_windows(), vec!["government"]);
    let _ = std::fs::remove_dir_all(&user);
}

/// The toolbar fits every screen, clear of the picker beside it and of the date.
#[test]
fn the_toolbar_fits_every_screen() {
    let user = std::env::temp_dir().join(format!("bf-pen-sizes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut h = app(user.clone(), "pt-BR", egui::vec2(1280.0, 720.0));
    h.run_steps(4);
    campaign(&mut h, &user);
    h.key_press(Key::P);
    steps(&mut h);
    for (w, hh) in SIZES {
        h.set_size(egui::vec2(w, hh));
        steps(&mut h);
        let screen = h.ctx.content_rect();
        let bar = h.get_by_label("pen-bar").rect();
        assert!(screen.contains_rect(bar), "{w}x{hh}: {bar:?}");
        let time = h.get_by_label("time").rect();
        assert!(!bar.intersects(time), "{w}x{hh}");
        let button = h.get_by_label_contains("Desenhar por cima do mapa").rect();
        assert!(!bar.intersects(button), "{w}x{hh}: {bar:?} {button:?}");
        for tool in ["Marca-texto", "Borracha", "Desfazer", "Sair do desenho"] {
            let r = h.get_by_label_contains(tool).rect();
            assert!(bar.contains_rect(r), "{w}x{hh}: {tool} {r:?} {bar:?}");
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// The panel of a sea route keeps clear of the toolbar and of the HUD, with the map mode picker
/// open or folded.
#[test]
fn the_route_panel_keeps_clear() {
    // Bombay to London, through Suez and Gibraltar.
    const ENDS: (u16, u16) = (358, 276);
    let user = std::env::temp_dir().join(format!("bf-pen-route-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut h = app(user.clone(), "pt-BR", egui::vec2(1280.0, 720.0));
    h.run_steps(4);
    campaign(&mut h, &user);
    let shared = &mut h.state_mut().shared;
    let world = shared.world.as_ref().unwrap();
    choose(shared.map_view.as_mut().unwrap(), world, Lens::Sea, 1925);
    let Screen::Game(g) = &mut h.state_mut().screen else {
        panic!("not in a campaign");
    };
    (g.sea_view_mut().from, g.sea_view_mut().to) = (Some(ENDS.0), Some(ENDS.1));
    let mut failures = Vec::new();
    for (w, hh) in SIZES {
        h.set_size(egui::vec2(w, hh));
        for (modes, drawing) in [(false, false), (false, true), (true, false), (true, true)] {
            h.state_mut().shared.hud.layout.map_modes_open = modes;
            pen(&mut h).on = drawing;
            steps(&mut h);
            let case = format!("{w}x{hh}, modes {modes}, pen {drawing}");
            let route = h.get_by_label("sea-route").rect();
            if !h.ctx.content_rect().contains_rect(route) {
                failures.push(format!("{case}: {route:?} off the screen"));
            }
            let last = h.get_by_label_contains("Só prévia").rect();
            if !route.contains_rect(last) {
                failures.push(format!("{case}: {last:?} out of {route:?}"));
            }
            // The two smallest screens have no room for all of them.
            if w < 1100.0 && modes && drawing {
                continue;
            }
            // The drawing button is the corner of the map mode picker.
            let mut others = vec!["time", "country-figures", "Desenhar por cima do mapa"];
            if drawing {
                others.push("pen-bar");
            }
            for other in others {
                let r = h.get_by_label_contains(other).rect();
                if route.intersects(r) {
                    failures.push(format!("{case}: {route:?} over {other} {r:?}"));
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&user);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
