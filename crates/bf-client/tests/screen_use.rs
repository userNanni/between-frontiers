//! What gets in the player's way on the main screens: the title of the country choice under its
//! buttons, a tab or a panel opened already scrolled, the population panel empty on the first
//! day and without a way out, Escape opening the menu over an open war window, and the panels of
//! the HUD showing under it.

mod common;
use common::layout::*;

use bf_client::app::Transition;
use bf_client::saves;
use bf_client::screens::Screen;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn steps(h: &mut H) {
    h.run_steps(4);
}

fn new_save(name: &str, locale: &str) -> (H, saves::Save, std::path::PathBuf) {
    let user = std::env::temp_dir().join(format!("bf-use-{name}-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let save = saves::create(&user.join("saves"), "Uso", 7, Date::new(1925, 1, 1)).unwrap();
    let mut h = app(user.clone(), locale, egui::vec2(1280.0, 720.0));
    steps(&mut h);
    (h, save, user)
}

/// A campaign of Sweden on its first day, paused.
fn campaign(name: &str, locale: &str) -> (H, std::path::PathBuf) {
    let (mut h, mut save, user) = new_save(name, locale);
    save.meta.player = Some("SWE".into());
    saves::write(&save).unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().apply(Transition::Game(save), &ctx);
    let started = std::time::Instant::now();
    while h.state().shared.world.is_none() && started.elapsed().as_secs() < 20 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
    steps(&mut h);
    (h, user)
}

fn has(h: &H, label: &str) -> bool {
    nodes(h).iter().any(|n| n.label == label)
}

fn press(h: &mut H, key: egui::Key) {
    h.key_press(key);
    steps(h);
}

/// Scrolls what is under `at` down.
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
    h.run_steps(30);
}

/// The labels of the frame `frame` and how high each lies.
fn heights(h: &H, frame: &str) -> Vec<(String, i32)> {
    let all = nodes(h);
    let area = all
        .iter()
        .find(|n| n.label == frame)
        .unwrap_or_else(|| panic!("no {frame}"))
        .rect;
    all.iter()
        .filter(|n| n.role == egui::accesskit::Role::Label && area.contains(n.rect.center()))
        .map(|n| (n.label.clone(), n.rect.top().round() as i32))
        .collect()
}

#[test]
fn the_title_of_the_country_choice_stays_clear_of_the_buttons() {
    let mut failures = Vec::new();
    for (locale, title, back) in [
        ("pt-BR", "Escolha seu país", "Voltar"),
        ("en", "Choose your country", "Back"),
    ] {
        let (mut h, save, user) = new_save("pick", locale);
        let ctx = h.ctx.clone();
        h.state_mut().apply(Transition::Pick(save), &ctx);
        steps(&mut h);
        for chosen in [false, true] {
            if chosen {
                h.set_size(egui::vec2(1280.0, 720.0));
                h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::F);
                steps(&mut h);
                h.event(egui::Event::Text("BRA".into()));
                steps(&mut h);
                press(&mut h, egui::Key::Enter);
            }
            for (w, hh) in SIZES {
                h.set_size(egui::vec2(w, hh));
                steps(&mut h);
                let case = format!("{locale} {w}×{hh} chosen {chosen}");
                failures.extend(check(&h, &case));
                failures.extend(no_overlapping_text(&h, &case));
                let all = nodes(&h);
                let button = |part: &str| {
                    all.iter()
                        .find(|n| n.role == egui::accesskit::Role::Button && n.label.contains(part))
                        .map(|n| n.rect)
                };
                let Some(t) = all.iter().find(|n| n.label == title).map(|n| n.rect) else {
                    failures.push(format!("{case}: no title"));
                    continue;
                };
                match button(back) {
                    Some(b) if b.intersects(t) => {
                        failures.push(format!("{case}: the title {t:?} under the button {b:?}"));
                    }
                    Some(_) => {}
                    None => failures.push(format!("{case}: no button to go back")),
                }
            }
        }
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn each_tab_and_each_panel_opens_at_its_own_place() {
    let (mut h, user) = campaign("scroll", "en");
    press(&mut h, egui::Key::G);
    let tab = |h: &mut H, name: &str| {
        h.get_all(egui_kittest::kittest::by().label(name))
            .next()
            .unwrap_or_else(|| panic!("no tab {name}"))
            .click();
        steps(h);
    };
    tab(&mut h, "Forces");
    let fresh = heights(&h, "government");
    tab(&mut h, "Laws");
    tab(&mut h, "Budget");
    let budget = heights(&h, "government");
    wheel(&mut h, egui::pos2(640.0, 450.0));
    assert_ne!(budget, heights(&h, "government"), "the budget scrolls");
    tab(&mut h, "Forces");
    assert_eq!(fresh, heights(&h, "government"), "the forces stay in place");
    press(&mut h, egui::Key::G);
    // The side panel, on a screen too low for all of it: a state after the country scrolled down.
    h.set_size(egui::vec2(960.0, 540.0));
    steps(&mut h);
    let (country, state) = {
        let world = h.state().shared.world.as_ref().expect("the map");
        let c = world.countries.iter().position(|c| c.tag() == "SWE");
        let s = world
            .states
            .iter()
            .position(|s| s.owner == c)
            .expect("a Swedish state");
        (c, s)
    };
    let pick = |h: &mut H, s: Option<usize>| {
        let bf_client::App { screen, shared, .. } = h.state_mut();
        if let Screen::Game(g) = screen {
            match s {
                Some(s) => g.select_state(shared.world.as_ref().expect("the map"), s),
                None => g.select(country),
            }
        }
        steps(h);
    };
    pick(&mut h, Some(state));
    let fresh = heights(&h, "country-panel");
    pick(&mut h, None);
    let top = heights(&h, "country-panel");
    wheel(&mut h, egui::pos2(760.0, 400.0));
    assert_ne!(top, heights(&h, "country-panel"), "the country scrolls");
    pick(&mut h, Some(state));
    assert_eq!(
        fresh,
        heights(&h, "country-panel"),
        "the state opens at the top"
    );
    let _ = std::fs::remove_dir_all(&user);
}

#[test]
fn the_population_panel_says_what_it_waits_for_and_closes() {
    for (locale, waiting, close) in [
        ("pt-BR", "quando o primeiro dia passar", "Fechar"),
        ("en", "once the first day has passed", "Close"),
    ] {
        let (mut h, user) = campaign("people", locale);
        press(&mut h, egui::Key::Y);
        assert!(has(&h, "population"), "{locale}: Y opens the panel");
        assert!(
            nodes(&h).iter().any(|n| n.label.contains(waiting)),
            "{locale}: the first day says what is missing"
        );
        assert!(check(&h, locale).is_empty());
        // Escape closes it and leaves the menu shut.
        press(&mut h, egui::Key::Escape);
        assert!(!has(&h, "population"), "{locale}: Escape closes the panel");
        assert!(!has(&h, "game-menu"), "{locale}: and opens no menu");
        press(&mut h, egui::Key::Y);
        h.get_by_label(close).click();
        steps(&mut h);
        assert!(!has(&h, "population"), "{locale}: the button closes it");
        press(&mut h, egui::Key::Escape);
        assert!(has(&h, "game-menu"), "{locale}: nothing open: the menu");
        let _ = std::fs::remove_dir_all(&user);
    }
}

#[test]
fn escape_closes_the_war_window_and_the_hud_waits_under_it() {
    let (mut h, user) = campaign("war", "en");
    h.set_size(egui::vec2(1920.0, 1080.0));
    steps(&mut h);
    assert!(has(&h, "overview"), "the overview shows on the map");
    press(&mut h, egui::Key::K);
    assert!(has(&h, "war"), "K opens the war");
    assert!(!has(&h, "overview"), "the overview waits under the window");
    press(&mut h, egui::Key::Escape);
    assert!(!has(&h, "war"), "Escape closes the window");
    assert!(!has(&h, "game-menu"), "and opens no menu");
    assert!(has(&h, "overview"), "the overview is back");
    let _ = std::fs::remove_dir_all(&user);
}
