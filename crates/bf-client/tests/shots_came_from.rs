//! Print of the men in uniform by the trade they left (`call_up_from_all`) in the forces tab:
//! France some months after a mobilization, with a reserve of two million put in for the print, and
//! forty thousand colonial troops on order.
//! `cargo test -p bf-client --release --test shots_came_from -- --ignored`; images in
//! `target/screenshots/forces/`.

#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

const THEME: &str = "forces";
const RULES: &str = "war,forces,call_up_from_all";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn soldiers_by_the_trade_they_left() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", RULES) };
    let switches = bf_sim::game::Switches::parse(RULES).expect("switches");
    let user = std::env::temp_dir().join(format!("bf-shots-came-from-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut data = bf_sim::data::GameData::load(&root()).expect("game data");
    data.switches = switches;
    let rules = data.rules();
    let tag = "FRA".to_string();
    let mut world = data.new_world();
    let fra = world.countries.iter().position(|(_, c)| c.tag == tag);
    world.war.countries[fra.expect("France")].reserve = 2_000_000;
    let mut s =
        bf_sim::game::Session::new(world, 1925, Date::new(1925, 1, 1), 2, Some(rules.clone()));
    s.submit(bf_sim::game::GameCommand::ChoosePlayer { tag: tag.clone() });
    s.submit(bf_sim::game::GameCommand::Mobilize {
        tag: tag.clone(),
        on: true,
    });
    // The mobilization calls nobody in the colonies: only troops ordered there record a trade.
    s.submit(bf_sim::game::GameCommand::OrderForces {
        tag: tag.clone(),
        unit: "garrison".into(),
        elements: 40,
        colonial: true,
    });
    while s.clock().date < Date::new(1925, 8, 3) {
        s.sim.step();
    }
    let view =
        bf_client::state_view::read(s.world(), &rules.catalogue, s.clock().date, &rules.switches)
            .expect("states");
    let fra = u16::try_from(fra.expect("France")).expect("an index");
    let men = |f: &bf_client::state_view::StateFigures| {
        let trades = f.uniform.as_ref().map(|u| &u.trades);
        trades.map_or(0, |t| t.iter().map(|x| x.1).sum::<i64>())
    };
    let (state, _) = view
        .states
        .iter()
        .enumerate()
        .filter(|(_, f)| f.known && !f.colony && f.market == fra)
        .max_by_key(|(_, f)| men(f))
        .expect("a French state");
    assert!(
        men(&view.states[state]) > 0,
        "no man of France's states has a trade"
    );
    for (locale, size, name, row) in [
        ("pt-BR", egui::vec2(1600.0, 900.0), "pt", "Gerentes"),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "No recorded trade",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Oficios", &tag);
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::G);
        h.run_steps(4);
        h.key_press(egui::Key::T);
        settle(&mut h);
        h.query_all(egui_kittest::kittest::by().label_contains(row))
            .next()
            .expect("a trade of the section")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("266-came-from-{name}"));
        let title = if name == "pt" {
            "DAS COLÔNIAS, "
        } else {
            "OF THE COLONIES "
        };
        h.query_all(egui_kittest::kittest::by().label_contains(title))
            .next()
            .expect("the men of the colonies by trade")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("266-colony-uniform-{name}"));
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        {
            let app = h.state_mut();
            let world = app.shared.world.as_ref().expect("world");
            if let bf_client::screens::Screen::Game(g) = &mut app.screen {
                g.select_state(world, state);
            }
        }
        settle(&mut h);
        let title = if name == "pt" {
            "DE FARDA, "
        } else {
            "IN UNIFORM, "
        };
        h.query_all(egui_kittest::kittest::by().label_contains(title))
            .next()
            .expect("the men of the state in uniform")
            .scroll_to_me();
        settle(&mut h);
        shot(&mut h, THEME, &format!("266-state-uniform-{name}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
