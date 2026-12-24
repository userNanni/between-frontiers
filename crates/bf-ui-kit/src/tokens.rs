//! Design tokens: the only place where colours, spacing, radii, shadows, type sizes and durations
//! are defined. Colours that stand for data (map lenses, fronts, fields) are in [`crate::palette`].
//!
//! Tokens are named by their role on screen, never by their hue.

use egui::Color32;

/// The colours of the game's interface: ink on paper. The same inks as [`dossier`], by the role
/// they have in a window; what lies straight on the dark map is written with [`night`].
pub mod color {
    use super::{Color32, dossier};

    /// Behind everything when no map is drawn.
    pub const BACKDROP: Color32 = Color32::from_rgb(0x0B, 0x0F, 0x14);
    pub const SURFACE: Color32 = dossier::PAPER;
    /// Panels laid over the map.
    pub const SURFACE_OVERLAY: Color32 = dossier::PAPER_HUD;
    pub const SURFACE_RAISED: Color32 = dossier::PAPER_RAISED;
    pub const SURFACE_HOVER: Color32 = dossier::PAPER_HOVER;
    pub const SURFACE_SUNKEN: Color32 = dossier::PAPER_SUNKEN;
    pub const BORDER: Color32 = dossier::SEPARATOR;
    pub const BORDER_STRONG: Color32 = dossier::CONTROL_BORDER;

    pub const TEXT: Color32 = dossier::INK;
    pub const TEXT_MUTED: Color32 = dossier::INK_MUTED;
    /// Paper has no fainter ink that still reads.
    pub const TEXT_FAINT: Color32 = dossier::INK_MUTED;

    pub const ACCENT: Color32 = dossier::INK_HEADING;
    pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x23, 0x42, 0x63);
    pub const ACCENT_PRESSED: Color32 = Color32::from_rgb(0x1B, 0x34, 0x50);
    pub const ON_ACCENT: Color32 = dossier::ON_ACTIVE;
    /// Selected rows and active segments.
    pub const ACCENT_SOFT: Color32 = dossier::PAPER_PICKED;

    pub const DANGER: Color32 = dossier::STAMP;
    pub const DANGER_SOFT: Color32 = dossier::PAPER_DANGER;
    pub const POSITIVE: Color32 = dossier::INK_POSITIVE;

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

/// Light ink and brass, for what is written straight over the dark map: the main menu.
pub mod night {
    use super::Color32;

    pub const SURFACE: Color32 = Color32::from_rgb(0x15, 0x1B, 0x23);
    pub const SURFACE_RAISED: Color32 = Color32::from_rgb(0x1D, 0x25, 0x30);
    pub const SURFACE_HOVER: Color32 = Color32::from_rgb(0x24, 0x2D, 0x3A);
    pub const SURFACE_SUNKEN: Color32 = Color32::from_rgb(0x0F, 0x14, 0x1A);
    pub const BORDER: Color32 = Color32::from_rgb(0x2C, 0x35, 0x42);
    pub const BORDER_STRONG: Color32 = Color32::from_rgb(0x46, 0x51, 0x62);

    pub const TEXT: Color32 = Color32::from_rgb(0xEC, 0xE3, 0xCF);
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(0xA9, 0xA0, 0x8E);
    pub const TEXT_FAINT: Color32 = Color32::from_rgb(0x9A, 0x94, 0x88);

    pub const ACCENT: Color32 = Color32::from_rgb(0xC9, 0xA4, 0x4C);
    pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0xDD, 0xBA, 0x62);
    pub const ACCENT_PRESSED: Color32 = Color32::from_rgb(0xAE, 0x8A, 0x38);
    pub const ON_ACCENT: Color32 = Color32::from_rgb(0x1A, 0x14, 0x08);
    pub const ACCENT_SOFT: Color32 = Color32::from_rgb(0x2E, 0x26, 0x12);

    pub const DANGER: Color32 = Color32::from_rgb(0xD4, 0x7D, 0x71);
    pub const DANGER_SOFT: Color32 = Color32::from_rgb(0x3A, 0x1D, 0x1A);
    pub const POSITIVE: Color32 = Color32::from_rgb(0x7F, 0xB0, 0x72);
}

/// The "Atlas and dossier" style: mid-century folders over the desk. [`crate::dossier`] draws its
/// pieces; [`color`] gives its inks to every window by their role.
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
    /// A figure on the card under the pointer.
    pub const FOLDER_HOVER: Color32 = Color32::from_rgb(0xE4, 0xCE, 0xA4);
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
    /// Under a slip lying on a sheet.
    pub const SLIP: Shadow = below(1, 3, Color32::from_black_alpha(0x55));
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
    use super::{Color32, color, dossier, night};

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

    /// The light inks over the dark map: no exceptions.
    #[test]
    fn inks_read_at_night() {
        use night::*;
        let mut wrong = Vec::new();
        for (name, ink) in [
            ("text", TEXT),
            ("muted", TEXT_MUTED),
            ("faint", TEXT_FAINT),
            ("accent", ACCENT),
            ("danger", DANGER),
            ("positive", POSITIVE),
        ] {
            for (k, s) in [
                color::BACKDROP,
                SURFACE,
                SURFACE_RAISED,
                SURFACE_HOVER,
                SURFACE_SUNKEN,
            ]
            .iter()
            .enumerate()
            {
                check(&mut wrong, &format!("{name} on night {k}"), ink, *s);
            }
        }
        for (pair, ink, surface) in [
            ("on accent", ON_ACCENT, ACCENT),
            ("on accent, hover", ON_ACCENT, ACCENT_HOVER),
            ("on accent, pressed", ON_ACCENT, ACCENT_PRESSED),
            ("accent, selected", ACCENT, ACCENT_SOFT),
            ("text, danger button", TEXT, DANGER_SOFT),
        ] {
            check(&mut wrong, pair, ink, surface);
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
                check(&mut wrong, &format!("{name} on sheet {k}"), ink, *s);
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
                check(&mut wrong, &format!("{name} on slip {k}"), ink, *s);
            }
        }
        for (pair, ink, surface) in [
            ("on active, hover", ON_ACTIVE, ACTIVE_HOVER),
            ("on heading", ON_ACTIVE, INK_HEADING),
            ("on heading, hover", ON_ACTIVE, color::ACCENT_HOVER),
            ("on heading, pressed", ON_ACTIVE, color::ACCENT_PRESSED),
            ("ink on folder", INK, FOLDER),
            ("ink on tab", INK, FOLDER_TAB),
            ("muted on folder", INK_MUTED_ON_FOLDER, FOLDER),
            ("on stamp", ON_STAMP, STAMP),
            ("on active", ON_ACTIVE, ACTIVE),
            ("muted on active", ON_ACTIVE_MUTED, ACTIVE),
        ] {
            check(&mut wrong, pair, ink, surface);
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    fn check(wrong: &mut Vec<String>, pair: &str, ink: Color32, surface: Color32) {
        let r = contrast(ink, surface);
        if r < TEXT {
            wrong.push(format!("{pair}: {r:.2}, under {TEXT}"));
        }
    }
}
