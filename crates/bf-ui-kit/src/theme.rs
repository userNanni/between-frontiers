//! Fonts and the base egui style derived from the tokens.

use std::sync::Arc;

use egui::{
    Context, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle, Visuals,
    style::{Selection, WidgetVisuals, Widgets},
};

use crate::surface::Ink;
use crate::tokens::{color, radius, size, space};

/// Inter for interface text, EB Garamond for display and titles; Special Elite, Courier Prime and
/// Kalam for the dossier style. Embedded so every machine renders the same accents; licences in
/// `assets/fonts/ATTRIBUTION.md`.
pub mod family {
    pub const SANS: &str = "inter";
    pub const SANS_MEDIUM: &str = "inter-medium";
    pub const SANS_SEMIBOLD: &str = "inter-semibold";
    pub const SERIF: &str = "garamond";
    pub const SERIF_MEDIUM: &str = "garamond-medium";
    pub const STAMP: &str = "special-elite";
    pub const TYPED: &str = "courier-prime";
    pub const TYPED_BOLD: &str = "courier-prime-bold";
    pub const HAND: &str = "kalam";
}

const INTER: &[u8] = include_bytes!("../../../assets/fonts/Inter-Regular.ttf");
const INTER_MEDIUM: &[u8] = include_bytes!("../../../assets/fonts/Inter-Medium.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../../../assets/fonts/Inter-SemiBold.ttf");
const GARAMOND: &[u8] = include_bytes!("../../../assets/fonts/EBGaramond-SemiBold.ttf");
const GARAMOND_MEDIUM: &[u8] = include_bytes!("../../../assets/fonts/EBGaramond-Medium.ttf");
const SPECIAL_ELITE: &[u8] = include_bytes!("../../../assets/fonts/SpecialElite-Regular.ttf");
const COURIER_PRIME: &[u8] = include_bytes!("../../../assets/fonts/CourierPrime-Regular.ttf");
const COURIER_PRIME_BOLD: &[u8] = include_bytes!("../../../assets/fonts/CourierPrime-Bold.ttf");
const KALAM: &[u8] = include_bytes!("../../../assets/fonts/Kalam-Regular.ttf");

pub fn sans(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn sans_medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(family::SANS_MEDIUM.into()))
}

pub fn sans_semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(family::SANS_SEMIBOLD.into()))
}

pub fn serif(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(family::SERIF.into()))
}

pub fn serif_medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(family::SERIF_MEDIUM.into()))
}

/// Stamps, titles and labels of the dossier. Its digits differ in width: not for columns of
/// numbers.
pub fn stamp(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(family::STAMP.into()))
}

/// Typewritten text; every character has the same width, so numbers line up.
pub fn typed(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(family::TYPED.into()))
}

pub fn typed_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(family::TYPED_BOLD.into()))
}

/// Notes by hand. Not for figures the player compares.
pub fn hand(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(family::HAND.into()))
}

fn fonts() -> FontDefinitions {
    let mut defs = FontDefinitions::default();
    let fallbacks: Vec<String> = defs
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    for (name, bytes) in [
        (family::SANS, INTER),
        (family::SANS_MEDIUM, INTER_MEDIUM),
        (family::SANS_SEMIBOLD, INTER_SEMIBOLD),
        (family::SERIF, GARAMOND),
        (family::SERIF_MEDIUM, GARAMOND_MEDIUM),
        (family::STAMP, SPECIAL_ELITE),
        (family::TYPED, COURIER_PRIME),
        (family::TYPED_BOLD, COURIER_PRIME_BOLD),
        (family::HAND, KALAM),
    ] {
        defs.font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }
    let chain = |first: &str| {
        let mut v = vec![first.to_owned()];
        v.extend(fallbacks.iter().cloned());
        v
    };
    defs.families
        .insert(FontFamily::Proportional, chain(family::SANS));
    for name in [
        family::SANS_MEDIUM,
        family::SANS_SEMIBOLD,
        family::SERIF,
        family::SERIF_MEDIUM,
    ] {
        defs.families
            .insert(FontFamily::Name(name.into()), chain(name));
    }
    // What the dossier's fonts lack (arrows, "●") comes from Inter before egui's own; the stamp's "ș" and "ț", which
    // Inter lacks too, from the typewriter.
    for (name, before) in [
        (family::STAMP, &[family::TYPED, family::SANS][..]),
        (family::TYPED, &[family::SANS]),
        (family::TYPED_BOLD, &[family::SANS_SEMIBOLD]),
        (family::HAND, &[family::SANS]),
    ] {
        let mut v = chain(name);
        v.splice(1..1, before.iter().map(|f| (*f).to_owned()));
        defs.families.insert(FontFamily::Name(name.into()), v);
    }
    defs
}

fn widget(fill: egui::Color32, stroke: egui::Color32, text: egui::Color32) -> WidgetVisuals {
    WidgetVisuals {
        bg_fill: fill,
        weak_bg_fill: fill,
        bg_stroke: Stroke::new(1.0, stroke),
        corner_radius: radius::MD.into(),
        fg_stroke: Stroke::new(1.0, text),
        expansion: 0.0,
    }
}

/// egui's own widgets on a surface filled with `fill`.
pub(crate) fn widgets(i: &Ink, fill: egui::Color32) -> Widgets {
    Widgets {
        noninteractive: widget(fill, i.border, i.text_muted),
        inactive: widget(i.raised, i.border, i.text),
        hovered: widget(i.hover, i.border_strong, i.text),
        active: widget(i.hover, i.accent, i.text),
        open: widget(i.raised, i.border_strong, i.text),
    }
}

/// Installs fonts and the base style. Call once at start-up.
pub fn install(ctx: &Context) {
    egui_extras::install_image_loaders(ctx);
    ctx.set_fonts(fonts());
    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Heading, serif(size::HEADING)),
            (TextStyle::Body, sans(size::BODY)),
            (TextStyle::Button, sans_medium(size::BODY)),
            (TextStyle::Small, sans(size::SMALL)),
            (TextStyle::Monospace, FontId::monospace(size::SMALL)),
        ]
        .into();
        style.spacing.item_spacing = egui::vec2(space::SM, space::SM);
        style.spacing.button_padding = egui::vec2(space::MD, space::SM);
        style.spacing.interact_size.y = 28.0;
        style.spacing.scroll.bar_width = 6.0;
        style.interaction.selectable_labels = false;

        let mut v = Visuals::dark();
        v.override_text_color = None;
        v.panel_fill = color::SURFACE;
        v.window_fill = color::SURFACE;
        v.window_stroke = Stroke::new(1.0, color::BORDER);
        v.window_corner_radius = radius::LG.into();
        v.extreme_bg_color = color::SURFACE_SUNKEN;
        v.faint_bg_color = color::SURFACE_RAISED;
        v.hyperlink_color = color::ACCENT;
        v.selection = Selection {
            bg_fill: color::ACCENT.gamma_multiply(0.35),
            stroke: Stroke::new(1.0, color::ACCENT),
        };
        v.text_cursor.stroke = Stroke::new(1.5, color::ACCENT);
        v.widgets = widgets(&crate::surface::DARK, color::SURFACE);
        style.visuals = v;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Portuguese, the other names on the map and the symbols of the texts.
    const CHARACTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789\
        áàâãéêíóôõúüçÁÀÂÃÉÊÍÓÔÕÚÜÇªº.,:;!?()[]%$+-/&'\"\
        ßäåæëìîïñòöøùûýāăąćČčďđēęěğīİıŁłńňŌōőřŚśşšţťūůűźżžșț\
        –—“”‘’•…‰‹›«»°·×÷−≈≤≥←↑→↓●²";

    type Font = (&'static str, fn(f32) -> FontId);
    const DOSSIER: [Font; 4] = [
        ("stamp", stamp),
        ("typed", typed),
        ("typed_bold", typed_bold),
        ("hand", hand),
    ];

    fn context() -> Context {
        let ctx = Context::default();
        install(&ctx);
        pass(&ctx, |_| {});
        ctx
    }

    fn pass(ctx: &Context, add: impl FnMut(&mut egui::Ui)) {
        // No renderer takes the atlas here: dropped on purpose (a debug build checks it).
        ctx.run_ui(egui::RawInput::default(), add)
            .textures_delta
            .clear();
    }

    #[test]
    fn every_font_draws_the_characters_of_the_game() {
        let ctx = context();
        let mut missing = Vec::new();
        for (name, font) in DOSSIER {
            for c in CHARACTERS.chars() {
                if !ctx.fonts_mut(|f| f.has_glyph(&font(size::BODY), c)) {
                    missing.push(format!("{name}: {c:?}"));
                }
            }
        }
        assert!(missing.is_empty(), "{}", missing.join("\n"));
    }

    #[test]
    fn typed_digits_line_up() {
        let ctx = context();
        for font in [typed(size::BODY), typed_bold(size::BODY)] {
            let width = |c| ctx.fonts_mut(|f| f.glyph_width(&font, c));
            for c in '1'..='9' {
                assert!((width(c) - width('0')).abs() < 0.01, "{font:?} {c}");
            }
        }
    }

    /// `cargo test -p bf-ui-kit font_cost -- --ignored --nocapture`: what the dossier's fonts add
    /// to the binary and, once drawn, to the atlas of glyphs.
    #[test]
    #[ignore = "a measurement, not a check"]
    fn font_cost() {
        for (name, bytes) in [
            ("Special Elite", SPECIAL_ELITE),
            ("Courier Prime", COURIER_PRIME),
            ("Courier Prime Bold", COURIER_PRIME_BOLD),
            ("Kalam", KALAM),
        ] {
            println!("{name}: {} bytes", bytes.len());
        }
        let ctx = context();
        let atlas = |when: &str| {
            let ([w, h], fill) = ctx.fonts(|f| (f.font_image_size(), f.font_atlas_fill_ratio()));
            println!(
                "{when}: {w} x {h}, {} KiB, {:.1} % full",
                w * h * 4 / 1024,
                fill * 100.0
            );
        };
        atlas("fonts loaded, not drawn");
        let draw = |fonts: &[FontId]| {
            pass(&ctx, |ui| {
                for font in fonts {
                    let _ = ui.painter().layout_no_wrap(
                        CHARACTERS.to_owned(),
                        font.clone(),
                        crate::tokens::color::TEXT,
                    );
                }
            });
        };
        draw(&[
            sans(size::BODY),
            sans(size::SMALL),
            sans_medium(size::BODY),
            sans_semibold(size::STAT),
            serif(size::TITLE),
            serif_medium(size::HEADING),
        ]);
        atlas("today's fonts drawn");
        use crate::tokens::dossier::size as d;
        draw(&[
            stamp(d::TITLE),
            stamp(d::SECTION),
            stamp(d::DATE),
            typed(d::TAB),
            typed_bold(d::TAB),
            typed_bold(d::VALUE),
            typed_bold(d::STAT),
            hand(size::BODY),
        ]);
        atlas("and the dossier's");
    }
}
