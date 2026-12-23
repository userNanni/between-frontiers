//! The borders of the provinces as shared vector arcs, `assets/map/provinces.arcs` (format and
//! reader in the `bf-map` crate). Run with `cargo run -p bf-mapgen --release -- arcs`.
//!
//! The polygons are the ones `provinces.png` is filled from: same exclusions, carves, projection
//! and winner where two overlap. The run fails if they no longer reproduce the image.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet};
use std::fs;
use std::path::Path;

use bf_map::{Arc, Arcs, Point};
use bf_sim::scenario::MapFile;

use crate::planar::{self, Faces};
use crate::preview;
use crate::projection::Frame;
use crate::raster::Ring;

/// Steps per texel: about 76 m at the equator, a tenth of a point at the client's closest zoom.
pub const SCALE: u32 = 64;
/// How far a simplified border may stray from the source, in texels: a quarter of a point at the
/// client's closest zoom (6 points per texel).
pub const TOLERANCE: f64 = 0.04;
/// A hole of the source no wider than this on average (texels) is a mismatch between outlines and
/// not a lake: the slits are under 0.05 wide, and the narrowest lake is over 1.
const GAP_WIDTH: f64 = 0.25;

/// Projected polygons (exterior and holes) of each province, in id order.
pub type Projected = [Vec<Vec<Ring>>];

/// Builds the arcs. `tolerance` 0 keeps every vertex of the source.
pub fn build(
    projected: &Projected,
    (width, height): (u32, u32),
    tolerance: f64,
) -> Result<Arcs, String> {
    let mut rings: Vec<(u32, Vec<Point>)> = Vec::new();
    // Parts follow the province order: the last one covering a face wins it, as in the image.
    let mut province_of: Vec<u16> = Vec::new();
    for (i, polygons) in projected.iter().enumerate() {
        for polygon in polygons {
            let part = province_of.len() as u32;
            province_of.push((i + 1) as u16);
            rings.extend(polygon.iter().map(|ring| (part, to_grid(ring))));
        }
    }
    let faces = planar::faces(planar::arrange(&rings, SCALE as i32)?, SCALE as i32);
    let mut label: Vec<u16> = faces
        .cover
        .iter()
        .map(|parts| parts.last().map_or(0, |&p| province_of[p as usize]))
        .collect();
    fill_gaps(&faces, &mut label);
    let borders: Vec<Border> = (0..faces.edges.len())
        .map(|e| Border {
            a: faces.edges[e].a,
            b: faces.edges[e].b,
            left: label[faces.left(e) as usize],
            right: label[faces.right(e) as usize],
        })
        .filter(|b| b.left != b.right)
        .collect();
    let mut arcs = chain(&borders, (width * SCALE) as i32);
    if tolerance > 0.0 {
        simplify(&mut arcs, tolerance * f64::from(SCALE));
    }
    arcs.sort_by(|a, b| (a.left, a.right, &a.points).cmp(&(b.left, b.right, &b.points)));
    let out = Arcs {
        width,
        height,
        scale: SCALE,
        provinces: projected.len() as u16,
        arcs,
    };
    let closed = out
        .rings()
        .map_err(|id| format!("province {id} has an open outline"))?;
    if let Some(id) = (1..closed.len()).find(|&id| closed[id].is_empty()) {
        return Err(format!("province {id} is smaller than a step of the grid"));
    }
    Ok(out)
}

fn to_grid(ring: &Ring) -> Vec<Point> {
    let s = f64::from(SCALE);
    ring.iter()
        .map(|&(x, y)| ((x * s).round() as i32, (y * s).round() as i32))
        .collect()
}

fn length(a: Point, b: Point) -> f64 {
    f64::from(a.0 - b.0).hypot(f64::from(a.1 - b.1))
}

/// Gives each narrow hole in the land to the neighbour with the longest border on it.
fn fill_gaps(faces: &Faces, label: &mut [u16]) {
    let mut around: BTreeMap<u32, BTreeMap<u16, f64>> = BTreeMap::new();
    for (e, edge) in faces.edges.iter().enumerate() {
        let (l, r) = (faces.left(e), faces.right(e));
        for (hole, other) in [(l, r), (r, l)] {
            if hole != 0 && hole != other && label[hole as usize] == 0 {
                *around
                    .entry(hole)
                    .or_default()
                    .entry(label[other as usize])
                    .or_default() += length(edge.a, edge.b);
            }
        }
    }
    let s = f64::from(SCALE);
    for (hole, sides) in around {
        let outline: f64 = sides.values().sum();
        let width = 2.0 * faces.area[hole as usize] / outline / s;
        if width > GAP_WIDTH {
            continue;
        }
        let widest = sides
            .iter()
            .filter(|s| *s.0 != 0)
            .max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(a.0)));
        if let Some((&id, _)) = widest {
            label[hole as usize] = id;
        }
    }
}

/// An edge between two provinces, sides as in [`Arc`] walking from `a` to `b`.
struct Border {
    a: Point,
    b: Point,
    left: u16,
    right: u16,
}

/// Joins edges into arcs that run from junction to junction. A junction is where the edges are
/// not two, or where the border meets the edge of the map (`right_edge` or 0).
fn chain(borders: &[Border], right_edge: i32) -> Vec<Arc> {
    // Both directions of each edge, by start: (start, edge, reversed).
    let mut from: Vec<(Point, u32, bool)> = borders
        .iter()
        .enumerate()
        .flat_map(|(i, b)| [(b.a, i as u32, false), (b.b, i as u32, true)])
        .collect();
    from.sort_unstable();
    let at = |p: Point| {
        let i = from.partition_point(|f| f.0 < p);
        let n = from[i..].iter().take_while(|f| f.0 == p).count();
        &from[i..i + n]
    };
    let on_edge = |i: u32| {
        let b = &borders[i as usize];
        b.a.0 == b.b.0 && (b.a.0 == 0 || b.a.0 == right_edge)
    };
    let junction = |p: Point| {
        let out = at(p);
        out.len() != 2 || on_edge(out[0].1) != on_edge(out[1].1)
    };
    let mut used = vec![false; borders.len()];
    let mut arcs = Vec::new();
    // Arcs with ends first; what is left are loops without a junction.
    for loops in [false, true] {
        for &(start, first, reversed) in &from {
            if used[first as usize] || !(loops || junction(start)) {
                continue;
            }
            let b = &borders[first as usize];
            let (left, right) = if reversed {
                (b.right, b.left)
            } else {
                (b.left, b.right)
            };
            let mut points = vec![start];
            let (mut i, mut back) = (first, reversed);
            loop {
                used[i as usize] = true;
                let b = &borders[i as usize];
                let end = if back { b.a } else { b.b };
                points.push(end);
                if end == start || junction(end) {
                    break;
                }
                let on = at(end).iter().find(|f| f.1 != i).expect("two edges meet");
                (i, back) = (on.1, on.2);
            }
            arcs.push(Arc {
                left,
                right,
                points,
            });
        }
    }
    arcs
}

fn distance_sq(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (f64::from(b.0 - a.0), f64::from(b.1 - a.1));
    let (px, py) = (f64::from(p.0 - a.0), f64::from(p.1 - a.1));
    let len = dx * dx + dy * dy;
    let t = if len > 0.0 {
        ((px * dx + py * dy) / len).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (ex, ey) = (px - t * dx, py - t * dy);
    ex * ex + ey * ey
}

fn in_triangle(p: Point, a: Point, b: Point, c: Point) -> bool {
    let side = |a: Point, b: Point| {
        (i64::from(b.0 - a.0) * i64::from(p.1 - a.1) - i64::from(b.1 - a.1) * i64::from(p.0 - a.0))
            .signum()
    };
    let s = [side(a, b), side(b, c), side(c, a)];
    let inside_box = (a.0.min(b.0).min(c.0)..=a.0.max(b.0).max(c.0)).contains(&p.0)
        && (a.1.min(b.1).min(c.1)..=a.1.max(b.1).max(c.1)).contains(&p.1);
    inside_box && !(s.contains(&1) && s.contains(&-1))
}

/// Drops the points that change the borders least, while every dropped point stays within
/// `tolerance` steps of the line that replaces it.
///
/// A point goes only if no other vertex of the map lies in the triangle it makes with its
/// neighbours and no edge joins those already. Nothing can then be crossed or squeezed flat, so
/// the arcs still meet only at junctions and every province keeps its rings.
pub fn simplify(arcs: &mut [Arc], tolerance: f64) {
    const NONE: u32 = u32::MAX;
    let limit = tolerance * tolerance;
    // One entry per point, linked along its arc; ends have no link outwards and never go.
    let mut points: Vec<Point> = Vec::new();
    let mut before: Vec<u32> = Vec::new();
    let mut after: Vec<u32> = Vec::new();
    for arc in arcs.iter() {
        let n = arc.points.len();
        for (k, &p) in arc.points.iter().enumerate() {
            let i = points.len() as u32;
            points.push(p);
            before.push(if k == 0 { NONE } else { i - 1 });
            after.push(if k + 1 == n { NONE } else { i + 1 });
        }
    }
    let mut dropped = vec![false; points.len()];
    let cell = |p: Point| (p.0.div_euclid(SCALE as i32), p.1.div_euclid(SCALE as i32));
    let mut grid: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
    for (i, &p) in points.iter().enumerate() {
        grid.entry(cell(p)).or_default().push(i as u32);
    }
    let pair = |a: Point, b: Point| (a.min(b), a.max(b));
    let mut joined: HashSet<(Point, Point)> = (0..points.len())
        .filter(|&i| after[i] != NONE)
        .map(|i| pair(points[i], points[i + 1]))
        .collect();

    // The furthest any source point between the neighbours of `i` is from the line joining them.
    let cost = |i: u32, before: &[u32], after: &[u32]| -> Option<f64> {
        let (a, c) = (before[i as usize], after[i as usize]);
        if a == NONE || c == NONE {
            return None;
        }
        let (pa, pc) = (points[a as usize], points[c as usize]);
        let worst = points[a as usize + 1..c as usize]
            .iter()
            .map(|&p| distance_sq(p, pa, pc))
            .fold(0.0, f64::max);
        (worst <= limit).then_some(worst)
    };
    // Non-negative floats order as their bits.
    let mut queue: BinaryHeap<Reverse<(u64, u32)>> = (0..points.len() as u32)
        .filter_map(|i| Some(Reverse((cost(i, &before, &after)?.to_bits(), i))))
        .collect();
    while let Some(Reverse((bits, i))) = queue.pop() {
        if dropped[i as usize] || cost(i, &before, &after).map(f64::to_bits) != Some(bits) {
            continue;
        }
        let (a, c) = (before[i as usize], after[i as usize]);
        let (pa, pb, pc) = (points[a as usize], points[i as usize], points[c as usize]);
        if pa == pc || joined.contains(&pair(pa, pc)) {
            continue;
        }
        let (low, high) = (
            cell((pa.0.min(pb.0).min(pc.0), pa.1.min(pb.1).min(pc.1))),
            cell((pa.0.max(pb.0).max(pc.0), pa.1.max(pb.1).max(pc.1))),
        );
        let blocked = (low.0..=high.0).any(|x| {
            (low.1..=high.1).any(|y| {
                grid.get(&(x, y)).is_some_and(|near| {
                    near.iter().any(|&j| {
                        let p = points[j as usize];
                        p != pa && p != pb && p != pc && in_triangle(p, pa, pb, pc)
                    })
                })
            })
        });
        if blocked {
            continue;
        }
        dropped[i as usize] = true;
        joined.remove(&pair(pa, pb));
        joined.remove(&pair(pb, pc));
        joined.insert(pair(pa, pc));
        if let Some(near) = grid.get_mut(&cell(pb)) {
            near.retain(|&j| j != i);
        }
        after[a as usize] = c;
        before[c as usize] = a;
        for j in [a, c] {
            if let Some(d) = cost(j, &before, &after) {
                queue.push(Reverse((d.to_bits(), j)));
            }
        }
    }
    let mut i = 0;
    for arc in arcs {
        arc.points.retain(|_| {
            i += 1;
            !dropped[i - 1]
        });
    }
}

pub fn run(root: &Path, frame: &Frame, survey: bool) -> Result<(), String> {
    let (_, provinces) = crate::load_provinces(root)?;
    let map_path = root.join("assets/map/provinces.ron");
    let map: MapFile = ron::from_str(
        &fs::read_to_string(&map_path).map_err(|e| format!("{}: {e}", map_path.display()))?,
    )
    .map_err(|e| format!("{}: {e}", map_path.display()))?;
    if !provinces
        .iter()
        .map(|p| &p.key)
        .eq(map.provinces.iter().map(|p| &p.key))
    {
        return Err("provinces.ron has other provinces: run bf-mapgen without arguments".into());
    }
    let projected: Vec<Vec<Vec<Ring>>> = provinces
        .iter()
        .map(|p| crate::project(frame, &p.geometry))
        .collect();
    let (w, h, image) = crate::terrain::read_png16(&root.join("assets/map/provinces.png"))?;
    if (w, h) != (frame.width, frame.height) || image != crate::rasterize(frame, &projected) {
        return Err("provinces.png does not match the sources: run bf-mapgen first".into());
    }

    let arcs = build(&projected, (w, h), TOLERANCE)?;
    let bytes = arcs.to_bytes();
    if Arcs::from_bytes(&bytes).as_ref() != Ok(&arcs) {
        return Err("provinces.arcs does not read back".into());
    }
    let path = root.join("assets/map/provinces.arcs");
    fs::write(&path, &bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    report("provinces.arcs", &arcs, bytes.len());
    write_preview(root, frame, &image, &map, &arcs)?;
    if survey {
        for tolerance in [0.0, 0.02, 0.08] {
            let arcs = build(&projected, (w, h), tolerance)?;
            report(
                &format!("tolerance {tolerance}"),
                &arcs,
                arcs.to_bytes().len(),
            );
        }
    }
    Ok(())
}

/// The arcs over the image, 12 times larger: `target-preview/arcs-*.png`.
fn write_preview(
    root: &Path,
    frame: &Frame,
    image: &[u16],
    map: &MapFile,
    arcs: &Arcs,
) -> Result<(), String> {
    const ZOOM: u32 = 12;
    let dir = root.join("target-preview");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let (state_of, colors) = crate::state_colors(frame, image, map);
    let windows: [(&str, f64, f64, f64, f64); 2] = [
        ("belgium-rhineland", 2.4, 52.0, 8.0, 49.3),
        ("weihaiwei", 121.5, 37.7, 122.8, 36.8),
    ];
    for (name, west, north, east, south) in windows {
        let (x0, y0) = frame.to_pixel(west, north);
        let (x1, y1) = frame.to_pixel(east, south);
        let window = (x0 as u32, y0 as u32, x1 as u32, y1 as u32);
        let grid = preview::Grid::sample(image, frame.width, window, 1).zoom(ZOOM);
        let place = |&p: &Point| {
            let (x, y) = arcs.texel(p);
            let z = f64::from(ZOOM);
            ((x - f64::from(window.0)) * z, (y - f64::from(window.1)) * z)
        };
        let lines: Vec<Vec<(f64, f64)>> = arcs
            .arcs
            .iter()
            .map(|arc| arc.points.iter().map(place).collect())
            .collect();
        let path = dir.join(format!("arcs-{name}.png"));
        preview::write_with_lines(&path, &grid, &state_of, &colors, &lines)?;
    }
    Ok(())
}

pub fn report(name: &str, arcs: &Arcs, size: usize) {
    let points: usize = arcs.arcs.iter().map(|a| a.points.len()).sum();
    println!(
        "{name}: {} arcs, {points} points, {size} bytes",
        arcs.arcs.len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_map::ring_area;

    fn committed() -> (Arcs, MapFile, Vec<u16>) {
        let dir = crate::repo_root().join("assets/map");
        let bytes = fs::read(dir.join("provinces.arcs")).unwrap();
        let map = ron::from_str(&fs::read_to_string(dir.join("provinces.ron")).unwrap()).unwrap();
        let (_, _, image) = crate::terrain::read_png16(&dir.join("provinces.png")).unwrap();
        (Arcs::from_bytes(&bytes).unwrap(), map, image)
    }

    /// The versioned arcs against the versioned image: every texel whose centre falls in another
    /// province than its pixel says is within a texel of a border.
    #[test]
    fn arcs_agree_with_the_image() {
        let (arcs, map, image) = committed();
        assert_eq!((arcs.width, arcs.height), (map.meta.width, map.meta.height));
        assert_eq!(usize::from(arcs.provinces), map.provinces.len());
        let rings = arcs.rings().expect("every outline closes");
        let mut drawn = vec![0u16; image.len()];
        for p in &map.provinces {
            let points: Vec<Vec<Point>> = rings[usize::from(p.id)]
                .iter()
                .map(|r| arcs.ring_points(r))
                .collect();
            let s = f64::from(arcs.scale);
            let area = points.iter().map(|r| ring_area(r)).sum::<f64>() / s / s;
            assert!(area > 0.0, "{} has no area", p.key);
            let outline: f64 = points
                .iter()
                .flat_map(|r| (0..r.len()).map(|i| length(r[i], r[(i + 1) % r.len()])))
                .sum::<f64>()
                / s;
            let on_image = points
                .iter()
                .flatten()
                .all(|q| q.1 <= (arcs.height * arcs.scale) as i32);
            assert!(
                !on_image || (area - f64::from(p.pixels)).abs() <= outline / 2.0 + 1.0,
                "{}: area {area}, {} pixels",
                p.key,
                p.pixels
            );
            let rings: Vec<Ring> = points
                .iter()
                .map(|r| r.iter().map(|&q| arcs.texel(q)).collect())
                .collect();
            crate::raster::fill_polygon(&mut drawn, arcs.width, arcs.height, &rings, p.id);
        }
        // A click by the borders gives the province the shapes fill, one texel in seven.
        let locator = bf_map::Locator::new(&arcs);
        for i in (0..drawn.len()).step_by(7) {
            let (x, y) = (i % arcs.width as usize, i / arcs.width as usize);
            let found = locator.at(x as f64 + 0.5, y as f64 + 0.5);
            assert_eq!(found, drawn[i], "texel ({x}, {y})");
        }
        let w = arcs.width as i32;
        let mut wrong: HashSet<(i32, i32)> = (0..image.len())
            .filter(|&i| drawn[i] != image[i])
            .map(|i| (i as i32 % w, i as i32 / w))
            .collect();
        println!("{} texels differ", wrong.len());
        assert!(
            wrong.len() < image.len() / 1000,
            "{} texels differ",
            wrong.len()
        );
        for v in arcs.arcs.iter().flat_map(|a| a.points.windows(2)) {
            let ((ax, ay), (bx, by)) = (arcs.texel(v[0]), arcs.texel(v[1]));
            for y in (ay.min(by) - 1.5).floor() as i32..=(ay.max(by) + 0.5).ceil() as i32 {
                for x in (ax.min(bx) - 1.5).floor() as i32..=(ax.max(bx) + 0.5).ceil() as i32 {
                    let s = arcs.scale as i32;
                    let centre = (x * s + s / 2, y * s + s / 2);
                    if wrong.contains(&(x, y))
                        && distance_sq(centre, v[0], v[1]) <= f64::from(s * s)
                    {
                        wrong.remove(&(x, y));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "far from any border: {wrong:?}");
    }

    #[test]
    fn arcs_meet_only_at_junctions() {
        let (arcs, _, _) = committed();
        assert!(arcs.arcs.iter().all(|a| a.left != a.right));
        let paths = arcs.arcs.iter().map(|a| a.points.as_slice());
        assert_eq!(planar::tests::conflicts(paths, SCALE as i32), 0);
        // The 180th meridian closes the shapes it cuts, on both sides of the map.
        assert!(arcs.arcs.iter().any(|a| arcs.is_map_edge(a)));
    }

    fn square(x: f64, y: f64, w: f64, h: f64) -> Ring {
        vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
    }

    fn province_area(arcs: &Arcs, id: usize) -> f64 {
        let s = f64::from(arcs.scale);
        let rings = &arcs.rings().unwrap()[id];
        rings
            .iter()
            .map(|r| ring_area(&arcs.ring_points(r)))
            .sum::<f64>()
            / s
            / s
    }

    /// Neighbours that do not match: a narrow gap, an overlap, a lake, an enclave and a province
    /// cut by the edge of the map.
    #[test]
    fn mismatched_neighbours_share_their_borders() {
        let provinces = vec![
            // A lake (a hole nobody fills) and an enclave (a hole province 3 fills).
            vec![vec![
                square(0.0, 0.0, 10.0, 10.0),
                square(2.0, 2.0, 2.0, 2.0),
                square(6.0, 6.0, 2.0, 2.0),
            ]],
            // A gap of 0.1 to the west, between two bridges that touch province 1.
            vec![
                vec![square(10.1, 0.0, 9.9, 10.0)],
                vec![square(10.0, 0.0, 0.1, 1.0)],
                vec![square(10.0, 9.0, 0.1, 1.0)],
            ],
            vec![vec![square(6.0, 6.0, 2.0, 2.0)]],
            // Overlaps province 2 by one texel and wins it.
            vec![vec![square(19.0, 0.0, 5.0, 10.0)]],
        ];
        let arcs = build(&provinces, (24, 12), TOLERANCE).unwrap();
        assert!((province_area(&arcs, 1) + province_area(&arcs, 2) - (92.0 + 90.0)).abs() < 0.01);
        assert_eq!(province_area(&arcs, 3), 4.0);
        assert_eq!(province_area(&arcs, 4), 50.0);
        let count = |l, r| {
            let pair = |a: &&Arc| (a.left.min(a.right), a.left.max(a.right)) == (l, r);
            arcs.arcs.iter().filter(pair).count()
        };
        assert_eq!((count(1, 2), count(1, 3), count(2, 4)), (1, 1, 1));
        assert_eq!(arcs.arcs.iter().filter(|a| arcs.is_map_edge(a)).count(), 2);
        let paths = arcs.arcs.iter().map(|a| a.points.as_slice());
        assert_eq!(planar::tests::conflicts(paths, SCALE as i32), 0);
    }

    #[test]
    fn simplifying_never_crosses_an_island() {
        // A shallow bay with an island in its mouth: straightening the coast would cross it.
        let coast = vec![(0.0, 0.0), (4.0, 0.5), (8.0, 0.0), (8.0, 8.0), (0.0, 8.0)];
        let island = square(3.9, 0.2, 0.2, 0.1);
        let provinces = vec![vec![vec![coast.clone()]], vec![vec![island]]];
        let points = |provinces: &Projected| -> usize {
            let arcs = build(provinces, (8, 8), 1.0).unwrap();
            let paths = arcs.arcs.iter().map(|a| a.points.as_slice());
            assert_eq!(planar::tests::conflicts(paths, SCALE as i32), 0);
            arcs.arcs
                .iter()
                .filter(|a| a.left == 1 || a.right == 1)
                .map(|a| a.points.len())
                .sum()
        };
        assert!(points(&provinces) > points(&[vec![vec![coast]]]));
    }
}
