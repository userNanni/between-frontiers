//! The landmarks that stand in the cities up close: `data/history/monuments.ron` says which, the
//! drawing of each is a mesh of `assets/map/models/`, made by the scripts of `tools/models/`.
//!
//! What already stood in 1925 always shows. What came later shows only once begun in the game:
//! the part of it that is up, inside its scaffolding, and then the whole.

use std::collections::HashMap;
use std::path::Path;

use super::city::{Builder, Rgb};
use crate::state_view::Stage;

#[derive(Clone, Debug, serde::Deserialize)]
pub struct MonumentsFile {
    pub monuments: Vec<MonumentDef>,
}

#[derive(Clone, Debug, serde::Deserialize)]
pub struct MonumentDef {
    /// Stable.
    pub key: String,
    pub name: Name,
    /// Key of the state in `states.ron`.
    pub state: String,
    /// Longitude and latitude of the monument itself.
    pub position: (f64, f64),
    /// [`look`]; one that is missing stands as a plain obelisk.
    pub model: String,
    pub origin: Origin,
    /// The year it was done, negative before our era: of those that stood in 1925.
    #[serde(default)]
    pub finished: Option<i32>,
    /// The town it stands in when that is not the city of the state.
    #[serde(default)]
    pub town: Option<Name>,
    pub source: String,
}

#[derive(Clone, Debug, serde::Deserialize)]
pub struct Name {
    pub pt: String,
    pub en: String,
}

/// What the tip of a monument of 1925 says.
#[derive(Clone, Debug)]
pub struct Standing {
    pub name: Name,
    /// [`MonumentDef::finished`].
    pub finished: Option<i32>,
}

impl From<&MonumentDef> for Standing {
    fn from(m: &MonumentDef) -> Self {
        Self {
            name: m.name.clone(),
            finished: m.finished,
        }
    }
}

/// The simulation reads the same file.
pub use bf_sim::monuments::Origin;

/// How a model stands on the ground.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// In the units of a city (`city::UNIT`): far taller than life, as the houses are.
    pub height: f32,
    /// Half the width, east to west, of the ground kept free around it.
    pub clear: f32,
    /// Half its depth, north to south.
    pub deep: f32,
    pub ground: Rgb,
    /// A quarter view shows more than the front of a tower.
    pub turn: f32,
    pub bridge: Bridge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bridge {
    None,
    /// Lies across the great river nearest to it.
    River,
    /// Lies across the sea, just where it stands in life.
    Strait,
}

const LAWN: Rgb = [0.50, 0.60, 0.36];
const PLAZA: Rgb = [0.80, 0.74, 0.62];
const ROCK: Rgb = [0.62, 0.55, 0.44];
const SAND: Rgb = [0.86, 0.78, 0.58];
/// The ground of a site in works.
pub const EARTH: Rgb = [0.66, 0.53, 0.38];

pub fn look(model: &str) -> Look {
    let (height, clear, ground, turn, bridge) = match model {
        "eiffel_tower" => (1.60, 0.46, LAWN, 0.24, Bridge::None),
        "tokyo_tower" => (1.70, 0.42, LAWN, -0.26, Bridge::None),
        "taj_mahal" => (1.00, 0.78, LAWN, 0.0, Bridge::None),
        "tower_bridge" => (0.60, 0.42, PLAZA, 0.0, Bridge::River),
        "statue_of_liberty" => (1.35, 0.52, LAWN, 0.0, Bridge::None),
        "colosseum" => (0.40, 0.84, PLAZA, 0.0, Bridge::None),
        "giza_pyramids" => (0.52, 1.04, SAND, 0.0, Bridge::None),
        "arc_de_triomphe" => (0.62, 0.42, PLAZA, 0.0, Bridge::None),
        "st_basil" => (1.05, 0.50, PLAZA, 0.0, Bridge::None),
        "big_ben" => (1.45, 0.28, PLAZA, 0.20, Bridge::None),
        "brandenburg_gate" => (0.50, 0.70, PLAZA, 0.0, Bridge::None),
        "temple_of_heaven" => (0.80, 0.88, PLAZA, 0.0, Bridge::None),
        "cristo_redentor" => (1.30, 0.62, LAWN, 0.0, Bridge::None),
        "empire_state" => (1.80, 0.46, PLAZA, 0.22, Bridge::None),
        "hoover_dam" => (0.50, 0.86, ROCK, 0.0, Bridge::None),
        "golden_gate" => (0.50, 0.30, PLAZA, 0.42, Bridge::Strait),
        "mount_rushmore" => (0.52, 0.74, ROCK, 0.0, Bridge::None),
        "palace_of_soviets" => (1.45, 0.80, PLAZA, 0.0, Bridge::None),
        "moscow_university" => (0.95, 0.80, LAWN, 0.0, Bridge::None),
        "anitkabir" => (0.42, 0.80, PLAZA, 0.0, Bridge::None),
        "atomium" => (1.10, 0.50, LAWN, 0.0, Bridge::None),
        "great_hall" => (0.22, 0.86, PLAZA, 0.0, Bridge::None),
        "valley_of_the_fallen" => (1.10, 0.74, ROCK, 0.0, Bridge::None),
        "cristo_rei" => (1.25, 0.42, LAWN, 0.0, Bridge::None),
        "national_congress" => (0.60, 0.78, LAWN, 0.0, Bridge::None),
        "gateway_arch" => (1.10, 0.72, LAWN, 0.0, Bridge::None),
        "motherland_calls" => (1.35, 0.72, LAWN, 0.0, Bridge::None),
        "sydney_opera" => (0.52, 0.80, PLAZA, 0.0, Bridge::None),
        "cn_tower" => (1.90, 0.36, PLAZA, 0.0, Bridge::None),
        "petronas_towers" => (1.70, 0.62, LAWN, 0.0, Bridge::None),
        "burj_khalifa" => (2.10, 0.42, SAND, 0.0, Bridge::None),
        _ => (0.60, 0.24, PLAZA, 0.0, Bridge::None),
    };
    // Long and narrow, or drawn flat: a round square would lie empty before them.
    let deep = match model {
        "brandenburg_gate" => 0.30,
        "temple_of_heaven" => 0.70,
        "colosseum" => 0.62,
        "giza_pyramids" => 0.72,
        "arc_de_triomphe" => 0.30,
        "palace_of_soviets" => 0.62,
        "moscow_university" | "great_hall" => 0.44,
        _ => clear,
    };
    Look {
        height,
        clear,
        deep,
        ground,
        turn,
        bridge,
    }
}

/// The landmark as it stands in a city of this radius: a wide one is drawn smaller in a small city,
/// or it would hide it.
pub fn fit(model: &str, radius: f32) -> Look {
    let mut look = look(model);
    if look.bridge == Bridge::None {
        let k = (0.55 * radius / look.clear).clamp(0.6, 1.0);
        look.height *= k;
        look.clear *= k;
        look.deep *= k;
    }
    look
}

/// Triangles one unit tall, the base on the origin, each of one colour.
pub struct Mesh(Vec<([[f32; 3]; 3], [u8; 3])>);

impl Mesh {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let body = bytes.strip_prefix(b"BFM1").ok_or("not a BFM1 mesh")?;
        let (count, body) = body.split_first_chunk::<4>().ok_or("cut short")?;
        if body.len() != u32::from_le_bytes(*count) as usize * 22 {
            return Err("the wrong length".into());
        }
        let step =
            |t: &[u8], i: usize| f32::from(i16::from_le_bytes([t[2 * i], t[2 * i + 1]])) / 4096.0;
        Ok(Self(
            body.as_chunks::<22>()
                .0
                .iter()
                .map(|t| {
                    let corner =
                        |c: usize| [step(t, 3 * c), step(t, 3 * c + 1), step(t, 3 * c + 2)];
                    ([corner(0), corner(1), corner(2)], [t[18], t[19], t[20]])
                })
                .collect(),
        ))
    }
}

/// The meshes by model key.
#[derive(Default)]
pub struct Models(HashMap<String, Mesh>);

impl Models {
    pub fn has(&self, model: &str) -> bool {
        self.0.contains_key(model)
    }

    /// Reads every `.mesh` of a folder; the second part says what went wrong.
    pub fn load(dir: &Path) -> (Self, Vec<String>) {
        let (mut out, mut wrong) = (HashMap::new(), Vec::new());
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != "mesh") {
                continue;
            }
            let mesh = std::fs::read(&path)
                .map_err(|e| e.to_string())
                .and_then(|b| Mesh::from_bytes(&b));
            match (mesh, path.file_stem()) {
                (Ok(m), Some(stem)) => {
                    out.insert(stem.to_string_lossy().into_owned(), m);
                }
                (Err(e), _) => wrong.push(format!("{}: {e}", path.display())),
                _ => {}
            }
        }
        (Self(out), wrong)
    }
}

/// Builds `model` at `at`, turned, as far as it has come.
pub fn raise(
    b: &mut Builder,
    model: &str,
    look: &Look,
    models: &Models,
    (at, turn): ([f32; 2], f32),
    stage: Stage,
) {
    let Some(mesh) = models.0.get(model) else {
        if stage == Stage::Done {
            obelisk(b, at, look.height);
        } else {
            scaffold(b, &|p| [at[0] + p[0], at[1] + p[1], p[2]], [0.12; 2], 0.3);
        }
        return;
    };
    let (s, c) = turn.sin_cos();
    let h = look.height;
    let place = |p: [f32; 3]| {
        [
            at[0] + (p[0] * c - p[1] * s) * h,
            at[1] + (p[0] * s + p[1] * c) * h,
            p[2] * h,
        ]
    };
    let Stage::Works(quarters) = stage else {
        for (corners, color) in &mesh.0 {
            b.triangle(corners.map(place), *color);
        }
        return;
    };
    let up = f32::from(quarters) / 4.0;
    let mut half = [0.0f32; 2];
    for (corners, color) in &mesh.0 {
        for t in below(*corners, up) {
            b.triangle(t.map(place), *color);
        }
        for p in corners {
            half = [half[0].max(p[0].abs()), half[1].max(p[1].abs())];
        }
    }
    // The poles stand clear of the walls and rise above what is up.
    let half = half.map(|v| v * h + 0.03);
    let turned = |p: [f32; 3]| {
        [
            at[0] + p[0] * c - p[1] * s,
            at[1] + p[0] * s + p[1] * c,
            p[2],
        ]
    };
    scaffold(b, &turned, half, (up * h + 0.12).min(h));
}

/// What of a triangle lies under the height `up`.
fn below(t: [[f32; 3]; 3], up: f32) -> Vec<[[f32; 3]; 3]> {
    let mut kept: Vec<[f32; 3]> = Vec::with_capacity(4);
    for i in 0..3 {
        let (a, b) = (t[i], t[(i + 1) % 3]);
        if a[2] <= up {
            kept.push(a);
        }
        if (a[2] <= up) != (b[2] <= up) {
            let k = (up - a[2]) / (b[2] - a[2]);
            kept.push([a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, up]);
        }
    }
    (2..kept.len())
        .map(|i| [kept[0], kept[i - 1], kept[i]])
        .collect()
}

/// Poles, planks and braces around the ground `half` wide each way, `top` tall, and a crane.
fn scaffold(b: &mut Builder, place: &dyn Fn([f32; 3]) -> [f32; 3], half: [f32; 2], top: f32) {
    const POLE: Rgb = [0.56, 0.40, 0.22];
    const PLANK: Rgb = [0.82, 0.66, 0.40];
    const CRANE: Rgb = [0.90, 0.66, 0.16];
    const LIFT: f32 = 0.13;
    let mut beam = |p: [f32; 3], q: [f32; 3], w: f32, c: Rgb| b.beam(place(p), place(q), (w, w), c);
    let floors = (top / LIFT).ceil().max(1.0) as usize;
    let corner = |i: usize| {
        let (x, y) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][i % 4];
        [x * half[0], y * half[1]]
    };
    for i in 0..4 {
        let (p, q) = (corner(i), corner(i + 1));
        let bays = (((p[0] - q[0]).hypot(p[1] - q[1])) / 0.2).ceil().max(1.0) as usize;
        let on = |k: usize, z: f32| {
            let t = k as f32 / bays as f32;
            [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, z]
        };
        for k in 0..bays {
            beam(on(k, 0.0), on(k, top + 0.03), 0.014, POLE);
        }
        for f in 1..=floors {
            let z = top * f as f32 / floors as f32;
            beam(on(0, z), on(bays, z), 0.018, PLANK);
            let (from, to) = if f % 2 == 0 { (0, 1) } else { (1, 0) };
            beam(on(from, z - top / floors as f32), on(to, z), 0.009, POLE);
        }
    }
    // The crane at a corner of the back, its arm over the works.
    let (x, y, z) = (half[0] + 0.05, -half[1] - 0.05, top + 0.26);
    beam([x, y, 0.0], [x, y, z], 0.026, CRANE);
    beam(
        [x + 0.12, y - 0.03, z - 0.05],
        [x - 0.42, y + 0.16, z - 0.05],
        0.02,
        CRANE,
    );
    beam([x, y, z], [x - 0.34, y + 0.13, z - 0.05], 0.007, POLE);
    beam(
        [x - 0.36, y + 0.14, z - 0.05],
        [x - 0.36, y + 0.14, z - 0.17],
        0.006,
        POLE,
    );
}

fn obelisk(b: &mut Builder, at: [f32; 2], height: f32) {
    const STONE: Rgb = [0.86, 0.82, 0.72];
    b.slab(at, 0.0, [0.16, 0.16], 0.0, 0.05, STONE);
    let up = |z: f32| [at[0], at[1], z];
    b.beam(up(0.05), up(height * 0.9), (0.07, 0.045), STONE);
    b.beam(up(height * 0.9), up(height), (0.045, 0.0), STONE);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn works_show_only_what_is_up() {
        let t = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
        assert_eq!(below(t, 1.0), vec![t]);
        assert!(below(t.map(|p| [p[0], p[1], p[2] + 0.6]), 0.5).is_empty());
        let cut = below(t, 0.5);
        assert_eq!(cut.len(), 2);
        assert!(cut.iter().flatten().all(|p| p[2] <= 0.5));
    }

    #[test]
    fn a_mesh_is_read_or_refused() {
        let mut bytes = b"BFM1\x01\0\0\0".to_vec();
        for v in [0i16, 0, 0, 4096, 0, 0, 0, 0, 2048] {
            bytes.extend(v.to_le_bytes());
        }
        bytes.extend([10, 20, 30, 0]);
        let mesh = Mesh::from_bytes(&bytes).expect("a mesh");
        assert_eq!(mesh.0.len(), 1);
        assert_eq!(mesh.0[0].0[1], [1.0, 0.0, 0.0]);
        assert_eq!(mesh.0[0].0[2], [0.0, 0.0, 0.5]);
        assert_eq!(mesh.0[0].1, [10, 20, 30]);
        assert!(Mesh::from_bytes(&bytes[..20]).is_err());
        assert!(Mesh::from_bytes(b"glTF").is_err());
    }
}
