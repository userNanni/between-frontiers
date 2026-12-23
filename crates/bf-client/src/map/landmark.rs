//! The landmarks that stand in the cities up close: `data/history/monuments.ron` says which, the
//! drawing of each is a mesh of `assets/map/models/`, made by `tools/models/landmarks.py`.
//!
//! What already stood in 1925 always shows. What came later shows only once built in the game.

use std::collections::HashMap;
use std::path::Path;

use super::city::{Builder, Rgb};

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
pub enum Origin {
    /// Stood already in 1925.
    Existing,
}

/// How a model stands on the ground.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// In the units of a city (`city::UNIT`): far taller than life, as the houses are.
    pub height: f32,
    /// Radius of the ground kept free around it.
    pub clear: f32,
    pub ground: Rgb,
    /// A quarter view shows more than the front of a tower.
    pub turn: f32,
    /// Stands across the river.
    pub bridge: bool,
}

const LAWN: Rgb = [0.50, 0.60, 0.36];
const PLAZA: Rgb = [0.80, 0.74, 0.62];

pub fn look(model: &str) -> Look {
    let (height, clear, ground, turn, bridge) = match model {
        "eiffel_tower" => (1.60, 0.46, LAWN, 0.24, false),
        "tokyo_tower" => (1.70, 0.42, LAWN, -0.26, false),
        "taj_mahal" => (1.00, 0.78, LAWN, 0.0, false),
        "tower_bridge" => (0.72, 0.42, PLAZA, 0.0, true),
        _ => (0.60, 0.24, PLAZA, 0.0, false),
    };
    Look {
        height,
        clear,
        ground,
        turn,
        bridge,
    }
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

/// Builds `model` at `at`, turned.
pub fn raise(b: &mut Builder, model: &str, look: &Look, models: &Models, at: [f32; 2], turn: f32) {
    if let Some(mesh) = models.0.get(model) {
        let (s, c) = turn.sin_cos();
        let h = look.height;
        for (corners, color) in &mesh.0 {
            let place = |p: [f32; 3]| {
                [
                    at[0] + (p[0] * c - p[1] * s) * h,
                    at[1] + (p[0] * s + p[1] * c) * h,
                    p[2] * h,
                ]
            };
            b.triangle(corners.map(place), *color);
        }
        return;
    }
    obelisk(b, at, look.height);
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
