//! Components. Each one paints itself from the tokens; screens compose these and nothing else.

use egui::{
    Color32, CornerRadius, FontId, Frame, Margin, Rect, Response, RichText, Sense, Stroke,
    StrokeKind, TextFormat, Ui, Vec2, WidgetText, text::LayoutJob,
};

use crate::surface::{figure, ink, on_paper};
use crate::texture::{Grain, grain_shape, paint_grain};
use crate::theme::{sans, sans_medium, sans_semibold, serif, serif_medium, stamp};
use crate::tokens::{color, control, dossier, motion, radius, shadow, size, space};

pub(crate) fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

// ---------------------------------------------------------------------------------------------
// Text

/// Large serif title of a screen, e.g. the game name on the main menu.
pub fn display(ui: &mut Ui, text: &str) -> Response {
    ui.label(
        RichText::new(text)
            .font(serif(size::DISPLAY))
            .color(ink(ui).text),
    )
}

pub fn title(ui: &mut Ui, text: &str) -> Response {
    if on_paper(ui) {
        return crate::dossier::stamped_title(ui, text);
    }
    ui.label(
        RichText::new(text)
            .font(serif(size::TITLE))
            .color(ink(ui).text),
    )
}

pub fn heading(ui: &mut Ui, text: &str) -> Response {
    if on_paper(ui) {
        return crate::dossier::section(ui, text);
    }
    ui.label(
        RichText::new(text)
            .font(serif_medium(size::HEADING))
            .color(ink(ui).text),
    )
}

pub fn body(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        egui::Label::new(
            RichText::new(text)
                .font(sans(size::BODY))
                .color(ink(ui).text),
        )
        .wrap(),
    )
}

pub fn muted(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        egui::Label::new(
            RichText::new(text)
                .font(sans(size::BODY))
                .color(ink(ui).text_muted),
        )
        .wrap(),
    )
}

pub fn small(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        egui::Label::new(
            RichText::new(text)
                .font(sans(size::SMALL))
                .color(ink(ui).text_muted),
        )
        .wrap(),
    )
}

/// A text that leads to another screen, tab or place on the map: accent and underlined, for the
/// accent alone is also the colour of headings and notes. A screen reader hears a button, as it opens
/// no page of its own. What acts where it stands is a [`Button`].
pub fn link(ui: &mut Ui, text: &str) -> Response {
    let color = ink(ui).accent;
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), sans_medium(size::SMALL), color);
    let pad = Vec2::new(0.0, space::XS);
    let (rect, response) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, text));
    if ui.is_rect_visible(rect) {
        let at = rect.shrink2(pad);
        // Heavier under the pointer; the focus of the keyboard has the ring of a button.
        let line = if response.hovered() { 2.0 } else { 1.0 };
        ui.painter()
            .hline(at.x_range(), at.bottom(), Stroke::new(line, color));
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect.expand2(Vec2::new(space::XS, 0.0)),
                radius::SM,
                Stroke::new(1.5, color),
                StrokeKind::Inside,
            );
        }
        ui.painter().galley(at.min, galley, color);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn error_text(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        egui::Label::new(
            RichText::new(text)
                .font(sans(size::SMALL))
                .color(ink(ui).danger),
        )
        .wrap(),
    )
}

/// Upper-case, letter-spaced label above a group or a field.
pub fn caption(ui: &mut Ui, text: &str) -> Response {
    ui.label(caption_job(text, ink(ui).text_faint))
}

pub fn caption_job(text: &str, color: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.append(
        &text.to_uppercase(),
        0.0,
        TextFormat {
            font_id: sans_semibold(size::CAPTION),
            color,
            extra_letter_spacing: 1.2,
            ..Default::default()
        },
    );
    job
}

// ---------------------------------------------------------------------------------------------
// Surfaces

/// A panel laid over the map: sidebars, menus, dialogs.
pub fn overlay_frame() -> Frame {
    Frame::new()
        .fill(color::SURFACE_OVERLAY)
        .stroke(Stroke::new(1.0, dossier::FOLDER_EDGE))
        .corner_radius(dossier::RADIUS_HUD)
        .inner_margin(Margin::same(space::XL as i8))
        .shadow(shadow::DOSSIER)
}

/// [`overlay_frame`] around `add`, with the grain of the paper.
pub fn overlay<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    grained(ui, space::XL, add)
}

/// A slip of the same paper with a narrow margin, for what opens beside a place on the map.
pub fn slip<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    grained(ui, space::MD, add)
}

fn grained<R>(ui: &mut Ui, margin: f32, add: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    // The size is known only after the content, and the grain goes under it.
    let frame = overlay_frame().inner_margin(Margin::same(margin as i8));
    frame.show(ui, |ui| {
        let under = ui.painter().add(egui::Shape::Noop);
        let out = add(ui);
        let rect = ui.min_rect().expand(margin);
        let grain = grain_shape(ui, rect, dossier::RADIUS_HUD, Grain::Paper);
        ui.painter().set(under, grain);
        out
    })
}

/// A card inside a panel: a slip of paper lying on the sheet, with cut corners and no outline.
pub fn card_frame() -> Frame {
    Frame::new()
        .fill(color::SURFACE_RAISED)
        .shadow(shadow::SLIP)
        .inner_margin(Margin::same(space::LG as i8))
}

/// Edge-to-edge bar (top bar, sidebar body) without rounded corners.
pub fn bar_frame() -> Frame {
    Frame::new()
        .fill(color::SURFACE_OVERLAY)
        .stroke(Stroke::new(1.0, color::BORDER))
        .inner_margin(Margin::symmetric(space::LG as i8, space::SM as i8))
}

pub fn divider(ui: &mut Ui) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0, ink(ui).border);
}

/// A colour square, e.g. a country's map colour.
pub fn swatch(ui: &mut Ui, fill: Color32, side: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
    ui.painter().rect(
        rect,
        radius::SM,
        fill,
        Stroke::new(1.0, color::KEYLINE),
        StrokeKind::Inside,
    );
    response
}

/// Small label, e.g. a country status: stamped on paper, a filled chip elsewhere.
pub fn badge(ui: &mut Ui, text: &str, tone: Tone) -> Response {
    let (fg, bg) = match tone {
        Tone::Neutral => (ink(ui).text_muted, ink(ui).hover),
        Tone::Accent => (ink(ui).accent, ink(ui).accent_soft),
        Tone::Danger => (ink(ui).danger, ink(ui).danger_soft),
    };
    let stamped = on_paper(ui);
    let font = if stamped {
        stamp(size::SMALL)
    } else {
        sans_medium(size::SMALL)
    };
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, fg);
    let size = galley.size() + Vec2::new(space::SM * 2.0, space::XS * 2.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    if stamped {
        let line = Stroke::new(1.2, fg);
        ui.painter()
            .rect_stroke(rect, radius::XS, line, StrokeKind::Inside);
    } else {
        ui.painter().rect_filled(rect, radius::SM, bg);
    }
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, fg);
    response
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Accent,
    Danger,
}

// ---------------------------------------------------------------------------------------------
// Buttons

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    /// The one action the screen is about.
    Primary,
    Secondary,
    /// Quiet action in a list of menu entries.
    Ghost,
    Danger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonSize {
    Large,
    Medium,
    Small,
}

#[must_use]
pub struct Button<'a> {
    label: &'a str,
    detail: Option<&'a str>,
    variant: Variant,
    size: ButtonSize,
    enabled: bool,
    width: Option<f32>,
    align_left: bool,
}

impl<'a> Button<'a> {
    pub fn new(label: &'a str, variant: Variant) -> Self {
        Self {
            label,
            detail: None,
            variant,
            size: ButtonSize::Medium,
            enabled: true,
            width: None,
            align_left: false,
        }
    }

    pub fn primary(label: &'a str) -> Self {
        Self::new(label, Variant::Primary)
    }

    pub fn secondary(label: &'a str) -> Self {
        Self::new(label, Variant::Secondary)
    }

    pub fn ghost(label: &'a str) -> Self {
        Self::new(label, Variant::Ghost)
    }

    pub fn danger(label: &'a str) -> Self {
        Self::new(label, Variant::Danger)
    }

    /// A second, smaller line under the label.
    pub fn detail(mut self, detail: Option<&'a str>) -> Self {
        self.detail = detail;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Fixed width; `f32::INFINITY` fills the available width.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn align_left(mut self) -> Self {
        self.align_left = true;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let (height, font) = match self.size {
            ButtonSize::Large => (control::HEIGHT_LG, sans_semibold(size::BODY_LG)),
            ButtonSize::Medium => (control::HEIGHT_MD, sans_medium(size::BODY)),
            ButtonSize::Small => (control::HEIGHT_SM, sans_medium(size::SMALL)),
        };
        let height = if self.detail.is_some() {
            height + 16.0
        } else {
            height
        };
        let pad = if self.size == ButtonSize::Small {
            space::MD
        } else {
            space::LG + 4.0
        };

        let mut label =
            ui.painter()
                .layout_no_wrap(self.label.to_owned(), font.clone(), Color32::PLACEHOLDER);
        // In a column, a label wider than the column wraps instead of running over what is
        // beside it; the button grows by the extra lines.
        let mut extra_h = 0.0;
        let room = ui.available_width() - pad * 2.0;
        if self.width.is_none()
            && !ui.layout().is_horizontal()
            && label.size().x > room
            && room > 4.0 * pad
        {
            let one_line = label.size().y;
            label = ui
                .painter()
                .layout(self.label.to_owned(), font, Color32::PLACEHOLDER, room);
            extra_h = label.size().y - one_line;
        }
        let detail = self.detail.map(|d| {
            ui.painter()
                .layout_no_wrap(d.to_owned(), sans(size::SMALL), Color32::PLACEHOLDER)
        });
        let content_w = label
            .size()
            .x
            .max(detail.as_ref().map_or(0.0, |d| d.size().x));
        let width = match self.width {
            Some(w) if w.is_infinite() => ui.available_width(),
            Some(w) => w,
            None => content_w + pad * 2.0,
        };
        let sense = if self.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height + extra_h), sense);
        let (enabled, label_text) = (self.enabled, self.label.to_owned());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, enabled, label_text.clone())
        });
        if !ui.is_rect_visible(rect) {
            return response;
        }

        let hover = ui.ctx().animate_bool_with_time(
            response.id,
            self.enabled && response.hovered(),
            motion::FAST,
        );
        let pressed = self.enabled && response.is_pointer_button_down_on();

        let (fill, fill_hover, stroke, text, sub) = match self.variant {
            Variant::Primary => (
                ink(ui).primary,
                ink(ui).primary_hover,
                Color32::TRANSPARENT,
                ink(ui).on_accent,
                ink(ui).on_accent.gamma_multiply(0.75),
            ),
            Variant::Secondary => (
                ink(ui).raised,
                ink(ui).hover,
                ink(ui).border_strong,
                ink(ui).text,
                ink(ui).text_muted,
            ),
            Variant::Ghost => (
                Color32::TRANSPARENT,
                ink(ui).hover,
                Color32::TRANSPARENT,
                ink(ui).text,
                ink(ui).text_muted,
            ),
            Variant::Danger => (
                ink(ui).danger_soft,
                lerp_color(ink(ui).danger_soft, ink(ui).danger, 0.25),
                ink(ui).danger,
                ink(ui).text,
                ink(ui).text_muted,
            ),
        };
        let mut fill = lerp_color(fill, fill_hover, hover);
        if pressed {
            fill = match self.variant {
                Variant::Primary => ink(ui).primary_pressed,
                _ => ink(ui).sunken,
            };
        }
        let (mut text, mut sub) = (text, sub);
        if !self.enabled {
            fill = match self.variant {
                Variant::Ghost => Color32::TRANSPARENT,
                _ => ink(ui).raised.gamma_multiply(0.6),
            };
            text = ink(ui).text_faint;
            sub = ink(ui).text_faint;
        }
        let stroke = if self.enabled && response.has_focus() {
            Stroke::new(1.5, ink(ui).accent)
        } else {
            Stroke::new(1.0, stroke)
        };
        ui.painter()
            .rect(rect, radius::MD, fill, stroke, StrokeKind::Inside);

        let total_h = label.size().y + detail.as_ref().map_or(0.0, |d| d.size().y + 2.0);
        let top = rect.center().y - total_h / 2.0;
        let x_of = |w: f32| {
            if self.align_left {
                rect.left() + pad
            } else {
                rect.center().x - w / 2.0
            }
        };
        let label_w = label.size().x;
        let label_h = label.size().y;
        ui.painter()
            .galley(egui::pos2(x_of(label_w), top), label, text);
        if let Some(d) = detail {
            let w = d.size().x;
            ui.painter()
                .galley(egui::pos2(x_of(w), top + label_h + 2.0), d, sub);
        }
        if self.enabled {
            response.on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            response
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Inputs

/// Labelled single-line text field. Escape only leaves the field: the field keeps the key
/// (egui would drop the focus before the game reads its keys, and the same Escape would close
/// the window around it), and lets go of the focus itself; a second Escape reaches the window.
pub fn text_field(ui: &mut Ui, value: &mut String, width: f32) -> Response {
    let frame = Frame::new()
        .fill(ink(ui).sunken)
        .stroke(Stroke::new(1.0, ink(ui).border_strong))
        .corner_radius(radius::MD)
        .inner_margin(Margin::symmetric(space::MD as i8, (space::SM + 1.0) as i8));
    let response = frame
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::singleline(value)
                    .font(sans(size::BODY))
                    .text_color(ink(ui).text)
                    .frame(Frame::NONE)
                    .desired_width(width - space::MD * 2.0)
                    .event_filter(ESCAPE_KEPT),
            )
        })
        .inner;
    leave_on_escape(ui, &response);
    response
}

/// What a text field keeps of the keyboard: the arrows to move in it, and Escape.
pub const ESCAPE_KEPT: egui::EventFilter = egui::EventFilter {
    horizontal_arrows: true,
    vertical_arrows: false,
    tab: false,
    escape: true,
};

/// A field that keeps Escape ([`ESCAPE_KEPT`]) lets go of the focus on it.
pub fn leave_on_escape(ui: &Ui, response: &Response) {
    if response.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        response.surrender_focus();
    }
}

/// A row of mutually exclusive options. Returns true when the value changed.
pub fn segmented<T: PartialEq + Clone>(
    ui: &mut Ui,
    value: &mut T,
    options: &[(T, String)],
) -> bool {
    segmented_rects(ui, value, options).0
}

/// [`segmented`], also returning where each option was drawn (for key tips over them).
pub fn segmented_rects<T: PartialEq + Clone>(
    ui: &mut Ui,
    value: &mut T,
    options: &[(T, String)],
) -> (bool, Vec<Rect>) {
    let mut changed = false;
    let mut rects = Vec::with_capacity(options.len());
    let paper = on_paper(ui);
    // On paper the options lie on the sheet itself, in the same places.
    let (well, edge) = if paper {
        (Color32::TRANSPARENT, Color32::TRANSPARENT)
    } else {
        (ink(ui).sunken, ink(ui).border)
    };
    let frame = Frame::new()
        .fill(well)
        .stroke(Stroke::new(1.0, edge))
        .corner_radius(radius::MD)
        .inner_margin(Margin::same(3));
    frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = space::XXS;
            for (option, label) in options {
                let selected = *value == *option;
                let galley = ui.painter().layout_no_wrap(
                    label.clone(),
                    sans_medium(size::LABEL),
                    Color32::PLACEHOLDER,
                );
                let size = Vec2::new(galley.size().x + space::LG * 2.0, control::HEIGHT_SM);
                let (rect, response) = ui.allocate_exact_size(size, Sense::click());
                rects.push(rect);
                let text = label.clone();
                response.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::Role::RadioButton,
                        true,
                        selected,
                        text.clone(),
                    )
                });
                let hover = response.hovered();
                if paper {
                    crate::dossier::paint_choice(
                        ui,
                        rect,
                        galley,
                        selected,
                        hover || response.has_focus(),
                    );
                    if response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                        && !selected
                    {
                        *value = option.clone();
                        changed = true;
                    }
                    continue;
                }
                let (fill, text) = if selected {
                    (ink(ui).accent_soft, ink(ui).accent)
                } else if hover {
                    (ink(ui).hover, ink(ui).text)
                } else {
                    (Color32::TRANSPARENT, ink(ui).text_muted)
                };
                ui.painter().rect_filled(rect, radius::SM, fill);
                if selected {
                    ui.painter().rect_stroke(
                        rect,
                        radius::SM,
                        Stroke::new(1.0, ink(ui).accent.gamma_multiply(0.6)),
                        StrokeKind::Inside,
                    );
                }
                ui.painter()
                    .galley(rect.center() - galley.size() / 2.0, galley, text);
                if response
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                    && !selected
                {
                    *value = option.clone();
                    changed = true;
                }
            }
        });
    });
    (changed, rects)
}

/// On/off switch.
pub fn toggle(ui: &mut Ui, on: &mut bool) -> Response {
    let size = Vec2::new(40.0, 22.0);
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let t = ui
        .ctx()
        .animate_bool_with_time(response.id, *on, motion::FAST * 1.5);
    let track = lerp_color(ink(ui).sunken, ink(ui).accent_soft, t);
    let border = lerp_color(ink(ui).border_strong, ink(ui).accent, t);
    ui.painter().rect(
        rect,
        CornerRadius::same(11),
        track,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    let x = egui::lerp(rect.left() + 11.0..=rect.right() - 11.0, t);
    let knob = lerp_color(ink(ui).text_muted, ink(ui).accent, t);
    ui.painter()
        .circle_filled(egui::pos2(x, rect.center().y), 7.5, knob);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Caption above a control, with an optional hint below it.
pub fn field<R>(ui: &mut Ui, label: &str, hint: Option<&str>, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = space::XS + 2.0;
        caption(ui, label);
        let r = add(ui);
        if let Some(hint) = hint {
            small(ui, hint);
        }
        r
    })
    .inner
}

// ---------------------------------------------------------------------------------------------
// Data display

/// Label on the left, value on the right. A value in words may be too long for the line in the typed
/// letter, which is wide: it goes in the text's letter then, and under the label if that is not
/// enough. It never runs into the label nor past the sheet.
pub fn stat_row(ui: &mut Ui, label: &str, value: &str) {
    let plain = sans_medium(size::BODY);
    let typed = figure(ui, plain.clone());
    let width = |text: &str, font: &FontId| {
        let galley = ui
            .painter()
            .layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE);
        galley.size().x
    };
    let room = ui.available_width() - width(label, &sans(size::BODY)) - space::MD;
    let beside = [&typed, &plain]
        .into_iter()
        .find(|f| width(value, f) <= room);
    let name = RichText::new(label)
        .font(sans(size::BODY))
        .color(ink(ui).text_muted);
    let text = |font: &FontId| RichText::new(value).font(font.clone()).color(ink(ui).text);
    if let Some(font) = beside {
        let text = text(font);
        ui.horizontal(|ui| {
            ui.label(name);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(text);
            });
        });
    } else {
        let text = text(&plain);
        ui.label(name);
        ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
            ui.add(egui::Label::new(text).wrap());
        });
    }
}

/// The largest size, from the headline's down to the body's, at which `value` fits in `width`.
fn stat_size(ui: &Ui, value: &str, width: f32) -> f32 {
    let mut size = size::STAT;
    while size > size::BODY
        && ui
            .painter()
            .layout_no_wrap(
                value.to_owned(),
                figure(ui, sans_semibold(size)),
                ink(ui).text,
            )
            .size()
            .x
            > width
    {
        size -= 1.0;
    }
    size.max(size::BODY)
}

/// A headline number: caption, value, detail.
pub fn stat_block(ui: &mut Ui, label: &str, value: &str, detail: Option<&str>) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = space::XXS;
        caption(ui, label);
        // A number never wraps nor ends in an ellipsis: "US$ 35,3 bilhões" stays on one line, and
        // a longer one ("US$ 1.299 bilhões") gets smaller rather than run over the next block.
        let size = stat_size(ui, value, ui.available_width());
        ui.add(
            egui::Label::new(
                RichText::new(value)
                    .font(figure(ui, sans_semibold(size)))
                    .color(ink(ui).text),
            )
            .extend(),
        );
        if let Some(d) = detail {
            ui.label(
                RichText::new(d)
                    .font(sans(size::SMALL))
                    .color(ink(ui).text_muted),
            );
        }
    });
}

/// Selectable list row with a colour mark, title, subtitle and trailing text.
pub struct ListRow<'a> {
    pub title: &'a str,
    pub subtitle: &'a str,
    pub trailing: &'a str,
    pub mark: Option<Color32>,
    /// Image shown instead of the colour mark, e.g. a flag (3:2).
    pub image: Option<egui::TextureId>,
    pub selected: bool,
}

impl ListRow<'_> {
    pub fn show(self, ui: &mut Ui) -> Response {
        let height = 62.0;
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::click());
        let title = self.title.to_owned();
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, title.clone()));
        let hover = ui
            .ctx()
            .animate_bool_with_time(response.id, response.hovered(), motion::FAST);
        let fill = if self.selected {
            ink(ui).accent_soft
        } else {
            lerp_color(ink(ui).raised, ink(ui).hover, hover)
        };
        let stroke = if self.selected {
            Stroke::new(1.0, ink(ui).accent.gamma_multiply(0.7))
        } else {
            Stroke::new(1.0, ink(ui).border)
        };
        let painter = ui.painter();
        painter.rect(rect, radius::MD, fill, stroke, StrokeKind::Inside);
        let mut x = rect.left() + space::LG;
        if let Some(tex) = self.image {
            let r = Rect::from_center_size(
                egui::pos2(x + 15.0, rect.center().y),
                Vec2::new(30.0, 20.0),
            );
            painter.image(
                tex,
                r,
                Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
            painter.rect_stroke(
                r,
                radius::SM,
                Stroke::new(1.0, color::KEYLINE),
                StrokeKind::Inside,
            );
            x += 30.0 + space::MD;
        } else if let Some(mark) = self.mark {
            let r = Rect::from_center_size(egui::pos2(x + 9.0, rect.center().y), Vec2::splat(18.0));
            painter.rect(
                r,
                radius::SM,
                mark,
                Stroke::new(1.0, color::KEYLINE),
                StrokeKind::Inside,
            );
            x += 18.0 + space::MD;
        }
        // Each text on one line, cut with an ellipsis where it would run into the next; the
        // whole of a cut text shows on hover.
        let one_line = |text: &str, font: egui::FontId, color: Color32, width: f32| {
            let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
            job.wrap = egui::text::TextWrapping {
                max_width: width.max(1.0),
                max_rows: 1,
                break_anywhere: true,
                overflow_character: Some('…'),
            };
            painter.layout_job(job)
        };
        let right = rect.right() - space::LG;
        let trailing = one_line(
            self.trailing,
            sans(size::SMALL),
            ink(ui).text_faint,
            (right - x) * 0.45,
        );
        let title = one_line(
            self.title,
            sans_semibold(size::BODY),
            ink(ui).text,
            right - trailing.size().x - space::MD - x,
        );
        let subtitle = one_line(
            self.subtitle,
            sans(size::SMALL),
            ink(ui).text_muted,
            right - x,
        );
        let cut = title.elided || subtitle.elided || trailing.elided;
        painter.galley(egui::pos2(x, rect.top() + 12.0), title, ink(ui).text);
        painter.galley(
            egui::pos2(x, rect.top() + 34.0),
            subtitle,
            ink(ui).text_muted,
        );
        painter.galley(
            egui::pos2(right - trailing.size().x, rect.top() + 14.0),
            trailing,
            ink(ui).text_faint,
        );
        let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
        if cut {
            let full = format!("{}\n{}\n{}", self.title, self.subtitle, self.trailing);
            response.on_hover_text(tooltip_text(&full))
        } else {
            response
        }
    }
}

/// Tooltip text in the kit's style.
pub fn tooltip_text(text: &str) -> WidgetText {
    RichText::new(text)
        .font(sans(size::SMALL))
        .color(color::TEXT)
        .into()
}

/// Vertical gap from the spacing scale.
pub fn gap(ui: &mut Ui, size: f32) {
    ui.add_space(size);
}

/// Paints an overlay panel's background into a fixed rectangle, for layouts that place the
/// panel's sections themselves (sidebars with a pinned footer).
pub fn paint_overlay(ui: &Ui, rect: Rect) {
    let painter = ui.painter();
    painter.add(shadow::DOSSIER.as_shape(rect, dossier::RADIUS_HUD));
    painter.rect(
        rect,
        dossier::RADIUS_HUD,
        color::SURFACE_OVERLAY,
        Stroke::new(1.0, dossier::FOLDER_EDGE),
        StrokeKind::Inside,
    );
    paint_grain(ui, rect, dossier::RADIUS_HUD, Grain::Paper);
}

/// Paints a window's background: a sheet on its manila card.
pub fn paint_sheet(ui: &Ui, rect: Rect) {
    let painter = ui.painter();
    paint_card(ui, rect);
    let sheet = rect.shrink(SHEET_EDGE);
    painter.rect_filled(sheet, radius::XS, dossier::PAPER);
    paint_grain(ui, sheet, radius::XS, Grain::Paper);
}

/// The card showing around the sheet of a window without tabs.
const SHEET_EDGE: f32 = 7.0;

/// Paints a bare piece of the folder's card, for what is written on the card itself.
pub fn paint_card(ui: &Ui, rect: Rect) {
    let painter = ui.painter();
    painter.add(shadow::DOSSIER.as_shape(rect, dossier::RADIUS_FOLDER));
    painter.rect(
        rect,
        dossier::RADIUS_FOLDER,
        dossier::FOLDER,
        Stroke::new(1.0, dossier::FOLDER_EDGE),
        StrokeKind::Inside,
    );
    paint_grain(ui, rect, dossier::RADIUS_FOLDER, Grain::Card);
}

/// Horizontal rule across a panel, at `y`.
pub fn paint_rule(ui: &Ui, rect: Rect, y: f32) {
    ui.painter()
        .hline(rect.x_range(), y, Stroke::new(1.0, ink(ui).border));
}

/// The head of a lever the government may fix: its name on the left and, on the right, the
/// choice between the historical rule and a value fixed by the government. Returns whether the
/// choice changed and the rectangles of the two options (for key tips).
pub fn lever_header(
    ui: &mut Ui,
    label: &str,
    fixed: &mut bool,
    rule_label: &str,
    fixed_label: &str,
) -> (bool, Vec<Rect>) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(label)
                .font(sans_medium(size::BODY))
                .color(ink(ui).text),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // Added from the right: the fixed option first, so the pair reads "rule | fixed".
            let options = [
                (true, fixed_label.to_owned()),
                (false, rule_label.to_owned()),
            ];
            let (changed, mut rects) = segmented_rects(ui, fixed, &options);
            rects.reverse();
            (changed, rects)
        })
        .inner
    })
    .inner
}

/// The line under a lever's head: what the rule gives now, muted, and the note that comes with
/// a fixed value (its limits, what it does), when there is one.
pub fn lever_rule_line(ui: &mut Ui, rule: &str, note: Option<&str>) {
    ui.add(
        egui::Label::new(
            egui::RichText::new(rule)
                .font(sans(size::SMALL))
                .color(ink(ui).text_muted),
        )
        .wrap(),
    );
    if let Some(n) = note {
        ui.add(
            egui::Label::new(
                egui::RichText::new(n)
                    .font(sans(size::SMALL))
                    .color(ink(ui).text_faint),
            )
            .wrap(),
        );
    }
}

/// [`Ui::columns`] whose columns lay out top-down without justifying: a wrapped paragraph keeps
/// its words at their spacing instead of stretching each line to the column's edge.
pub fn columns<R>(ui: &mut Ui, n: usize, add: impl FnOnce(&mut [Ui]) -> R) -> R {
    let spacing = ui.spacing().item_spacing.x;
    let total_spacing = spacing * (n as f32 - 1.0);
    let width = (ui.available_width() - total_spacing) / (n as f32);
    let top_left = ui.cursor().min;
    let mut cols: Vec<Ui> = (0..n)
        .map(|i| {
            let pos = top_left + egui::vec2(i as f32 * (width + spacing), 0.0);
            let rect =
                egui::Rect::from_min_max(pos, egui::pos2(pos.x + width, ui.max_rect().bottom()));
            let mut c = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(rect)
                    .layout(egui::Layout::top_down(egui::Align::LEFT)),
            );
            c.set_width(width);
            c
        })
        .collect();
    let out = add(&mut cols[..]);
    let mut widest = width;
    let mut tallest = 0.0f32;
    for c in &cols {
        widest = widest.max(c.min_rect().width());
        tallest = tallest.max(c.min_size().y);
    }
    let size = egui::vec2(
        ui.available_width().max(total_spacing + widest * n as f32),
        tallest,
    );
    ui.advance_cursor_after_rect(egui::Rect::from_min_size(top_left, size));
    out
}
