//! The mid-century folder: a manila card around a sheet of paper, its pages as tabs along the top,
//! and what is written on the sheet (stamped headings, hatched bars, double lines under a total,
//! the choice in force circled in red). [`crate::surface::set_paper`] makes the shared components
//! write on it.
//!
//! Everything is painted as vectors, a mesh or two per piece: no texture, nothing kept between
//! frames. The sheet has no ruled lines, because figures scroll all over it.

use std::sync::Arc;

use egui::{
    Color32, CornerRadius, Galley, Mesh, Pos2, Rect, Response, RichText, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, epaint::EllipseShape, pos2, vec2,
};

use crate::components::lerp_color;
use crate::surface::PAPER as SHEET;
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
        self.sheet.shrink2(vec2(space::LG, space::SM + space::XXS))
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
        painter.rect_filled(self.sheet, 0, d::PAPER);
    }
}

/// The folder's tabs in `strip`, left to right, the open one running into the sheet under it.
/// Returns whether the page changed and where each tab is (for key tips).
pub fn tabs<T: PartialEq + Clone>(
    ui: &mut Ui,
    strip: Rect,
    value: &mut T,
    options: &[(T, String)],
) -> (bool, Vec<Rect>) {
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
    let pad = ((strip.width() - written - TAB_GAP * (n - 1.0)) / (2.0 * n))
        .clamp(TAB_PAD_MIN, TAB_PAD)
        .floor();
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(strip)
            .layout(egui::Layout::left_to_right(egui::Align::Min)),
        |ui| {
            ui.spacing_mut().item_spacing.x = TAB_GAP;
            let open_now = value.clone();
            for ((option, label), galley) in options.iter().zip(labels) {
                let open = open_now == *option;
                let size = vec2(galley.size().x + 2.0 * pad, strip.height());
                let (id, rect) = ui.allocate_space(size);
                // What lies under the window (the map) does not see the pointer through a tab.
                ui.interact(rect, id.with("block"), Sense::CLICK | Sense::DRAG);
                let response = ui.interact(rect, id, Sense::click());
                rects.push(rect);
                response.widget_info(|| {
                    egui::WidgetInfo::selected(egui::Role::RadioButton, true, open, label)
                });
                let lit = response.hovered() || response.has_focus();
                paint_tab(ui, rect, galley, open, lit);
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
    (changed, rects)
}

fn paint_tab(ui: &Ui, rect: Rect, label: Arc<Galley>, open: bool, lit: bool) {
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
    painter.galley(at.center() - label.size() / 2.0, label, d::INK);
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
        // Two turns of the pen that do not quite meet.
        let radius = rect.size() / 2.0 - vec2(1.0, 1.5);
        for (off, grow, width) in [(vec2(0.0, 0.0), 0.0, 1.4), (vec2(0.6, 0.8), 0.5, 0.8)] {
            painter.add(EllipseShape {
                center: rect.center() + off,
                radius: radius + Vec2::splat(grow),
                fill: Color32::TRANSPARENT,
                stroke: Stroke::new(width, d::STAMP),
                angle: 0.0,
            });
        }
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
    use crate::surface::{DARK, PAPER, ink, set_paper};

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

    /// The dark surface is today's look, colour by colour, and paper stays in its own `Ui`.
    #[test]
    fn paper_does_not_leak() {
        let ctx = context();
        run(&ctx, |ui| {
            assert_eq!(*ink(ui), DARK);
            ui.scope(|ui| {
                set_paper(ui);
                assert_eq!(*ink(ui), PAPER);
                ui.horizontal(|ui| assert_eq!(*ink(ui), PAPER, "a child inherits it"));
                egui::ScrollArea::vertical()
                    .show(ui, |ui| assert_eq!(*ink(ui), PAPER, "so does what scrolls"));
                egui::Area::new(egui::Id::unique("another window")).show(ui.ctx(), |ui| {
                    assert_eq!(*ink(ui), DARK, "a layer does not")
                });
            });
            assert_eq!(*ink(ui), DARK, "nor what comes after");
        });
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
                let (_, first) = tabs(ui, folder.tabs, &mut 0, &options);
                let (_, other) = tabs(ui, folder.tabs, &mut 3, &options);
                assert_eq!(first, other, "the row moves with the open page");
                let last = first.last().unwrap().right();
                assert!(last <= folder.sheet.right(), "{last} at {width}");
            });
        }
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
