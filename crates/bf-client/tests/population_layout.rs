//! The population panel with a month of figures: its scroll bar stays inside the panel, which a
//! table wider than the sheet would push out over the map. The table of the terms of fertility
//! says in its first column why a term has no number. A name too long for its column ends in "…".

mod common;
use common::layout::*;
#[path = "common/shots.rs"]
mod shots;

use egui_kittest::kittest::Queryable;
use laplace_schelling::calendar::Date;

/// The texts painted inside `panel` that run past the right edge they are clipped at.
fn cut_texts(h: &egui_kittest::Harness<'_, bf_client::App>, panel: egui::Rect) -> Vec<String> {
    fn walk(shape: &egui::Shape, clip: egui::Rect, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Vec(all) => all.iter().for_each(|s| walk(s, clip, out)),
            egui::Shape::Text(t) => {
                let r = t.visual_bounding_rect();
                if clip.y_range().intersects(r.y_range())
                    && r.left() < clip.right()
                    && r.right() > clip.right() + 1.0
                {
                    out.push(t.galley.text().to_owned());
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for s in &h.output().shapes {
        if panel.contains_rect(s.clip_rect) {
            walk(&s.shape, s.clip_rect, &mut out);
        }
    }
    out
}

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
            for text in cut_texts(&h, panel.rect) {
                failures.push(format!(
                    "{locale} {w}×{hh}: \"{text}\" is cut without \"…\""
                ));
            }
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
