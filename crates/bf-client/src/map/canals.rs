//! Ship canals of the map up close, from `data/map/canals.ron`. They go with the rivers from the
//! start, and so look like them, and the cities leave them room; the file of the rivers has some
//! already (Suez, Panama), which are not in the list.

use bf_map::{Arc, Arcs};
use bf_sim::scenario::MapMeta;

/// One line of `data/map/canals.ron`.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct Canal {
    pub key: String,
    /// How great, as the scale rank of the rivers.
    pub rank: u16,
    /// Longitude and latitude, from one end to the other.
    pub at: Vec<(f64, f64)>,
}

/// Puts the canals after the rivers. What of them is beyond the map is left out.
pub fn add(rivers: &mut Arcs, canals: &[Canal], meta: &MapMeta) {
    let steps = rivers.scale as f32;
    for c in canals {
        let mut points: Vec<bf_map::Point> =
            c.at.iter()
                .filter_map(|&(lon, lat)| crate::world::project(meta, lon, lat))
                .map(|(x, y)| ((x * steps).round() as i32, (y * steps).round() as i32))
                .collect();
        points.dedup();
        if points.len() > 1 {
            rivers.arcs.push(Arc {
                left: c.rank + 1,
                right: 0,
                points,
            });
        }
    }
}
