//! Overlapping polygons to a planar partition on an integer grid.
//!
//! Every edge carries the parts (polygons) it bounds. Edges are cut where they meet until they
//! touch only at their ends; crossing an edge then toggles its parts, so every face knows exactly
//! which parts cover it. Neighbours whose vertices do not match, overlaps and gaps all come out as
//! faces of their own. Integer arithmetic and sorted lists: the same input, the same partition.

use bf_map::Point;

/// Rounds of cutting before giving up. The Natural Earth map takes about five.
const MAX_ROUNDS: usize = 60;

/// Undirected edge, `a < b`, with the parts on exactly one side of it (sorted, never empty).
pub struct Edge {
    pub a: Point,
    pub b: Point,
    parts: Vec<u32>,
}

fn cross(o: Point, a: Point, b: Point) -> i64 {
    let (ax, ay) = (i64::from(a.0 - o.0), i64::from(a.1 - o.1));
    let (bx, by) = (i64::from(b.0 - o.0), i64::from(b.1 - o.1));
    ax * by - ay * bx
}

/// Whether `p` lies on the segment, ends excluded.
fn inside_segment(p: Point, a: Point, b: Point) -> bool {
    p != a
        && p != b
        && cross(a, b, p) == 0
        && (a.0.min(b.0)..=a.0.max(b.0)).contains(&p.0)
        && (a.1.min(b.1)..=a.1.max(b.1)).contains(&p.1)
}

/// The grid point nearest to where two segments cross, if they properly cross.
fn crossing(a: Point, b: Point, c: Point, d: Point) -> Option<Point> {
    let (s1, s2) = (cross(a, b, c), cross(a, b, d));
    let (s3, s4) = (cross(c, d, a), cross(c, d, b));
    if s1.signum() * s2.signum() != -1 || s3.signum() * s4.signum() != -1 {
        return None;
    }
    let (num, den) = (i128::from(s3), i128::from(s3) - i128::from(s4));
    let at = |p: i32, q: i32| {
        let twice = 2 * num * i128::from(q - p) + den;
        let (n, d) = if den < 0 {
            (-twice, -2 * den)
        } else {
            (twice, 2 * den)
        };
        p + n.div_euclid(d) as i32
    };
    Some((at(a.0, b.0), at(a.1, b.1)))
}

/// Pairs of an edge and a cell of `cell` steps it passes through, sorted by cell.
fn cells(edges: &[Edge], cell: i32) -> Vec<((i32, i32), u32)> {
    let mut out = Vec::with_capacity(edges.len() * 2);
    for (i, e) in edges.iter().enumerate() {
        let (top, bottom) = if e.a.1 <= e.b.1 {
            (e.a, e.b)
        } else {
            (e.b, e.a)
        };
        for row in top.1.div_euclid(cell)..=bottom.1.div_euclid(cell) {
            // The stretch of x the edge covers in this row, a step wider on each side.
            let x_at = |y: i32| -> i32 {
                if y <= top.1 {
                    top.0
                } else if y >= bottom.1 {
                    bottom.0
                } else {
                    let dy = i64::from(bottom.1 - top.1);
                    let dx = i64::from(bottom.0 - top.0);
                    top.0 + (dx * i64::from(y - top.1)).div_euclid(dy) as i32
                }
            };
            let (x0, x1) = (x_at(row * cell), x_at((row + 1) * cell));
            let (first, last) = if top.1 == bottom.1 {
                (top.0.min(bottom.0), top.0.max(bottom.0))
            } else {
                (x0.min(x1) - 1, x0.max(x1) + 1)
            };
            for col in first.div_euclid(cell)..=last.div_euclid(cell) {
                out.push(((row, col), i as u32));
            }
        }
    }
    out.sort_unstable();
    out
}

/// Merges equal edges: a part on both sides of an edge is not bounded by it.
fn merge(mut raw: Vec<(Point, Point, u32)>) -> Vec<Edge> {
    raw.sort_unstable();
    let mut out: Vec<Edge> = Vec::new();
    for same in raw.chunk_by(|x, y| (x.0, x.1) == (y.0, y.1)) {
        let parts: Vec<u32> = same
            .chunk_by(|x, y| x.2 == y.2)
            .filter(|c| c.len() % 2 == 1)
            .map(|c| c[0].2)
            .collect();
        if !parts.is_empty() {
            out.push(Edge {
                a: same[0].0,
                b: same[0].1,
                parts,
            });
        }
    }
    out
}

fn edge(a: Point, b: Point, part: u32) -> Option<(Point, Point, u32)> {
    (a != b).then(|| (a.min(b), a.max(b), part))
}

/// Where edges cross or touch away from their ends: the edge to cut and the point.
fn cuts(edges: &[Edge], cell: i32) -> Vec<(u32, Point)> {
    let mut cuts: Vec<(u32, Point)> = Vec::new();
    for bucket in cells(edges, cell).chunk_by(|x, y| x.0 == y.0) {
        for (k, &(_, i)) in bucket.iter().enumerate() {
            let e = &edges[i as usize];
            let (ey0, ey1) = (e.a.1.min(e.b.1), e.a.1.max(e.b.1));
            for &(_, j) in &bucket[k + 1..] {
                let f = &edges[j as usize];
                // `a < b`, so `a.0 <= b.0`.
                if f.a.0 > e.b.0
                    || e.a.0 > f.b.0
                    || f.a.1.min(f.b.1) > ey1
                    || f.a.1.max(f.b.1) < ey0
                {
                    continue;
                }
                if let Some(p) = crossing(e.a, e.b, f.a, f.b) {
                    cuts.extend([(i, p), (j, p)]);
                    continue;
                }
                for p in [f.a, f.b] {
                    if inside_segment(p, e.a, e.b) {
                        cuts.push((i, p));
                    }
                }
                for p in [e.a, e.b] {
                    if inside_segment(p, f.a, f.b) {
                        cuts.push((j, p));
                    }
                }
            }
        }
    }
    cuts.retain(|&(i, p)| p != edges[i as usize].a && p != edges[i as usize].b);
    cuts
}

/// The edges of closed rings, each with its part, cut so that they meet only at their ends.
pub fn arrange(rings: &[(u32, Vec<Point>)], cell: i32) -> Result<Vec<Edge>, String> {
    let mut raw = Vec::new();
    for (part, ring) in rings {
        for (i, &a) in ring.iter().enumerate() {
            raw.extend(edge(a, ring[(i + 1) % ring.len()], *part));
        }
    }
    let mut edges = merge(raw);
    for _ in 0..MAX_ROUNDS {
        let mut cuts = cuts(&edges, cell);
        if cuts.is_empty() {
            return Ok(edges);
        }
        // Along each edge from `a` to `b`.
        let along = |&(i, p): &(u32, Point)| {
            let e = &edges[i as usize];
            let d = i64::from(e.b.0 - e.a.0) * i64::from(p.0 - e.a.0)
                + i64::from(e.b.1 - e.a.1) * i64::from(p.1 - e.a.1);
            (i, d, p)
        };
        cuts.sort_unstable_by_key(along);
        cuts.dedup();
        let mut raw = Vec::with_capacity(edges.len() + cuts.len());
        let mut cuts = cuts.into_iter().peekable();
        for (i, e) in edges.iter().enumerate() {
            let mut path = vec![e.a];
            while let Some((_, p)) = cuts.next_if(|c| c.0 as usize == i) {
                path.push(p);
            }
            path.push(e.b);
            for w in path.windows(2) {
                raw.extend(e.parts.iter().filter_map(|&part| edge(w[0], w[1], part)));
            }
        }
        edges = merge(raw);
    }
    Err(format!("edges still cross after {MAX_ROUNDS} rounds"))
}

/// The faces of an arrangement. Half-edge `2 * e` walks edge `e` from `a` to `b`, `2 * e + 1`
/// back; each belongs to the face on its left hand (y down).
pub struct Faces {
    pub edges: Vec<Edge>,
    /// Face of every half-edge.
    pub face: Vec<u32>,
    /// Parts that cover each face, sorted. Face 0 is the outside.
    pub cover: Vec<Vec<u32>>,
    /// Area of each face in square steps; the outside has none.
    pub area: Vec<f64>,
}

impl Faces {
    pub fn left(&self, e: usize) -> u32 {
        self.face[2 * e]
    }

    pub fn right(&self, e: usize) -> u32 {
        self.face[2 * e + 1]
    }
}

fn toggle(parts: &[u32], by: &[u32]) -> Vec<u32> {
    let mut out: Vec<u32> = parts
        .iter()
        .filter(|p| by.binary_search(p).is_err())
        .chain(by.iter().filter(|p| parts.binary_search(p).is_err()))
        .copied()
        .collect();
    out.sort_unstable();
    out
}

/// Rank of a direction by its clockwise turn from east: half-plane, then the cross product.
fn direction_order(u: Point, v: Point) -> std::cmp::Ordering {
    let half = |(x, y): Point| u8::from(y < 0 || (y == 0 && x < 0));
    let c = i64::from(u.0) * i64::from(v.1) - i64::from(u.1) * i64::from(v.0);
    half(u).cmp(&half(v)).then(0.cmp(&c))
}

pub fn faces(edges: Vec<Edge>, cell: i32) -> Faces {
    let n = edges.len() * 2;
    let start = |h: usize| {
        if h.is_multiple_of(2) {
            edges[h / 2].a
        } else {
            edges[h / 2].b
        }
    };
    let direction = |h: usize| {
        let (p, q) = (start(h), start(h ^ 1));
        (q.0 - p.0, q.1 - p.1)
    };
    // Half-edges around each vertex, clockwise.
    let mut order: Vec<u32> = (0..n as u32).collect();
    order.sort_unstable_by(|&x, &y| {
        let (x, y) = (x as usize, y as usize);
        start(x)
            .cmp(&start(y))
            .then_with(|| direction_order(direction(x), direction(y)))
    });
    // After arriving by the twin of `h`, the walk that keeps the face on the left leaves by the
    // next half-edge clockwise from `h`.
    let mut next = vec![0u32; n];
    for around in order.chunk_by(|&x, &y| start(x as usize) == start(y as usize)) {
        for (i, &h) in around.iter().enumerate() {
            next[h as usize ^ 1] = around[(i + 1) % around.len()];
        }
    }

    // Boundary walks and their areas (positive with the face inside).
    let mut walk = vec![u32::MAX; n];
    let mut walk_area: Vec<f64> = Vec::new();
    for h in 0..n {
        if walk[h] != u32::MAX {
            continue;
        }
        let id = walk_area.len() as u32;
        let (mut at, mut twice) = (h, 0i64);
        while walk[at] == u32::MAX {
            walk[at] = id;
            let (p, q) = (start(at), start(at ^ 1));
            twice += i64::from(q.0) * i64::from(p.1) - i64::from(p.0) * i64::from(q.1);
            at = next[at] as usize;
        }
        walk_area.push(twice as f64 / 2.0);
    }

    // Edges by row, to find what lies to the west of a point.
    let mut rows: Vec<(i32, u32)> = Vec::with_capacity(edges.len() * 2);
    for (i, e) in edges.iter().enumerate() {
        let (y0, y1) = (e.a.1.min(e.b.1), e.a.1.max(e.b.1));
        if y0 < y1 {
            rows.extend((y0.div_euclid(cell)..=y1.div_euclid(cell)).map(|r| (r, i as u32)));
        }
    }
    rows.sort_unstable();

    // Connected pieces from west to east. `order` starts at the westernmost vertex, so the first
    // half-edge of a piece not seen yet is at its westernmost vertex, and whatever contains the
    // piece has been seen.
    let mut face_of_walk = vec![u32::MAX; walk_area.len()];
    let mut cover: Vec<Vec<u32>> = vec![Vec::new()];
    let mut area = vec![0.0];
    let mut seen = vec![false; n];
    for &seed in &order {
        let seed = seed as usize;
        if seen[seed] {
            continue;
        }
        let v = start(seed);
        // The outside of the piece is the face just west of `v`: the one before its first
        // half-edge clockwise from west.
        let around = order.partition_point(|&h| start(h as usize) < v);
        let west = order[around..]
            .iter()
            .take_while(|&&h| start(h as usize) == v)
            .map(|&h| h as usize)
            .min_by(|&x, &y| {
                let from_west = |(dx, dy): Point| (-dx, -dy);
                direction_order(from_west(direction(x)), from_west(direction(y)))
            })
            .expect("the seed starts at v");
        let outer = walk[west];
        // The nearest edge west of `v`, just below its row.
        let row = v.1.div_euclid(cell);
        let mut nearest: Option<(f64, f64, usize)> = None;
        let first = rows.partition_point(|r| r.0 < row);
        for &(_, i) in rows[first..].iter().take_while(|r| r.0 == row) {
            let e = &edges[i as usize];
            let (top, bottom) = if e.a.1 <= e.b.1 {
                (e.a, e.b)
            } else {
                (e.b, e.a)
            };
            if !(top.1 <= v.1 && v.1 < bottom.1) {
                continue;
            }
            // East of the edge: a clockwise turn from the way down is to the west.
            if cross(top, bottom, v) >= 0 {
                continue;
            }
            let slope = f64::from(bottom.0 - top.0) / f64::from(bottom.1 - top.1);
            let x = f64::from(top.0) + f64::from(v.1 - top.1) * slope;
            if nearest.is_none_or(|(nx, ns, _)| (x, slope) > (nx, ns)) {
                // The half-edge with the east on its left hand walks down.
                let down = 2 * i as usize + usize::from(e.a.1 > e.b.1);
                nearest = Some((x, slope, down));
            }
        }
        let around_face = nearest.map_or(0, |(_, _, h)| face_of_walk[walk[h] as usize]);
        face_of_walk[outer as usize] = around_face;
        if around_face != 0 {
            area[around_face as usize] += walk_area[outer as usize];
        }
        // Spread over the piece, naming a face at every new walk.
        let mut stack = vec![west];
        seen[west] = true;
        while let Some(h) = stack.pop() {
            let here = face_of_walk[walk[h] as usize];
            let twin = h ^ 1;
            let w = walk[twin] as usize;
            if face_of_walk[w] == u32::MAX {
                face_of_walk[w] = cover.len() as u32;
                let parts = toggle(&cover[here as usize], &edges[h / 2].parts);
                cover.push(parts);
                area.push(walk_area[w]);
            }
            for g in [twin, next[h] as usize] {
                if !seen[g] {
                    seen[g] = true;
                    stack.push(g);
                }
            }
        }
    }
    let face = walk.iter().map(|&w| face_of_walk[w as usize]).collect();
    Faces {
        edges,
        face,
        cover,
        area,
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// How many times the segments of the paths cross, touch away from their ends or repeat.
    pub fn conflicts<'a>(paths: impl Iterator<Item = &'a [Point]>, cell: i32) -> usize {
        let mut raw: Vec<(Point, Point, u32)> = paths
            .flat_map(|path| path.windows(2).filter_map(|w| edge(w[0], w[1], 0)))
            .collect();
        raw.sort_unstable();
        let all = raw.len();
        raw.dedup();
        let repeated = all - raw.len();
        repeated + cuts(&merge(raw), cell).len()
    }

    fn square(x: i32, y: i32, size: i32) -> Vec<Point> {
        vec![(x, y), (x + size, y), (x + size, y + size), (x, y + size)]
    }

    /// Covered area by set of parts.
    fn covered(rings: &[(u32, Vec<Point>)]) -> std::collections::BTreeMap<Vec<u32>, f64> {
        let f = faces(arrange(rings, 16).unwrap(), 16);
        let mut out = std::collections::BTreeMap::new();
        for (cover, area) in f.cover.iter().zip(&f.area).skip(1) {
            *out.entry(cover.clone()).or_default() += area;
        }
        out
    }

    #[test]
    fn overlaps_and_holes_become_faces() {
        let got = covered(&[
            (0, square(0, 0, 100)),
            (0, square(20, 20, 40)),
            (1, square(30, 30, 10)),
            (2, square(90, 0, 100)),
        ]);
        assert_eq!(got[&vec![0]], 10_000.0 - 1_600.0 - 1_000.0);
        assert_eq!(got[&vec![]], 1_600.0 - 100.0);
        assert_eq!(got[&vec![1]], 100.0);
        assert_eq!(got[&vec![0, 2]], 1_000.0);
        assert_eq!(got[&vec![2]], 9_000.0);
    }

    #[test]
    fn crossing_edges_are_cut() {
        let bow = [(0, vec![(0, 0), (31, 17), (31, 0), (0, 17)])];
        let edges = arrange(&bow, 16).unwrap();
        assert_eq!(edges.len(), 6);
        assert!(cuts(&edges, 16).is_empty());
    }
}
