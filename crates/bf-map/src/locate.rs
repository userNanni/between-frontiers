//! Which province lies under a point of the map, from the borders and not from the pixels.

use crate::{Arcs, Point};

/// The stretches of border by texel row. The province at a point is the one on the near side of
/// the first border to its left: every arc knows both its sides, so no outline is closed.
#[derive(Clone, Debug)]
pub struct Locator {
    scale: f64,
    width: f64,
    /// The points of every arc in a row.
    points: Vec<Point>,
    /// Where each arc starts in `points`, and its sides.
    starts: Vec<u32>,
    sides: Vec<(u16, u16)>,
    /// `segments[rows[y]..rows[y + 1]]` are the stretches that cross texel row `y`, each by its
    /// first point.
    rows: Vec<u32>,
    segments: Vec<u32>,
}

impl Locator {
    pub fn new(arcs: &Arcs) -> Self {
        let scale = arcs.scale as i32;
        let (mut points, mut starts, mut sides) = (Vec::new(), Vec::new(), Vec::new());
        for arc in &arcs.arcs {
            starts.push(points.len() as u32);
            sides.push((arc.left, arc.right));
            points.extend_from_slice(&arc.points);
        }
        // A few islands lie below the image, so the rows go as far down as the points.
        let bottom = points.iter().map(|p| p.1).max().unwrap_or(0).max(0);
        let mut rows = vec![0u32; (bottom / scale) as usize + 2];
        // The rows a stretch crosses; a level one never decides which side a point is on.
        let span = |a: Point, b: Point| {
            let (top, end) = (a.1.min(b.1).max(0), a.1.max(b.1));
            (top < end).then(|| (top / scale) as usize..=((end - 1) / scale) as usize)
        };
        let each = |f: &mut dyn FnMut(usize, u32)| {
            for (arc, &start) in arcs.arcs.iter().zip(&starts) {
                for (i, v) in arc.points.windows(2).enumerate() {
                    for row in span(v[0], v[1]).into_iter().flatten() {
                        f(row, start + i as u32);
                    }
                }
            }
        };
        each(&mut |row, _| rows[row + 1] += 1);
        for i in 1..rows.len() {
            rows[i] += rows[i - 1];
        }
        let mut next = rows.clone();
        let mut segments = vec![0; rows[rows.len() - 1] as usize];
        each(&mut |row, s| {
            segments[next[row] as usize] = s;
            next[row] += 1;
        });
        Self {
            scale: f64::from(scale),
            width: f64::from(arcs.width),
            points,
            starts,
            sides,
            rows,
            segments,
        }
    }

    /// The province at a point in texels, 0 for water or beyond the map. The map does not wrap
    /// here: `x` runs from 0 to the width.
    pub fn at(&self, x: f64, y: f64) -> u16 {
        if !(y >= 0.0 && (0.0..self.width).contains(&x)) {
            return 0;
        }
        let row = y as usize;
        let Some(&[from, to]) = self.rows.get(row..row.saturating_add(2)) else {
            return 0;
        };
        let (x, y) = (x * self.scale, y * self.scale);
        // The nearest crossing; where several leave one point, the one furthest right just below.
        let mut best: Option<((f64, f64), u32)> = None;
        for &s in &self.segments[from as usize..to as usize] {
            let (a, b) = self.ends(s);
            if (a.1 <= y) == (b.1 <= y) {
                continue;
            }
            let slope = (b.0 - a.0) / (b.1 - a.1);
            // From the upper end, so that stretches from one point agree on where it is.
            let top = if a.1 < b.1 { a } else { b };
            let cross = (top.0 + (y - top.1) * slope, slope);
            if cross.0 <= x && best.is_none_or(|(c, _)| cross > c) {
                best = Some((cross, s));
            }
        }
        let Some((_, s)) = best else {
            return 0;
        };
        let arc = self.starts.partition_point(|&start| start <= s) - 1;
        let (a, b) = self.ends(s);
        // Walking down the map, the east is on the left hand.
        if a.1 < b.1 {
            self.sides[arc].0
        } else {
            self.sides[arc].1
        }
    }

    fn ends(&self, s: u32) -> ((f64, f64), (f64, f64)) {
        let p = |i: usize| (f64::from(self.points[i].0), f64::from(self.points[i].1));
        (p(s as usize), p(s as usize + 1))
    }

    /// Memory held, in bytes.
    pub fn bytes(&self) -> usize {
        size_of_val(&self.points[..])
            + size_of_val(&self.starts[..])
            + size_of_val(&self.sides[..])
            + size_of_val(&self.rows[..])
            + size_of_val(&self.segments[..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Arc;

    fn locator(scale: u32, list: &[(u16, u16, &[Point])]) -> Locator {
        Locator::new(&Arcs {
            width: 20,
            height: 10,
            scale,
            provinces: 3,
            arcs: list
                .iter()
                .map(|&(left, right, points)| Arc {
                    left,
                    right,
                    points: points.to_vec(),
                })
                .collect(),
        })
    }

    /// Square 0..10 split down the middle, with an enclave of 3 in the west half.
    const SPLIT: &[(u16, u16, &[Point])] = &[
        (1, 2, &[(5, 10), (5, 0)]),
        (0, 2, &[(5, 0), (10, 0), (10, 10), (5, 10)]),
        (0, 1, &[(5, 10), (0, 10), (0, 0), (5, 0)]),
        (1, 3, &[(1, 1), (3, 1), (3, 3), (1, 3), (1, 1)]),
    ];

    #[test]
    fn neighbours_an_enclave_and_the_water() {
        let l = locator(1, SPLIT);
        assert_eq!([l.at(0.5, 5.0), l.at(4.9, 2.0), l.at(3.5, 2.0)], [1; 3]);
        assert_eq!([l.at(5.1, 2.0), l.at(9.9, 9.9)], [2; 2]);
        assert_eq!(l.at(2.0, 2.0), 3);
        assert_eq!([l.at(10.1, 5.0), l.at(15.0, 0.0)], [0; 2]);
    }

    #[test]
    fn a_step_finer_than_a_texel() {
        let l = locator(2, SPLIT);
        assert_eq!([l.at(2.4, 1.9), l.at(2.6, 1.9), l.at(1.0, 1.0)], [1, 2, 3]);
        assert_eq!(l.at(5.1, 1.0), 0);
    }

    #[test]
    fn beyond_the_map_is_nothing() {
        let l = locator(1, SPLIT);
        for (x, y) in [
            (-0.1, 5.0),
            (20.0, 5.0),
            (5.0, -0.1),
            (5.0, 10.0),
            (5.0, 1e12),
            (f64::NAN, 5.0),
            (5.0, f64::NAN),
        ] {
            assert_eq!(l.at(x, y), 0, "({x}, {y})");
        }
        assert_eq!(locator(1, &[]).at(5.0, 5.0), 0);
    }

    /// On the very height of a junction, the sides are those just below it.
    #[test]
    fn at_the_height_of_a_junction() {
        // Three provinces around (5, 5): 1 above, 2 below to the west, 3 below to the east.
        let l = locator(
            1,
            &[
                (1, 2, &[(5, 5), (0, 5)]),
                (3, 2, &[(5, 5), (5, 10)]),
                (3, 1, &[(10, 5), (5, 5)]),
                (0, 1, &[(0, 5), (0, 0), (10, 0), (10, 5)]),
                (0, 3, &[(10, 5), (10, 10), (5, 10)]),
                (0, 2, &[(5, 10), (0, 10), (0, 5)]),
            ],
        );
        assert_eq!([l.at(4.0, 4.9), l.at(6.0, 4.9)], [1; 2]);
        assert_eq!([l.at(4.0, 5.0), l.at(5.0, 5.0), l.at(6.0, 5.0)], [2, 3, 3]);
        // A fan from one point: the wedge between the two arcs belongs to 1.
        let fan = locator(
            1,
            &[(1, 2, &[(5, 0), (0, 10)]), (1, 3, &[(10, 10), (5, 0)])],
        );
        assert_eq!([fan.at(5.0, 5.0), fan.at(8.0, 5.0)], [1, 3]);
        assert_eq!(fan.at(5.0, 0.0), 3);
    }
}
