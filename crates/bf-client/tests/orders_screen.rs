//! The orders screen says why: Hungary in 1925, in peace, with an order of cavalry stalled and the
//! military ceiling at zero. The waiting line gives the peace's reason (no war in it) and no date;
//! the infantry, which no one Hungary trades with makes while `equip_abroad` is off, is offered
//! under "No maker:" and, picked, says why instead of an order button. Its own binary.

use bf_client::app::Transition;
use bf_client::saves;
use bf_sim::game::GameCommand;
use egui_kittest::kittest::{NodeT, Queryable};
use laplace_schelling::calendar::Date;

mod common;
use common::layout::*;

fn session() -> bf_sim::game::Session {
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let mut s = bf_sim::game::Session::new(
        data.new_world(),
        7,
        Date::new(1925, 1, 1),
        1,
        Some(data.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "HUN".into() });
    s.sim.step();
    {
        let w = s.sim.world_mut();
        let ci = w
            .countries
            .iter()
            .position(|(_, c)| c.tag == "HUN")
            .unwrap();
        w.levers
            .set(&mut w.econ.markets, ci, |l| l.military = Some(0));
        w.war.countries[ci].queue.push(bf_sim::war::ForceOrder {
            unit: "cavalry".into(),
            generation: Some(0),
            colonial: false,
            ordered: laplace_schelling::Fixed::from_int(5),
            delivered: laplace_schelling::Fixed::ZERO,
            built: Vec::new(),
            buying: Vec::new(),
            stalled: 0,
        });
    }
    while s.clock().date < Date::new(1925, 3, 2) {
        s.sim.step();
    }
    s
}

#[test]
fn the_orders_screen_says_why() {
    let session = session();
    let mut failures = Vec::new();
    for locale in ["pt-BR", "en"] {
        let en = locale == "en";
        let user = std::env::temp_dir().join(format!("bf-orders-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut save =
            saves::create(&user.join("saves"), "Encomendas", 7, Date::new(1925, 1, 1)).unwrap();
        save.meta.player = Some("HUN".into());
        save.meta.date = session.clock().date;
        std::fs::write(
            save.dir.join(saves::WORLD_FILE),
            session.save("test", "orders").unwrap(),
        )
        .unwrap();
        saves::write(&save).unwrap();
        let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        let ctx = h.ctx.clone();
        h.state_mut().apply(Transition::Game(save), &ctx);
        h.run_steps(4);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        let forces = if en { "Forces" } else { "Forças" };
        if let Some(n) = h
            .query_all(egui_kittest::kittest::by().label(forces))
            .next()
        {
            n.click();
        }
        h.run_steps(4);
        let text = |h: &egui_kittest::Harness<'_, bf_client::App>, part: &str| {
            h.query_all(egui_kittest::kittest::by().label_contains(part))
                .next()
                .is_some()
        };
        // 1. Stalled, in peace: the reason without the war, and no date.
        let stalled = if en { "Stalled for" } else { "Parada há" };
        let war = if en { "at war" } else { "em guerra" };
        let no_date = if en { "no forecast" } else { "sem previsão" };
        if !text(&h, stalled) {
            failures.push(format!("{locale}: no stalled line"));
        }
        if text(&h, war) {
            failures.push(format!("{locale}: the war in the peace's reason"));
        }
        if !text(&h, no_date) {
            failures.push(format!("{locale}: a date promised with no room"));
        }
        // 2. The infantry offered with its reason, and no order button once picked.
        let mark = if en { "No maker:" } else { "Sem fabricante:" };
        let unit = if en { "Infantry" } else { "Infantaria" };
        // The button of the type: its name is also a cell of the forces' table.
        let button = |h: &egui_kittest::Harness<'_, bf_client::App>, press: bool| {
            let mut all = h.query_all(egui_kittest::kittest::by().label(unit));
            let found = all.find(|n| n.accesskit_node().role() == egui::accesskit::Role::Button);
            if let Some(n) = &found {
                if press { n.click() } else { n.scroll_to_me() }
            }
            found.is_some()
        };
        match text(&h, mark) && button(&h, false) {
            false => failures.push(format!("{locale}: the infantry is not offered")),
            true => {
                h.run_steps(4);
                button(&h, true);
                h.run_steps(4);
                let why = if en {
                    "No maker: the"
                } else {
                    "Sem fabricante: o"
                };
                if !text(&h, why) {
                    failures.push(format!("{locale}: no reason once picked"));
                }
                let order = if en { "Order" } else { "Encomendar" };
                if h.query_all(egui_kittest::kittest::by().label(order))
                    .next()
                    .is_some()
                {
                    failures.push(format!("{locale}: an order button for no maker"));
                }
            }
        }
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
