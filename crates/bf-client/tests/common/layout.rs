//! What the layout tests share: the logical screens, a headless app at a size, and the checks
//! that every element lies on the screen and inside its window, and that no text runs into
//! another.
#![allow(dead_code)]

use std::path::PathBuf;

use bf_client::App;
use bf_client::paths::Paths;
use egui::Rect;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Logical screens: the floor, 4:3, 16:9, 16:10 (the Steam Deck), 21:9 and 4K at 100 %.
pub const SIZES: [(f32, f32); 10] = [
    (960.0, 540.0),
    (1024.0, 768.0),
    (1280.0, 720.0),
    (1280.0, 800.0),
    (1600.0, 900.0),
    (1920.0, 1080.0),
    (1920.0, 1200.0),
    (2560.0, 1080.0),
    (3440.0, 1440.0),
    (3840.0, 2160.0),
];

pub fn app(user: PathBuf, locale: &str, size: egui::Vec2) -> Harness<'static, App> {
    std::fs::create_dir_all(&user).unwrap();
    std::fs::write(
        user.join("settings.ron"),
        format!("(locale: \"{locale}\", ui_scale: 100, map_labels: true, autosave: Off)"),
    )
    .unwrap();
    let paths = Paths::new(&root(), user.clone(), user);
    Harness::builder()
        .with_size(size)
        .build_eframe(move |cc| App::new(cc, paths))
}

pub struct Node {
    pub role: egui::accesskit::Role,
    pub label: String,
    pub rect: Rect,
    /// One of the country figures at the top: its parents in the tree lead to their frame.
    pub figure: bool,
    /// The part of `rect` the scrolling area it is in lets through.
    pub shown: Rect,
    /// In an area that scrolls, out of the part that shows. It is not drawn, but it still reports
    /// its place, over whatever lies there.
    pub scrolled: bool,
}

pub fn nodes(h: &Harness<'_, App>) -> Vec<Node> {
    let screen = h.ctx.content_rect();
    let mut all = every_node(h);
    // Veils and catchers the size of the screen hold nothing to read.
    all.retain(|n| n.rect.area() < screen.area() * 0.9);
    all
}

/// [`nodes`] with those that take the whole screen, as a sheet does on a large one.
fn every_node(h: &Harness<'_, App>) -> Vec<Node> {
    use egui::accesskit::Role;
    // A bar is as tall as the part that shows, and comes right after what it scrolls: what lies
    // beside them, such as a head that stays, is in sight.
    let bars: Vec<_> = h
        .query_all(egui_kittest::kittest::by())
        .filter_map(|n| {
            let a = n.accesskit_node();
            let b = a.bounding_box()?;
            if a.role() != Role::ScrollBar || b.height() <= b.width() {
                return None;
            }
            let scrolls = a
                .parent()?
                .children()
                .take_while(|c| c.id() != a.id())
                .filter(|c| c.role() != Role::ScrollBar)
                .last()?;
            Some((scrolls.id(), b.y0, b.y1))
        })
        .collect();
    h.query_all(egui_kittest::kittest::by())
        .filter_map(|n| {
            let a = n.accesskit_node();
            let b = a.bounding_box()?;
            let parents: Vec<_> = std::iter::successors(a.parent(), |p| p.parent()).collect();
            let y = (b.y0 + b.y1) / 2.0;
            let rect = Rect::from_min_max(
                egui::pos2(b.x0 as f32, b.y0 as f32),
                egui::pos2(b.x1 as f32, b.y1 as f32),
            );
            let mut shown = rect;
            let mut scrolled = false;
            for (_, y0, y1) in bars
                .iter()
                .filter(|(of, ..)| parents.iter().any(|p| p.id() == *of))
            {
                shown.min.y = shown.min.y.max(*y0 as f32);
                shown.max.y = shown.max.y.min(*y1 as f32);
                scrolled |= y < *y0 || y > *y1;
            }
            Some(Node {
                figure: parents.iter().any(|p| {
                    p.role() == Role::Window && p.label().as_deref() == Some("country-figures")
                }),
                shown,
                scrolled,
                role: a.role(),
                label: a.label().or_else(|| a.value()).unwrap_or_default(),
                rect,
            })
        })
        .filter(|n| n.rect.width() > 0.0 && n.rect.height() > 0.0)
        .collect()
}

/// What failed on one screen, as lines.
pub fn check(h: &Harness<'_, App>, case: &str) -> Vec<String> {
    use egui::accesskit::Role;
    let screen = h.ctx.content_rect();
    let all = nodes(h);
    let is_frame = |n: &Node| matches!(n.role, Role::Window | Role::Pane);
    let scrolls: Vec<Rect> = all
        .iter()
        .filter(|n| n.role == Role::ScrollBar)
        .map(|n| n.rect)
        .collect();
    let tol = 0.5;
    let mut out = Vec::new();
    for (i, n) in all.iter().enumerate() {
        let r = n.rect;
        if is_frame(n) {
            if !screen.expand(tol).contains_rect(r) {
                out.push(format!("{case}: frame {} {r:?} off the screen", n.label));
            }
            continue;
        }
        if n.role == Role::ScrollBar {
            continue;
        }
        // Across: on the screen, and inside the frame drawn last before it under its middle
        // (the window it belongs to; frames drawn later cover it).
        if r.left() < screen.left() - tol || r.right() > screen.right() + tol {
            out.push(format!(
                "{case}: {:?} {:?} {r:?} off the screen across",
                n.role, n.label
            ));
            continue;
        }
        // Text scrolled out of view is not drawn: the frame it lies over is not its own.
        if !n.scrolled
            && let Some(f) = all[..i]
                .iter()
                .rev()
                .find(|f| is_frame(f) && f.rect.contains(r.center()))
            && (r.left() < f.rect.left() - tol || r.right() > f.rect.right() + tol)
        {
            out.push(format!(
                "{case}: {:?} {:?} {r:?} out of {} {:?}",
                n.role, n.label, f.label, f.rect
            ));
        }
        // Down: on the screen, unless an area that scrolls holds it (below its top, or
        // scrolled past above it).
        if r.top() < screen.top() - tol || r.bottom() > screen.bottom() + tol {
            let scrolled = scrolls.iter().any(|s| {
                s.right() >= r.right() - tol
                    && (s.top() <= r.top() + tol || r.bottom() <= s.top() + tol)
            });
            if !scrolled {
                out.push(format!(
                    "{case}: {:?} {:?} {r:?} off the screen down",
                    n.role, n.label
                ));
            }
        }
    }
    out
}

/// Texts side by side never run into each other: a number that does not fit would. (A cut text
/// keeps its whole label for screen readers, so the check is on where the texts lie.)
///
/// See [`overlaps`] for the one pair that does not count.
pub fn no_overlapping_text(h: &Harness<'_, App>, case: &str) -> Vec<String> {
    no_overlapping_among(h, nodes(h), case)
}

/// [`no_overlapping_text`] on the sheet `name` and what is drawn after it: the sheet hides what
/// it lies over, whose texts are still there for the harness.
pub fn no_overlapping_text_on(h: &Harness<'_, App>, name: &str, case: &str) -> Vec<String> {
    let mut all = every_node(h);
    let Some(sheet) = all.iter().position(|n| n.label == name) else {
        return vec![format!("{case}: no {name} on the screen")];
    };
    no_overlapping_among(h, all.split_off(sheet), case)
}

fn no_overlapping_among(h: &Harness<'_, App>, among: Vec<Node>, case: &str) -> Vec<String> {
    let labels: Vec<Node> = among
        .into_iter()
        .filter(|n| n.role == egui::accesskit::Role::Label && !n.label.is_empty())
        .collect();
    let mut out = Vec::new();
    // A sum or a count shown narrower than it is wide was cut.
    let numeric = |t: &str| {
        t.chars().any(|c| c.is_ascii_digit())
            && (t.starts_with("US$") || t.starts_with('$') || t.chars().all(|c| c.is_ascii_digit()))
    };
    for n in labels.iter().filter(|n| numeric(&n.label)) {
        let wide = h.ctx.fonts_mut(|f| {
            // A number is in the sans or, on paper, typed, where a short one is narrower.
            let mut wide = |font| {
                f.layout_no_wrap(n.label.clone(), font, egui::Color32::WHITE)
                    .size()
                    .x
            };
            let small = bf_ui_kit::tokens::size::SMALL;
            wide(bf_ui_kit::theme::sans(small)).min(wide(bf_ui_kit::theme::typed_bold(small)))
        });
        if n.rect.width() + 1.0 < wide {
            out.push(format!(
                "{case}: {:?} {:?} cut to {:.0} of {:.0} px",
                n.label,
                n.rect,
                n.rect.width(),
                wide
            ));
        }
    }
    out.extend(overlaps(&labels, case));
    out
}

/// The labels that run into each other. Text scrolled out of view and text that shows, such as
/// a head over it, do not: the screen does not draw the first, nor the part of a line the area
/// cuts. Two lines scrolled out do: they would as soon as they came into view.
pub fn overlaps(labels: &[Node], case: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (i, a) in labels.iter().enumerate() {
        for b in &labels[i + 1..] {
            if a.scrolled != b.scrolled {
                continue;
            }
            let both = if a.scrolled {
                a.rect.intersect(b.rect)
            } else {
                a.shown.intersect(b.shown)
            };
            let same_row = both.height() > a.rect.height().min(b.rect.height()) * 0.5;
            if same_row && both.width() > 1.0 {
                out.push(format!(
                    "{case}: {:?} {:?} runs into {:?} {:?}",
                    a.label, a.rect, b.label, b.rect
                ));
            }
        }
    }
    out
}

/// How long a test waits for an answer that never comes. No test that passes takes this long.
pub const LIMIT: std::time::Duration = std::time::Duration::from_secs(120);

/// Runs frames until `ok`; false when it never was.
pub fn until<'a>(h: &mut Harness<'a, App>, ok: impl Fn(&Harness<'a, App>) -> bool) -> bool {
    let started = std::time::Instant::now();
    while !ok(h) {
        if started.elapsed() > LIMIT {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.run_steps(1);
    }
    true
}

/// Runs frames until the simulation's thread answered every order and the screen shows it: what
/// a test does between an action and its effect, however busy the machine is.
pub fn settle(h: &mut Harness<'_, App>) {
    let settled = |h: &Harness<'_, App>| match &h.state().screen {
        bf_client::screens::Screen::Game(g) => g.settled(),
        _ => true,
    };
    // A frame that draws the answer may ask again (a view read on demand).
    loop {
        assert!(until(h, settled), "the simulation did not answer");
        h.run_steps(2);
        if settled(h) {
            return;
        }
    }
}
