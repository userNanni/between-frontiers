//! The provinces and their borders as vectors, for the map seen up close: where a texel of
//! `provinces.png` covers more than about a pixel, its steps show.
//!
//! The arcs of `provinces.arcs` become triangles (one mesh for every province) and lines. Each
//! time the camera moves, the GPU draws both into two textures of the size of the map on screen:
//! the province under each pixel, and how much of each kind of border covers it. The map's shader
//! then reads the province there instead of in `provinces.png`, so every colour, hatching and
//! highlight works the same near and far.
//!
//! The rivers of `rivers.arcs` are lines too, in a third texture, drawn only while the ground
//! shows.

use bf_map::{Arcs, Locator, ring_area};
use bytemuck::{Pod, Zeroable};
use egui_wgpu::wgpu;

use super::banks::Banks;

/// Side of a chunk in texels: what is out of sight is skipped chunk by chunk.
const CHUNK: f32 = 256.0;
/// The steps of the arcs, which the packed vertices and the shader count on.
pub const SCALE: u32 = 64;

/// Steps per texel of the farms along the rivers, as the shader reads them.
const BANK_STEPS: f32 = 1024.0;

/// A stretch of a buffer and the texels it covers.
#[derive(Clone, Debug)]
struct Chunk {
    min: [f32; 2],
    max: [f32; 2],
    start: u32,
    end: u32,
}

/// Corner of a province: x in 20 bits and y in 19 (steps), the province in 13.
type Corner = [u32; 2];

/// Point of a border: x, y (steps) and the province on each side, left in the low half; 0 on the
/// last point of an arc, where no stretch begins.
type LinePoint = [u32; 3];

/// The geometry as the GPU takes it. Dropped once uploaded.
pub struct Mesh {
    corners: Vec<Corner>,
    triangles: Vec<u32>,
    fill_chunks: Vec<Chunk>,
    line: Vec<LinePoint>,
    line_chunks: Vec<Chunk>,
    /// Points as in `line`, with the river in place of the provinces: its rank (1 the greatest) in
    /// 8 bits, then the width of the farms on the left and on the right in 12 bits each
    /// ([`BANK_STEPS`] per texel).
    rivers: Vec<LinePoint>,
    river_chunks: Vec<Chunk>,
}

/// The borders kept on the CPU, for the click.
pub struct VectorMap {
    locator: Locator,
}

impl VectorMap {
    /// The province at a point in texels, 0 for water.
    pub fn at(&self, x: f32, y: f32) -> u16 {
        self.locator.at(f64::from(x), f64::from(y))
    }
}

/// Reads the arcs into what the click and the drawing need.
pub fn build(arcs: &Arcs) -> Result<(VectorMap, Mesh), String> {
    if arcs.scale != SCALE {
        return Err(format!("{} steps per texel, expected {SCALE}", arcs.scale));
    }
    if arcs.width * SCALE >= 1 << 20 || arcs.provinces >= 1 << 13 {
        return Err("the map does not fit the packed vertices".into());
    }
    let mesh = Mesh::build(arcs)?;
    let locator = Locator::new(arcs);
    Ok((VectorMap { locator }, mesh))
}

/// Which chunk a box belongs to: the tile of its middle.
fn tile(min: [f32; 2], max: [f32; 2]) -> (u32, u32) {
    let mid = |k: usize| (((min[k] + max[k]) / 2.0).max(0.0) / CHUNK) as u32;
    (mid(1), mid(0))
}

fn bounds(points: impl Iterator<Item = bf_map::Point>) -> ([f32; 2], [f32; 2]) {
    let (mut min, mut max) = ([f32::MAX; 2], [f32::MIN; 2]);
    for (x, y) in points {
        for (k, v) in [x, y].into_iter().enumerate() {
            let v = v as f32 / SCALE as f32;
            min[k] = min[k].min(v);
            max[k] = max[k].max(v);
        }
    }
    (min, max)
}

/// Something to draw with its tile and the texels it covers (least, greatest).
type Piece<T> = ((u32, u32), [f32; 2], [f32; 2], T);

/// Puts the pieces of the same tile together: they are sorted, and `add` writes a piece and
/// returns where the buffer ends.
fn chunked<T>(mut pieces: Vec<Piece<T>>, mut add: impl FnMut(&T) -> u32) -> Vec<Chunk> {
    pieces.sort_by_key(|p| p.0);
    let mut out: Vec<((u32, u32), Chunk)> = Vec::new();
    let mut at = 0;
    for (t, min, max, piece) in &pieces {
        let end = add(piece);
        match out.last_mut() {
            Some((last, c)) if last == t => {
                for k in 0..2 {
                    c.min[k] = c.min[k].min(min[k]);
                    c.max[k] = c.max[k].max(max[k]);
                }
                c.end = end;
            }
            _ => out.push((
                *t,
                Chunk {
                    min: *min,
                    max: *max,
                    start: at,
                    end,
                },
            )),
        }
        at = end;
    }
    out.into_iter().map(|(_, c)| c).collect()
}

/// Whether the ring holds the point (in half steps, so that the middle of an edge is whole).
fn holds(ring: &[bf_map::Point], (px, py): (i64, i64)) -> bool {
    let mut inside = false;
    for (i, a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        let (ax, ay) = (i64::from(a.0) * 2, i64::from(a.1) * 2);
        let (bx, by) = (i64::from(b.0) * 2, i64::from(b.1) * 2);
        if (ay > py) != (by > py) {
            let side = (bx - ax) * (py - ay) - (px - ax) * (by - ay);
            if (side > 0) == (by > ay) {
                inside = !inside;
            }
        }
    }
    inside
}

/// A piece of land: its corners and the triangles over them.
struct Land {
    province: u16,
    points: Vec<bf_map::Point>,
    triangles: Vec<u32>,
}

/// The triangles of one province's rings.
fn triangulate(
    province: u16,
    rings: Vec<Vec<bf_map::Point>>,
    earcut: &mut earcut::Earcut<f32>,
) -> Vec<Land> {
    let (outer, holes): (Vec<_>, Vec<_>) = rings.into_iter().partition(|r| ring_area(r) > 0.0);
    let mut land: Vec<(Vec<bf_map::Point>, Vec<u32>)> =
        outer.iter().map(|r| (r.clone(), Vec::new())).collect();
    for hole in holes {
        // A hole may touch its outline at a corner, never along an edge.
        let mid = (
            i64::from(hole[0].0) + i64::from(hole[1].0),
            i64::from(hole[0].1) + i64::from(hole[1].1),
        );
        let of = outer
            .iter()
            .enumerate()
            .filter(|(_, r)| holds(r, mid))
            .min_by(|a, b| ring_area(a.1).total_cmp(&ring_area(b.1)));
        if let Some((i, _)) = of {
            let (points, starts) = &mut land[i];
            starts.push(points.len() as u32);
            points.extend(hole);
        }
    }
    land.into_iter()
        .map(|(points, starts)| {
            let mut triangles = Vec::new();
            // From the first corner, so that the figures stay small and exact.
            let (x0, y0) = points[0];
            earcut.earcut(
                points
                    .iter()
                    .map(|p| [(p.0 - x0) as f32, (p.1 - y0) as f32]),
                &starts,
                &mut triangles,
            );
            Land {
                province,
                points,
                triangles,
            }
        })
        .collect()
}

/// The arcs as lines, chunk by chunk; `mark` says what goes with the stretch from a point on,
/// never 0.
fn lines<'a, T: Copy>(
    arcs: impl Iterator<Item = (&'a bf_map::Arc, T)>,
    mark: impl Fn(&bf_map::Arc, T, usize) -> u32,
) -> (Vec<LinePoint>, Vec<Chunk>) {
    let mut line: Vec<LinePoint> = Vec::new();
    let pieces = arcs
        .map(|a| {
            let (min, max) = bounds(a.0.points.iter().copied());
            (tile(min, max), min, max, a)
        })
        .collect();
    let chunks = chunked(pieces, |&(a, with): &(&bf_map::Arc, T)| {
        let last = a.points.len() - 1;
        line.extend(a.points.iter().enumerate().map(|(i, p)| {
            [
                p.0.max(0) as u32,
                p.1.max(0) as u32,
                if i == last { 0 } else { mark(a, with, i) },
            ]
        }));
        line.len() as u32
    });
    (line, chunks)
}

impl Mesh {
    fn build(arcs: &Arcs) -> Result<Self, String> {
        let rings = arcs
            .rings()
            .map_err(|p| format!("province {p} does not close"))?;
        // The provinces are independent: shared among the processors, in steps so that each gets
        // its part of the long outlines of the north.
        let workers = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
        let rings = &rings;
        let land: Vec<Land> = std::thread::scope(|s| {
            let jobs: Vec<_> = (0..workers)
                .map(|w| {
                    s.spawn(move || {
                        let mut earcut = earcut::Earcut::new();
                        (w..rings.len())
                            .step_by(workers)
                            .flat_map(|id| {
                                let of = rings[id].iter().map(|r| arcs.ring_points(r)).collect();
                                triangulate(id as u16, of, &mut earcut)
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            jobs.into_iter()
                .flat_map(|j| j.join().expect("triangulation"))
                .collect()
        });
        let (mut corners, mut triangles) = (Vec::new(), Vec::new());
        let pieces = land
            .into_iter()
            .map(|l| {
                let (min, max) = bounds(l.points.iter().copied());
                (tile(min, max), min, max, l)
            })
            .collect();
        let fill_chunks = chunked(pieces, |l: &Land| {
            let base = corners.len() as u32;
            corners.extend(l.points.iter().map(|&p| corner(p, l.province)));
            triangles.extend(l.triangles.iter().map(|t| base + t));
            triangles.len() as u32
        });

        let (line, line_chunks) = lines(
            arcs.arcs
                .iter()
                .filter(|a| !arcs.is_map_edge(a))
                .map(|a| (a, ())),
            |a, (), _| u32::from(a.left) | u32::from(a.right) << 16,
        );
        Ok(Self {
            corners,
            triangles,
            fill_chunks,
            line,
            line_chunks,
            rivers: Vec::new(),
            river_chunks: Vec::new(),
        })
    }

    /// Adds the rivers, from a file made for the same map.
    pub fn add_rivers(&mut self, rivers: &Arcs, banks: &Banks) -> Result<(), String> {
        if rivers.scale != SCALE {
            return Err(format!(
                "{} steps per texel, expected {SCALE}",
                rivers.scale
            ));
        }
        (self.rivers, self.river_chunks) =
            lines(rivers.arcs.iter().zip(&banks.widths), |a, widths, i| {
                let [l, r] = widths[i].map(|w| ((w * BANK_STEPS) as u32).min(0xFFF));
                u32::from(a.left).min(0xFF) | l << 8 | r << 20
            });
        Ok(())
    }

    /// The courses with their corners cut, for the closest look; where they start, end and meet
    /// stays put.
    pub fn round_courses(rivers: &mut Arcs) {
        for arc in &mut rivers.arcs {
            let [first, .., last] = arc.points[..] else {
                continue;
            };
            let mut out = vec![first];
            for w in arc.points.windows(2) {
                let ((ax, ay), (bx, by)) = (w[0], w[1]);
                out.push(((3 * ax + bx) / 4, (3 * ay + by) / 4));
                out.push(((ax + 3 * bx) / 4, (ay + 3 * by) / 4));
            }
            out.push(last);
            out.dedup();
            arc.points = out;
        }
    }

    /// What it takes on the GPU.
    pub fn bytes(&self) -> usize {
        std::mem::size_of_val(&self.corners[..])
            + std::mem::size_of_val(&self.triangles[..])
            + std::mem::size_of_val(&self.line[..])
            + std::mem::size_of_val(&self.rivers[..])
    }
}

fn corner((x, y): bf_map::Point, province: u16) -> Corner {
    let (x, y) = (x.max(0) as u32, y.max(0) as u32);
    [x | y << 20, y >> 12 | u32::from(province) << 7]
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
struct Uniforms {
    origin: [f32; 2],
    /// Pixels per texel.
    zoom: f32,
    selected: u32,
    size: [f32; 2],
    /// 1 when the rivers are drawn.
    rivers: u32,
    tilt: f32,
}

/// The geometry on the GPU. Cheap to clone; it outlives a change of owners.
#[derive(Clone)]
pub struct Buffers {
    corners: wgpu::Buffer,
    triangles: wgpu::Buffer,
    line: wgpu::Buffer,
    fill_chunks: std::sync::Arc<Vec<Chunk>>,
    line_chunks: std::sync::Arc<Vec<Chunk>>,
    /// `None` without `rivers.arcs`.
    rivers: Option<wgpu::Buffer>,
    river_chunks: std::sync::Arc<Vec<Chunk>>,
}

impl Buffers {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, mesh: Mesh) -> Self {
        let buffer = |label, bytes: &[u8], usage| {
            let b = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: bytes.len() as u64,
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            queue.write_buffer(&b, 0, bytes);
            b
        };
        Self {
            corners: buffer(
                "map corners",
                bytemuck::cast_slice(&mesh.corners),
                wgpu::BufferUsages::VERTEX,
            ),
            triangles: buffer(
                "map triangles",
                bytemuck::cast_slice(&mesh.triangles),
                wgpu::BufferUsages::INDEX,
            ),
            line: buffer(
                "map borders",
                bytemuck::cast_slice(&mesh.line),
                wgpu::BufferUsages::VERTEX,
            ),
            fill_chunks: mesh.fill_chunks.into(),
            line_chunks: mesh.line_chunks.into(),
            rivers: (!mesh.rivers.is_empty()).then(|| {
                buffer(
                    "map rivers",
                    bytemuck::cast_slice(&mesh.rivers),
                    wgpu::BufferUsages::VERTEX,
                )
            }),
            river_chunks: mesh.river_chunks.into(),
        }
    }
}

/// The textures of the size of the map on screen, as the map's shader reads them.
struct Targets {
    size: [u32; 2],
    provinces: wgpu::TextureView,
    borders: wgpu::TextureView,
    rivers: wgpu::TextureView,
    bind_group: wgpu::BindGroup,
}

pub struct VectorGpu {
    pub buffers: Buffers,
    uniforms: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    fill: wgpu::RenderPipeline,
    line: wgpu::RenderPipeline,
    river: wgpu::RenderPipeline,
    targets: Option<Targets>,
    /// What the textures show now.
    drawn: Option<Uniforms>,
}

const PROVINCES: wgpu::TextureFormat = wgpu::TextureFormat::R16Uint;
const BORDERS: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const RIVERS: wgpu::TextureFormat = wgpu::TextureFormat::Rg8Unorm;

/// Group 1 of the map's shader.
pub fn targets_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let tex = |binding, sample_type| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type,
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    };
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("map up close"),
        entries: &[
            tex(0, wgpu::TextureSampleType::Uint),
            tex(1, wgpu::TextureSampleType::Float { filterable: false }),
            tex(2, wgpu::TextureSampleType::Float { filterable: false }),
        ],
    })
}

fn targets(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, size: [u32; 2]) -> Targets {
    let view = |label, format| {
        device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: size[0],
                    height: size[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default())
    };
    let provinces = view("map provinces up close", PROVINCES);
    let borders = view("map borders up close", BORDERS);
    let rivers = view("map rivers up close", RIVERS);
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("map up close"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&provinces),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&borders),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(&rivers),
            },
        ],
    });
    Targets {
        size,
        provinces,
        borders,
        rivers,
        bind_group,
    }
}

/// A one-pixel stand-in for the textures, while the map is far.
pub fn empty_targets(device: &wgpu::Device, layout: &wgpu::BindGroupLayout) -> wgpu::BindGroup {
    targets(device, layout, [1, 1]).bind_group
}

impl VectorGpu {
    pub fn new(device: &wgpu::Device, buffers: Buffers, owners: &wgpu::TextureView) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("map up close"),
            source: wgpu::ShaderSource::Wgsl(include_str!("vector.wgsl").into()),
        });
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("map up close"),
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("map up close, drawing"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Uint,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("map up close, drawing"),
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniforms.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(owners),
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("map up close"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = |label, vs, fs, buffers: &[_], format, blend| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(vs),
                    buffers,
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fs),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let fill = pipeline(
            "map provinces up close",
            "vs_fill",
            "fs_fill",
            &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Corner>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0 => Uint32x2],
            })],
            PROVINCES,
            None,
        );
        // Where two stretches meet the stronger one stays: added up, every corner would be darker.
        let strongest = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Max,
        };
        let stride = std::mem::size_of::<LinePoint>() as u64;
        let blend = Some(wgpu::BlendState {
            color: strongest,
            alpha: strongest,
        });
        let stretch = [
            Some(wgpu::VertexBufferLayout {
                array_stride: stride,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &wgpu::vertex_attr_array![0 => Uint32x3],
            }),
            Some(wgpu::VertexBufferLayout {
                array_stride: stride,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &wgpu::vertex_attr_array![1 => Uint32x3],
            }),
        ];
        let line = pipeline(
            "map borders up close",
            "vs_line",
            "fs_line",
            &stretch,
            BORDERS,
            blend,
        );
        let river = pipeline(
            "map rivers up close",
            "vs_river",
            "fs_river",
            &stretch,
            RIVERS,
            blend,
        );
        Self {
            buffers,
            uniforms,
            bind_group,
            fill,
            line,
            river,
            targets: None,
            drawn: None,
        }
    }

    /// Draws the textures for this view, unless they already show it.
    #[allow(clippy::too_many_arguments)]
    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        layout: &wgpu::BindGroupLayout,
        map: &super::gpu::Uniforms,
        sight: eframe::egui::Rect,
        size: [u32; 2],
    ) {
        if self.targets.as_ref().is_none_or(|t| t.size != size) {
            self.targets = Some(targets(device, layout, size));
            self.drawn = None;
        }
        let u = Uniforms {
            origin: map.view_origin,
            zoom: size[0] as f32 / map.view_size[0],
            selected: map.selected,
            size: [size[0] as f32, size[1] as f32],
            rivers: u32::from(map.ground > 0.0),
            tilt: map.tilt,
        };
        let Some(t) = &self.targets else { return };
        if self.drawn == Some(u) {
            return;
        }
        self.drawn = Some(u);
        queue.write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&u));
        // The widest line reaches a few pixels past its border, the farms by a river further.
        let reach = 4.0 / u.zoom + super::banks::WIDEST + 0.5;
        let (from, to): ([f32; 2], [f32; 2]) = (sight.min.into(), sight.max.into());
        let seen =
            |c: &&Chunk| (0..2).all(|k| c.max[k] + reach >= from[k] && c.min[k] - reach <= to[k]);
        let mut pass = |label, view| {
            encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some(label),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                })
                .forget_lifetime()
        };
        let b = &self.buffers;
        {
            let mut p = pass("map provinces up close", &t.provinces);
            p.set_pipeline(&self.fill);
            p.set_bind_group(0, &self.bind_group, &[]);
            p.set_vertex_buffer(0, b.corners.slice(..));
            p.set_index_buffer(b.triangles.slice(..), wgpu::IndexFormat::Uint32);
            for c in b.fill_chunks.iter().filter(seen) {
                p.draw_indexed(c.start..c.end, 0, 0..1);
            }
        }
        let mut stretches = |label, view, pipeline, points: &wgpu::Buffer, chunks: &[Chunk]| {
            let mut p = pass(label, view);
            p.set_pipeline(pipeline);
            p.set_bind_group(0, &self.bind_group, &[]);
            p.set_vertex_buffer(0, points.slice(..));
            p.set_vertex_buffer(1, points.slice(std::mem::size_of::<LinePoint>() as u64..));
            for c in chunks.iter().filter(seen) {
                // The last point of a chunk ends an arc: no stretch begins there.
                p.draw(0..6, c.start..c.end - 1);
            }
        };
        let (line, river) = (&self.line, &self.river);
        stretches(
            "map borders up close",
            &t.borders,
            line,
            &b.line,
            &b.line_chunks,
        );
        if let Some(points) = b.rivers.as_ref().filter(|_| u.rivers == 1) {
            stretches(
                "map rivers up close",
                &t.rivers,
                river,
                points,
                &b.river_chunks,
            );
        }
    }

    pub fn bind_group(&self) -> Option<&wgpu::BindGroup> {
        self.targets.as_ref().map(|t| &t.bind_group)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arcs() -> Arcs {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/map/provinces.arcs");
        Arcs::from_bytes(&std::fs::read(path).unwrap()).unwrap()
    }

    fn unpack(c: Corner) -> (i64, i64, u32) {
        (
            i64::from(c[0] & 0xF_FFFF),
            i64::from(c[0] >> 20 | (c[1] & 0x7F) << 12),
            c[1] >> 7,
        )
    }

    #[test]
    fn a_rounded_course_keeps_its_ends() {
        let mut arcs = Arcs {
            width: 64,
            height: 64,
            scale: SCALE,
            provinces: 1,
            arcs: vec![bf_map::Arc {
                left: 1,
                right: 1,
                points: vec![(0, 0), (400, 0), (400, 400)],
            }],
        };
        Mesh::round_courses(&mut arcs);
        assert_eq!(
            arcs.arcs[0].points,
            [
                (0, 0),
                (100, 0),
                (300, 0),
                (400, 100),
                (400, 300),
                (400, 400)
            ]
        );
    }

    /// The triangles cover each province exactly: their areas add up to its outline's.
    #[test]
    fn triangles_cover_every_province() {
        let arcs = arcs();
        let (_, mesh) = build(&arcs).unwrap();
        let mut covered = vec![0i64; usize::from(arcs.provinces) + 1];
        for t in mesh.triangles.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| unpack(mesh.corners[i as usize]));
            assert_eq!((a.2, a.2), (b.2, c.2));
            covered[a.2 as usize] += ((b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1)).abs();
        }
        let rings = arcs.rings().unwrap();
        let mut wrong = Vec::new();
        for (id, of) in rings.iter().enumerate() {
            let area: f64 = of.iter().map(|r| ring_area(&arcs.ring_points(r))).sum();
            let off = (covered[id] as f64 / 2.0 - area).abs();
            if off > area.abs() * 1e-3 + 1.0 {
                wrong.push(format!("{id}: {} for {area}", covered[id] as f64 / 2.0));
            }
        }
        assert!(
            wrong.is_empty(),
            "{} provinces: {}",
            wrong.len(),
            wrong.join("; ")
        );
    }

    /// Every piece is in a chunk, and the chunks run over the buffers without a gap.
    #[test]
    fn chunks_hold_everything() {
        let (_, mesh) = build(&arcs()).unwrap();
        for (chunks, len) in [
            (&mesh.fill_chunks, mesh.triangles.len()),
            (&mesh.line_chunks, mesh.line.len()),
        ] {
            let mut at = 0;
            for c in chunks {
                assert_eq!(c.start, at);
                assert!(c.end > c.start);
                at = c.end;
            }
            assert_eq!(at as usize, len);
        }
        for c in &mesh.line_chunks {
            assert_eq!(mesh.line[c.end as usize - 1][2], 0);
        }
    }

    /// `cargo test -p bf-client --release --lib vector_cost -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement, not a check"]
    fn vector_cost() {
        let t = std::time::Instant::now();
        let arcs = arcs();
        println!("read: {:?}", t.elapsed());
        for _ in 0..3 {
            let t = std::time::Instant::now();
            let mesh = Mesh::build(&arcs).unwrap();
            println!(
                "mesh: {:?}, {} corners, {} triangles, {} line points, {} bytes, {} + {} chunks",
                t.elapsed(),
                mesh.corners.len(),
                mesh.triangles.len() / 3,
                mesh.line.len(),
                mesh.bytes(),
                mesh.fill_chunks.len(),
                mesh.line_chunks.len(),
            );
        }
        let t = std::time::Instant::now();
        let l = Locator::new(&arcs);
        println!("locator: {:?}, {} bytes", t.elapsed(), l.bytes());
    }
}
