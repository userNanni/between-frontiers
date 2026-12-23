//! Prints of the drawing over the map, and what many drawings cost in a frame.
//! `cargo test -p bf-client --release --test shots_pen -- --ignored --nocapture`; images in
//! `target/screenshots/pen/`.

mod common;
#[path = "common/pen_case.rs"]
mod pen_case;
#[path = "common/shots.rs"]
mod shots;

use bf_client::pen::Tool;
use egui::{Key, Pos2, Vec2, pos2};
use pen_case::*;
use shots::{harness, shot};

const THEME: &str = "pen";

/// A hand's circle around `c`.
fn ring(c: Pos2, r: Vec2) -> Vec<Pos2> {
    (0..=40)
        .map(|i| {
            let a = i as f32 / 40.0 * 6.5 - 1.2;
            let shake = 1.0 + (i as f32 * 1.7).sin() * 0.02;
            c + Vec2::new(a.cos() * r.x, a.sin() * r.y) * shake
        })
        .collect()
}

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn drawings() {
    let user = std::env::temp_dir().join(format!("bf-shots-pen-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    for (locale, size, name) in [
        ("pt-BR", egui::vec2(1280.0, 720.0), "pt-1280"),
        ("en", egui::vec2(1920.0, 1080.0), "en-1920"),
    ] {
        let home = user.join(name);
        let mut h = harness(home.clone(), locale, size);
        h.run_steps(4);
        campaign(&mut h, &home);
        shot(&mut h, THEME, &format!("270-map-{name}"));
        let c = (size / 2.0).to_pos2();
        h.key_press(Key::P);
        steps(&mut h);
        drag(
            &mut h,
            &ring(c + Vec2::new(-60.0, -40.0), Vec2::new(90.0, 55.0)),
        );
        h.key_press(Key::M);
        steps(&mut h);
        let wave: Vec<Pos2> = (0..30)
            .map(|i| {
                c + Vec2::new(
                    -200.0 + i as f32 * 12.0,
                    90.0 + (i as f32 * 0.4).sin() * 14.0,
                )
            })
            .collect();
        drag(&mut h, &wave);
        h.key_press(Key::A);
        steps(&mut h);
        pen(&mut h).set_color(2);
        drag(
            &mut h,
            &[c + Vec2::new(200.0, 40.0), c + Vec2::new(60.0, -20.0)],
        );
        h.key_press(Key::T);
        steps(&mut h);
        pen(&mut h).set_color(0);
        drag(&mut h, &[c + Vec2::new(-40.0, 140.0)]);
        steps(&mut h);
        let words = if locale == "en" {
            "Attack in the spring"
        } else {
            "Atacar na primavera"
        };
        h.event(egui::Event::Text(words.into()));
        steps(&mut h);
        shot(&mut h, THEME, &format!("271-writing-{name}"));
        h.key_press(Key::Enter);
        steps(&mut h);
        shot(&mut h, THEME, &format!("272-drawn-{name}"));
        // Closer: the drawings follow the map.
        h.event(egui::Event::PointerMoved(c));
        if let Some(cam) = h
            .state_mut()
            .shared
            .map_view
            .as_mut()
            .and_then(|v| v.camera.as_mut())
        {
            cam.zoom *= 2.2;
        }
        steps(&mut h);
        shot(&mut h, THEME, &format!("273-closer-{name}"));
        h.key_press(Key::Escape);
        steps(&mut h);
        shot(&mut h, THEME, &format!("274-left-{name}"));
    }
    let _ = std::fs::remove_dir_all(&user);
}

/// Milliseconds of interface work in a frame (layout and tessellation, no GPU) with 0, 100 and
/// 1,000 strokes in sight.
#[test]
#[ignore = "a measure; run with --ignored --nocapture"]
fn frame_cost() {
    let user = std::env::temp_dir().join(format!("bf-pen-cost-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let mut h = harness(user.clone(), "en", egui::vec2(1920.0, 1080.0));
    h.run_steps(4);
    campaign(&mut h, &user);
    h.key_press(Key::Space);
    steps(&mut h);
    let mut done = 0;
    for count in [0, 100, 1000] {
        pen(&mut h).pick(Tool::Pen);
        pen(&mut h).on = true;
        steps(&mut h);
        while done < count {
            let at = pos2(
                300.0 + (done * 37 % 1300) as f32,
                200.0 + (done * 53 % 700) as f32,
            );
            let texel = {
                let cam = h.state().shared.map_view.as_ref().unwrap().camera.unwrap();
                move |p: Pos2| {
                    cam.to_texel(
                        egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(1920.0, 1080.0)),
                        p,
                    )
                }
            };
            let zoom = h
                .state()
                .shared
                .map_view
                .as_ref()
                .unwrap()
                .camera
                .unwrap()
                .zoom;
            let points: Vec<Pos2> = ring(at, Vec2::new(60.0, 40.0))
                .into_iter()
                .map(&texel)
                .collect();
            let p = pen(&mut h);
            p.pointer(
                &bf_client::map::PenPointer {
                    origin: Some(points[0]),
                    path: points[1..].to_vec(),
                    down: true,
                    ..Default::default()
                },
                zoom,
                0.0,
            );
            p.pointer(&Default::default(), zoom, 0.0);
            done += 1;
        }
        assert_eq!(pen(&mut h).items().len(), count);
        pen(&mut h).leave();
        steps(&mut h);
        let mut times: Vec<f64> = (0..200)
            .map(|_| {
                let t = std::time::Instant::now();
                h.run_steps(1);
                let shapes = h.output().shapes.clone();
                let ppp = h.ctx.pixels_per_point();
                std::hint::black_box(h.ctx.tessellate(shapes, ppp));
                t.elapsed().as_secs_f64() * 1e3
            })
            .collect();
        times.sort_by(f64::total_cmp);
        println!(
            "{count} drawings: median {:.3} ms, 95th {:.3} ms",
            times[100], times[190]
        );
    }
    let _ = std::fs::remove_dir_all(&user);
}
