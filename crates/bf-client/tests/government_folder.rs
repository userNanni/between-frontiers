//! The Government window as a paper folder: its tabs open their pages, everything written on the
//! sheet is in a dark ink, and the paper stays inside the window.

mod common;
#[path = "common/pen_case.rs"]
mod pen_case;
use common::layout::{app, nodes};
use pen_case::{campaign, game, steps};

use bf_client::App;
use bf_client::screens::government::Tab;
use bf_ui_kit::tokens::dossier as d;
use egui::{Color32, Rect, Shape};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

fn opened(name: &str) -> (Harness<'static, App>, std::path::PathBuf) {
    let user = std::env::temp_dir().join(format!("bf-folder-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut h = app(user.clone(), "en", egui::vec2(1280.0, 720.0));
    steps(&mut h);
    campaign(&mut h, &user);
    h.key_press(egui::Key::G);
    steps(&mut h);
    (h, user)
}

fn frame(h: &Harness<'_, App>, label: &str) -> Rect {
    nodes(h)
        .iter()
        .find(|n| n.label == label)
        .unwrap_or_else(|| panic!("no {label}"))
        .rect
}

/// Every colour of a filled rectangle or a text on the screen, and where it is.
fn colours(h: &Harness<'_, App>) -> (Vec<(Color32, Rect)>, Vec<(Color32, Rect, String)>) {
    fn walk(
        shape: &Shape,
        clip: Rect,
        fills: &mut Vec<(Color32, Rect)>,
        texts: &mut Vec<(Color32, Rect, String)>,
    ) {
        match shape {
            Shape::Vec(all) => all.iter().for_each(|s| walk(s, clip, fills, texts)),
            Shape::Rect(r) => fills.push((r.fill, r.rect.intersect(clip))),
            Shape::Text(t) => {
                let at = t.visual_bounding_rect().intersect(clip);
                for s in &t.galley.job.sections {
                    let c = t.override_text_color.unwrap_or(s.format.color);
                    let c = if c == Color32::PLACEHOLDER {
                        t.fallback_color
                    } else {
                        c
                    };
                    texts.push((c, at, t.galley.text().to_owned()));
                }
            }
            _ => {}
        }
    }
    let (mut fills, mut texts) = (Vec::new(), Vec::new());
    for s in &h.output().shapes {
        walk(&s.shape, s.clip_rect, &mut fills, &mut texts);
    }
    fills.retain(|f| f.1.is_positive());
    texts.retain(|t| t.1.is_positive());
    (fills, texts)
}

fn light(c: Color32) -> bool {
    u32::from(c.r()) + u32::from(c.g()) + u32::from(c.b()) > 3 * 0x90
}

#[test]
fn a_folder_tab_opens_its_page_written_in_ink() {
    let (mut h, user) = opened("tabs");
    for (label, tab) in [
        ("Works", Tab::Works),
        ("Money and debt", Tab::Money),
        ("Debts between governments", Tab::Ledger),
        ("Trade", Tab::Trade),
        ("Laws", Tab::Laws),
        ("Forces", Tab::Forces),
        ("Budget", Tab::Budget),
    ] {
        // The tabs come before the page, whose headings may repeat a label.
        h.get_all_by_label(label).next().expect(label).click();
        steps(&mut h);
        assert_eq!(game(&h).government_tab(), Some(tab), "{label}");
        let window = frame(&h, "government");
        let (fills, texts) = colours(&h);
        assert!(
            fills
                .iter()
                .any(|f| f.0 == d::PAPER && window.contains_rect(f.1)),
            "{label}: the sheet"
        );
        // White on a pressed or primary button is the one light text of a sheet.
        let pale: Vec<_> = texts
            .iter()
            .filter(|t| window.contains_rect(t.1) && light(t.0) && t.0 != d::ON_ACTIVE)
            .collect();
        assert!(pale.is_empty(), "{label}: light text on paper: {pale:?}");
    }
    let _ = std::fs::remove_dir_all(&user);
}

#[test]
fn the_paper_stays_in_the_government_window() {
    let (mut h, user) = opened("leak");
    let papers = [d::PAPER, d::FOLDER, d::PAPER_RAISED, d::PAPER_SUNKEN];
    let window = frame(&h, "government").expand(1.0);
    let (fills, texts) = colours(&h);
    for (c, at) in &fills {
        assert!(!papers.contains(c) || window.contains_rect(*at), "{at:?}");
    }
    for (c, at, text) in &texts {
        assert!(
            *c != d::INK || window.contains_rect(*at),
            "ink outside the folder: {text}"
        );
    }
    // Another window, after it: as dark as before.
    h.key_press(egui::Key::G);
    steps(&mut h);
    h.key_press(egui::Key::Y);
    steps(&mut h);
    frame(&h, "population");
    let (fills, texts) = colours(&h);
    assert!(!fills.iter().any(|f| papers.contains(&f.0)), "paper left");
    assert!(!texts.iter().any(|t| t.0 == d::INK), "ink left");
    let _ = std::fs::remove_dir_all(&user);
}
