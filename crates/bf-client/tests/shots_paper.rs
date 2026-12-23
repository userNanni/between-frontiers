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
            h.key_press(Key::Escape);
            h.run_steps(4);
        }
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// What the grain costs in a frame of 1920 × 1080: the HUD's two panels and a large window drawn
/// with it and without it, in turns. Both times include reading the image back, the same in each.
/// `cargo test -p bf-client --release --test shots_paper grain_cost -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement, not a check"]
fn grain_cost() {
    use bf_ui_kit::texture::{Grain, paint_grain};
    use egui::{Rect, pos2, vec2};
    use std::time::Instant;
    let panels = [
        (
            Rect::from_min_size(pos2(12.0, 12.0), vec2(790.0, 122.0)),
            Grain::Card,
        ),
        (
            Rect::from_min_size(pos2(1330.0, 12.0), vec2(580.0, 56.0)),
            Grain::Paper,
        ),
        (
            Rect::from_min_size(pos2(12.0, 150.0), vec2(1200.0, 860.0)),
            Grain::Card,
        ),
        (
            Rect::from_min_size(pos2(24.0, 190.0), vec2(1176.0, 808.0)),
            Grain::Paper,
        ),
    ];
    // The tests draw on the processor, for the same image everywhere; the game, on the GPU.
    for on_what in ["the processor", "the GPU"] {
        let mut setup = egui_kittest::wgpu::default_wgpu_setup();
        if on_what == "the GPU"
            && let egui_wgpu::WgpuSetup::CreateNew(new) = &mut setup
        {
            new.native_adapter_selector = Some(std::sync::Arc::new(|adapters, _| {
                let gpu = |a: &&wgpu::Adapter| a.get_info().device_type != wgpu::DeviceType::Cpu;
                let a = adapters.iter().find(gpu).ok_or("no GPU")?;
                println!("GPU: {}", a.get_info().name);
                Ok(a.clone())
            }));
        }
        let mut h = egui_kittest::Harness::builder()
            .with_size(vec2(1920.0, 1080.0))
            .wgpu_setup(setup)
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
            let t = Instant::now();
            h.render().expect("render");
            times[usize::from(on)].push(t.elapsed().as_secs_f64() * 1e3);
        }
        for t in &mut times {
            t.sort_by(f64::total_cmp);
        }
        let [off, on] = times.map(|t| t[t.len() / 2]);
        println!(
            "grain at 1920 on {on_what}: median {off:.3} ms without, {on:.3} ms with, {:+.3} ms",
            on - off
        );
    }
}
