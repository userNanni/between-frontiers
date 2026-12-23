//! Design tokens: the only place where colours, spacing, radii, shadows, type sizes and durations
//! are defined. Colours that stand for data (map lenses, fronts, fields) are in [`crate::palette`].
//!
//! Tokens are named by their role on screen, never by their hue.

use egui::Color32;

/// Colours. Dark ink surfaces with parchment text and a brass accent, so the map stays the most
/// colourful thing on screen.
pub mod color {
    use super::Color32;

    /// Behind everything when no map is drawn.
    pub const BACKDROP: Color32 = Color32::from_rgb(0x0B, 0x0F, 0x14);
    pub const SURFACE: Color32 = Color32::from_rgb(0x15, 0x1B, 0x23);
    /// Panels laid over the map.
    pub const SURFACE_OVERLAY: Color32 = Color32::from_rgba_premultiplied(0x13, 0x18, 0x1F, 0xF2);
    pub const SURFACE_RAISED: Color32 = Color32::from_rgb(0x1D, 0x25, 0x30);
    pub const SURFACE_HOVER: Color32 = Color32::from_rgb(0x24, 0x2D, 0x3A);
    pub const SURFACE_SUNKEN: Color32 = Color32::from_rgb(0x0F, 0x14, 0x1A);
    pub const BORDER: Color32 = Color32::from_rgb(0x2C, 0x35, 0x42);
    pub const BORDER_STRONG: Color32 = Color32::from_rgb(0x46, 0x51, 0x62);

    pub const TEXT: Color32 = Color32::from_rgb(0xEC, 0xE3, 0xCF);
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(0xA9, 0xA0, 0x8E);
    pub const TEXT_FAINT: Color32 = Color32::from_rgb(0x72, 0x6C, 0x61);

    pub const ACCENT: Color32 = Color32::from_rgb(0xC9, 0xA4, 0x4C);
    pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0xDD, 0xBA, 0x62);
    pub const ACCENT_PRESSED: Color32 = Color32::from_rgb(0xAE, 0x8A, 0x38);
    pub const ON_ACCENT: Color32 = Color32::from_rgb(0x1A, 0x14, 0x08);
    /// Selected rows and active segments.
    pub const ACCENT_SOFT: Color32 = Color32::from_rgba_premultiplied(0x2E, 0x26, 0x12, 0xFF);

    pub const DANGER: Color32 = Color32::from_rgb(0xC8, 0x5A, 0x4C);
    pub const DANGER_SOFT: Color32 = Color32::from_rgb(0x3A, 0x1D, 0x1A);
    pub const POSITIVE: Color32 = Color32::from_rgb(0x7F, 0xB0, 0x72);

    pub const SHADOW: Color32 = Color32::from_rgba_premultiplied(0, 0, 0, 0x90);

    /// [`BACKDROP`] over the map behind a menu; `alpha` from 0 to 1.
    pub fn backdrop_shade(alpha: f32) -> Color32 {
        let c = BACKDROP;
        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (alpha * 255.0) as u8)
    }

    /// Over the game while a dialog waits for an answer.
    pub const SCRIM: Color32 = Color32::from_black_alpha(140);
    /// Over the game behind a window that takes the whole screen.
    pub const SCRIM_WINDOW: Color32 = Color32::from_black_alpha(120);
    /// Over the map while the player arranges the panels.
    pub const SCRIM_ARRANGE: Color32 = Color32::from_black_alpha(110);
    /// Over a panel that is being arranged.
    pub const SCRIM_PANEL: Color32 = Color32::from_black_alpha(70);

    /// Outline of a colour sample or a flag, readable whatever the colour inside.
    pub const KEYLINE: Color32 = Color32::from_black_alpha(140);
    /// The same outline on a grip.
    pub const KEYLINE_GRIP: Color32 = Color32::from_black_alpha(160);

    /// Darkens a button drawn over the accent, at rest and under the pointer.
    pub const ON_ACCENT_WELL: Color32 = Color32::from_black_alpha(30);
    pub const ON_ACCENT_WELL_HOVER: Color32 = Color32::from_black_alpha(60);
    /// Light over an image under the pointer.
    pub const IMAGE_HOVER: Color32 = Color32::from_rgba_premultiplied(16, 16, 16, 16);
    /// Every other column of a wide canvas.
    pub const BAND: Color32 = Color32::from_rgba_premultiplied(5, 5, 5, 5);
}

/// The "Atlas and dossier" style: mid-century folders over the desk. The government window uses it
/// ([`crate::dossier`]); its content reads its inks from [`crate::surface`].
///
/// Which ink goes on which surface is in the contrast test of this file; a pair that is not there
/// is not for text. Numbers go on a plain surface, never over [`PAPER_RULE`] or a texture.
///
/// [`PAPER_RULE`]: dossier::PAPER_RULE
pub mod dossier {
    use super::Color32;

    /// The card of the folder, around the sheet; also the country panel of the HUD.
    pub const FOLDER: Color32 = Color32::from_rgb(0xD9, 0xBF, 0x8F);
    /// The tab of a page that is not open.
    pub const FOLDER_TAB: Color32 = Color32::from_rgb(0xC4, 0xA5, 0x6F);
    /// The edge of a tab and of the card.
    pub const FOLDER_EDGE: Color32 = Color32::from_rgb(0xA8, 0x8A, 0x57);
    /// The sheet inside the folder and the tab of the open page.
    pub const PAPER: Color32 = Color32::from_rgb(0xEF, 0xEA, 0xDC);
    /// The sheet of the HUD: date, speed and tools.
    pub const PAPER_HUD: Color32 = Color32::from_rgb(0xEC, 0xE6, 0xD4);
    /// The slip of a telegram.
    pub const PAPER_TELEGRAM: Color32 = Color32::from_rgb(0xE9, 0xDC, 0xB6);
    /// The ruled lines of the sheet.
    pub const PAPER_RULE: Color32 = Color32::from_rgba_unmultiplied_const(0x9F, 0xB4, 0xC0, 0x3A);
    /// The white mount around a flag or a photograph.
    pub const MOUNT: Color32 = Color32::from_rgb(0xF6, 0xF2, 0xE6);

    /// On a sheet: a slip or a button laid on it, a row under the pointer, a well (the track of a
    /// bar, a pressed button), what is picked, and a warning.
    pub const PAPER_RAISED: Color32 = MOUNT;
    pub const PAPER_HOVER: Color32 = Color32::from_rgb(0xE4, 0xDC, 0xC8);
    pub const PAPER_SUNKEN: Color32 = Color32::from_rgb(0xDD, 0xD5, 0xC0);
    pub const PAPER_PICKED: Color32 = Color32::from_rgb(0xDC, 0xE1, 0xDF);
    pub const PAPER_DANGER: Color32 = Color32::from_rgb(0xF0, 0xD6, 0xCB);

    pub const INK: Color32 = Color32::from_rgb(0x2A, 0x27, 0x23);
    /// Notes and secondary text on a sheet.
    pub const INK_MUTED: Color32 = Color32::from_rgb(0x5C, 0x55, 0x48);
    /// Secondary text on the folder's card, darker because the card is.
    pub const INK_MUTED_ON_FOLDER: Color32 = Color32::from_rgb(0x5B, 0x4C, 0x33);
    /// Headings of a section, and the bars of income.
    pub const INK_HEADING: Color32 = Color32::from_rgb(0x2F, 0x53, 0x79);
    /// The lighter stroke of a hatched bar of [`INK_HEADING`].
    pub const INK_HEADING_HATCH: Color32 = Color32::from_rgb(0x6F, 0x8C, 0xAB);
    /// A good figure: a surplus, a group in favour.
    pub const INK_POSITIVE: Color32 = Color32::from_rgb(0x2A, 0x60, 0x35);
    /// Title and frame of a telegram.
    pub const INK_TELEGRAM: Color32 = Color32::from_rgb(0x7A, 0x2A, 0x22);

    /// The stamp: the choice in force, the date, an alert. Only on paper, not on the folder.
    pub const STAMP: Color32 = Color32::from_rgb(0xA5, 0x29, 0x1F);
    /// The lighter stroke of a hatched bar of [`STAMP`].
    pub const STAMP_HATCH: Color32 = Color32::from_rgb(0xCF, 0x7B, 0x70);
    pub const ON_STAMP: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);

    /// A pressed or active tool: the ink as the surface.
    pub const ACTIVE: Color32 = INK;
    /// The same under the pointer.
    pub const ACTIVE_HOVER: Color32 = Color32::from_rgb(0x45, 0x40, 0x38);
    pub const ON_ACTIVE: Color32 = PAPER;
    pub const ON_ACTIVE_MUTED: Color32 = Color32::from_rgb(0xCF, 0xC7, 0xB2);

    /// Outline of a stepper or an option.
    pub const CONTROL_BORDER: Color32 = Color32::from_rgb(0x6D, 0x63, 0x53);
    /// Thin line between groups of tools.
    pub const SEPARATOR: Color32 = Color32::from_rgb(0xB9, 0xAE, 0x93);

    /// Radii of the folder's corners, its tabs and the HUD's panels.
    pub const RADIUS_FOLDER: u8 = 8;
    pub const RADIUS_TAB: u8 = 7;
    pub const RADIUS_HUD: u8 = 10;

    /// Type sizes, in points.
    pub mod size {
        /// Title of the folder, stamped.
        pub const TITLE: f32 = 32.0;
        /// Heading of a section, stamped.
        pub const SECTION: f32 = 19.0;
        /// The date in the HUD, stamped.
        pub const DATE: f32 = 18.0;
        /// Headline number, typed.
        pub const STAT: f32 = 20.0;
        /// Number in a row, typed.
        pub const VALUE: f32 = 15.0;
        /// Label of a tab, typed.
        pub const TAB: f32 = 14.0;
    }
}

/// Spacing scale in points.
pub mod space {
    /// Lines of the same block.
    pub const XXS: f32 = 2.0;
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
    pub const XL: f32 = 24.0;
    pub const XXL: f32 = 32.0;
    pub const HUGE: f32 = 56.0;
}

pub mod radius {
    /// Thin bars and small samples.
    pub const HAIR: u8 = 1;
    pub const XS: u8 = 2;
    pub const SM: u8 = 3;
    /// Rows under the pointer and framed sides.
    pub const ROW: u8 = 4;
    pub const MD: u8 = 5;
    /// A sunken detail inside a window.
    pub const WELL: u8 = 6;
    pub const LG: u8 = 8;
}

pub mod shadow {
    use super::{Color32, color};
    use egui::Shadow;

    const fn below(offset: i8, blur: u8, color: Color32) -> Shadow {
        Shadow {
            offset: [0, offset],
            blur,
            spread: 0,
            color,
        }
    }

    /// Under a panel laid over the map.
    pub const PANEL: Shadow = below(8, 28, color::SHADOW);
    /// Under the country's flag in the top bar.
    pub const BANNER: Shadow = below(4, 14, color::SHADOW);
    /// Under a folder or a HUD panel of the dossier style.
    pub const DOSSIER: Shadow = below(10, 14, Color32::from_black_alpha(0x99));
}

/// Type scale in points.
pub mod size {
    pub const DISPLAY: f32 = 64.0;
    pub const TITLE: f32 = 30.0;
    pub const HEADING: f32 = 21.0;
    /// Label of a large button.
    pub const BODY_LG: f32 = 16.0;
    pub const BODY: f32 = 15.0;
    /// Name of a group or an option, between body and small.
    pub const LABEL: f32 = 14.0;
    pub const SMALL: f32 = 13.0;
    /// Notes in dense lists and side panels.
    pub const NOTE: f32 = 12.5;
    pub const HINT: f32 = 12.0;
    pub const CAPTION: f32 = 11.5;
    /// Ends of a scale and other marks on a drawing.
    pub const MARK: f32 = 11.0;
    /// Key tips and tags on small tiles.
    pub const TIP: f32 = 9.5;
    /// Country code standing in for a flag; also the smallest text drawn.
    pub const CODE: f32 = 9.0;
    pub const STAT: f32 = 20.0;
    /// Rank inside the medallion of the top bar.
    pub const MEDAL: f32 = 17.0;
    /// Name of a technology in the tree, before the zoom.
    pub const TREE_NAME: f32 = 13.5;
}

pub mod motion {
    /// Hover and press transitions, in seconds.
    pub const FAST: f32 = 0.08;
}

/// Control heights.
pub mod control {
    pub const HEIGHT_LG: f32 = 48.0;
    pub const HEIGHT_MD: f32 = 36.0;
    pub const HEIGHT_SM: f32 = 28.0;
}

#[cfg(test)]
mod tests {
    use super::{Color32, color, dossier};

    /// WCAG 2.1 contrast ratio of two opaque colours.
    fn contrast(a: Color32, b: Color32) -> f32 {
        let luminance = |c: Color32| {
            let l = |x: u8| {
                let x = f32::from(x) / 255.0;
                if x <= 0.04045 {
                    x / 12.92
                } else {
                    ((x + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * l(c.r()) + 0.7152 * l(c.g()) + 0.0722 * l(c.b())
        };
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// The least WCAG asks of text.
    const TEXT: f32 = 4.5;

    #[test]
    fn contrast_matches_wcag() {
        assert!((contrast(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 0.01);
        assert!((contrast(Color32::WHITE, Color32::WHITE) - 1.0).abs() < 0.01);
        // #767676 on white is the usual example of a grey that just passes.
        assert!((contrast(Color32::from_gray(0x76), Color32::WHITE) - 4.54).abs() < 0.01);
    }

    /// The inks of today's screens on the surfaces they are drawn on. `Some` is the ratio of a
    /// pair that was already under the minimum when the test was written: it may not get worse,
    /// and leaves the list when it is fixed.
    #[test]
    fn inks_read_on_todays_surfaces() {
        let surfaces = [
            ("surface", color::SURFACE),
            // Nearly opaque: over a white map it would be lighter by 13 at most.
            ("overlay", color::SURFACE_OVERLAY.to_opaque()),
            ("raised", color::SURFACE_RAISED),
            ("hover", color::SURFACE_HOVER),
            ("sunken", color::SURFACE_SUNKEN),
        ];
        let known: [(&str, Color32, [Option<f32>; 5]); 6] = [
            ("text", color::TEXT, [None; 5]),
            ("muted", color::TEXT_MUTED, [None; 5]),
            ("accent", color::ACCENT, [None; 5]),
            ("positive", color::POSITIVE, [None; 5]),
            (
                "faint",
                color::TEXT_FAINT,
                [Some(3.3), Some(3.3), Some(2.9), Some(2.6), Some(3.5)],
            ),
            (
                "danger",
                color::DANGER,
                [Some(4.1), Some(4.1), Some(3.6), Some(3.3), Some(4.4)],
            ),
        ];
        let mut wrong = Vec::new();
        for (ink, c, floors) in known {
            for ((surface, s), floor) in surfaces.iter().zip(floors) {
                check(&mut wrong, &format!("{ink} on {surface}"), c, *s, floor);
            }
        }
        for (pair, ink, surface, floor) in [
            ("on accent", color::ON_ACCENT, color::ACCENT, None),
            (
                "on accent, hover",
                color::ON_ACCENT,
                color::ACCENT_HOVER,
                None,
            ),
            (
                "on accent, pressed",
                color::ON_ACCENT,
                color::ACCENT_PRESSED,
                None,
            ),
            ("accent, selected", color::ACCENT, color::ACCENT_SOFT, None),
            ("text, danger button", color::TEXT, color::DANGER_SOFT, None),
            ("danger badge", color::DANGER, color::DANGER_SOFT, Some(3.6)),
        ] {
            check(&mut wrong, pair, ink, surface, floor);
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// Every ink of the dossier on every surface it may be written on: no exceptions.
    #[test]
    fn inks_read_on_the_dossier() {
        use dossier::*;
        let sheets = [PAPER, PAPER_HUD, PAPER_TELEGRAM];
        let mut wrong = Vec::new();
        for (name, ink) in [
            ("ink", INK),
            ("muted", INK_MUTED),
            ("heading", INK_HEADING),
            ("stamp", STAMP),
            ("telegram", INK_TELEGRAM),
            ("positive", INK_POSITIVE),
        ] {
            for (k, s) in sheets.iter().enumerate() {
                check(&mut wrong, &format!("{name} on sheet {k}"), ink, *s, None);
            }
        }
        // What lies on the sheet takes every ink a screen may write with.
        for (k, s) in [
            PAPER_RAISED,
            PAPER_HOVER,
            PAPER_SUNKEN,
            PAPER_PICKED,
            PAPER_DANGER,
        ]
        .iter()
        .enumerate()
        {
            for (name, ink) in [
                ("ink", INK),
                ("muted", INK_MUTED),
                ("heading", INK_HEADING),
                ("stamp", STAMP),
                ("positive", INK_POSITIVE),
            ] {
                check(&mut wrong, &format!("{name} on slip {k}"), ink, *s, None);
            }
        }
        for (pair, ink, surface) in [
            ("on active, hover", ON_ACTIVE, ACTIVE_HOVER),
            ("on heading", ON_ACTIVE, INK_HEADING),
            ("ink on folder", INK, FOLDER),
            ("ink on tab", INK, FOLDER_TAB),
            ("muted on folder", INK_MUTED_ON_FOLDER, FOLDER),
            ("on stamp", ON_STAMP, STAMP),
            ("on active", ON_ACTIVE, ACTIVE),
            ("muted on active", ON_ACTIVE_MUTED, ACTIVE),
        ] {
            check(&mut wrong, pair, ink, surface, None);
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    fn check(
        wrong: &mut Vec<String>,
        pair: &str,
        ink: Color32,
        surface: Color32,
        known: Option<f32>,
    ) {
        let r = contrast(ink, surface);
        match known {
            None if r < TEXT => wrong.push(format!("{pair}: {r:.2}, under {TEXT}")),
            Some(floor) if r < floor => wrong.push(format!("{pair}: {r:.2}, was {floor}")),
            Some(_) if r >= TEXT => {
                wrong.push(format!("{pair}: {r:.2} passes now, drop it from the list"));
            }
            _ => {}
        }
    }
}
