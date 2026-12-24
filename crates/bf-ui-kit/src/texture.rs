//! The grain of the paper: a faint tile laid over a filled sheet or card. The colours stay those of
//! the tokens; the tile only shades them, a little darker here and lighter there.

use egui::{
    Color32, ColorImage, Context, CornerRadius, Id, Mesh, Pos2, Rect, Shape, TextureHandle,
    TextureOptions, Ui, epaint::RectShape,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Grain {
    Paper,
    Card,
}

/// Side of a tile, in points and in pixels.
const TILE: f32 = 512.0;

impl Grain {
    fn bytes(self) -> &'static [u8] {
        match self {
            Grain::Paper => include_bytes!("../../../assets/textures/paper.png"),
            Grain::Card => include_bytes!("../../../assets/textures/card.png"),
        }
    }

    /// The tile as a veil: black where the grey is below 128, white where above, clear at 128.
    fn image(self) -> ColorImage {
        let grey = image::load_from_memory(self.bytes())
            .expect("a texture of the game")
            .to_luma8();
        let size = [grey.width() as usize, grey.height() as usize];
        let pixels = grey
            .as_raw()
            .iter()
            .map(|&g| match g.checked_sub(128) {
                Some(up) => Color32::from_white_alpha(up),
                None => Color32::from_black_alpha(128 - g),
            })
            .collect();
        ColorImage::new(size, pixels)
    }

    fn texture(self, ctx: &Context) -> TextureHandle {
        let id = Id::unique(("grain", self));
        if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
            return t;
        }
        let t = ctx.load_texture(
            format!("{self:?}"),
            self.image(),
            TextureOptions::LINEAR_REPEAT,
        );
        ctx.data_mut(|d| d.insert_temp(id, t.clone()));
        t
    }
}

/// Lays the grain over `rect`, already filled.
pub fn paint_grain(ui: &Ui, rect: Rect, corner: impl Into<CornerRadius>, grain: Grain) {
    if ui.is_rect_visible(rect) {
        ui.painter().add(grain_shape(ui, rect, corner, grain));
    }
}

/// The grain over `rect`. It starts at the corner of `rect`, so it moves with the window.
pub fn grain_shape(ui: &Ui, rect: Rect, corner: impl Into<CornerRadius>, grain: Grain) -> Shape {
    let uv = Rect::from_min_size(egui::Pos2::ZERO, rect.size() / TILE);
    let texture = grain.texture(ui.ctx());
    Shape::Rect(RectShape::filled(rect, corner, Color32::WHITE).with_texture(texture.id(), uv))
}

/// The grain over a four-sided sheet that may be turned: its corners on the screen, in order, each
/// with where it falls on the tile, in tiles.
pub fn grain_quad(ctx: &Context, corners: [(Pos2, Pos2); 4], grain: Grain) -> Shape {
    let mut mesh = Mesh::with_texture(grain.texture(ctx).id());
    for (pos, uv) in corners {
        mesh.vertices.push(egui::epaint::Vertex {
            pos,
            uv,
            color: Color32::WHITE,
        });
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    Shape::mesh(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The grain never moves a colour far, and on the whole does not move it at all: the contrast
    /// checked for the tokens holds on the textured sheet.
    #[test]
    fn grain_is_faint_and_even() {
        for grain in [Grain::Paper, Grain::Card] {
            let grey = image::load_from_memory(grain.bytes()).unwrap().to_luma8();
            assert_eq!(grey.dimensions(), (TILE as u32, TILE as u32));
            let px = grey.as_raw();
            let n = px.len() as f64;
            let mean = px.iter().map(|&g| f64::from(g)).sum::<f64>() / n;
            assert!((mean - 128.0).abs() < 1.5, "{grain:?}: mean {mean}");
            let far = px.iter().filter(|&&g| g.abs_diff(128) > 40).count() as f64 / n;
            assert!(far < 0.01, "{grain:?}: {far} far from the colour");
        }
    }
}
