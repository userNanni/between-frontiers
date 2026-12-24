//! Where the woods of each state stand, for the map up close: the places of `forest.png` from the
//! most wooded down, until the state has the `forest_km2` of `land.ron`. The image tells where the
//! trees were in 2019, the figure how much there was in 1925.

use std::path::Path;

use crate::world::World;

/// Bytes over the whole map, one a texel: 128 is the edge of the woods, more is inside them.
pub struct Forest(pub Vec<u8>);

impl Forest {
    pub fn load(
        path: &Path,
        world: &World,
        width: u32,
        height: u32,
        ids: &[u16],
        state_of: &[u16],
    ) -> Result<Self, String> {
        let woods = image::open(path).map_err(|e| e.to_string())?.to_luma8();
        if (woods.width(), woods.height()) != (width, height) {
            return Err("made for another map".into());
        }
        let mut shares = Vec::new();
        for (state, land) in world.states.iter().zip(&world.land) {
            let id = usize::from(state.def.id);
            if shares.len() <= id {
                shares.resize(id + 1, 0.0);
            }
            if let Some(land) = land {
                shares[id] = (land.forest_km2 / state.def.area_km2.max(1.0)).clamp(0.0, 1.0);
            }
        }
        Ok(Self(lay(
            width as usize,
            woods.as_raw(),
            ids,
            state_of,
            &shares,
        )))
    }
}

/// `woods` in, how far inside or outside the woods out; `shares` of the land by state.
fn lay(width: usize, woods: &[u8], ids: &[u16], state_of: &[u16], shares: &[f32]) -> Vec<u8> {
    let state = |id: u16| usize::from(state_of.get(usize::from(id)).copied().unwrap_or(0));
    let mut counts = vec![[0u32; 256]; shares.len().max(1)];
    for (&id, &w) in ids.iter().zip(woods) {
        if let Some(c) = counts.get_mut(state(id)).filter(|_| id != 0) {
            c[usize::from(w)] += 1;
        }
    }
    // For each state and value: the share of the land more wooded, and that of the same value.
    let ranks: Vec<[(f32, f32); 256]> = counts
        .iter()
        .map(|c| {
            let all = c.iter().sum::<u32>().max(1) as f32;
            let mut out = [(0.0, 0.0); 256];
            let mut above = 0;
            for w in (0..256).rev() {
                out[w] = (above as f32 / all, c[w] as f32 / all);
                above += c[w];
            }
            out
        })
        .collect();
    let mut out: Vec<u8> = ids
        .iter()
        .zip(woods)
        .enumerate()
        .map(|(i, (&id, &w))| {
            let s = state(id);
            let (Some(&share), Some(ranks)) = (shares.get(s), ranks.get(s)) else {
                return 0;
            };
            if id == 0 {
                return 0;
            }
            // Places of the same value go one before the other by lot, in clumps.
            let (above, same) = ranks[usize::from(w)];
            let rank = above + same * lot(i % width / 3, i / width / 3);
            inside(share, rank)
        })
        .collect();
    // The water takes the value of the shore, so that the woods reach it.
    for i in 1..out.len() {
        if ids[i] == 0 && !i.is_multiple_of(width) {
            out[i] = if ids[i - 1] == 0 { 0 } else { out[i - 1] };
        }
    }
    for i in (0..out.len().saturating_sub(1)).rev() {
        if ids[i] == 0 && out[i] == 0 && ids[i + 1] != 0 {
            out[i] = out[i + 1];
        }
    }
    out
}

fn inside(share: f32, rank: f32) -> u8 {
    if share <= 0.0 {
        return 0;
    }
    if share >= 1.0 {
        return 255;
    }
    let far = (share - rank) / (2.0 * share.min(1.0 - share));
    (128.0 + 127.0 * far.clamp(-1.0, 1.0)).round() as u8
}

/// A number from 0 to 1 for a place, always the same.
pub(super) fn lot(x: usize, y: usize) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    ((h ^ (h >> 12)) & 0xFFFF) as f32 / 65535.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two states of 60 × 60 side by side, the woods thicker to the west.
    fn wooded(shares: [f32; 2], woods: impl Fn(usize) -> u8) -> [f32; 2] {
        let ids: Vec<u16> = (0..7200).map(|i| (i % 120 / 60) as u16 + 1).collect();
        let woods: Vec<u8> = (0..7200).map(|i| woods(i % 120)).collect();
        let out = lay(120, &woods, &ids, &[0, 1, 2], &[0.0, shares[0], shares[1]]);
        [1, 2].map(|s| {
            let trees = out
                .iter()
                .zip(&ids)
                .filter(|(v, id)| **id == s && **v > 128);
            trees.count() as f32 / 3600.0
        })
    }

    #[test]
    fn each_state_has_the_woods_of_its_figure() {
        for shares in [[0.10, 0.80], [0.5, 0.02], [0.0, 1.0]] {
            // Where the image tells the places apart, and where it tells nothing.
            for got in [wooded(shares, |x| 255 - 2 * x as u8), wooded(shares, |_| 0)] {
                for (got, share) in got.iter().zip(shares) {
                    assert!((got - share).abs() < 0.04, "{got} for {share}");
                }
            }
        }
    }

    #[test]
    fn the_most_wooded_places_come_first() {
        let ids = vec![1u16; 100];
        let woods: Vec<u8> = (0..100).collect();
        let out = lay(100, &woods, &ids, &[0, 1], &[0.0, 0.3]);
        assert!(out[75] > 128 && out[60] < 128, "{} {}", out[75], out[60]);
    }
}
