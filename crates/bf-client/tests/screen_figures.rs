//! What must stay in sight on the screens of figures: the balance in the budget at 720 lines, the
//! name of the state and of the debt over what scrolls, and a small rate that never reads zero.

mod common;
use common::layout::*;
#[path = "common/shots.rs"]
mod shots;

use bf_client::screens::Screen;
use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn campaign(s: &bf_sim::game::Session, locale: &str, size: egui::Vec2) -> (H, std::path::PathBuf) {
    let user = std::env::temp_dir().join(format!("bf-figures-{locale}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let save = shots::write_campaign(&user, s, "Contas", "ITA");
    let mut h = app(user.clone(), locale, size);
    shots::open(&mut h, save);
    let started = std::time::Instant::now();
    let ready = |h: &H| {
        let there =
            matches!(&h.state().screen, Screen::Game(g) if g.snapshot().government.is_some());
        there && h.state().shared.world.is_some()
    };
    while !ready(&h) && started.elapsed().as_secs() < 30 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
    h.run_steps(6);
    (h, user)
}

/// Where `label` shows, if it is in the part of the screen the player sees.
fn seen(h: &H, label: &str) -> Option<egui::Rect> {
    let screen = h.ctx.content_rect();
    nodes(h)
        .iter()
        .find(|n| n.label == label && !n.scrolled && screen.contains_rect(n.rect))
        .map(|n| n.rect)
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
    h.run_steps(30);
}

fn tab(h: &mut H, name: &str) {
    h.get_all(egui_kittest::kittest::by().label(name))
        .next()
        .unwrap_or_else(|| panic!("no tab {name}"))
        .click();
    h.run_steps(4);
}

#[test]
fn the_balance_and_the_names_stay_in_sight() {
    let s = shots::session("ITA", Date::new(1925, 2, 10), Default::default());
    for (locale, budget, balance, cash, debts, owed, state_of) in [
        (
            "pt-BR",
            "Orçamento",
            "Saldo",
            "Caixa do Tesouro",
            "Dívidas entre governos",
            "A Alemanha nos deve",
            "Brasil",
        ),
        (
            "en",
            "Budget",
            "Balance",
            "Treasury cash",
            "Debts between governments",
            "Germany owes us",
            "Brazil",
        ),
    ] {
        let (mut h, user) = campaign(&s, locale, egui::vec2(1280.0, 720.0));
        h.key_press(egui::Key::G);
        h.run_steps(4);
        tab(&mut h, budget);
        let before = [balance, cash].map(|l| {
            seen(&h, l).unwrap_or_else(|| panic!("{locale}: {l} out of sight at 1280 × 720"))
        });
        // The classes' taxes are parts of the income tax: the sum comes first, on their column.
        let i18n = &h.state().shared.i18n;
        let sum = seen(&h, &i18n.tr("gov-income-tax")).expect("the income tax");
        let class = seen(&h, &i18n.tr("gov-class-0")).expect("the lower class");
        assert!(
            sum.left() == class.left() && sum.bottom() <= class.top(),
            "{locale}: the income tax comes before its parts"
        );
        wheel(&mut h, egui::pos2(400.0, 500.0));
        assert_eq!(
            before.map(Some),
            [balance, cash].map(|l| seen(&h, l)),
            "{locale}: the balance stays while the budget scrolls"
        );
        tab(&mut h, debts);
        let name = seen(&h, owed).unwrap_or_else(|| panic!("{locale}: no \"{owed}\""));
        let last = |h: &H| {
            nodes(h)
                .iter()
                .filter(|n| !n.scrolled)
                .map(|n| n.label.clone())
                .collect::<Vec<_>>()
        };
        let shown = last(&h);
        wheel(&mut h, egui::pos2(800.0, 500.0));
        assert_ne!(shown, last(&h), "{locale}: the debt scrolls");
        assert_eq!(Some(name), seen(&h, owed), "{locale}: and keeps its name");
        assert!(check(&h, locale).is_empty());
        h.key_press(egui::Key::G);
        h.run_steps(4);
        // A Brazilian state, on a screen too low for all of it.
        h.set_size(egui::vec2(960.0, 540.0));
        let title = {
            let bf_client::App { screen, shared, .. } = h.state_mut();
            let world = shared.world.as_ref().expect("the map");
            let bra = world.countries.iter().position(|c| c.tag() == "BRA");
            let s = world
                .states
                .iter()
                .position(|s| s.owner == bra)
                .expect("a Brazilian state");
            let Screen::Game(g) = screen else {
                panic!("not in a campaign")
            };
            g.select_state(world, s);
            bf_client::text::state_name(&shared.i18n, &world.states[s].def)
        };
        h.run_steps(4);
        let at = seen(&h, &title).unwrap_or_else(|| panic!("{locale}: no {title}"));
        let country = nodes(&h)
            .iter()
            .any(|n| n.label.contains(state_of) && !n.scrolled);
        assert!(country, "{locale}: the state says whose it is");
        wheel(&mut h, egui::pos2(760.0, 420.0));
        assert_eq!(Some(at), seen(&h, &title), "{locale}: the name stays");
        let _ = std::fs::remove_dir_all(&user);
    }
}

#[test]
fn a_positive_rate_never_reads_as_zero() {
    let (h, user) = {
        let user = std::env::temp_dir().join(format!("bf-rate-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        (app(user.clone(), "pt-BR", egui::vec2(1280.0, 720.0)), user)
    };
    let i18n = &h.state().shared.i18n;
    let text = |x: f64, digits: usize| bf_client::text::share_text(i18n, x, digits);
    for (x, digits, wanted) in [
        (0.0, 0, "0\u{a0}%"),
        (0.0002, 0, "menos de 0,1\u{a0}%"),
        (0.0008, 0, "0,1\u{a0}%"),
        (0.003, 0, "0,3\u{a0}%"),
        (0.006, 0, "1\u{a0}%"),
        (0.0002, 1, "menos de 0,1\u{a0}%"),
        (0.00002, 2, "menos de 0,01\u{a0}%"),
        (0.27, 0, "27\u{a0}%"),
        (-0.002, 0, i18n_minus(i18n).as_str()),
    ] {
        assert_eq!(text(x, digits), wanted, "{x} with {digits}");
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// What a small negative share read before: only positive ones changed.
fn i18n_minus(i18n: &bf_i18n::I18n) -> String {
    bf_client::text::pct_text(i18n, i18n.decimal(-0.2, 0))
}
