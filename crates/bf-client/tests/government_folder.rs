//! The Government window as a paper folder: its tabs open their pages, everything written on the
//! sheet is in a dark ink, and the other windows and the HUD are paper too.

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
    opened_at(name, egui::vec2(1280.0, 720.0))
}

fn opened_at(name: &str, size: egui::Vec2) -> (Harness<'static, App>, std::path::PathBuf) {
    let user = std::env::temp_dir().join(format!("bf-folder-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut h = app(user.clone(), "en", size);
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

type Fills = Vec<(Color32, Rect)>;
type Texts = Vec<(Color32, Rect, String)>;

/// Every colour of a filled rectangle or a text on the screen, and where it is.
fn colours(h: &Harness<'_, App>) -> (Fills, Texts) {
    fn walk(shape: &Shape, clip: Rect, fills: &mut Fills, texts: &mut Texts) {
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
        // White on a pressed or primary button is the one light text of a sheet; the letters of
        // the shortcuts lie on dark badges of their own, inside the tabs.
        let badge = |at: Rect| {
            fills
                .iter()
                .any(|f| f.0 == d::ACTIVE && f.1.expand(1.0).contains_rect(at))
        };
        let pale: Vec<_> = texts
            .iter()
            .filter(|t| {
                window.contains_rect(t.1) && light(t.0) && t.0 != d::ON_ACTIVE && !badge(t.1)
            })
            .collect();
        assert!(pale.is_empty(), "{label}: light text on paper: {pale:?}");
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// Every window of the campaign and the HUD around it are paper: nothing keeps the colours of the
/// main menu, and light text lies only on ink.
#[test]
fn every_window_is_on_paper() {
    use bf_ui_kit::tokens::night;
    let (mut h, user) = opened("everywhere");
    h.key_press(egui::Key::G);
    steps(&mut h);
    let dark = [
        night::SURFACE,
        night::SURFACE_RAISED,
        night::SURFACE_OVERLAY,
        night::SURFACE_HOVER,
        night::SURFACE_SUNKEN,
    ];
    for (key, window) in [
        (egui::Key::Y, "population"),
        (egui::Key::R, "research-panel"),
        (egui::Key::N, "economy"),
        (egui::Key::J, "journal"),
    ] {
        h.key_press(key);
        steps(&mut h);
        let panels = [
            frame(&h, window),
            frame(&h, "country-figures"),
            frame(&h, "time"),
        ];
        let (fills, texts) = colours(&h);
        let left: Vec<_> = fills.iter().filter(|f| dark.contains(&f.0)).collect();
        assert!(left.is_empty(), "{window}: still dark: {left:?}");
        let pale: Vec<_> = texts
            .iter()
            .filter(|t| panels.iter().any(|p| p.contains_rect(t.1)))
            .filter(|t| [night::TEXT, night::TEXT_MUTED, night::ACCENT].contains(&t.0))
            .collect();
        assert!(pale.is_empty(), "{window}: light text on paper: {pale:?}");
        h.key_press(key);
        steps(&mut h);
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// Whether a page fades into the paper at the foot of the window: it goes on below.
fn fades_at_the_foot(h: &Harness<'_, App>, window: Rect) -> bool {
    fn meshes(shape: &Shape, out: &mut Vec<Rect>) {
        match shape {
            Shape::Vec(all) => all.iter().for_each(|s| meshes(s, out)),
            // The fade: bare paper at the edge, nothing at the other end.
            Shape::Mesh(m)
                if m.vertices.first().is_some_and(|v| v.color == d::PAPER)
                    && m.vertices
                        .last()
                        .is_some_and(|v| v.color == Color32::TRANSPARENT) =>
            {
                out.push(m.calc_bounds())
            }
            _ => {}
        }
    }
    let mut all = Vec::new();
    for s in &h.output().shapes {
        meshes(&s.shape, &mut all);
    }
    all.iter()
        .any(|r| window.contains_rect(*r) && window.bottom() - r.bottom() < 40.0)
}

/// The folder grows down to hold a long page, as far as the screen goes; where the page still goes
/// on, it fades into the paper.
#[test]
fn the_folder_grows_to_its_page() {
    let (mut h, user) = opened_at("grows", egui::vec2(1280.0, 720.0));
    let small = frame(&h, "government");
    assert!(small.bottom() <= 720.0, "{small:?}");
    assert!(fades_at_the_foot(&h, small), "a page cut without a sign");
    h.set_size(egui::vec2(1920.0, 1080.0));
    steps(&mut h);
    let tall = frame(&h, "government");
    assert!(tall.height() > 700.0, "the budget does not fit in {tall:?}");
    assert!(tall.bottom() <= 1080.0, "{tall:?}");
    // Room enough for the whole budget: nothing hidden.
    h.set_size(egui::vec2(1920.0, 2400.0));
    steps(&mut h);
    let whole = frame(&h, "government");
    assert!(whole.bottom() < 2300.0, "{whole:?}");
    assert!(!fades_at_the_foot(&h, whole), "a sign with nothing hidden");
    let _ = std::fs::remove_dir_all(&user);
}

/// The tabs that explain their numbers under the pointer say so in the same words.
#[test]
fn the_tabs_give_the_same_hint() {
    let folder = common::layout::root().join("assets/i18n");
    for (locale, hint) in [
        ("pt-BR", "Passe o cursor sobre um valor para ver o cálculo."),
        ("en", "Hover over a value to see how it is worked out."),
    ] {
        for (file, key) in [
            ("government.ftl", "gov-budget-basis"),
            ("government.ftl", "gov-money-basis"),
            ("tariffs.ftl", "tariff-line"),
        ] {
            let text = std::fs::read_to_string(folder.join(locale).join(file)).unwrap();
            let line = text
                .lines()
                .find(|l| l.starts_with(&format!("{key} =")))
                .unwrap_or_else(|| panic!("{locale} {key}"));
            assert!(line.ends_with(hint), "{locale}: {line}");
        }
    }
}
