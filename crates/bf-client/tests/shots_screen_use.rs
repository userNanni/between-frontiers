//! Prints of what the first batch of the interface's refinement fixed: the country choice with a
//! country chosen, a tab opened after another was scrolled, the population on the first day, the
//! map mode picker with its key tips, the war window over the HUD and the war's button in the
//! agendas. `cargo test -p bf-client --release --test shots_screen_use -- --ignored`; images in
//! `target/screenshots/use/`.

#[path = "common/shots.rs"]
mod shots;
#[path = "common/war_rules.rs"]
mod war_rules;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;
use shots::*;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn settle(h: &mut H) {
    for _ in 0..30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

fn press(h: &mut H, key: egui::Key) {
    h.key_press(key);
    settle(h);
}

fn wheel(h: &mut H, at: egui::Pos2) {
    h.input_mut().events.push(egui::Event::PointerMoved(at));
    h.run_steps(1);
    for _ in 0..3 {
        h.input_mut().events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -200.0),
            modifiers: egui::Modifiers::NONE,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
        });
        h.run_steps(1);
    }
    settle(h);
}

fn click(h: &mut H, label: &str) {
    h.query_all(egui_kittest::kittest::by().label(label))
        .next()
        .unwrap_or_else(|| panic!("no {label}"))
        .click();
    settle(h);
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn the_main_screens_in_use() {
    // SAFETY: the client takes its switches from `BF_RULES`; one thread.
    unsafe { std::env::set_var("BF_RULES", war_rules::OFF) };
    let user = std::env::temp_dir().join(format!("bf-shots-use-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let first_day = session("ITA", Date::new(1925, 1, 1), Default::default());
    let mut at_war = war_rules::at_war(war_rules::OFF);
    // Allies put in for the print: the war's button names each side's leader and counts them.
    let w = at_war.sim.world_mut();
    let allies = ["FRA", "ROM", "CZE"].map(|t| {
        let i = w.countries.iter().position(|(_, c)| c.tag == t);
        i.unwrap_or_else(|| panic!("no {t}")) as u16
    });
    w.war.conflicts.wars[0].side_b.extend(allies);
    for (size, name) in [
        (egui::vec2(1280.0, 720.0), "1280"),
        (egui::vec2(1920.0, 1080.0), "1920"),
    ] {
        let home = user.join(name);
        let print = |h: &mut H, scene: &str| shot(h, "use", &format!("268-{scene}-{name}"));
        // The country choice, with Italy chosen.
        let save =
            bf_client::saves::create(&home.join("saves"), "Uso", 7, Date::new(1925, 1, 1)).unwrap();
        let mut h = harness(home.join("pick"), "pt-BR", size);
        let ctx = h.ctx.clone();
        h.state_mut()
            .apply(bf_client::app::Transition::Pick(save), &ctx);
        settle(&mut h);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F);
        settle(&mut h);
        h.event(egui::Event::Text("ITA".into()));
        settle(&mut h);
        press(&mut h, egui::Key::Enter);
        print(&mut h, "pick");
        // The first day: the population, the picker, a tab after another scrolled.
        let day = home.join("day");
        let save = write_campaign(&day, &first_day, "Uso", "ITA");
        let mut h = harness(day, "pt-BR", size);
        open(&mut h, save);
        settle(&mut h);
        press(&mut h, egui::Key::Y);
        print(&mut h, "population");
        press(&mut h, egui::Key::Y);
        click_containing(&mut h, "Modo do mapa");
        settle(&mut h);
        print(&mut h, "lens");
        press(&mut h, egui::Key::Escape);
        press(&mut h, egui::Key::G);
        click(&mut h, "Orçamento");
        wheel(&mut h, egui::pos2(size.x / 2.0, size.y * 0.65));
        click(&mut h, "Forças");
        print(&mut h, "tab");
        // At war: the window over the HUD, and the war's button in the agendas.
        let war = home.join("war");
        let save = write_campaign(&war, &at_war, "Uso", war_rules::TAG);
        let mut h = harness(war, "pt-BR", size);
        open(&mut h, save);
        settle(&mut h);
        press(&mut h, egui::Key::K);
        print(&mut h, "war");
        press(&mut h, egui::Key::K);
        press(&mut h, egui::Key::J);
        print(&mut h, "agendas");
    }
    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&user);
}
