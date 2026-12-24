//! The table the map lies on, seen when the camera goes back past the whole map: the objects of
//! the time around the sheet. The wood, the felt and the sheet's margin are the map's shader's
//! (`desk` in `map.wgsl`); here are their colours, their measures and what lies on them.

use bf_ui_kit::palette::table as ink;
use bf_ui_kit::texture::{self, Grain};
use bf_ui_kit::theme;
use eframe::egui::epaint::TextShape;
use eframe::egui::{self, Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, Vec2};

use super::{Camera, MapData};

/// The table, in units of which the map takes [`MAP`].
pub const SIZE: Vec2 = Vec2::new(1600.0, 900.0);
/// Where the map lies on it.
pub const MAP: Rect = Rect {
    min: Pos2::new(206.0, 171.0),
    max: Pos2::new(1394.0, 766.0),
};

/// Side of a tile of the paper's grain, in the table's units.
const GRAIN_TILE: f32 = 420.0;

/// What the objects say.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Desk {
    pub year: i32,
    pub day: u32,
    pub month: String,
    /// The folders, from the top.
    pub folders: [String; 3],
    pub telegram: String,
}

/// Texels per unit of the table.
pub fn unit(map: &MapData) -> f32 {
    map.width as f32 / MAP.width()
}

/// The table's rectangle, in texels.
pub fn bounds(map: &MapData) -> Rect {
    let m = unit(map);
    Rect::from_min_size(Pos2::ZERO - MAP.min.to_vec2() * m, SIZE * m)
}

/// The wood, its grain (and how strong), the felt and its thread, for the shader.
pub fn materials(year: i32) -> [[f32; 4]; 4] {
    let i = age(year);
    let c = |c: Color32, a: f32| {
        [
            f32::from(c.r()) / 255.0,
            f32::from(c.g()) / 255.0,
            f32::from(c.b()) / 255.0,
            a,
        ]
    };
    [
        c(ink::WOOD[i], 0.0),
        c(ink::GRAIN[i], [1.0, 0.9, 0.25, 0.55][i]),
        c(ink::FELT[i], 0.0),
        c(ink::THREAD[i], 0.0),
    ]
}

/// Which table a year has.
fn age(year: i32) -> usize {
    match year {
        ..1950 => 0,
        1950..1970 => 1,
        1970..1992 => 2,
        _ => 3,
    }
}

/// An object on the table: its own axes, turned by `angle`, from `at`.
#[derive(Clone, Copy)]
struct Place<'a> {
    painter: &'a Painter,
    camera: &'a Camera,
    rect: Rect,
    unit: f32,
    at: Vec2,
    angle: f32,
}

impl Place<'_> {
    fn on(&self, x: f32, y: f32, degrees: f32) -> Self {
        Self {
            at: Vec2::new(x, y),
            angle: degrees.to_radians(),
            ..*self
        }
    }

    /// The sides that make a circle of this radius look round on the screen.
    fn round(&self, r: f32) -> u32 {
        ((r * self.scale()).sqrt() * 9.0).clamp(16.0, 200.0) as u32
    }

    /// Screen points per unit of the table.
    fn scale(&self) -> f32 {
        self.unit * self.camera.zoom
    }

    fn to(&self, p: Pos2) -> Pos2 {
        let (s, c) = self.angle.sin_cos();
        let turned = Vec2::new(p.x * c - p.y * s, p.x * s + p.y * c);
        let texel = (self.at + turned - MAP.min.to_vec2()) * self.unit;
        self.camera.to_screen(self.rect, texel.to_pos2())
    }

    fn convex(&self, points: impl IntoIterator<Item = Pos2>, fill: Color32) {
        let points = points.into_iter().map(|p| self.to(p)).collect();
        self.painter
            .add(Shape::convex_polygon(points, fill, Stroke::NONE));
    }

    fn block(&self, x: f32, y: f32, w: f32, h: f32, round: f32, fill: Color32) {
        self.convex(rounded(x, y, w, h, round), fill);
    }

    /// The grain of the paper over a block already filled.
    fn grain(&self, x: f32, y: f32, w: f32, h: f32, grain: Grain) {
        let corners = [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
            .map(|(x, y)| (self.to(Pos2::new(x, y)), Pos2::new(x, y) / GRAIN_TILE));
        self.painter
            .add(texture::grain_quad(self.painter.ctx(), corners, grain));
    }

    fn disc(&self, x: f32, y: f32, r: f32, fill: Color32) {
        self.oval(x, y, r, r, fill);
    }

    fn oval(&self, x: f32, y: f32, rx: f32, ry: f32, fill: Color32) {
        self.convex(arc(x, y, rx, ry, 0.0, 360.0, self.round(rx.max(ry))), fill);
    }

    fn line(&self, points: impl IntoIterator<Item = Pos2>, width: f32, color: Color32) {
        let points = points.into_iter().map(|p| self.to(p)).collect();
        self.painter.add(Shape::line(
            points,
            Stroke::new((width * self.scale()).max(0.5), color),
        ));
    }

    fn frame(&self, x: f32, y: f32, w: f32, h: f32, width: f32, color: Color32) {
        let mut points = rounded(x, y, w, h, 0.0);
        points.push(points[0]);
        self.line(points, width, color);
    }

    /// The soft shadow of a block, falling `drop` below it.
    fn shade(&self, x: f32, y: f32, w: f32, h: f32, round: f32, drop: f32) {
        // It falls down the table, whichever way the object is turned.
        let (s, c) = self.angle.sin_cos();
        let (x, y) = (x + drop * s, y + drop * c);
        for grow in [6.0, 3.0, 0.0] {
            self.block(
                x - grow,
                y - grow,
                w + grow * 2.0,
                h + grow * 2.0,
                round + grow,
                ink::SHADE,
            );
        }
    }

    fn text(&self, x: f32, y: f32, text: &str, font: fn(f32) -> FontId, size: f32, color: Color32) {
        self.fitted(x, y, text, font, size, f32::INFINITY, color);
    }

    /// Text centred at a point, smaller if it would pass `width`.
    #[allow(clippy::too_many_arguments)]
    fn fitted(
        &self,
        x: f32,
        y: f32,
        text: &str,
        font: fn(f32) -> FontId,
        size: f32,
        width: f32,
        color: Color32,
    ) {
        // Whole sizes: a new one for every step of the zoom would fill the atlas of glyphs.
        let mut px = (size * self.scale()).round();
        if px < 5.0 {
            return;
        }
        let mut galley = self
            .painter
            .layout_no_wrap(text.to_owned(), font(px), color);
        let room = width * self.scale();
        if galley.size().x > room {
            px = (px * room / galley.size().x).floor().max(5.0);
            galley = self
                .painter
                .layout_no_wrap(text.to_owned(), font(px), color);
        }
        let corner = self.to(Pos2::new(x, y)) - galley.size() / 2.0;
        let shape = TextShape::new(corner, galley, color)
            .with_angle_and_anchor(self.angle, Align2::CENTER_CENTER);
        self.painter.add(shape);
    }
}

fn arc(x: f32, y: f32, rx: f32, ry: f32, from: f32, to: f32, steps: u32) -> Vec<Pos2> {
    // A whole turn does not repeat its first point.
    let last = if to - from >= 360.0 { steps } else { steps - 1 };
    (0..steps)
        .map(|i| {
            let a = (from + (to - from) * i as f32 / last as f32).to_radians();
            Pos2::new(x + rx * a.cos(), y + ry * a.sin())
        })
        .collect()
}

fn rounded(x: f32, y: f32, w: f32, h: f32, round: f32) -> Vec<Pos2> {
    let r = round.min(w / 2.0).min(h / 2.0);
    if r <= 0.0 {
        return [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
            .map(Pos2::from)
            .to_vec();
    }
    let corner = |cx: f32, cy: f32, from: f32| arc(cx, cy, r, r, from, from + 90.0, 7);
    [
        corner(x + r, y + r, 180.0),
        corner(x + w - r, y + r, 270.0),
        corner(x + w - r, y + h - r, 0.0),
        corner(x + r, y + h - r, 90.0),
    ]
    .concat()
}

/// Paints what lies on the table, where it is in sight.
pub fn paint(ui: &egui::Ui, rect: Rect, camera: &Camera, map: &MapData, desk: &Desk) {
    let painter = ui.painter().with_clip_rect(rect);
    let unit = unit(map);
    let i = age(desk.year);
    let sight = camera.sight(rect);
    let table = Place {
        painter: &painter,
        camera,
        rect,
        unit,
        at: Vec2::ZERO,
        angle: 0.0,
    };
    // An object and the circle that holds it, on the table.
    let object = |x: f32, y: f32, reach: f32, draw: &dyn Fn()| {
        let at = (Pos2::new(x, y) - MAP.min) * unit;
        if sight.expand(reach * unit).contains(at.to_pos2()) {
            draw();
        }
    };

    for (n, (x, y, turn)) in [(8.0, 372.0, -6.0), (2.0, 398.0, 3.0), (12.0, 424.0, -2.0)]
        .into_iter()
        .enumerate()
    {
        object(100.0, y + 80.0, 160.0, &|| {
            folder(&table.on(x, y, turn), ink::FOLDERS[n], &desk.folders[n]);
        });
    }
    margin(&table);
    corners(&table, i);
    object(1494.0, 262.0, 130.0, &|| {
        calendar(&table.on(1432.0, 190.0, 3.0), i, desk)
    });
    object(84.0, 670.0, 120.0, &|| stamp(&table.on(74.0, 640.0, 0.0)));
    for (x, y, turn) in [
        (150.0, 602.0, 20.0),
        (172.0, 628.0, 75.0),
        (134.0, 650.0, -30.0),
    ] {
        object(x, y, 40.0, &|| clip(&table.on(x, y, turn), i));
    }
    object(110.0, 230.0, 190.0, &|| match i {
        0 => inkwell(&table.on(116.0, 180.0, 0.0)),
        1 => radio(&table.on(28.0, 150.0, 0.0)),
        2 => calculator(&table.on(34.0, 142.0, -3.0)),
        _ => telephone(&table.on(58.0, 142.0, -5.0)),
    });
    object(1496.0, 742.0, 100.0, &|| cup(&table, i));
    object(1220.0, 860.0, 200.0, &|| {
        pen(&table.on(1060.0, 866.0, -3.0), i)
    });
    object(1496.0, 465.0, 150.0, &|| {
        telegram(&table.on(1398.0, 392.0, -4.0), i, &desk.telegram);
    });
    object(610.0, 868.0, 320.0, &|| {
        ruler(&table.on(330.0, 846.0, 0.8), i)
    });
}

fn folder(p: &Place<'_>, color: Color32, name: &str) {
    p.shade(0.0, 14.0, 200.0, 150.0, 2.0, 5.0);
    p.convex(
        [(0.0, 0.0), (70.0, 0.0), (78.0, 14.0), (0.0, 14.0)].map(Pos2::from),
        color,
    );
    p.block(0.0, 14.0, 200.0, 150.0, 0.0, color);
    p.grain(0.0, 14.0, 200.0, 150.0, Grain::Card);
    p.line(
        [Pos2::new(0.0, 22.0), Pos2::new(200.0, 22.0)],
        1.0,
        ink::FOLD,
    );
    p.block(8.0, 3.0, 56.0, 12.0, 0.0, ink::LABEL);
    p.fitted(36.0, 9.0, name, theme::typed_bold, 10.5, 52.0, ink::TYPED);
}

/// The grain on the sheet's margin, which the shader fills.
fn margin(table: &Place<'_>) {
    let (sheet, map) = (MAP.expand(14.0), MAP);
    let strip = |a: Pos2, b: Pos2| {
        table.grain(a.x, a.y, b.x - a.x, b.y - a.y, Grain::Paper);
    };
    strip(sheet.min, Pos2::new(sheet.max.x, map.min.y));
    strip(Pos2::new(sheet.min.x, map.max.y), sheet.max);
    strip(Pos2::new(sheet.min.x, map.min.y), map.left_bottom());
    strip(map.right_top(), Pos2::new(sheet.max.x, map.max.y));
}

/// What holds the sheet: brass tacks, later tape.
fn corners(table: &Place<'_>, i: usize) {
    let sheet = MAP.expand(14.0);
    for (x, y, turn) in [
        (sheet.min.x, sheet.min.y, -40.0),
        (sheet.max.x, sheet.min.y, 40.0),
        (sheet.min.x, sheet.max.y, 40.0),
        (sheet.max.x, sheet.max.y, -40.0),
    ] {
        if i == 0 {
            let inward = sheet.center() - Pos2::new(x, y);
            let p = table.on(
                x + inward.x.signum() * 13.0,
                y + inward.y.signum() * 13.0,
                0.0,
            );
            p.shade(-9.0, -9.0, 18.0, 18.0, 9.0, 4.0);
            brass(&p, 0.0, 0.0, 10.0);
        } else {
            let tape = ink::TAPE[usize::from(i == 3)];
            table
                .on(x, y, turn)
                .block(-42.0, -13.0, 84.0, 26.0, 0.0, tape);
        }
    }
}

/// A knob of brass, lit from the upper left.
fn brass(p: &Place<'_>, x: f32, y: f32, r: f32) {
    let [light, body, dark] = ink::METAL[0];
    p.disc(x, y, r, dark);
    p.disc(x - r * 0.08, y - r * 0.10, r * 0.86, body);
    p.disc(x - r * 0.24, y - r * 0.30, r * 0.42, light);
}

fn calendar(p: &Place<'_>, i: usize, desk: &Desk) {
    p.shade(-6.0, -6.0, 136.0, 150.0, 4.0, 8.0);
    p.block(
        -6.0,
        -6.0,
        136.0,
        150.0,
        4.0,
        ink::BOARD[usize::from(i > 1)],
    );
    p.block(0.0, 0.0, 124.0, 136.0, 0.0, ink::LEAF);
    p.grain(0.0, 0.0, 124.0, 136.0, Grain::Paper);
    p.block(0.0, 0.0, 124.0, 30.0, 0.0, ink::RED);
    for x in [34.0, 90.0] {
        p.disc(x, -2.0, 4.0, ink::STEEL);
    }
    if desk.day > 0 {
        p.fitted(
            62.0,
            15.0,
            &desk.month,
            theme::stamp,
            17.0,
            112.0,
            Color32::WHITE,
        );
        p.text(
            62.0,
            74.0,
            &desk.day.to_string(),
            theme::serif,
            66.0,
            ink::TYPED,
        );
        p.text(
            62.0,
            119.0,
            &desk.year.to_string(),
            theme::typed,
            14.0,
            ink::FADED,
        );
    }
}

fn stamp(p: &Place<'_>) {
    p.shade(-44.0, 34.0, 112.0, 70.0, 5.0, 8.0);
    p.block(-44.0, 34.0, 112.0, 70.0, 5.0, ink::BLACK);
    p.block(-36.0, 42.0, 96.0, 54.0, 2.0, ink::PAD);
    let [dark, wood, light] = ink::HANDLE;
    p.shade(-16.0, 14.0, 60.0, 18.0, 9.0, 5.0);
    p.oval(14.0, 22.0, 33.0, 12.0, dark);
    p.convex(
        [(-3.0, 18.0), (7.0, -26.0), (21.0, -26.0), (31.0, 18.0)].map(Pos2::from),
        wood,
    );
    p.oval(14.0, 18.0, 17.0, 5.0, wood);
    p.oval(14.0, -36.0, 17.0, 16.0, wood);
    p.oval(12.0, -42.0, 12.0, 9.0, light);
}

fn clip(p: &Place<'_>, i: usize) {
    let mut wire = vec![Pos2::new(0.0, 0.0)];
    wire.extend(arc(20.0, 5.0, 5.0, 5.0, -90.0, 90.0, 9));
    wire.extend(arc(-4.0, 6.5, 3.5, 3.5, 90.0, 270.0, 9));
    wire.push(Pos2::new(16.0, 3.0));
    p.line(wire, 2.0, ink::METAL[i][1]);
}

fn inkwell(p: &Place<'_>) {
    let [light, body, dark] = ink::METAL[0];
    p.shade(-58.0, -40.0, 116.0, 86.0, 6.0, 9.0);
    p.block(-58.0, -40.0, 116.0, 86.0, 6.0, dark);
    p.block(-58.0, -40.0, 114.0, 83.0, 6.0, body);
    p.line(
        [Pos2::new(-54.0, -38.0), Pos2::new(52.0, -38.0)],
        2.0,
        light,
    );
    p.block(-50.0, -32.0, 100.0, 70.0, 4.0, ink::TRAY);
    p.disc(0.0, 3.0, 29.0, ink::GLASS);
    p.disc(0.0, 3.0, 24.0, ink::INK);
    brass(p, 0.0, 3.0, 17.0);
}

fn radio(p: &Place<'_>) {
    p.shade(0.0, 0.0, 164.0, 96.0, 14.0, 9.0);
    p.block(0.0, 0.0, 164.0, 96.0, 14.0, ink::BAKELITE);
    p.block(12.0, 12.0, 88.0, 72.0, 6.0, ink::CLOTH);
    for i in 0..9 {
        let y = 19.0 + i as f32 * 7.2;
        p.line(
            [Pos2::new(16.0, y), Pos2::new(96.0, y)],
            1.6,
            ink::FOLDERS[2],
        );
    }
    p.disc(132.0, 36.0, 21.0, ink::METAL[0][2]);
    p.disc(132.0, 36.0, 19.0, ink::LABEL);
    p.line(
        [Pos2::new(132.0, 36.0), Pos2::new(142.0, 23.0)],
        2.0,
        ink::RED,
    );
    p.disc(132.0, 74.0, 8.0, ink::CLOTH);
}

fn calculator(p: &Place<'_>) {
    p.shade(0.0, 0.0, 146.0, 178.0, 9.0, 8.0);
    p.block(0.0, 0.0, 146.0, 178.0, 9.0, ink::BLACK);
    p.block(12.0, 12.0, 122.0, 32.0, 0.0, ink::SCREEN_OFF);
    p.text(112.0, 28.0, "0.", theme::typed_bold, 24.0, ink::LED);
    for i in 0..16u8 {
        let (x, y) = (f32::from(i % 4), f32::from(i / 4));
        let key = ink::KEYS[usize::from(i % 4 == 3)];
        p.block(12.0 + x * 31.0, 56.0 + y * 29.0, 26.0, 22.0, 3.0, key);
    }
}

fn telephone(p: &Place<'_>) {
    p.shade(0.0, 0.0, 86.0, 184.0, 16.0, 8.0);
    p.block(0.0, 0.0, 86.0, 184.0, 16.0, ink::CASE);
    p.block(5.0, 5.0, 76.0, 174.0, 12.0, ink::BLACK);
    p.block(12.0, 24.0, 62.0, 58.0, 0.0, ink::SCREEN);
    for i in 0..12u8 {
        let (x, y) = (f32::from(i % 3), f32::from(i / 3));
        p.block(
            13.0 + x * 21.0,
            98.0 + y * 18.0,
            18.0,
            13.0,
            4.0,
            ink::BUTTON,
        );
    }
}

/// Seen from above: the handle leaves the edge of the cup, its outer end rounded.
fn cup(table: &Place<'_>, i: usize) {
    let (china, rim) = ink::CUPS[i];
    let p = table.on(1496.0, 742.0, 0.0);
    p.shade(-70.0, -70.0, 140.0, 140.0, 70.0, 9.0);
    p.disc(0.0, 0.0, 72.0, china);
    p.disc(0.0, 0.0, 66.5, rim);
    p.disc(0.0, 0.0, 63.5, china);
    let handle = table.on(1496.0, 742.0, -28.0);
    let shape = |grow: f32| {
        let mut out = vec![Pos2::new(38.0, -6.5 - grow)];
        out.extend(arc(64.5, 0.0, 6.5 + grow, 6.5 + grow, -90.0, 90.0, 13));
        out.push(Pos2::new(38.0, 6.5 + grow));
        out
    };
    handle.convex(shape(0.8), ink::OUTLINE);
    handle.convex(shape(-0.4), china);
    let shine = [Pos2::new(47.0, -2.0), Pos2::new(64.0, -2.0)];
    handle.line(shine, 2.0, ink::SHINE);
    p.disc(0.0, 0.0, 45.0, ink::OUTLINE);
    p.disc(0.0, 0.0, 43.5, china);
    p.disc(0.0, 0.0, 37.0, ink::COFFEE);
    p.line(arc(0.0, 0.0, 29.0, 29.0, 206.0, 262.0, 32), 4.0, ink::CREAM);
}

fn pen(p: &Place<'_>, i: usize) {
    let (body, metal) = ink::PENS[i];
    p.shade(4.0, -8.0, 296.0, 16.0, 8.0, 7.0);
    p.block(0.0, -10.0, 176.0, 20.0, 9.0, body);
    p.convex(
        [
            (170.0, -10.0),
            (273.0, -10.0),
            (301.0, -3.0),
            (301.0, 3.0),
            (273.0, 10.0),
            (170.0, 10.0),
        ]
        .map(Pos2::from),
        body,
    );
    p.convex(
        [(301.0, -3.0), (333.0, 0.0), (301.0, 3.0)].map(Pos2::from),
        metal,
    );
    p.block(166.0, -11.0, 7.0, 22.0, 0.0, metal);
    p.block(179.0, -11.0, 3.0, 22.0, 0.0, metal);
    p.block(12.0, -13.0, 114.0, 5.0, 2.5, metal);
    p.line(
        [Pos2::new(11.0, -6.0), Pos2::new(268.0, -6.0)],
        1.5,
        ink::GLINT,
    );
}

fn telegram(p: &Place<'_>, i: usize, title: &str) {
    p.shade(0.0, 0.0, 196.0, 150.0, 0.0, 6.0);
    p.block(0.0, 0.0, 196.0, 150.0, 0.0, ink::SLIPS[i]);
    p.grain(0.0, 0.0, 196.0, 150.0, Grain::Paper);
    p.frame(8.0, 8.0, 180.0, 134.0, 1.0, ink::OFFICE);
    p.fitted(98.0, 27.0, title, theme::stamp, 17.0, 165.0, ink::OFFICE);
    p.line(
        [Pos2::new(18.0, 42.0), Pos2::new(178.0, 42.0)],
        1.0,
        ink::OFFICE,
    );
    // Typed lines, too small to be read from the chair.
    for (n, words) in [
        [34.0, 18.0, 52.0, 26.0],
        [22.0, 44.0, 12.0, 46.0],
        [40.0, 30.0, 0.0, 0.0],
    ]
    .iter()
    .enumerate()
    {
        let mut x = 18.0;
        for w in words.iter().filter(|w| **w > 0.0) {
            p.block(x, 60.0 + n as f32 * 20.0, *w, 5.0, 1.0, ink::BLUR);
            x += w + 7.0;
        }
    }
}

fn ruler(p: &Place<'_>, i: usize) {
    let (face, mark) = ink::RULERS[i];
    p.shade(0.0, 0.0, 560.0, 36.0, 0.0, 5.0);
    p.block(0.0, 0.0, 560.0, 36.0, 0.0, face);
    for n in 0..111 {
        let long = if n % 10 == 0 {
            14.0
        } else if n % 5 == 0 {
            10.0
        } else {
            6.0
        };
        let x = 6.0 + n as f32 * 5.0;
        p.line([Pos2::new(x, 0.0), Pos2::new(x, long)], 0.9, mark);
        if n % 10 == 0 && n > 0 && n < 110 {
            p.text(x, 24.0, &(n / 10).to_string(), theme::typed, 11.0, mark);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shape_is_closed_and_inside_its_box() {
        for round in [0.0, 5.0, 40.0] {
            let points = rounded(2.0, 3.0, 40.0, 20.0, round);
            let b = Rect::from_points(&points);
            assert!((b.min - Pos2::new(2.0, 3.0)).length() < 0.01, "{b:?}");
            assert!((b.max - Pos2::new(42.0, 23.0)).length() < 0.01, "{b:?}");
        }
        let ring = arc(0.0, 0.0, 1.0, 1.0, 0.0, 360.0, 8);
        assert!(
            (ring[0] - ring[7]).length() > 0.5,
            "the first point comes once"
        );
    }

    #[test]
    fn every_year_has_a_table() {
        assert_eq!(
            [1925, 1949, 1950, 1970, 1992, 2026].map(age),
            [0, 0, 1, 2, 3, 3]
        );
    }
}
