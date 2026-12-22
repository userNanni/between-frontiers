//! The country panel's headline numbers never run into each other: the United States, whose GDP
//! ("US$ 1.299 bilhões") and population are the longest, on the smallest logical screen.

use bf_client::app::Transition;
use bf_client::saves;
use laplace_schelling::calendar::Date;

mod common;
use common::layout::*;

#[test]
fn the_largest_figures_fit_the_country_panel() {
    let mut failures = Vec::new();
    for locale in ["pt-BR", "en"] {
        let user =
            std::env::temp_dir().join(format!("bf-country-panel-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut save =
            saves::create(&user.join("saves"), "Painel", 7, Date::new(1925, 1, 1)).unwrap();
        save.meta.player = Some("USA".into());
        saves::write(&save).unwrap();
        let mut h = app(user.clone(), locale, egui::vec2(960.0, 540.0));
        h.run_steps(4);
        let ctx = h.ctx.clone();
        h.state_mut().apply(Transition::Game(save), &ctx);
        h.run_steps(4);
        h.key_press(egui::Key::C);
        h.run_steps(4);
        assert!(
            nodes(&h).iter().any(|n| n.label == "country-panel"),
            "{locale}: no country panel"
        );
        failures.extend(no_overlapping_text(&h, &format!("{locale} 960×540")));
        let all = nodes(&h);
        // The check knows the figures at the top by their parent in the tree.
        let figures = all
            .iter()
            .filter(|n| n.figure && n.role == egui::accesskit::Role::Label)
            .count();
        assert!(figures >= 10, "{locale}: {figures} country figures");
        // Nor does one leave its column for the panel's margin.
        let panel = all
            .iter()
            .find(|n| n.label == "country-panel")
            .unwrap()
            .rect;
        for n in &all {
            if n.role == egui::accesskit::Role::Label
                && panel.contains(n.rect.center())
                && n.rect.right() > panel.right() - 20.0
            {
                failures.push(format!(
                    "{locale}: {:?} {:?} past its column",
                    n.label, n.rect
                ));
            }
        }
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The layout tests forgive one overlap: a country figure and a text scrolled out of view.
#[test]
fn two_country_figures_never_overlap_unseen() {
    let label = |figure: bool, scrolled: bool, x: f32| Node {
        role: egui::accesskit::Role::Label,
        label: "US$ 1.299 bilhões".into(),
        rect: egui::Rect::from_min_size(egui::pos2(x, 70.0), egui::vec2(100.0, 20.0)),
        figure,
        scrolled,
    };
    let hits = |a, b| overlaps(&[a, b], "").len();
    assert_eq!(hits(label(true, false, 0.0), label(true, false, 50.0)), 1);
    assert_eq!(hits(label(true, false, 0.0), label(false, false, 50.0)), 1);
    assert_eq!(hits(label(false, true, 0.0), label(false, true, 50.0)), 1);
    assert_eq!(hits(label(true, false, 0.0), label(false, true, 50.0)), 0);
    assert_eq!(hits(label(false, true, 0.0), label(true, false, 50.0)), 0);
}
