//! Prints of the HUD and of each window of the campaign, all on paper: Italy in July 1926, in
//! Portuguese at 1280 × 720 and 1920 × 1080 and in English at 1280 × 720.
//! `cargo test -p bf-client --release --test shots_paper -- --ignored`; images in
//! `target/screenshots/paper/`.

#[path = "common/rules_env.rs"]
mod rules_env;
#[path = "common/shots.rs"]
mod shots;

use egui::Key;
use laplace_schelling::calendar::Date;
use shots::*;

const TAG: &str = "ITA";

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn hud_and_windows() {
    let env = rules_env::rules_env();
    let rules = bf_sim::data::GameData::profile(&root().join("data"), "rd1").expect("rd1");
    env.set(&rules);
    let switches = bf_sim::data::GameData::switches_in(&root().join("data")).expect("switches");
    let s = session(TAG, Date::new(1926, 7, 1), switches);
    let user = std::env::temp_dir().join(format!("bf-shots-paper-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let settle = |h: &mut egui_kittest::Harness<'_, bf_client::App>| {
        // The pointer off everything, or a tip covers the page.
        h.event(egui::Event::PointerGone);
        for _ in 0..20 {
            std::thread::sleep(std::time::Duration::from_millis(25));
            h.run_steps(1);
        }
    };
    for (locale, size, name) in [
        ("pt-BR", egui::vec2(1280.0, 720.0), "pt-1280"),
        ("pt-BR", egui::vec2(1920.0, 1080.0), "pt-1920"),
        ("en", egui::vec2(1280.0, 720.0), "en-1280"),
    ] {
        let home = user.join(name);
        let save = write_campaign(&home, &s, "Papel", TAG);
        let mut h = harness(home, locale, size);
        settle(&mut h);
        shot(&mut h, "paper", &format!("470-menu-{name}"));
        open(&mut h, save);
        settle(&mut h);
        shot(&mut h, "paper", &format!("471-hud-{name}"));
        // The tip of the first figure of the HUD.
        h.hover_at(egui::pos2(170.0, 36.0));
        for _ in 0..40 {
            std::thread::sleep(std::time::Duration::from_millis(25));
            h.run_steps(1);
        }
        shot(&mut h, "paper", &format!("482-tip-{name}"));
        settle(&mut h);
        for (n, key, window) in [
            (472, Key::G, "government"),
            (473, Key::N, "economy"),
            (474, Key::J, "journal"),
            (475, Key::Y, "population"),
            (476, Key::R, "research"),
            (477, Key::C, "country"),
            (478, Key::K, "war"),
            (479, Key::I, "influence"),
            (480, Key::F8, "hud-edit"),
            (481, Key::F1, "keys"),
        ] {
            h.key_press(key);
            h.run_steps(4);
            settle(&mut h);
            shot(&mut h, "paper", &format!("{n}-{window}-{name}"));
            // The other two tables of the economy, by the place of their tabs at this size.
            if n == 473 && name == "pt-1280" {
                for (tab, x) in [("states", 510.0), ("goods", 588.0)] {
                    let at = egui::pos2(x, 185.0);
                    h.hover_at(at);
                    h.drag_at(at);
                    h.drop_at(at);
                    h.run_steps(4);
                    settle(&mut h);
                    shot(&mut h, "paper", &format!("{n}-{tab}-{name}"));
                }
            }
            h.key_press(Key::Escape);
            h.run_steps(4);
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// Draws each frame many times over as the game does, with the filter of the GPU, and keeps the time
/// of one. The renderer of the prints filters by hand in the shader and reads the image back, which
/// the game never does.
struct Clock {
    gpu: egui_wgpu::RenderState,
    ms: std::rc::Rc<std::cell::Cell<f64>>,
}

impl egui_kittest::TestRenderer for Clock {
    fn handle_delta(&mut self, delta: &mut egui::TexturesDelta) {
        let mut r = self.gpu.renderer.write();
        for (id, images) in delta.set.drain() {
            for image in images {
                r.update_texture(&self.gpu.device, &self.gpu.queue, id, &image);
            }
        }
    }

    fn render(
        &mut self,
        ctx: &egui::Context,
        output: &egui::FullOutput,
    ) -> Result<image::RgbaImage, String> {
        const TIMES: u32 = 50;
        let (device, queue) = (&self.gpu.device, &self.gpu.queue);
        let mut r = self.gpu.renderer.write();
        let size = ctx.content_rect().size();
        let screen = egui_wgpu::ScreenDescriptor {
            pixels_per_point: 1.0,
            size_in_pixels: [size.x as u32, size.y as u32],
        };
        let view = device
            .create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width: screen.size_in_pixels[0],
                    height: screen.size_in_pixels[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.gpu.target_format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default());
        let shapes = ctx.tessellate(output.shapes.clone(), 1.0);
        let mut encoder = device.create_command_encoder(&Default::default());
        let buffers = r.update_buffers(device, queue, &mut encoder, &shapes, &screen);
        for _ in 0..TIMES {
            let mut pass = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                        depth_slice: None,
                    })],
                    ..Default::default()
                })
                .forget_lifetime();
            r.render(&mut pass, &shapes, &screen);
        }
        let commands = encoder.finish();
        let t = std::time::Instant::now();
        queue.submit(buffers.into_iter().chain([commands]));
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|e| e.to_string())?;
        self.ms
            .set(t.elapsed().as_secs_f64() * 1e3 / f64::from(TIMES));
        Ok(image::RgbaImage::new(1, 1))
    }
}

/// What the grain costs in a frame of 1920 × 1080 on the GPU: the HUD's two panels and a large
/// window drawn with it and without it, in turns.
/// `cargo test -p bf-client --release --test shots_paper grain_cost -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement, not a check"]
fn grain_cost() {
    use bf_ui_kit::texture::{Grain, paint_grain};
    use egui::{Rect, pos2, vec2};
    let panel = |x, y, w, h, grain| (Rect::from_min_size(pos2(x, y), vec2(w, h)), grain);
    let panels = [
        panel(12.0, 12.0, 790.0, 122.0, Grain::Card),
        panel(1330.0, 12.0, 580.0, 56.0, Grain::Paper),
        panel(12.0, 150.0, 1200.0, 860.0, Grain::Card),
        panel(24.0, 190.0, 1176.0, 808.0, Grain::Paper),
    ];
    let mut setup = egui_kittest::wgpu::default_wgpu_setup();
    if let egui_wgpu::WgpuSetup::CreateNew(new) = &mut setup {
        new.native_adapter_selector = Some(std::sync::Arc::new(|adapters, _| {
            let gpu = |a: &&wgpu::Adapter| a.get_info().device_type != wgpu::DeviceType::Cpu;
            let a = adapters.iter().find(gpu).ok_or("no GPU")?;
            println!("GPU: {}", a.get_info().name);
            Ok(a.clone())
        }));
    }
    let ms = std::rc::Rc::new(std::cell::Cell::new(0.0));
    let clock = Clock {
        gpu: egui_kittest::wgpu::create_render_state(setup, Default::default()),
        ms: ms.clone(),
    };
    let mut h = egui_kittest::Harness::builder()
        .with_size(vec2(1920.0, 1080.0))
        .renderer(clock)
        .build_ui_state(
            move |ui, on: &mut bool| {
                for (rect, grain) in panels {
                    ui.painter()
                        .rect_filled(rect, 0, bf_ui_kit::tokens::color::SURFACE);
                    if *on {
                        paint_grain(ui, rect, 0, grain);
                    }
                }
            },
            true,
        );
    // The textures go up once, before the clock.
    h.render().expect("render");
    let mut times = [Vec::new(), Vec::new()];
    for k in 0..200 {
        let on = k % 2 == 0;
        *h.state_mut() = on;
        h.run_steps(1);
        h.render().expect("render");
        times[usize::from(on)].push(ms.get());
    }
    for t in &mut times {
        t.sort_by(f64::total_cmp);
    }
    let [off, on] = times.map(|t| t[t.len() / 2]);
    println!(
        "grain at 1920: median {off:.3} ms without, {on:.3} ms with, {:+.3} ms",
        on - off
    );
}
