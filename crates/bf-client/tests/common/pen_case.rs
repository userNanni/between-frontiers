//! A campaign on the map, and the pointer over it, for the tests of the drawing mode.
#![allow(dead_code)]

use bf_client::app::Transition;
use bf_client::screens::Screen;
use bf_client::{App, saves};
use egui::{Event, Modifiers, PointerButton, Pos2};
use egui_kittest::Harness;

pub fn steps(h: &mut Harness<'_, App>) {
    for _ in 0..8 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.run_steps(1);
    }
    crate::common::layout::settle(h);
}

/// Opens a new campaign of Sweden and waits for the map.
pub fn campaign(h: &mut Harness<'_, App>, user: &std::path::Path) {
    let mut save = saves::create(
        &user.join("saves"),
        "Pen",
        7,
        laplace_schelling::calendar::Date::new(1925, 1, 1),
    )
    .unwrap();
    save.meta.player = Some("SWE".into());
    saves::write(&save).unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().apply(Transition::Game(save), &ctx);
    let started = std::time::Instant::now();
    while (h.state().shared.world.is_none() || h.state().shared.map.is_none())
        && started.elapsed().as_secs() < 30
    {
        steps(h);
    }
    steps(h);
    // The first campaign lights the key tips.
    h.state_mut().shared.keys.set_hint_mode(false);
    steps(h);
}

pub fn game<'a>(h: &'a Harness<'_, App>) -> &'a bf_client::screens::game::State {
    match &h.state().screen {
        Screen::Game(g) => g,
        _ => panic!("not in a campaign"),
    }
}

pub fn pen<'a>(h: &'a mut Harness<'_, App>) -> &'a mut bf_client::pen::Pen {
    match &mut h.state_mut().screen {
        Screen::Game(g) => g.pen_mut(),
        _ => panic!("not in a campaign"),
    }
}

pub fn button(h: &mut Harness<'_, App>, pos: Pos2, button: PointerButton, pressed: bool) {
    h.event(Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: Modifiers::NONE,
    });
    h.run_steps(1);
}

/// Presses at the first point, goes through the others and lets go.
pub fn drag_with(h: &mut Harness<'_, App>, points: &[Pos2], with: PointerButton) {
    h.event(Event::PointerMoved(points[0]));
    h.run_steps(1);
    button(h, points[0], with, true);
    for p in &points[1..] {
        h.event(Event::PointerMoved(*p));
        h.run_steps(1);
    }
    button(h, *points.last().unwrap(), with, false);
    h.run_steps(2);
}

pub fn drag(h: &mut Harness<'_, App>, points: &[Pos2]) {
    drag_with(h, points, PointerButton::Primary);
}
