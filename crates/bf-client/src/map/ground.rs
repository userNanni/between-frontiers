//! What the land looks like up close: the colour of the ground from the climate, and how much of
//! it is under crops, pasture and forest, as in `land.ron`.
//!
//! The figures are per state, but the ground does not change at a border: they are laid on a
//! coarse grid and blurred over it, sea left out.

use crate::world::World;

/// Texels of the map per cell of the grid.
const CELL: u32 = 8;
/// Cells the blur reaches on each side, and how many times it runs.
const REACH: usize = 2;
const PASSES: usize = 3;

/// The ground on a grid over the whole map, for the map's shader.
pub struct Ground {
    pub width: u32,
    pub height: u32,
    /// RGBA8: the colour of the open ground; a = share of the land under crops.
    pub colour: Vec<u8>,
    /// RG8: share of the land under forest and under pasture.
    pub cover: Vec<u8>,
}

/// Colour of the open ground in each climate, in the order of `bf_sim::resources::CLIMATES`.
const CLIMATE_COLOURS: [[f32; 3]; 14] = [
    [0.36, 0.50, 0.28], // tropical rainforest
    [0.42, 0.54, 0.30], // tropical monsoon
    [0.64, 0.62, 0.36], // tropical savanna
    [0.86, 0.74, 0.52], // hot desert
    [0.76, 0.69, 0.55], // cold desert
    [0.76, 0.67, 0.43], // hot steppe
    [0.70, 0.67, 0.45], // cold steppe
    [0.66, 0.63, 0.40], // mediterranean
    [0.52, 0.60, 0.35], // humid subtropical
    [0.52, 0.61, 0.37], // oceanic
    [0.58, 0.62, 0.40], // humid continental
    [0.52, 0.57, 0.43], // subarctic
    [0.66, 0.67, 0.58], // tundra
    [0.92, 0.94, 0.95], // ice cap
];
/// Where the climate is not known.
const PLAIN: [f32; 3] = [0.60, 0.62, 0.42];

/// Colour (3), crops, forest and pasture of a state.
type Look = [f32; 6];

/// `banks` is the share of the land with farms by the rivers, which are drawn apart.
fn look(land: &bf_sim::resources::StateLand, area_km2: f32, banks: f32) -> Look {
    let mut colour = [0.0; 3];
    let mut sum = 0.0;
    for (climate, share) in &land.climate {
        let i = bf_sim::resources::CLIMATES
            .iter()
            .position(|c| c == climate);
        if let Some(of) = i.and_then(|i| CLIMATE_COLOURS.get(i)) {
            for (c, v) in colour.iter_mut().zip(of) {
                *c += v * share;
            }
            sum += share;
        }
    }
    let [r, g, b] = if sum > 0.0 {
        colour.map(|c| c / sum)
    } else {
        PLAIN
    };
    let part = |km2: f32| (km2 / area_km2.max(1.0)).clamp(0.0, 1.0);
    [
        r,
        g,
        b,
        (part(land.cropland_km2) - banks).max(0.0),
        part(land.forest_km2),
        part(land.pasture_km2),
    ]
}

impl Ground {
    /// `banks`, by state id: the share of the land with farms already placed by the rivers.
    pub fn build(
        world: &World,
        width: u32,
        height: u32,
        ids: &[u16],
        state_of: &[u16],
        banks: &[f32],
    ) -> Self {
        let mut looks = vec![[PLAIN[0], PLAIN[1], PLAIN[2], 0.0, 0.0, 0.0]; 1];
        for (state, land) in world.states.iter().zip(&world.land) {
            let id = state.def.id as usize;
            if looks.len() <= id {
                looks.resize(id + 1, looks[0]);
            }
            if let Some(land) = land {
                looks[id] = look(
                    land,
                    state.def.area_km2,
                    banks.get(id).copied().unwrap_or(0.0),
                );
            }
        }
        lay(width, height, ids, state_of, &looks)
    }
}

/// Lays the look of each state over the grid and blurs it.
fn lay(width: u32, height: u32, ids: &[u16], state_of: &[u16], looks: &[Look]) -> Ground {
    let (w, h) = (
        width.div_ceil(CELL) as usize,
        height.div_ceil(CELL) as usize,
    );
    // The last value is the weight: how much land the cell holds.
    let mut cells = vec![[0.0f32; 7]; w * h];
    for (y, row) in ids.chunks_exact(width as usize).enumerate().step_by(2) {
        for (x, &id) in row.iter().enumerate().step_by(2) {
            if id == 0 {
                continue;
            }
            let state = state_of.get(usize::from(id)).copied().unwrap_or(0);
            let Some(l) = looks.get(usize::from(state)) else {
                continue;
            };
            let c = &mut cells[y / CELL as usize * w + x / CELL as usize];
            for (c, v) in c.iter_mut().zip(l) {
                *c += v;
            }
            c[6] += 1.0;
        }
    }
    let mut line = Vec::new();
    for _ in 0..PASSES {
        for y in 0..h {
            blur(&mut cells, y * w, 1, w, &mut line);
        }
        for x in 0..w {
            blur(&mut cells, x, w, h, &mut line);
        }
    }
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    let (mut colour, mut cover) = (Vec::with_capacity(w * h * 4), Vec::with_capacity(w * h * 2));
    for c in &cells {
        // Far out at sea nothing reaches the cell, and nothing reads it either.
        let v = |k: usize| if c[6] > 0.0 { c[k] / c[6] } else { looks[0][k] };
        colour.extend([v(0), v(1), v(2), v(3)].map(byte));
        cover.extend([v(4), v(5)].map(byte));
    }
    Ground {
        width: w as u32,
        height: h as u32,
        colour,
        cover,
    }
}

/// Sum over `REACH` cells on each side along a line of the grid. The weight goes with the
/// values, so the scale does not matter.
fn blur(cells: &mut [[f32; 7]], start: usize, step: usize, len: usize, line: &mut Vec<[f32; 7]>) {
    line.clear();
    line.extend((0..len).map(|i| cells[start + i * step]));
    for i in 0..len {
        let mut sum = [0.0; 7];
        for c in &line[i.saturating_sub(REACH)..(i + REACH + 1).min(len)] {
            for (s, v) in sum.iter_mut().zip(c) {
                *s += v;
            }
        }
        cells[start + i * step] = sum.map(|s| s / (2 * REACH + 1) as f32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_climate_has_a_colour() {
        assert_eq!(CLIMATE_COLOURS.len(), bf_sim::resources::CLIMATES.len());
    }

    /// Two states side by side, half the map each; sea on the last quarter of the second.
    #[test]
    fn the_ground_changes_gradually_and_the_sea_does_not_count() {
        let (w, h) = (256u32, 64u32);
        let ids: Vec<u16> = (0..w * h)
            .map(|i| match i % w {
                0..=127 => 1,
                128..=191 => 2,
                _ => 0,
            })
            .collect();
        let looks = [
            [0.5; 6],
            [0.2, 0.2, 0.2, 0.0, 0.0, 0.0],
            [0.8, 0.8, 0.8, 1.0, 1.0, 1.0],
        ];
        let g = lay(w, h, &ids, &[0, 1, 2], &looks);
        let crops: Vec<u8> = (0..24)
            .map(|x| g.colour[((4 * g.width + x) * 4 + 3) as usize])
            .collect();
        assert_eq!(crops[0], 0);
        assert!(crops.windows(2).all(|p| p[0] <= p[1]), "{crops:?}");
        let step = crops.windows(2).map(|p| p[1] - p[0]).max().unwrap();
        assert!(step < 90, "{crops:?}");
        // By the shore the share is the state's own, not thinned by the water.
        assert_eq!(crops[23], 255);
    }
}
