//! The rivers drawn on the map up close, `assets/map/rivers.arcs`. Run with
//! `cargo run -p bf-mapgen --release -- rivers`.
//!
//! The file has the format of `provinces.arcs` with another meaning for the sides: `left` is the
//! scale rank of Natural Earth plus one (1 for the greatest rivers), `right` is always 0, and
//! `provinces` holds the greatest `left`. The lines are open.

use std::fs;
use std::path::Path;

use bf_map::{Arc, Arcs, Point};
use shapefile::dbase::{FieldValue, Record};

use crate::arcs::{SCALE, TOLERANCE, report, simplify};
use crate::projection::Frame;
use crate::sources;

/// Scale ranks of the source run from 0 to 12.
const MAX_RANK: u16 = 12;

/// The projected line in steps, without repeated points; the part beyond the map is left out.
fn to_grid(frame: &Frame, part: &[shapefile::Point]) -> Vec<Vec<Point>> {
    let s = f64::from(SCALE);
    let (w, h) = (f64::from(frame.width), f64::from(frame.height));
    let mut out = vec![Vec::new()];
    for p in part {
        let (x, y) = frame.to_pixel(p.x, p.y);
        if !(0.0..=w).contains(&x) || !(0.0..=h).contains(&y) {
            out.push(Vec::new());
            continue;
        }
        let q = ((x * s).round() as i32, (y * s).round() as i32);
        let line = out.last_mut().expect("never empty");
        if line.last() != Some(&q) {
            line.push(q);
        }
    }
    out.retain(|l| l.len() > 1);
    out
}

fn read(shp: &Path, frame: &Frame) -> Result<Vec<Arc>, String> {
    let fail = |e: shapefile::Error| format!("{}: {e}", shp.display());
    let mut reader = shapefile::Reader::from_path(shp).map_err(fail)?;
    let mut arcs = Vec::new();
    for item in reader.iter_shapes_and_records_as::<shapefile::Polyline, Record>() {
        let (shape, record) = item.map_err(fail)?;
        // The line through a lake stays: a reservoir younger than the map is land here, and the
        // water of the other lakes hides it.
        if let Some(FieldValue::Character(Some(class))) = record.get("featurecla")
            && class.starts_with("Canal")
        {
            continue;
        }
        let rank = match record.get("scalerank") {
            Some(FieldValue::Numeric(Some(v)) | FieldValue::Double(v)) => *v,
            Some(FieldValue::Integer(v)) => f64::from(*v),
            _ => return Err(format!("{}: a river without a scale rank", shp.display())),
        };
        if !(0.0..=f64::from(MAX_RANK)).contains(&rank) {
            return Err(format!("{}: scale rank {rank}", shp.display()));
        }
        for part in shape.parts() {
            arcs.extend(to_grid(frame, part).into_iter().map(|points| Arc {
                left: rank as u16 + 1,
                right: 0,
                points,
            }));
        }
    }
    Ok(arcs)
}

pub fn run(root: &Path, frame: &Frame) -> Result<(), String> {
    let shp = sources::fetch(&sources::RIVERS, &root.join("data/raw"))?;
    let mut arcs = read(&shp, frame)?;
    simplify(&mut arcs, TOLERANCE * f64::from(SCALE));
    arcs.sort_by(|a, b| (a.left, &a.points).cmp(&(b.left, &b.points)));
    let file = Arcs {
        width: frame.width,
        height: frame.height,
        scale: SCALE,
        provinces: MAX_RANK + 1,
        arcs,
    };
    let bytes = file.to_bytes();
    if Arcs::from_bytes(&bytes).as_ref() != Ok(&file) {
        return Err("rivers.arcs does not read back".into());
    }
    let path = root.join("assets/map/rivers.arcs");
    fs::write(&path, &bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    report("rivers.arcs", &file, bytes.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The committed file reads, fits the map and holds rivers where they are.
    #[test]
    fn rivers_are_in_place() {
        let path = crate::repo_root().join("assets/map/rivers.arcs");
        let file = Arcs::from_bytes(&fs::read(path).unwrap()).unwrap();
        let frame = Frame::new(crate::WIDTH, crate::LAT_TOP, crate::LAT_BOTTOM);
        assert_eq!(
            (file.width, file.height, file.scale),
            (frame.width, frame.height, SCALE)
        );
        assert!(file.arcs.iter().all(|a| a.left > 0 && a.right == 0));
        // The Nile at Luxor, the Rhine at Cologne, the Amazon at Manaus: within 3 texels of a
        // point of a river of the first ranks.
        for (name, lon, lat) in [
            ("Nile", 32.64, 25.70),
            ("Rhine", 6.96, 50.94),
            ("Amazon", -59.9, -3.15),
        ] {
            let (x, y) = frame.to_pixel(lon, lat);
            let near = file.arcs.iter().filter(|a| a.left <= 6).any(|a| {
                a.points.windows(2).any(|s| {
                    let ((ax, ay), (bx, by)) = (file.texel(s[0]), file.texel(s[1]));
                    let (dx, dy) = (bx - ax, by - ay);
                    let t = ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy);
                    let t = t.clamp(0.0, 1.0);
                    (ax + t * dx - x).hypot(ay + t * dy - y) < 3.0
                })
            });
            assert!(near, "{name}");
        }
    }
}
