//! The ships moored off a city by the sea, drawn by hand here: a liner and a freighter. How many
//! lie there comes from the trade of its state (`cities.rs`); where, from the water around it.

use std::f32::consts::TAU;

use super::city::{Builder, Plan, Rgb, Site, UNIT};

/// How far from the centre of its city a ship may lie, in texels: a little beyond the houses, and
/// for a small city as far as to clear a shore 3.5 texels away, the most that `cities.ron` takes.
pub fn far(plan: &Plan) -> f32 {
    (plan.radius * UNIT + 2.4).max(5.0)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Freighter,
    Liner,
}

impl Kind {
    /// In texels.
    fn length(self) -> f32 {
        match self {
            Kind::Freighter => 0.80,
            Kind::Liner => 1.05,
        }
    }
}

/// A ship is long by 1, its bow towards +x, its keel at the water.
struct Hull<'a> {
    b: &'a mut Builder,
    at: [f32; 2],
    turn: f32,
    length: f32,
}

impl Hull<'_> {
    fn put(&self, p: [f32; 3]) -> [f32; 3] {
        let (s, c) = self.turn.sin_cos();
        [
            self.at[0] + (c * p[0] - s * p[1]) * self.length,
            self.at[1] + (s * p[0] + c * p[1]) * self.length,
            p[2] * self.length,
        ]
    }

    /// The walls over the outline `o` from `low` to `high`, and the deck on them.
    fn prism(&mut self, o: &[[f32; 2]], (low, high): (f32, f32), wall: Rgb, deck: Rgb) {
        let [wall, deck] = [wall, deck].map(|c| c.map(|v| (v * 255.0) as u8));
        let at = |p: [f32; 2], z| self.put([p[0], p[1], z]);
        let mut out = Vec::new();
        for (i, &p) in o.iter().enumerate() {
            let q = o[(i + 1) % o.len()];
            let [a, b, c, d] = [at(p, low), at(q, low), at(q, high), at(p, high)];
            out.extend([([a, b, c], wall), ([a, c, d], wall)]);
        }
        for w in o[1..].windows(2) {
            out.push(([at(o[0], high), at(w[0], high), at(w[1], high)], deck));
        }
        for (p, color) in out {
            self.b.triangle(p, color);
        }
    }

    fn block(&mut self, x: f32, size: [f32; 2], z: (f32, f32), wall: Rgb, deck: Rgb) {
        let [w, d] = size.map(|v| v / 2.0);
        self.prism(
            &[[x - w, -d], [x + w, -d], [x + w, d], [x - w, d]],
            z,
            wall,
            deck,
        );
    }

    fn funnel(&mut self, x: f32, r: f32, z: (f32, f32), color: Rgb) {
        let ring: [[f32; 2]; 6] = std::array::from_fn(|i| {
            let (s, c) = (i as f32 / 6.0 * TAU).sin_cos();
            [x + c * r, s * r]
        });
        self.prism(&ring, z, color, DARK);
    }
}

const WHITE: Rgb = [0.98, 0.95, 0.88];
const DARK: Rgb = [0.16, 0.16, 0.19];
const DECK: Rgb = [0.80, 0.62, 0.42];

fn draw(h: &mut Hull, kind: Kind) {
    match kind {
        Kind::Freighter => {
            let w = 0.10;
            let hull = [
                [-0.5, -0.05],
                [-0.45, -w],
                [0.28, -w],
                [0.5, 0.0],
                [0.28, w],
                [-0.45, w],
                [-0.5, 0.05],
            ];
            let (red, hatch) = ([0.74, 0.24, 0.17], [0.50, 0.42, 0.34]);
            h.prism(&hull, (0.0, 0.05), red, red);
            h.prism(&hull, (0.05, 0.10), DARK, DECK);
            h.block(-0.08, [0.2, 0.16], (0.10, 0.17), WHITE, WHITE);
            h.block(-0.02, [0.07, 0.13], (0.17, 0.22), WHITE, WHITE);
            h.funnel(-0.12, 0.04, (0.17, 0.32), [0.92, 0.42, 0.16]);
            for x in [-0.32, 0.12, 0.27] {
                h.block(x, [0.1, 0.1], (0.10, 0.12), hatch, hatch);
            }
            for x in [-0.22, 0.19] {
                h.block(x, [0.016, 0.016], (0.10, 0.30), DECK, DECK);
            }
        }
        Kind::Liner => {
            let w = 0.075;
            let hull = [
                [-0.5, -0.03],
                [-0.45, -w],
                [0.27, -w],
                [0.5, 0.0],
                [0.27, w],
                [-0.45, w],
                [-0.5, 0.03],
            ];
            h.prism(&hull, (0.0, 0.02), [0.66, 0.22, 0.17], DARK);
            h.prism(&hull, (0.02, 0.085), DARK, DARK);
            h.prism(&hull, (0.085, 0.10), WHITE, DECK);
            for (z, size, deck) in [
                (0.10, [0.66, 0.115], [0.86, 0.78, 0.66]),
                (0.135, [0.56, 0.095], [0.86, 0.78, 0.66]),
                (0.17, [0.44, 0.075], WHITE),
            ] {
                h.block(-0.05, size, (z, z + 0.035), WHITE, deck);
            }
            for x in [-0.20, -0.05, 0.10] {
                h.funnel(x, 0.028, (0.205, 0.30), [0.86, 0.32, 0.18]);
            }
            for x in [-0.40, 0.33] {
                h.block(x, [0.012, 0.012], (0.10, 0.27), DECK, WHITE);
            }
        }
    }
}

/// Whether the water is clear all around a ship lying here.
fn afloat(site: &dyn Site, at: [f32; 2], turn: f32, length: f32) -> bool {
    let (s, c) = turn.sin_cos();
    // What stands leans north: its funnels over what is behind it, the houses south of it over it.
    let room = [[0.0, 0.0], [0.0, -0.18], [0.0, 0.25]];
    (-4..=4).all(|i| {
        let x = i as f32 / 4.0 * 0.62 * length;
        [-0.2, 0.0, 0.2].iter().all(|y| {
            let y = y * length;
            let p = [at[0] + c * x - s * y, at[1] + s * x + c * y];
            room.iter().all(|r| site.water(p[0] + r[0], p[1] + r[1]))
        })
    })
}

/// The freighter that comes up a river, in texels: smaller than those at sea, for the river to hold
/// it.
pub const UP_RIVER: f32 = 0.5;

/// Draws a freighter so long at `at`, its bow towards `turn`.
pub fn freighter(at: [f32; 2], turn: f32, length: f32, out: &mut Builder) {
    let mut hull = Hull {
        b: out,
        at,
        turn,
        length,
    };
    draw(&mut hull, Kind::Freighter);
}

/// Moors the ships of `plan` around its centre, in texels: the nearest clear water first, and the
/// same places whatever their number, so that one more ship moves none of the others.
/// `clear` is what stands in the city, and how much room it takes.
pub fn moor(plan: &Plan, site: &dyn Site, clear: &[([f32; 2], f32)], out: &mut Builder) {
    let kinds: &[Kind] = match plan.ships {
        0 => return,
        1 => &[Kind::Freighter],
        2 => &[Kind::Freighter, Kind::Freighter],
        _ => &[Kind::Freighter, Kind::Freighter, Kind::Liner],
    };
    let seed = plan
        .seed
        .bytes()
        .fold(11u32, |a, b| a.wrapping_mul(33) ^ u32::from(b));
    let lean = (seed % 97) as f32 / 97.0;
    let far = far(plan);
    let mut lying: Vec<[f32; 2]> = Vec::new();
    for &kind in kinds {
        let length = kind.length();
        let spot = (0..)
            .map(|i| 0.4 + i as f32 * 0.15)
            .take_while(|r| *r <= far)
            .find_map(|r| {
                (0..32).find_map(|i| {
                    let (s, c) = ((i as f32 + lean) / 32.0 * TAU).sin_cos();
                    let at = [c * r, s * r];
                    let apart = |p: &[f32; 2], d: f32| (p[0] - at[0]).hypot(p[1] - at[1]) > d;
                    if !lying.iter().all(|p| apart(p, 0.95))
                        || !clear.iter().all(|(p, d)| apart(p, d + length * 0.5))
                    {
                        return None;
                    }
                    let map = [plan.at[0] + at[0], plan.at[1] + at[1]];
                    // Side on to whoever looks, or nearly: that is how a ship is known.
                    [0.14, -0.35, 0.49, 2.79, -0.70, 0.84]
                        .iter()
                        .map(|t| t + (lean - 0.5) * 0.2)
                        .find(|&t| afloat(site, map, t, length))
                        .map(|t| (at, t))
                })
            });
        let Some((at, turn)) = spot else { continue };
        lying.push(at);
        let mut hull = Hull {
            b: out,
            at,
            turn,
            length,
        };
        draw(&mut hull, kind);
    }
}
