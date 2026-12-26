//! Colours that stand for data: the map's lenses, fronts, technologies, the sea. The only place
//! where they are defined; the interface's own colours are in [`crate::tokens`].
//!
//! A map colour is an [`Rgb`], because the map's shader takes an alpha of its own (it asks for the
//! hatch); [`fill`] turns one into a colour of the interface.

use egui::Color32;

use crate::tokens::color;

pub type Rgb = [u8; 3];

/// The colour at full opacity, for a legend or a sample.
pub const fn fill(c: Rgb) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// The colour as the map's palette takes it, opaque.
pub const fn opaque(c: Rgb) -> [u8; 4] {
    [c[0], c[1], c[2], 255]
}

pub mod map {
    use super::{Color32, Rgb};

    /// Paper tone for land with nothing to show in the current lens.
    pub const EMPTY: Rgb = [196, 188, 170];
    /// Land without an owner.
    pub const UNOWNED: (u8, u8, u8) = (120, 112, 98);
    /// A country born in the game that history did not make.
    pub const NEW_COUNTRY: (u8, u8, u8) = (150, 150, 140);
    /// A country with nothing special, as a legend's sample.
    pub const ANY_COUNTRY: (u8, u8, u8) = (150, 150, 150);

    /// Ink of the countries' names, fainter behind the menus.
    pub const fn label_ink(alpha: u8) -> Color32 {
        Color32::from_rgba_unmultiplied_const(22, 17, 12, alpha)
    }

    /// The strip of paper under a city's name.
    pub const fn label_paper(alpha: u8) -> Color32 {
        Color32::from_rgba_unmultiplied_const(238, 227, 200, alpha)
    }

    /// The glow of a trade zone.
    pub fn trade_glow(alpha: u8) -> Color32 {
        Color32::from_rgba_unmultiplied(255, 208, 106, alpha)
    }

    /// Shortage, half and plenty.
    pub const SHORT: Rgb = [190, 60, 50];
    pub const HALF: Rgb = [215, 170, 70];
    pub const MET: Rgb = [80, 150, 80];

    /// Land fit for a use, at its best.
    pub const FARM_HIGH: Rgb = [40, 120, 50];

    /// Köppen colours, close to the usual classification maps so they read at once.
    pub const CLIMATES: [Rgb; 14] = [
        [0, 70, 160],    // tropical rainforest
        [40, 120, 220],  // tropical monsoon
        [110, 170, 235], // tropical savanna
        [220, 60, 50],   // hot desert
        [240, 150, 150], // cold desert
        [230, 150, 50],  // hot steppe
        [240, 205, 110], // cold steppe
        [235, 225, 60],  // mediterranean
        [140, 210, 90],  // humid subtropical
        [60, 160, 70],   // oceanic
        [60, 190, 200],  // humid continental
        [120, 90, 170],  // subarctic
        [150, 150, 150], // tundra
        [235, 240, 245], // ice cap
    ];

    /// Hue of each resource's ramp.
    pub fn resource(key: &str) -> Rgb {
        match key {
            "coal" | "oil" | "natural_gas" => [40, 40, 48],
            "iron_ore" | "manganese" | "chromium" => [150, 60, 40],
            "copper" => [190, 95, 30],
            "bauxite" => [170, 50, 70],
            "gold" => [200, 150, 20],
            "uranium" => [60, 150, 40],
            "rare_earths" => [110, 40, 160],
            "phosphate" | "potash" | "sulfur" => [160, 150, 20],
            _ => [40, 90, 140],
        }
    }

    /// The country the influence lens looks at.
    pub const FOCUS: Rgb = [205, 165, 70];
    /// Influence ramp: from the paper of "none measured" to this.
    pub const INFLUENCE_HIGH: Rgb = [30, 70, 140];
    /// A pair the influence knows with no channel measured.
    pub const UNMEASURED: Rgb = [178, 170, 152];

    /// The blocs, in the order the legend lists them; each comes with its name there.
    pub const BLOCS: [Rgb; 10] = [
        [178, 62, 52],
        [52, 96, 170],
        [70, 140, 70],
        [150, 90, 170],
        [210, 140, 40],
        [40, 150, 150],
        [140, 100, 60],
        [200, 90, 140],
        [100, 110, 40],
        [90, 90, 90],
    ];
    /// What a bloc's colour is mixed with for the members that do not lead it.
    pub const BLOC_MEMBER: Rgb = [236, 228, 210];

    /// The player's fronts, by order, on the map and in the war window.
    pub const FRONTS: [Rgb; 8] = [
        [196, 120, 40],
        [60, 120, 190],
        [130, 70, 160],
        [40, 140, 110],
        [190, 160, 40],
        [170, 70, 90],
        [90, 150, 50],
        [110, 110, 120],
    ];
    /// The line no front covers (FR8), hatched.
    pub const UNCOVERED: Rgb = [200, 40, 40];
    /// The rest of the line a front being drawn may take.
    pub const FRONT_LINE: Rgb = [150, 150, 150];

    /// On gold; behind exchange control, hatched.
    pub const GOLD_ON: Rgb = [201, 164, 76];
    pub const GOLD_CONTROL: Rgb = [160, 70, 60];

    /// The states' metrics: from the paper of the lowest to this.
    pub const STATE_HIGH: Rgb = [30, 105, 120];
}

pub mod sea {
    use super::{Color32, Rgb};

    /// Tints of the zones, painted see-through: neighbours differ, no zone shouts.
    const ZONES: [Rgb; 6] = [
        [70, 120, 160],
        [60, 140, 150],
        [90, 110, 170],
        [60, 130, 130],
        [100, 130, 165],
        [75, 105, 145],
    ];
    const ZONE_ALPHA: u8 = 70;

    /// The tint of a zone, by its id.
    pub const fn zone(id: u8) -> Color32 {
        let t = ZONES[(id as usize * 7) % ZONES.len()];
        Color32::from_rgba_unmultiplied_const(t[0], t[1], t[2], ZONE_ALPHA)
    }

    pub const ZONE_EDGE: Color32 = Color32::from_rgba_unmultiplied_const(20, 35, 55, 200);

    /// A zone that may be chosen on the map, and the one under the pointer or already chosen.
    pub const LIT: Color32 = Color32::from_rgba_unmultiplied_const(150, 200, 225, 110);
    pub const LIT_CHOSEN: Color32 = Color32::from_rgba_unmultiplied_const(240, 246, 250, 130);

    /// Ice on the map: the lines of the seasonal, and the two tones of the permanent.
    pub const ICE_SEASONAL: Color32 = Color32::from_rgba_unmultiplied_const(225, 235, 245, 130);
    pub const ICE_LINE: Color32 = Color32::from_rgba_unmultiplied_const(235, 242, 250, 170);
    pub const ICE: Color32 = Color32::from_rgba_unmultiplied_const(200, 215, 230, 110);
    /// The same ice in the legend, opaque.
    pub const LEGEND_ICE_SEASONAL: Color32 = Color32::from_rgb(225, 235, 245);
    pub const LEGEND_ICE: Color32 = Color32::from_rgb(200, 215, 230);
    pub const LEGEND_ICE_LINE: Color32 = Color32::from_rgb(245, 248, 252);

    pub const NAME: Color32 = Color32::from_rgb(214, 228, 240);
    pub const NAME_SHADOW: Color32 = Color32::from_black_alpha(160);
    /// The dashes of the trade between countries, their edge, and the tint of the pair pointed at.
    pub const TRADE: Color32 = Color32::from_rgb(250, 240, 214);
    pub const TRADE_EDGE: Color32 = Color32::from_black_alpha(150);
    pub const TRADE_LIT: Color32 = Color32::from_rgb(255, 176, 74);
    /// Under the line of a route.
    pub const ROUTE_CASING: Color32 = Color32::from_black_alpha(140);
    /// Outline of the two ends of a route.
    pub const ROUTE_END: Color32 = Color32::BLACK;
    /// An open strait or canal off the route, and the outline of any.
    pub const PASSAGE: Color32 = Color32::from_rgb(235, 228, 210);
    pub const PASSAGE_EDGE: Color32 = Color32::from_black_alpha(200);
}

pub mod flag {
    use super::Color32;

    /// The country's code where it has no image.
    pub const CODE: Color32 = Color32::from_rgba_unmultiplied_const(255, 248, 230, 210);
    /// Light at the top and shade at the bottom, so flat flags read as cloth.
    pub const SHEEN: Color32 = Color32::from_rgba_premultiplied(22, 22, 22, 22);
    pub const SHADE: Color32 = Color32::from_black_alpha(40);
}

pub mod tech {
    use super::{Color32, color};

    /// How far a technology has come.
    pub const UNKNOWN: Color32 = color::TEXT_FAINT;
    pub const SCIENCE: Color32 = color::ACCENT;
    pub const PROTOTYPE: Color32 = Color32::from_rgb(0x85, 0x56, 0x10);
    pub const INDUSTRIAL: Color32 = color::POSITIVE;
    pub const DIFFUSED: Color32 = Color32::from_rgb(0x1C, 0x68, 0x68);

    /// Each field, in the order of the simulation's `FIELDS`.
    pub const FIELDS: [Color32; 12] = [
        Color32::from_rgb(0x8F, 0xB8, 0x60),
        Color32::from_rgb(0xB0, 0x8A, 0x5A),
        Color32::from_rgb(0xE0, 0xB0, 0x40),
        Color32::from_rgb(0x9A, 0xA4, 0xB0),
        Color32::from_rgb(0xB0, 0x7C, 0xC6),
        Color32::from_rgb(0xD0, 0x88, 0x50),
        Color32::from_rgb(0x60, 0xB0, 0xE0),
        Color32::from_rgb(0x50, 0xC8, 0xB0),
        Color32::from_rgb(0x70, 0x90, 0xE0),
        Color32::from_rgb(0xE0, 0x70, 0x80),
        Color32::from_rgb(0xC0, 0x50, 0x48),
        Color32::from_rgb(0xD0, 0xA0, 0xC8),
    ];
}

/// Levels of schooling in the pyramid: none, reads without school, primary, secondary, tertiary
/// (a ramp from sand to dark blue, as ink on paper).
pub const SCHOOLING: [Color32; 5] = [
    Color32::from_rgb(0xC9, 0xB9, 0x92),
    Color32::from_rgb(0xA6, 0x9A, 0x7E),
    Color32::from_rgb(0x8A, 0xA5, 0xC0),
    Color32::from_rgb(0x4F, 0x77, 0xA0),
    Color32::from_rgb(0x1F, 0x3D, 0x5E),
];

/// The table under the map, by age: 1925, 1950, 1970, 1992 on.
pub mod table {
    use super::Color32;

    const fn c(r: u8, g: u8, b: u8) -> Color32 {
        Color32::from_rgb(r, g, b)
    }
    const fn a(r: u8, g: u8, b: u8, a: u8) -> Color32 {
        Color32::from_rgba_unmultiplied_const(r, g, b, a)
    }

    pub const WOOD: [Color32; 4] = [
        c(106, 58, 31),
        c(168, 109, 54),
        c(141, 143, 134),
        c(201, 171, 132),
    ];
    pub const GRAIN: [Color32; 4] = [c(28, 11, 4), c(75, 37, 13), c(59, 63, 58), c(138, 106, 69)];
    pub const FELT: [Color32; 4] = [c(31, 61, 51), c(90, 42, 34), c(76, 90, 76), c(43, 50, 56)];
    pub const THREAD: [Color32; 4] = [
        c(195, 157, 82),
        c(217, 192, 138),
        c(57, 66, 58),
        c(74, 84, 92),
    ];
    /// Lit, body and dark.
    pub const METAL: [[Color32; 3]; 4] = [
        [c(243, 221, 162), c(180, 140, 66), c(126, 93, 39)],
        [c(240, 230, 196), c(183, 160, 106), c(111, 92, 51)],
        [c(240, 242, 240), c(155, 162, 159), c(101, 108, 105)],
        [c(228, 236, 240), c(139, 152, 161), c(77, 89, 98)],
    ];

    pub const SHADE: Color32 = a(0, 0, 0, 52);
    pub const OUTLINE: Color32 = a(0, 0, 0, 85);
    pub const SHINE: Color32 = a(255, 255, 255, 136);
    pub const GLINT: Color32 = a(255, 255, 255, 80);
    pub const FOLD: Color32 = a(0, 0, 0, 34);

    pub const FOLDERS: [Color32; 3] = [c(201, 167, 103), c(185, 128, 90), c(217, 191, 143)];
    pub const LABEL: Color32 = c(243, 236, 216);
    pub const TYPED: Color32 = c(42, 39, 35);
    pub const FADED: Color32 = c(92, 85, 72);
    pub const BLUR: Color32 = a(43, 36, 25, 130);
    pub const TAPE: [Color32; 2] = [a(233, 217, 160, 219), a(232, 238, 240, 115)];
    pub const BOARD: [Color32; 2] = [c(74, 42, 22), c(51, 56, 59)];
    pub const LEAF: Color32 = c(244, 239, 225);
    pub const RED: Color32 = c(165, 41, 31);
    pub const STEEL: Color32 = c(85, 85, 85);
    pub const BLACK: Color32 = c(43, 43, 45);
    pub const PAD: Color32 = c(91, 26, 26);
    /// Dark, wood and lit.
    pub const HANDLE: [Color32; 3] = [c(58, 29, 16), c(122, 68, 36), c(143, 85, 48)];
    pub const TRAY: Color32 = c(38, 22, 12);
    pub const GLASS: Color32 = c(98, 116, 134);
    pub const INK: Color32 = c(13, 26, 43);
    pub const BAKELITE: Color32 = c(230, 211, 168);
    pub const CLOTH: Color32 = c(107, 58, 34);
    pub const SCREEN_OFF: Color32 = c(24, 6, 6);
    pub const LED: Color32 = c(255, 74, 52);
    pub const KEYS: [Color32; 2] = [c(216, 210, 195), c(217, 119, 43)];
    pub const CASE: Color32 = c(170, 179, 185);
    pub const SCREEN: Color32 = c(169, 208, 222);
    pub const BUTTON: Color32 = c(125, 136, 144);
    /// The china and its rim.
    pub const CUPS: [(Color32, Color32); 4] = [
        (c(241, 234, 217), c(184, 143, 69)),
        (c(127, 174, 159), c(240, 230, 207)),
        (c(217, 119, 43), c(91, 44, 16)),
        (c(243, 244, 242), c(195, 201, 204)),
    ];
    pub const COFFEE: Color32 = c(44, 21, 9);
    pub const CREAM: Color32 = c(185, 121, 63);
    /// The body and the metal.
    pub const PENS: [(Color32, Color32); 4] = [
        (c(21, 18, 15), c(220, 184, 101)),
        (c(123, 31, 26), c(216, 211, 196)),
        (c(36, 88, 168), c(213, 217, 219)),
        (c(170, 178, 184), c(89, 99, 107)),
    ];
    pub const SLIPS: [Color32; 4] = [
        c(233, 220, 182),
        c(239, 230, 198),
        c(241, 239, 228),
        c(250, 250, 250),
    ];
    pub const OFFICE: Color32 = c(122, 42, 34);
    /// The face and its marks.
    pub const RULERS: [(Color32, Color32); 4] = [
        (c(217, 184, 120), c(59, 42, 20)),
        (c(239, 230, 198), c(64, 55, 42)),
        (c(207, 224, 223), c(51, 65, 63)),
        (c(223, 231, 234), c(57, 69, 76)),
    ];
}
