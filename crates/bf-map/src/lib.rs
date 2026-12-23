//! The borders of the provinces as shared arcs: `assets/map/provinces.arcs`.
//!
//! Each border is stored once, with the province on each side. Coordinates are those of
//! `provinces.png` (texels, origin at the top-left corner, y down), in steps of 1/[`Arcs::scale`]
//! of a texel, so the arcs lie exactly over the image. `bf-mapgen arcs` writes the file; the
//! client reads it. No drawing here.
//!
//! # File
//!
//! All integers but the magic are LEB128 varints; signed ones are zigzag-encoded first.
//!
//! ```text
//! magic     8 bytes, "BFARCS1\n"
//! header    width, height (texels), scale (steps per texel), provinces, arcs, points
//! per arc   left, right (province ids), n (points), n pairs of signed dx, dy
//! ```
//!
//! The deltas run on from the last point of the arc before; the first arc starts from (0, 0).

mod format;
mod locate;
mod rings;

pub use format::ReadError;
pub use locate::Locator;
pub use rings::{ArcRef, Ring, ring_area};

/// A point in steps of 1/[`Arcs::scale`] of a texel.
pub type Point = (i32, i32);

/// A stretch of border between two provinces, or between a province and the water.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arc {
    /// Province on the left hand of who walks the arc looking at the map (y down): walking east,
    /// the one to the north. 0 is water or beyond the edge of the map.
    pub left: u16,
    /// Province on the right hand; never equal to `left`.
    pub right: u16,
    /// Two points or more, no two in a row equal. The first and the last are junctions with other
    /// arcs, or the same point when the arc closes on itself (an island, an enclave).
    pub points: Vec<Point>,
}

impl Arc {
    pub fn is_closed(&self) -> bool {
        self.points.first() == self.points.last()
    }

    /// Whether one side is water or beyond the map.
    pub fn is_outer(&self) -> bool {
        self.left == 0 || self.right == 0
    }
}

/// Every border of the map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arcs {
    /// Size of `provinces.png`. A few islands lie below `height`, off the image.
    pub width: u32,
    pub height: u32,
    /// Steps per texel.
    pub scale: u32,
    /// Provinces are numbered 1 to `provinces`, as in `provinces.png` and `provinces.ron`.
    pub provinces: u16,
    pub arcs: Vec<Arc>,
}

impl Arcs {
    /// A point in texels.
    pub fn texel(&self, (x, y): Point) -> (f64, f64) {
        let s = f64::from(self.scale);
        (f64::from(x) / s, f64::from(y) / s)
    }

    /// Whether the arc runs along the left or the right edge of the map, where the 180th meridian
    /// cuts a province in two: it closes the shape but is no border, and is not to be drawn.
    pub fn is_map_edge(&self, arc: &Arc) -> bool {
        let right = (self.width * self.scale) as i32;
        [0, right]
            .iter()
            .any(|&edge| arc.points.iter().all(|p| p.0 == edge))
    }
}
