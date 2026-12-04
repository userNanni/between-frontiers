//! Prints of the gradual switches of method (`gradual_switches`): the methods tab with the
//! states that reviewed their methods this month and next, and the state panel with the month
//! its buildings review them. `cargo test -p bf-client --release --test shots_gradual --
//! --ignored`; images in `target/screenshots/gradual/`.

#[path = "common/shots.rs"]
mod shots;

use laplace_schelling::calendar::Date;
use shots::*;

const RULES: &str = "gradual_switches";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Brazil in March 1926: the methods tab, then the capital's state. Portuguese at 1600 × 900,
/// English at 1280 × 720.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn gradual_switches() {
    let user = std::env::temp_dir().join(format!("bf-shots-gradual-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let switches = data.switches.with(RULES).expect("switches");
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", RULES) };
    let s = session("BRA", Date::new(1926, 3, 2), switches);
    for (locale, size, name, tab) in [
        ("pt-BR", egui::vec2(1600.0, 900.0), "pt", "Métodos"),
        ("en", egui::vec2(1280.0, 720.0), "en-1280", "Methods"),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Gradual", "BRA");
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::E);
        h.run_steps(4);
        assert!(click_containing(&mut h, tab), "no methods tab");
        h.run_steps(4);
        shot(&mut h, "gradual", &format!("247-gradual-methods-{name}"));
        h.key_press(egui::Key::Escape);
        h.run_steps(4);
        assert!(
            select_capital_state(&mut h, "BRA").is_some(),
            "no capital state"
        );
        settle(&mut h);
        shot(&mut h, "gradual", &format!("247-gradual-state-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// Selects the state that holds `tag`'s capital, as a click on it does; its index.
fn select_capital_state(
    h: &mut egui_kittest::Harness<'_, bf_client::App>,
    tag: &str,
) -> Option<usize> {
    let app = h.state_mut();
    let world = app.shared.world.as_ref()?;
    let c = world.countries.iter().find(|c| c.tag() == tag)?;
    let state = world.provinces[usize::from(c.capital_province?) - 1].state?;
    if let bf_client::screens::Screen::Game(g) = &mut app.screen {
        g.select_state(world, state);
    }
    h.run_steps(4);
    Some(state)
}
