//! The outline of each province, put together from the shared arcs.

use std::cmp::Ordering;
use std::collections::HashMap;

use crate::{Arcs, Point};

/// An arc of [`Arcs::arcs`], walked forwards or backwards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArcRef {
    pub arc: u32,
    pub reversed: bool,
}

/// A closed walk along the border of a province, which stays on the left hand (see
/// [`crate::Arc::left`]). A ring never crosses itself; it touches itself at a point only when the
/// land on both sides of that point is joined elsewhere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ring {
    pub arcs: Vec<ArcRef>,
}

/// Where a walk along an arc starts and ends, with the directions from there into the arc.
struct Ends {
    first: Point,
    out: (i64, i64),
    last: Point,
    back: (i64, i64),
}

fn sub(a: Point, b: Point) -> (i64, i64) {
    (
        i64::from(a.0) - i64::from(b.0),
        i64::from(a.1) - i64::from(b.1),
    )
}

/// Order of directions by the clockwise turn (on the map, y down) from `from`; `from` itself
/// comes last.
fn clockwise_from(from: (i64, i64), a: (i64, i64), b: (i64, i64)) -> Ordering {
    let cross = |u: (i64, i64), v: (i64, i64)| u.0 * v.1 - u.1 * v.0;
    let dot = |u: (i64, i64), v: (i64, i64)| u.0 * v.0 + u.1 * v.1;
    // 0: less than half a turn; 1: half a turn; 2: more; 3: a full turn.
    let sector = |v| match cross(from, v).signum() {
        1 => 0,
        0 if dot(from, v) < 0 => 1,
        -1 => 2,
        _ => 3,
    };
    sector(a).cmp(&sector(b)).then_with(|| 0.cmp(&cross(a, b)))
}

impl Arcs {
    /// The points of an arc in the direction of the walk.
    pub fn walk(&self, r: ArcRef) -> impl Iterator<Item = Point> + '_ {
        let points = &self.arcs[r.arc as usize].points;
        let n = points.len();
        (0..n).map(move |i| points[if r.reversed { n - 1 - i } else { i }])
    }

    /// The points of a ring, the first one not repeated at the end.
    pub fn ring_points(&self, ring: &Ring) -> Vec<Point> {
        let mut out = Vec::new();
        for &r in &ring.arcs {
            out.extend(self.walk(r));
            out.pop();
        }
        out
    }

    /// The rings of every province, indexed by id; index 0 (water) is empty. Outer rings and
    /// holes come mixed: [`ring_area`] tells them apart. `Err` names a province whose arcs do not
    /// close.
    pub fn rings(&self) -> Result<Vec<Vec<Ring>>, u16> {
        let mut of_province: Vec<Vec<ArcRef>> = vec![Vec::new(); usize::from(self.provinces) + 1];
        for (i, arc) in self.arcs.iter().enumerate() {
            for (side, reversed) in [(arc.left, false), (arc.right, true)] {
                if side != 0 {
                    of_province[usize::from(side)].push(ArcRef {
                        arc: i as u32,
                        reversed,
                    });
                }
            }
        }
        of_province
            .iter()
            .enumerate()
            .map(|(id, refs)| self.close(refs).ok_or(id as u16))
            .collect()
    }

    fn close(&self, refs: &[ArcRef]) -> Option<Vec<Ring>> {
        let ends: Vec<Ends> = refs
            .iter()
            .map(|r| {
                let mut p = self.walk(*r);
                let (first, second) = (p.next()?, p.next()?);
                let points = &self.arcs[r.arc as usize].points;
                let k = if r.reversed { 0 } else { points.len() - 1 };
                let near = if r.reversed { 1 } else { k - 1 };
                Some(Ends {
                    first,
                    out: sub(second, first),
                    last: points[k],
                    back: sub(points[near], points[k]),
                })
            })
            .collect::<Option<_>>()?;
        let mut from: HashMap<Point, Vec<usize>> = HashMap::new();
        for (i, e) in ends.iter().enumerate() {
            from.entry(e.first).or_default().push(i);
        }
        let mut used = vec![false; refs.len()];
        let mut rings = Vec::new();
        for first in 0..refs.len() {
            if used[first] {
                continue;
            }
            let mut arcs = Vec::new();
            let mut at = first;
            loop {
                if used[at] {
                    return None;
                }
                used[at] = true;
                arcs.push(refs[at]);
                let Ends { last, back, .. } = ends[at];
                // Where several arcs of the province leave a junction, the sharpest left turn
                // keeps to the same piece of land.
                at = *from
                    .get(&last)?
                    .iter()
                    .min_by(|&&a, &&b| clockwise_from(back, ends[a].out, ends[b].out))?;
                if at == first {
                    break;
                }
            }
            rings.push(Ring { arcs });
        }
        Some(rings)
    }
}

/// Signed area of a ring in square steps: positive for an outer ring, negative for a hole.
pub fn ring_area(points: &[Point]) -> f64 {
    let mut twice = 0i64;
    for (i, &a) in points.iter().enumerate() {
        let b = points[(i + 1) % points.len()];
        twice += i64::from(b.0) * i64::from(a.1) - i64::from(a.0) * i64::from(b.1);
    }
    twice as f64 / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Arc;

    fn arcs(list: &[(u16, u16, &[Point])]) -> Arcs {
        Arcs {
            width: 100,
            height: 100,
            scale: 1,
            provinces: 3,
            arcs: list
                .iter()
                .map(|&(left, right, points)| Arc {
                    left,
                    right,
                    points: points.to_vec(),
                })
                .collect(),
        }
    }

    fn areas(a: &Arcs, id: usize) -> Vec<f64> {
        let rings = a.rings().unwrap();
        let mut v: Vec<f64> = rings[id]
            .iter()
            .map(|r| ring_area(&a.ring_points(r)))
            .collect();
        v.sort_by(f64::total_cmp);
        v
    }

    #[test]
    fn neighbours_share_an_arc() {
        // Square 0..10 split down the middle, with an enclave of 3 in the west half.
        let a = arcs(&[
            (1, 2, &[(5, 10), (5, 0)]),
            (0, 2, &[(5, 0), (10, 0), (10, 10), (5, 10)]),
            (0, 1, &[(5, 10), (0, 10), (0, 0), (5, 0)]),
            (1, 3, &[(1, 1), (3, 1), (3, 3), (1, 3), (1, 1)]),
        ]);
        assert_eq!(areas(&a, 1), [-4.0, 50.0]);
        assert_eq!(areas(&a, 2), [50.0]);
        assert_eq!(areas(&a, 3), [4.0]);
    }

    #[test]
    fn pieces_that_touch_at_a_corner_are_two_rings() {
        // A chequerboard: 1 in two corners, 2 in the others, all meeting at (5, 5).
        let a = arcs(&[
            (0, 1, &[(0, 5), (0, 0), (5, 0)]),
            (0, 2, &[(5, 0), (10, 0), (10, 5)]),
            (0, 1, &[(10, 5), (10, 10), (5, 10)]),
            (0, 2, &[(5, 10), (0, 10), (0, 5)]),
            (1, 2, &[(5, 5), (5, 0)]),
            (2, 1, &[(5, 5), (10, 5)]),
            (1, 2, &[(5, 5), (5, 10)]),
            (2, 1, &[(5, 5), (0, 5)]),
        ]);
        assert_eq!(areas(&a, 1), [25.0, 25.0]);
        assert_eq!(areas(&a, 2), [25.0, 25.0]);
    }

    #[test]
    fn an_open_outline_is_an_error() {
        let a = arcs(&[(0, 2, &[(5, 0), (10, 0), (10, 10)])]);
        assert_eq!(a.rings(), Err(2));
    }
}
