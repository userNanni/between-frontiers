//! Prints of the state's factories (`state_industry` and `fixed_methods` on, owner's decisions
//! E0 to E4): Government → Works → "Mandar construir" → "Fábricas do Estado", and the panel of
//! a Swiss state with a level of commerce the state ordered in 1925, "do Estado: 1
//! nível", and the second step of closing it.
//! `cargo test -p bf-client --release --test shots_state_industry -- --ignored`; images in
//! `target/screenshots/state-industry/`.

#[path = "common/shots.rs"]
mod shots;

use laplace_schelling::calendar::Date;
use shots::*;

const RULES: &str = "state_industry,fixed_methods";
const THEME: &str = "state-industry";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

fn scroll(h: &mut egui_kittest::Harness<'_, bf_client::App>, at: egui::Pos2, dy: f32, n: usize) {
    h.input_mut().events.push(egui::Event::PointerMoved(at));
    h.run_steps(1);
    for _ in 0..n {
        h.input_mut().events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, dy),
            modifiers: egui::Modifiers::NONE,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
        });
        h.run_steps(1);
    }
    settle(h);
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn state_factories() {
    let user = std::env::temp_dir().join(format!("bf-shots-state-industry-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let switches = data.switches.with(RULES).expect("switches");
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", RULES) };
    let mut s = session("CHE", Date::new(1925, 1, 8), switches);
    let kind = data
        .catalogue
        .buildings
        .iter()
        .position(|b| b.key == "trade_center")
        .unwrap() as u16;
    // A Swiss state with commerce, and its index on the map (the state id less one).
    let ci = s
        .world()
        .countries
        .iter()
        .position(|(_, c)| c.tag == "CHE")
        .unwrap();
    let region = s
        .world()
        .econ
        .regions
        .iter()
        .position(|r| {
            usize::from(r.market) == ci && r.plants.iter().any(|p| p.kind == kind && p.levels > 0)
        })
        .unwrap() as u32;
    let state = usize::from(s.world().econ.regions[region as usize].state) - 1;
    s.submit(bf_sim::game::GameCommand::AddWork {
        tag: "CHE".into(),
        region,
        kind,
    });
    while s.clock().date < Date::new(1926, 9, 1) {
        s.sim.step();
    }
    assert_eq!(s.world().industry.state_level(region as usize, kind), 1);
    for (locale, size, name, factories, close) in [
        (
            "pt-BR",
            egui::vec2(1600.0, 900.0),
            "pt",
            "Fábricas do Estado",
            "Fechar os níveis do Estado…",
        ),
        (
            "en",
            egui::vec2(1280.0, 720.0),
            "en-1280",
            "State factories",
            "Close the state's levels…",
        ),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Fábricas", "CHE");
        let mut h = harness(home.clone(), locale, size);
        open(&mut h, save);
        settle(&mut h);
        h.key_press(egui::Key::G);
        settle(&mut h);
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::B);
        settle(&mut h);
        let mid = egui::pos2(size.x / 2.0, size.y / 2.0);
        scroll(&mut h, mid, -400.0, 12);
        shot(&mut h, THEME, &format!("393-public-works-{name}"));
        assert!(click_containing(&mut h, factories), "no {factories}");
        settle(&mut h);
        scroll(&mut h, mid, -400.0, 12);
        shot(&mut h, THEME, &format!("394-factories-{name}"));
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
        assert!(click_containing(&mut h, close), "no {close}");
        settle(&mut h);
        shot(&mut h, THEME, &format!("395-state-owned-{name}"));
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
