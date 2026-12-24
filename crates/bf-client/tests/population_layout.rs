//! The population panel with a month of figures: its scroll bar stays inside the panel, which a
//! table wider than the sheet would push out over the map. The table of the terms of fertility
//! says in its first column why a term has no number.

mod common;
use common::layout::*;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

#[test]
fn the_scroll_bar_stays_in_the_panel() {
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = shots::session("ITA", Date::new(1925, 3, 2), data.switches);
    let mut failures = Vec::new();
    for (locale, reason) in [
        ("pt-BR", "(sem medição líquida)"),
        ("en", "(no net measurement)"),
    ] {
        let user =
            std::env::temp_dir().join(format!("bf-population-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let save = shots::write_campaign(&user, &s, "População", "ITA");
        let mut h = app(user.clone(), locale, egui::vec2(1280.0, 720.0));
        h.run_steps(4);
        shots::open(&mut h, save);
        h.key_press(egui::Key::Y);
        let shown = until(&mut h, |h| {
            h.query_all(egui_kittest::kittest::by().label_contains(reason))
                .next()
                .is_some()
        });
        assert!(shown, "{locale}: no {reason:?}");
        for (w, hh) in [(1280.0, 720.0), (1920.0, 1080.0)] {
            h.set_size(egui::vec2(w, hh));
            h.run_steps(4);
            let all = nodes(&h);
            let panel = all.iter().find(|n| n.label == "population").expect("panel");
            let bars: Vec<_> = all
                .iter()
                .filter(|n| {
                    n.role == egui::accesskit::Role::ScrollBar
                        && n.rect.height() > n.rect.width()
                        && n.rect.left() > panel.rect.center().x
                        && n.rect.left() < panel.rect.right() + 100.0
                })
                .collect();
            assert!(!bars.is_empty(), "{locale} {w}: no bar");
            for b in bars {
                if b.rect.right() > panel.rect.right() {
                    failures.push(format!(
                        "{locale} {w}×{hh}: the bar ends at {} and the panel at {}",
                        b.rect.right(),
                        panel.rect.right()
                    ));
                }
            }
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
