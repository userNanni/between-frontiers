//! What a component is drawn on. A window sets the surface of its content once ([`set_paper`]) and
//! the shared components, and the screens through [`ink`], take their colours from it; everything
//! else stays on the dark surface.
//!
//! The mark is `Visuals::dark_mode` of the [`Ui`]'s own style: child areas inherit it, and what
//! opens in a layer of its own (tooltips, popups, other windows) starts from the global style,
//! which is dark. Nothing has to be put back.

use egui::{Color32, FontId, Stroke, Ui, style::Selection};

use crate::theme::{typed_bold, widgets};
use crate::tokens::{color, dossier};

/// The colours of a surface, by role; the names are those of [`crate::tokens::color`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ink {
    pub text: Color32,
    pub text_muted: Color32,
    pub text_faint: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub on_accent: Color32,
    /// What is picked.
    pub accent_soft: Color32,
    /// The one action a screen is about: at rest, under the pointer, pressed.
    pub primary: Color32,
    pub primary_hover: Color32,
    pub primary_pressed: Color32,
    pub danger: Color32,
    pub danger_soft: Color32,
    pub positive: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub raised: Color32,
    pub hover: Color32,
    pub sunken: Color32,
}

pub static DARK: Ink = Ink {
    text: color::TEXT,
    text_muted: color::TEXT_MUTED,
    text_faint: color::TEXT_FAINT,
    accent: color::ACCENT,
    accent_hover: color::ACCENT_HOVER,
    on_accent: color::ON_ACCENT,
    accent_soft: color::ACCENT_SOFT,
    primary: color::ACCENT,
    primary_hover: color::ACCENT_HOVER,
    primary_pressed: color::ACCENT_PRESSED,
    danger: color::DANGER,
    danger_soft: color::DANGER_SOFT,
    positive: color::POSITIVE,
    border: color::BORDER,
    border_strong: color::BORDER_STRONG,
    raised: color::SURFACE_RAISED,
    hover: color::SURFACE_HOVER,
    sunken: color::SURFACE_SUNKEN,
};

pub static PAPER: Ink = Ink {
    text: dossier::INK,
    text_muted: dossier::INK_MUTED,
    // The sheet has no fainter ink that still reads.
    text_faint: dossier::INK_MUTED,
    accent: dossier::INK_HEADING,
    accent_hover: dossier::INK,
    on_accent: dossier::ON_ACTIVE,
    accent_soft: dossier::PAPER_PICKED,
    primary: dossier::ACTIVE,
    primary_hover: dossier::ACTIVE_HOVER,
    primary_pressed: dossier::ACTIVE,
    danger: dossier::STAMP,
    danger_soft: dossier::PAPER_DANGER,
    positive: dossier::INK_POSITIVE,
    border: dossier::SEPARATOR,
    border_strong: dossier::CONTROL_BORDER,
    raised: dossier::PAPER_RAISED,
    hover: dossier::PAPER_HOVER,
    sunken: dossier::PAPER_SUNKEN,
};

/// The colours of the surface `ui` draws on.
pub fn ink(ui: &Ui) -> &'static Ink {
    if on_paper(ui) { &PAPER } else { &DARK }
}

pub fn on_paper(ui: &Ui) -> bool {
    !ui.visuals().dark_mode
}

/// The font of a number: typed on paper, `today` elsewhere, at the same size.
pub fn figure(ui: &Ui, today: FontId) -> FontId {
    if on_paper(ui) {
        typed_bold(today.size)
    } else {
        today
    }
}

/// Puts `ui` and what is drawn in it from here on a sheet of paper.
pub fn set_paper(ui: &mut Ui) {
    let i = &PAPER;
    // The scroll bar shows whenever a page goes on, not only under the pointer.
    let bar = &mut ui.style_mut().spacing.scroll;
    bar.floating_width = 4.0;
    bar.dormant_handle_opacity = 0.7;
    let v = ui.visuals_mut();
    v.dark_mode = false;
    v.panel_fill = dossier::PAPER;
    v.window_fill = dossier::PAPER;
    v.window_stroke = Stroke::new(1.0, i.border);
    v.extreme_bg_color = i.raised;
    v.faint_bg_color = i.hover;
    v.hyperlink_color = i.accent;
    v.error_fg_color = i.danger;
    v.warn_fg_color = i.danger;
    v.selection = Selection {
        bg_fill: i.accent_soft,
        stroke: Stroke::new(1.0, i.accent),
    };
    v.text_cursor.stroke = Stroke::new(1.5, i.accent);
    v.widgets = widgets(i, dossier::PAPER);
}
