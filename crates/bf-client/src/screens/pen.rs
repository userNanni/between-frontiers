//! Drawing over the map: paints the drawings, the text being written and the toolbar. The model
//! is [`crate::pen`].

use bf_i18n::I18n;
use bf_ui_kit::theme::sans_semibold;
use bf_ui_kit::tokens::{color, radius, space};
use bf_ui_kit::{Icon, icon_button};
use egui::{Color32, Context, Pos2, Rect, Sense, Stroke, Ui, Vec2};

use crate::keys::{self, id};
use crate::map::Camera;
use crate::pen::{Item, LASER_SECS, Pen, REACH, Shape, Tool};

/// The drawings' colours: ink, red, blue and amber, told apart from one another and from the
/// map's pastels.
pub const COLORS: [Color32; 4] = [
    Color32::from_rgb(0x1E, 0x1B, 0x18),
    Color32::from_rgb(0xC0, 0x28, 0x1E),
    Color32::from_rgb(0x1F, 0x5A, 0xA8),
    Color32::from_rgb(0xE3, 0xA0, 0x08),
];
const COLOR_NAMES: [&str; 4] = [
    "pen-color-ink",
    "pen-color-red",
    "pen-color-blue",
    "pen-color-amber",
];
/// Light edge around arrows and letters, for dark countries.
const EDGE: Color32 = Color32::from_rgb(0xF6, 0xEF, 0xDF);

/// Side of the button that opens the mode, beside the map mode picker.
pub const BUTTON: f32 = 40.0;
const TOOL: f32 = 34.0;
const SWATCH: f32 = 26.0;
const GAP: f32 = 4.0;
const PAD: f32 = 8.0;

fn tool_face(tool: Tool) -> (Icon, &'static str) {
    match tool {
        Tool::Move => (Icon::Hand, "pen-tool-move"),
        Tool::Pen => (Icon::Pen, "pen-tool-pen"),
        Tool::Marker => (Icon::Marker, "pen-tool-marker"),
        Tool::Arrow => (Icon::Arrow, "pen-tool-arrow"),
        Tool::Text => (Icon::Text, "pen-tool-text"),
        Tool::Eraser => (Icon::Eraser, "pen-tool-eraser"),
        Tool::Laser => (Icon::Laser, "pen-tool-laser"),
    }
}

/// The keys of the mode, while it is on.
pub fn commands(ctx: &Context, pen: &mut Pen) {
    for (tool, cmd) in Tool::ALL.into_iter().zip(id::PEN_TOOLS) {
        if keys::fired(ctx, cmd) {
            pen.pick(tool);
        }
    }
    for (i, cmd) in id::PEN_COLORS.into_iter().enumerate() {
        if keys::fired(ctx, cmd) {
            pen.set_color(i);
        }
    }
    if keys::fired(ctx, id::PEN_UNDO) {
        pen.undo();
    }
    if keys::fired(ctx, id::PEN_REDO) {
        pen.redo();
    }
    if keys::fired(ctx, id::PEN_CLEAR) {
        pen.clear();
    }
}

/// Paints the drawings on the map in `rect`. Costs nothing with none.
pub fn paint(ui: &Ui, rect: Rect, camera: &Camera, pen: &mut Pen) {
    let zoom = camera.zoom;
    let painter = ui.painter().with_clip_rect(rect);
    let seen = Rect::from_min_max(
        camera.to_texel(rect, rect.min),
        camera.to_texel(rect, rect.max),
    );
    for item in pen.items() {
        if item.bounds(zoom).intersects(seen) {
            paint_item(&painter, rect, camera, item);
        }
    }
    if let Some(draft) = pen.draft(zoom) {
        paint_item(&painter, rect, camera, &draft);
    }
    let tint = COLORS[pen.color()];
    let now = ui.input(|i| i.time);
    let trail: Vec<(Pos2, f32)> = pen
        .laser(now)
        .map(|(p, age)| (camera.to_screen(rect, p), 1.0 - (age / LASER_SECS) as f32))
        .collect();
    if !trail.is_empty() {
        for w in trail.windows(2) {
            let life = w[1].1;
            for (width, alpha) in [(9.0, 0.25), (3.5, 0.95)] {
                painter.line_segment(
                    [w[0].0, w[1].0],
                    Stroke::new(width * life.max(0.2), tint.gamma_multiply(alpha * life)),
                );
            }
        }
        ui.ctx().request_repaint();
    }
}

fn paint_item(painter: &egui::Painter, rect: Rect, camera: &Camera, item: &Item) {
    let to = |p: Pos2| camera.to_screen(rect, p);
    let size = item.scale.at(camera.zoom);
    let tint = COLORS[item.color];
    match &item.shape {
        Shape::Stroke { points, marker } => {
            let tint = if *marker {
                tint.gamma_multiply(0.42)
            } else {
                tint
            };
            let line: Vec<Pos2> = points.iter().map(|p| to(*p)).collect();
            if let [first, .., last] = line.as_slice() {
                // Round ends; the highlighter's stay flat, or they would show twice as dark.
                if !marker {
                    painter.circle_filled(*first, size / 2.0, tint);
                    painter.circle_filled(*last, size / 2.0, tint);
                }
                painter.add(egui::Shape::line(line, Stroke::new(size, tint)));
            } else if let [dot] = line.as_slice() {
                painter.circle_filled(*dot, size * 0.7, tint);
            }
        }
        Shape::Arrow { from, to: tip } => {
            let (a, b) = (to(*from), to(*tip));
            let along = (b - a).normalized();
            let head = (size * 4.5).min(a.distance(b) * 0.6);
            for (extra, tint) in [(1.5, EDGE), (0.0, tint)] {
                let neck = b - along * head * 0.8;
                painter.circle_filled(a, size / 2.0 + extra, tint);
                painter.line_segment([a, neck], Stroke::new(size + extra * 2.0, tint));
                let side = along.rot90() * (head * 0.45 + extra);
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        b + along * extra * 2.0,
                        b - along * (head + extra) + side,
                        b - along * (head + extra) - side,
                    ],
                    tint,
                    Stroke::NONE,
                ));
            }
        }
        Shape::Text { at, text, .. } => {
            let galley = painter.layout_no_wrap(text.clone(), sans_semibold(size.round()), tint);
            let at = to(*at);
            for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                painter.galley_with_override_text_color(
                    at + Vec2::new(x, y) * 1.2,
                    galley.clone(),
                    EDGE,
                );
            }
            painter.galley(at, galley, tint);
        }
    }
}

/// The field of the text being written, on the map. Enter, Escape or a click outside ends it.
pub fn text_field(ui: &mut Ui, rect: Rect, camera: &Camera, i18n: &I18n, pen: &mut Pen) {
    let Some(w) = &mut pen.writing else {
        return;
    };
    let size = w.scale.at(camera.zoom).round();
    let at = camera.to_screen(rect, w.at);
    let field = Rect::from_min_size(
        at - Vec2::new(6.0, 4.0),
        Vec2::new(size * (w.wide + 2.0).max(8.0) + 12.0, size * 1.3 + 8.0),
    );
    let tint = COLORS[w.color];
    let letters = field.shrink2(Vec2::new(6.0, 4.0));
    let out = super::region(ui, letters, |ui| {
        ui.painter().rect(
            field,
            radius::SM,
            EDGE,
            Stroke::new(1.5, tint),
            egui::StrokeKind::Outside,
        );
        egui::TextEdit::singleline(&mut w.text)
            .id(ui.make_persistent_id("pen-text"))
            .frame(egui::Frame::NONE)
            .margin(egui::Margin::ZERO)
            .font(sans_semibold(size))
            .text_color(tint)
            .hint_text(i18n.tr("pen-text-hint"))
            .desired_width(letters.width())
            .show(ui)
    });
    w.wide = out.galley.size().x / size;
    if w.fresh {
        w.fresh = false;
        out.response.request_focus();
    } else if out.response.lost_focus() || !out.response.has_focus() {
        pen.commit_text();
    }
}

/// The pointer's shape for the tool in hand, over the map.
pub fn cursor(ui: &Ui, rect: Rect, camera: &Camera, pen: &Pen, hover: Option<Pos2>) {
    use egui::CursorIcon as C;
    let Some(p) = hover else {
        return;
    };
    let icon = match pen.tool {
        Tool::Move if pen.over_item(p, camera.zoom) => C::Move,
        Tool::Move if ui.input(|i| i.pointer.primary_down()) => C::Grabbing,
        Tool::Move => C::Grab,
        Tool::Text => C::Text,
        Tool::Eraser => {
            let at = camera.to_screen(rect, p);
            let painter = ui.painter().with_clip_rect(rect);
            painter.circle(
                at,
                REACH,
                EDGE.gamma_multiply(0.5),
                Stroke::new(1.5, COLORS[0]),
            );
            C::None
        }
        Tool::Laser => {
            let at = camera.to_screen(rect, p);
            let painter = ui.painter().with_clip_rect(rect);
            let tint = COLORS[pen.color()];
            painter.circle_filled(at, 8.0, tint.gamma_multiply(0.3));
            painter.circle_filled(at, 4.0, tint);
            C::None
        }
        _ => C::Crosshair,
    };
    ui.ctx().set_cursor_icon(icon);
}

/// The button that turns the mode on and off; true when used.
pub fn button(ui: &mut Ui, rect: Rect, i18n: &I18n, on: bool) -> bool {
    super::region(ui, rect, |ui| {
        let tip = keys::tip(ui.ctx(), &i18n.tr("pen-button-tip"), id::PEN);
        let r = icon_button(ui, Icon::Pen, rect.width(), &tip, on);
        keys::badge(ui, r.rect, id::PEN);
        keys::pressed(ui, id::PEN, &r)
    })
}

/// Size of the toolbar.
pub fn bar_size() -> Vec2 {
    // Tools, colours, then undo, redo, erase everything and the way out.
    let tools = Tool::ALL.len() as f32 * (TOOL + GAP);
    let colors = COLORS.len() as f32 * (SWATCH + GAP);
    let rest = 4.0 * (TOOL + GAP);
    Vec2::new(
        PAD * 2.0 + tools + colors + rest + space::MD * 2.0 - GAP,
        TOOL + PAD * 2.0,
    )
}

/// Where the toolbar goes: at the bottom, centred in what the HUD's panels leave free there.
/// With no room for it, centred on the screen, over them.
pub fn bar_place(screen: Rect, panels: impl IntoIterator<Item = Rect>) -> Rect {
    let size = bar_size();
    let margin = crate::hud::GAP;
    let y = screen.bottom() - margin - size.y;
    let (mut left, mut right) = (screen.left() + margin, screen.right() - margin);
    for r in panels {
        if r.bottom() <= y || r.top() >= y + size.y {
            continue;
        }
        if r.center().x < screen.center().x {
            left = left.max(r.right() + margin);
        } else {
            right = right.min(r.left() - margin);
        }
    }
    let half = size.x / 2.0;
    let x = if right - left >= size.x {
        screen.center().x.clamp(left + half, right - half)
    } else {
        screen.center().x
    };
    Rect::from_min_size(Pos2::new(x - half, y), size)
}

/// The toolbar in `rect`.
pub fn bar(ui: &mut Ui, rect: Rect, i18n: &I18n, pen: &mut Pen) {
    // Drawing does not go through it.
    ui.interact(
        rect,
        ui.make_persistent_id("pen-bar-block"),
        Sense::click_and_drag(),
    );
    super::frame(ui, rect, "pen-bar");
    let mut x = rect.left() + PAD;
    let y = rect.center().y;
    let mut next = |w: f32| {
        let r = Rect::from_min_size(Pos2::new(x, y - w / 2.0), Vec2::splat(w));
        x += w + GAP;
        r
    };
    let tools: Vec<Rect> = Tool::ALL.iter().map(|_| next(TOOL)).collect();
    let colors: Vec<Rect> = COLORS
        .iter()
        .map(|_| next(SWATCH).translate(Vec2::new(space::MD, 0.0)))
        .collect();
    let rest: Vec<Rect> = (0..4)
        .map(|_| next(TOOL).translate(Vec2::new(space::MD * 2.0, 0.0)))
        .collect();
    let command =
        |ui: &mut Ui, r: Rect, icon: Icon, text: &str, cmd: &'static str, on: bool, live: bool| {
            super::region(ui, r, |ui| {
                ui.add_enabled_ui(live, |ui| {
                    let tip = keys::tip(ui.ctx(), &i18n.tr(text), cmd);
                    let resp = icon_button(ui, icon, r.width(), &tip, on);
                    // The redo's keys are wider than its button and would cover the undo's; the
                    // tip has them.
                    if cmd != id::PEN_REDO {
                        keys::badge(ui, resp.rect, cmd);
                    }
                    keys::pressed(ui, cmd, &resp)
                })
                .inner
            })
        };
    for ((tool, r), cmd) in Tool::ALL.into_iter().zip(tools).zip(id::PEN_TOOLS) {
        let (icon, text) = tool_face(tool);
        if command(ui, r, icon, text, cmd, pen.tool == tool, true) {
            pen.pick(tool);
        }
    }
    let live = pen.tool.has_color();
    for (i, (r, cmd)) in colors.into_iter().zip(id::PEN_COLORS).enumerate() {
        let sense = if live { Sense::click() } else { Sense::hover() };
        let resp = ui.interact(r, ui.make_persistent_id(("pen-color", i)), sense);
        let name = i18n.tr(COLOR_NAMES[i]);
        let on = live && pen.color() == i;
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, live, on, name.clone()));
        let fade = if live { 1.0 } else { 0.35 };
        let p = ui.painter();
        // The ink is as dark as the bar: a light ring sets every colour apart from it.
        p.circle(
            r.center(),
            SWATCH / 2.0 - 5.0,
            COLORS[i].gamma_multiply(fade),
            Stroke::new(1.5, EDGE.gamma_multiply(0.7 * fade)),
        );
        if on || resp.has_focus() || (live && resp.hovered()) {
            let ring = if on {
                color::ACCENT
            } else {
                color::BORDER_STRONG
            };
            p.circle_stroke(r.center(), SWATCH / 2.0 - 1.0, Stroke::new(2.0, ring));
        }
        let tip = keys::tip(ui.ctx(), &name, cmd);
        let resp = resp
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(bf_ui_kit::tooltip_text(&tip));
        if live && keys::pressed(ui, cmd, &resp) {
            pen.set_color(i);
        }
    }
    let (undo, redo) = (pen.can_undo(), pen.can_redo());
    if command(
        ui,
        rest[0],
        Icon::Undo,
        "pen-undo",
        id::PEN_UNDO,
        false,
        undo,
    ) {
        pen.undo();
    }
    if command(
        ui,
        rest[1],
        Icon::Redo,
        "pen-redo",
        id::PEN_REDO,
        false,
        redo,
    ) {
        pen.redo();
    }
    let some = !pen.items().is_empty();
    if command(
        ui,
        rest[2],
        Icon::Trash,
        "pen-clear",
        id::PEN_CLEAR,
        false,
        some,
    ) {
        pen.clear();
    }
    let close = super::region(ui, rest[3], |ui| {
        let label = i18n.tr("pen-close");
        let tip = keys::tip(ui.ctx(), &label, id::BACK);
        bf_ui_kit::close_button(ui, &label, &tip).clicked()
    });
    if close {
        pen.leave();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_goes_between_the_panels() {
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0));
        let lens = Rect::from_min_size(Pos2::new(12.0, 668.0), Vec2::new(248.0, 40.0));
        let country = Rect::from_min_size(Pos2::new(888.0, 80.0), Vec2::new(380.0, 620.0));
        let top = Rect::from_min_size(Pos2::new(12.0, 12.0), Vec2::new(800.0, 110.0));
        let r = bar_place(screen, [lens, country, top]);
        assert!(!r.intersects(lens) && !r.intersects(country), "{r:?}");
        assert!(screen.contains_rect(r));
        // Nothing beside it: the middle of the screen.
        assert_eq!(bar_place(screen, [top]).center().x, 640.0);
    }
}
