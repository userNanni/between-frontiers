//! Prints of the words and the figures of batch 1b: the budget with its balance in sight, a debt
//! and a state scrolled down with their names on top, the state's rates, the goods' header, the
//! agendas' conditions, the laws and the game's menu.
//! `cargo test -p bf-client --release --test shots_screen_words -- --ignored`; images in
//! `target/screenshots/words/`.

#[path = "common/shots.rs"]
mod shots;

use bf_client::screens::Screen;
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
fn the_words_and_the_figures() {
    let user = std::env::temp_dir().join(format!("bf-shots-words-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let s = session("ITA", Date::new(1925, 3, 10), Default::default());
    for (locale, size, name) in [
        ("pt-BR", egui::vec2(1280.0, 720.0), "1280"),
        ("pt-BR", egui::vec2(1920.0, 1080.0), "1920"),
        ("en", egui::vec2(1280.0, 720.0), "en-1280"),
    ] {
        let en = locale == "en";
        let say = |pt: &'static str, en_: &'static str| if en { en_ } else { pt };
        let home = user.join(name);
        let print = |h: &mut H, scene: &str| shot(h, "words", &format!("269-{scene}-{name}"));
        let save = write_campaign(&home, &s, "Uso", "ITA");
        let mut h = harness(home, locale, size);
        open(&mut h, save);
        settle(&mut h);
        press(&mut h, egui::Key::G);
        click(&mut h, say("Orçamento", "Budget"));
        print(&mut h, "budget");
        click(
            &mut h,
            say("Dívidas entre governos", "Debts between governments"),
        );
        wheel(&mut h, egui::pos2(size.x * 0.65, size.y * 0.65));
        print(&mut h, "debt");
        click(&mut h, say("Leis", "Laws"));
        print(&mut h, "laws");
        press(&mut h, egui::Key::G);
        press(&mut h, egui::Key::J);
        print(&mut h, "agendas");
        press(&mut h, egui::Key::J);
        press(&mut h, egui::Key::N);
        click(&mut h, say("Bens", "Goods"));
        print(&mut h, "goods");
        press(&mut h, egui::Key::N);
        {
            let bf_client::App { screen, shared, .. } = h.state_mut();
            let world = shared.world.as_ref().expect("the map");
            let state = world
                .states
                .iter()
                .position(|s| bf_client::text::state_name(&shared.i18n, &s.def) == "Pará")
                .expect("Pará");
            if let Screen::Game(g) = screen {
                g.select_state(world, state);
            }
        }
        settle(&mut h);
        print(&mut h, "state");
        wheel(&mut h, egui::pos2(size.x - 200.0, size.y * 0.6));
        print(&mut h, "state-scrolled");
        press(&mut h, egui::Key::F10);
        print(&mut h, "menu");
    }
    let _ = std::fs::remove_dir_all(&user);
}
