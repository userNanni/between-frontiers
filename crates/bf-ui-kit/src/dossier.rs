//! The mid-century folder: a manila card around a sheet of paper, its pages as tabs along the top,
//! and what is written on the sheet (stamped headings, hatched bars, double lines under a total,
//! the choice in force circled with a red pen).
//!
//! Everything is painted as vectors, a mesh or two per piece: no texture, nothing kept between
//! frames, but for how tall a page wants to be ([`page_need`]). The sheet has no ruled lines, because
//! figures scroll all over it.

use std::sync::Arc;

use egui::{
    Color32, CornerRadius, Galley, Mesh, Pos2, Rect, Response, RichText, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, pos2, vec2,
};

use crate::components::lerp_color;
use crate::surface::PAPER as SHEET;
use crate::texture::{Grain, paint_grain};
use crate::theme::{stamp, typed, typed_bold};
use crate::tokens::{dossier as d, shadow, space};

/// Height of the row of tabs over the card.
pub const TABS_H: f32 = 32.0;
/// The card showing around the sheet, at the sides and the foot.
pub const CARD_EDGE: f32 = 14.0;
/// How much lower a tab that is not open is.
const TAB_DROP: f32 = 4.0;
const TAB_GAP: f32 = 2.0;
/// Room beside a tab's label; less of it when the folder is narrow.
const TAB_PAD: f32 = 12.0;
const TAB_PAD_MIN: f32 = 4.0;

/// Where the parts of a folder lie in its window's rectangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Folder {
    pub tabs: Rect,
    pub card: Rect,
    /// The sheet, flush with the card's top so that the open tab runs into it.
    pub sheet: Rect,
}

impl Folder {
    pub fn of(rect: Rect) -> Self {
        let top = rect.top() + TABS_H;
        let sheet = Rect::from_min_max(
            pos2(rect.left() + CARD_EDGE, top),
            rect.max - Vec2::splat(CARD_EDGE),
        );
        Self {
            tabs: Rect::from_min_max(
                pos2(sheet.left() + space::SM, rect.top()),
                pos2(sheet.right(), top),
            ),
            card: Rect::from_min_max(pos2(rect.left(), top), rect.max),
            sheet,
        }
    }

    /// The part of the sheet to write on.
    pub fn page(&self) -> Rect {
        let mut page = self.sheet.shrink2(vec2(space::LG, space::SM + space::XXS));
        page.min.y = self.sheet.top() + space::LG;
        page
    }

    /// Paints the card and the sheet; the tabs come with [`tabs`].
    pub fn paint(&self, ui: &Ui) {
        let painter = ui.painter();
        painter.add(shadow::DOSSIER.as_shape(self.card, d::RADIUS_FOLDER));
        painter.rect(
            self.card,
            d::RADIUS_FOLDER,
            d::FOLDER,
            Stroke::new(1.0, d::FOLDER_EDGE),
            StrokeKind::Inside,
        );
        paint_grain(ui, self.card, d::RADIUS_FOLDER, Grain::Card);
        painter.rect_filled(self.sheet, 0, d::PAPER);
        paint_grain(ui, self.sheet, 0, Grain::Paper);
    }
}

/// Where a row of tabs was drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct TabRow {
    /// Another page was opened.
    pub changed: bool,
    pub rects: Vec<Rect>,
    /// The place of each tab's shortcut, after its label; `None` when the row has no room for them.
    pub keys: Option<Vec<Rect>>,
}

/// The folder's tabs in `strip`, left to right, the open one running into the sheet under it.
/// `keys` is the size of each tab's shortcut (zero: none), kept free inside the tab.
pub fn tabs<T: PartialEq + Clone>(
    ui: &mut Ui,
    strip: Rect,
    value: &mut T,
    options: &[(T, String)],
    keys: &[Vec2],
) -> TabRow {
    let mut changed = false;
    let mut rects = Vec::with_capacity(options.len());
    // The two weights have the same width: the row does not move when a page opens.
    let labels: Vec<Arc<Galley>> = options
        .iter()
        .map(|(option, label)| {
            let font = if value == option {
                typed_bold(d::size::TAB)
            } else {
                typed(d::size::TAB)
            };
            ui.painter().layout_no_wrap(label.clone(), font, d::INK)
        })
        .collect();
    let n = options.len().max(1) as f32;
    let written: f32 = labels.iter().map(|g| g.size().x).sum();
    let key_room = |k: usize| match keys.get(k) {
        Some(s) if s.x > 0.0 => s.x + space::XS,
        _ => 0.0,
    };
    let free = strip.width() - written - TAB_GAP * (n - 1.0);
    let keyed: f32 = (0..options.len()).map(key_room).sum();
    let room = free - keyed >= 2.0 * n * TAB_PAD_MIN;
    let pad = ((free - if room { keyed } else { 0.0 }) / (2.0 * n))
        .clamp(TAB_PAD_MIN, TAB_PAD)
        .floor();
    let mut slots = Vec::with_capacity(options.len());
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(strip)
            .layout(egui::Layout::left_to_right(egui::Align::Min)),
        |ui| {
            ui.spacing_mut().item_spacing.x = TAB_GAP;
            let open_now = value.clone();
            for (k, ((option, label), galley)) in options.iter().zip(labels).enumerate() {
                let open = open_now == *option;
                let key = if room { key_room(k) } else { 0.0 };
                let size = vec2(galley.size().x + 2.0 * pad + key, strip.height());
                let (id, rect) = ui.allocate_space(size);
                // What lies under the window (the map) does not see the pointer through a tab.
                ui.interact(rect, id.with("block"), Sense::CLICK | Sense::DRAG);
                let response = ui.interact(rect, id, Sense::click());
                rects.push(rect);
                response.widget_info(|| {
                    egui::WidgetInfo::selected(egui::Role::RadioButton, true, open, label)
                });
                let lit = response.hovered() || response.has_focus();
                let middle = paint_tab(ui, rect, pad, galley, open, lit);
                let slot = keys.get(k).copied().unwrap_or_default();
                slots.push(Rect::from_min_size(
                    pos2(rect.right() - pad - slot.x, middle - slot.y / 2.0),
                    slot,
                ));
                if response
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                    && !open
                {
                    *value = option.clone();
                    changed = true;
                }
            }
        },
    );
    TabRow {
        changed,
        rects,
        keys: room.then_some(slots),
    }
}

/// Paints a tab, its label `pad` from the left; returns the height its label is centred on.
fn paint_tab(ui: &Ui, rect: Rect, pad: f32, label: Arc<Galley>, open: bool, lit: bool) -> f32 {
    let round = CornerRadius {
        nw: d::RADIUS_TAB,
        ne: d::RADIUS_TAB,
        sw: 0,
        se: 0,
    };
    let painter = ui.painter();
    let mut at = rect;
    if open {
        // One point into the sheet, over the card's edge.
        at.max.y += 1.0;
        painter.rect_filled(at, round, d::PAPER);
    } else {
        at.min.y += TAB_DROP;
        painter.rect(
            at,
            round,
            if lit { d::FOLDER } else { d::FOLDER_TAB },
            Stroke::new(1.0, d::FOLDER_EDGE),
            StrokeKind::Inside,
        );
    }
    let middle = at.center().y;
    painter.galley(
        pos2(rect.left() + pad, middle - label.size().y / 2.0),
        label,
        d::INK,
    );
    middle
}

/// Height over which a page fades where it goes on past the edge, and the part of it, at the very
/// edge, that is bare paper: no line shows cut in half.
const FADE_H: f32 = 36.0;
const FADE_BARE: f32 = 10.0;

fn need_id() -> egui::Id {
    egui::Id::unique("bf-dossier-page-need")
}

/// Forgets what the page of the last frame wanted. Before a page is written.
pub fn page_begin(ui: &Ui) {
    ui.data_mut(|d| d.remove::<f32>(need_id()));
}

/// The lowest point, on the screen, that what [`scroll`] holds would reach with nothing hidden,
/// since [`page_begin`].
pub fn page_need(ui: &Ui) -> Option<f32> {
    ui.data(|d| d.get_temp(need_id()))
}

/// What scrolls on a sheet, in all the height left: a thin bar whenever something is hidden, and
/// the page fading into the paper on the side where it goes on. `grows`: the folder may grow to
/// show it whole ([`page_need`]); not for what fits itself to the height it is given.
pub fn scroll(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    grows: bool,
    add: impl FnOnce(&mut Ui),
) {
    let top = ui.cursor().top();
    // The pages of the folder leave the bar its room themselves.
    let room = std::mem::take(&mut ui.spacing_mut().scroll.floating_allocated_width);
    let out = egui::ScrollArea::vertical()
        .id_salt(id)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().scroll.floating_allocated_width = room;
            add(ui)
        });
    ui.spacing_mut().scroll.floating_allocated_width = room;
    if grows {
        let bottom = top + out.content_size.y;
        ui.data_mut(|d| {
            let need = d.get_temp_mut_or(need_id(), bottom);
            *need = need.max(bottom);
        });
    }
    let view = out.inner_rect;
    // The bar keeps its place at the right.
    let bar = ui.spacing().scroll.bar_width + 2.0;
    let (above, below) = hidden(
        out.state.clamped_offset().y,
        out.content_size.y,
        view.height(),
    );
    let x = egui::Rangef::new(view.left() - 4.0, view.right() - bar);
    for (edge, inward, hidden) in [(view.top(), 1.0, above), (view.bottom(), -1.0, below)] {
        if hidden > 0.5 {
            let strength = (hidden / FADE_BARE).min(1.0);
            fade(ui, x, edge, inward, strength);
            goes_on(ui, pos2(x.center(), edge), inward, strength);
        }
    }
}

/// How much of a page of height `content` lies above and below a view of height `view`.
fn hidden(offset: f32, content: f32, view: f32) -> (f32, f32) {
    (offset.max(0.0), (content - view - offset).max(0.0))
}

fn fade(ui: &Ui, x: egui::Rangef, edge: f32, inward: f32, strength: f32) {
    let full = d::PAPER.gamma_multiply(strength);
    let mut mesh = Mesh::default();
    for (depth, c) in [
        (0.0, full),
        (FADE_BARE, full),
        (FADE_H, Color32::TRANSPARENT),
    ] {
        let y = edge + inward * depth;
        mesh.colored_vertex(pos2(x.min, y), c);
        mesh.colored_vertex(pos2(x.max, y), c);
    }
    for k in [0, 2] {
        mesh.add_triangle(k, k + 1, k + 3);
        mesh.add_triangle(k, k + 3, k + 2);
    }
    ui.painter().add(Shape::mesh(mesh));
}

/// The mark that the page goes on past `edge`: a small arrowhead in ink on the bare paper there.
fn goes_on(ui: &Ui, edge: Pos2, inward: f32, strength: f32) {
    let tip = edge + vec2(0.0, inward * 2.0);
    let back = inward * (FADE_BARE - 4.0);
    ui.painter().line(
        vec![tip + vec2(-8.0, back), tip, tip + vec2(8.0, back)],
        Stroke::new(1.6, d::INK_MUTED.gamma_multiply(strength)),
    );
}

/// The folder's title, stamped.
pub fn stamped_title(ui: &mut Ui, text: &str) -> Response {
    ui.label(
        RichText::new(text)
            .font(stamp(d::size::TITLE))
            .color(SHEET.text),
    )
}

/// The heading of a section, stamped in blue.
pub fn section(ui: &mut Ui, text: &str) -> Response {
    ui.label(
        RichText::new(text)
            .font(stamp(d::size::SECTION))
            .color(d::INK_HEADING),
    )
}

/// An option of a choice: circled in red when it is in force, underlined when it is not.
/// `label` is laid out with [`Color32::PLACEHOLDER`].
pub(crate) fn paint_choice(ui: &Ui, rect: Rect, label: Arc<Galley>, in_force: bool, lit: bool) {
    let painter = ui.painter();
    let at = rect.center() - label.size() / 2.0;
    if in_force {
        painter.add(Shape::mesh(pen_ring(rect, seed_of(label.text()))));
        painter.galley(at, label, d::STAMP);
        return;
    }
    if lit {
        painter.rect_filled(rect, 0, SHEET.hover);
    }
    painter.hline(
        rect.shrink(space::XS).x_range(),
        rect.bottom() - 1.0,
        Stroke::new(1.0, d::CONTROL_BORDER),
    );
    painter.galley(at, label, SHEET.text);
}

/// A number that is always the same for the same words: each option keeps its own ring.
fn seed_of(text: &str) -> u32 {
    text.bytes().fold(0x811C_9DC5, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

/// Points along a ring, and how far apart it starts and ends.
const RING_POINTS: usize = 96;
/// Width of the pen in the middle of the stroke, and of the soft edge on each side.
const PEN_W: f32 = 1.9;
const PEN_SOFT: f32 = 0.8;

/// The line a red pen leaves when it circles what lies in `rect`: one open stroke, a little over a
/// turn, that starts inside, ends outside and never closes. Between an ellipse and a rounded box,
/// so that a long label does not get pointed ends. `seed` changes the hand, not the shape.
fn pen_line(rect: Rect, seed: u32) -> Vec<Pos2> {
    use std::f32::consts::TAU;
    let pick = |k: u32| (seed.rotate_left(k * 7) & 0xFF) as f32 / 255.0;
    let half = rect.size() / 2.0 - vec2(1.5, 1.5);
    // The longer the label, the flatter the top and the foot; the ends stay round.
    let flat = 2.0 + 0.45 * (2.0 * half.x / half.y - 2.0).clamp(0.0, 8.0);
    let start = -0.17 * TAU + 0.05 * TAU * pick(0);
    let turn = TAU * (1.07 + 0.05 * pick(1));
    let (p1, p2) = (TAU * pick(2), TAU * pick(3));
    // A slight slant, less on a long label: its ends must not come over the words.
    let tilt = (0.012 + 0.012 * pick(4)).min(1.2 / half.x);
    let at = |s: f32| {
        // Against the clock, as a right hand does.
        let t = start - turn * s;
        let (sin, cos) = t.sin_cos();
        let x = cos.signum() * cos.abs().powf(2.0 / flat);
        let y = sin.signum() * sin.abs().powf(2.0 / 2.7);
        let shake = 0.45 * (2.0 * t + p1).sin() + 0.35 * (3.0 * t + p2).sin();
        // From just inside to just outside.
        let out = shake - 1.3 + 2.6 * s;
        let p = vec2(x * (half.x + out), y * (half.y + out * 0.8));
        rect.center() + vec2(p.x + p.y * tilt, p.y - p.x * tilt)
    };
    // The curve runs fast over the flat parts: spread the points evenly along it.
    let fine: Vec<Pos2> = (0..=4 * RING_POINTS)
        .map(|k| at(k as f32 / (4 * RING_POINTS) as f32))
        .collect();
    let mut run = vec![0.0];
    for w in fine.windows(2) {
        run.push(run[run.len() - 1] + w[0].distance(w[1]));
    }
    let whole = run[run.len() - 1];
    let mut i = 0;
    (0..=RING_POINTS)
        .map(|k| {
            let want = whole * k as f32 / RING_POINTS as f32;
            while i + 2 < run.len() && run[i + 1] < want {
                i += 1;
            }
            let step = (run[i + 1] - run[i]).max(f32::EPSILON);
            fine[i].lerp(fine[i + 1], ((want - run[i]) / step).clamp(0.0, 1.0))
        })
        .collect()
}

/// [`pen_line`] as ink: thin where the pen lands and lifts, fuller between.
fn pen_ring(rect: Rect, seed: u32) -> Mesh {
    let line = pen_line(rect, seed);
    let last = line.len() - 1;
    let mut mesh = Mesh::default();
    mesh.reserve_vertices(4 * line.len());
    mesh.reserve_triangles(6 * last);
    let phase = (seed & 0xFF) as f32;
    for (k, p) in line.iter().enumerate() {
        let along = line[(k + 1).min(last)] - line[k.saturating_sub(1)];
        let side = along.normalized().rot90();
        let s = k as f32 / last as f32;
        let landing = (s / 0.10).min((1.0 - s) / 0.16).min(1.0);
        let press = 1.0 + 0.16 * (11.0 * s + phase).sin();
        let core = PEN_W * press * (0.35 + 0.65 * landing) / 2.0;
        for (off, c) in [
            (-core - PEN_SOFT, Color32::TRANSPARENT),
            (-core, d::STAMP),
            (core, d::STAMP),
            (core + PEN_SOFT, Color32::TRANSPARENT),
        ] {
            mesh.colored_vertex(*p + side * off, c);
        }
        if k > 0 {
            let b = 4 * k as u32;
            for j in 0..3 {
                mesh.add_triangle(b - 4 + j, b - 3 + j, b + j);
                mesh.add_triangle(b - 3 + j, b + j, b + j + 1);
            }
        }
    }
    mesh
}

/// Distance between the strokes of a hatched bar, and their width.
const HATCH_STEP: f32 = 4.0;
const HATCH_W: f32 = 1.4;

/// A bar hatched as with a pen: `fill` with slanted lighter strokes. One mesh.
pub fn hatched_bar(ui: &Ui, rect: Rect, fill: Color32) {
    if rect.width() < 0.5 || !ui.is_rect_visible(rect) {
        return;
    }
    let light = if fill == d::INK_HEADING {
        d::INK_HEADING_HATCH
    } else if fill == d::STAMP {
        d::STAMP_HATCH
    } else {
        lerp_color(fill, d::PAPER, 0.4)
    };
    ui.painter().add(Shape::mesh(hatch(rect, fill, light)));
}

fn hatch(rect: Rect, fill: Color32, light: Color32) -> Mesh {
    let slant = rect.height();
    // A stroke keeps inside the bar: the first starts at its left, the last ends at its right.
    let room = rect.width() - slant - HATCH_W;
    let strokes = if room < 0.0 {
        0
    } else {
        (room / HATCH_STEP) as usize + 1
    };
    let mut mesh = Mesh::default();
    mesh.reserve_vertices(4 * (strokes + 1));
    mesh.reserve_triangles(2 * (strokes + 1));
    let mut quad = |corners: [Pos2; 4], c: Color32| {
        let base = mesh.vertices.len() as u32;
        for p in corners {
            mesh.colored_vertex(p, c);
        }
        mesh.add_triangle(base, base + 1, base + 2);
        mesh.add_triangle(base, base + 2, base + 3);
    };
    quad(
        [
            rect.left_top(),
            rect.right_top(),
            rect.right_bottom(),
            rect.left_bottom(),
        ],
        fill,
    );
    for k in 0..strokes {
        let x = rect.left() + k as f32 * HATCH_STEP;
        quad(
            [
                pos2(x + slant, rect.top()),
                pos2(x + slant + HATCH_W, rect.top()),
                pos2(x + HATCH_W, rect.bottom()),
                pos2(x, rect.bottom()),
            ],
            light,
        );
    }
    mesh
}

/// The lines around a total: one above, two below. They lie on the edges of `rect`.
pub fn total_lines(ui: &Ui, rect: Rect) {
    let painter = ui.painter();
    for (y, width) in [
        (rect.top(), 1.2),
        (rect.bottom() - 1.5, 1.0),
        (rect.bottom() + 1.0, 1.0),
    ] {
        painter.hline(rect.x_range(), y, Stroke::new(width, d::INK));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surface::{NIGHT, PAPER, ink, set_night};

    fn context() -> egui::Context {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        run(&ctx, |_| {});
        ctx
    }

    fn run(ctx: &egui::Context, add: impl FnMut(&mut Ui)) {
        ctx.run_ui(egui::RawInput::default(), add)
            .textures_delta
            .clear();
    }

    /// Everything is on paper but what asks for the night, which stays in its own `Ui`.
    #[test]
    fn night_does_not_leak() {
        let ctx = context();
        run(&ctx, |ui| {
            assert_eq!(*ink(ui), PAPER);
            ui.scope(|ui| {
                set_night(ui);
                assert_eq!(*ink(ui), NIGHT);
                ui.horizontal(|ui| assert_eq!(*ink(ui), NIGHT, "a child inherits it"));
                egui::Area::new(egui::Id::unique("a window")).show(ui.ctx(), |ui| {
                    assert_eq!(*ink(ui), PAPER, "a layer does not")
                });
            });
            assert_eq!(*ink(ui), PAPER, "nor what comes after");
        });
    }

    /// The pen goes round the label without touching it, hardly leaves its place, and does not
    /// close; the same words always get the same ring.
    #[test]
    fn a_pen_ring_goes_round_and_stays_open() {
        for (k, w) in [60.0, 95.0, 160.0, 260.0].into_iter().enumerate() {
            let rect = Rect::from_min_size(pos2(20.0, 20.0), vec2(w, 28.0));
            // Where the letters are: the line of text is taller than they.
            let label = rect.shrink2(vec2(space::LG, 7.0));
            for word in ["Histórico", "Regra histórica", "Attack", "É"] {
                let seed = seed_of(word);
                let line = pen_line(rect, seed);
                assert_eq!(line, pen_line(rect, seed));
                for p in &line {
                    assert!(!label.contains(*p), "{word} {k}: {p:?} on the label");
                    assert!(rect.expand(3.0).contains(*p), "{word} {k}: {p:?} far off");
                }
                let gap = line[0].distance(line[line.len() - 1]);
                assert!(gap > 2.0, "{word} {k}: closed, {gap}");
                // All four sides.
                let at = Rect::from_points(&line);
                assert!(at.contains_rect(label), "{word} {k}: {at:?}");
                assert!(pen_ring(rect, seed).is_valid());
            }
        }
    }

    #[test]
    fn tabs_fit_a_narrow_strip_and_keep_their_places() {
        let ctx = context();
        let options: Vec<(usize, String)> = [
            "Orçamento",
            "Obras",
            "Moeda e dívida",
            "Dívidas entre governos",
            "Comércio",
            "Leis",
            "Forças",
        ]
        .iter()
        .enumerate()
        .map(|(k, s)| (k, (*s).to_owned()))
        .collect();
        // The narrowest the government window gets, and its usual size.
        for width in [720.0, 1040.0] {
            let folder = Folder::of(Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 420.0)));
            run(&ctx, |ui| {
                let keys = [vec2(20.0, 13.0); 7];
                let first = tabs(ui, folder.tabs, &mut 0, &options, &keys);
                let other = tabs(ui, folder.tabs, &mut 3, &options, &keys);
                assert_eq!(first.rects, other.rects, "the row moves with the open page");
                let last = first.rects.last().unwrap().right();
                assert!(last <= folder.sheet.right(), "{last} at {width}");
                // The shortcuts lie inside their tabs, where there is room for them.
                assert_eq!(first.keys.is_some(), width > 1000.0, "{width}");
                for (slot, tab) in first.keys.iter().flatten().zip(&first.rects) {
                    assert!(tab.contains_rect(*slot), "{slot:?} in {tab:?}");
                }
            });
        }
    }

    #[test]
    fn a_page_tells_what_it_hides() {
        assert_eq!(hidden(0.0, 300.0, 400.0), (0.0, 0.0));
        assert_eq!(hidden(0.0, 500.0, 400.0), (0.0, 100.0));
        assert_eq!(hidden(100.0, 500.0, 400.0), (100.0, 0.0));
        let ctx = context();
        run(&ctx, |ui| {
            page_begin(ui);
            assert_eq!(page_need(ui), None);
            let top = ui.cursor().top();
            ui.scope(|ui| {
                ui.set_max_height(100.0);
                scroll(ui, "short", true, |ui| {
                    ui.allocate_space(vec2(50.0, 40.0));
                });
            });
            let short = page_need(ui).unwrap();
            assert!(short - top < 100.0, "{short} from {top}");
            scroll(ui, "itself", false, |ui| {
                ui.allocate_space(vec2(50.0, 9000.0));
            });
            assert_eq!(page_need(ui), Some(short), "fits itself");
            scroll(ui, "long", true, |ui| {
                ui.allocate_space(vec2(50.0, 9000.0));
            });
            assert!(page_need(ui).unwrap() >= top + 9000.0);
        });
    }

    #[test]
    fn a_hatched_bar_keeps_inside_its_rectangle() {
        for w in [1.0, 6.0, 7.5, 80.0, 300.0] {
            let rect = Rect::from_min_size(pos2(10.0, 10.0), vec2(w, 7.0));
            let mesh = hatch(rect, d::STAMP, d::STAMP_HATCH);
            assert!(mesh.is_valid());
            assert!(rect.expand(0.01).contains_rect(mesh.calc_bounds()), "{w}");
        }
    }
}
