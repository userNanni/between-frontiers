//! Prints of the map's lenses with their legends, and of the panels being arranged (F8): what a
//! change of colours must keep.
//! `cargo test -p bf-client --release --test shots_lenses -- --ignored`; images in
//! `target/screenshots/lenses/`.

#[path = "common/shots.rs"]
mod shots;

use laplace_schelling::calendar::Date;
use shots::*;

const THEME: &str = "lenses";

fn settle(h: &mut egui_kittest::Harness<'_, bf_client::App>) {
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(25));
        h.run_steps(1);
    }
}

/// Britain in February 1926, in Portuguese at 1600 × 900: one print for each kind of lens, with
/// the panel of lenses open; then the panels being arranged.
#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn every_lens() {
    use bf_client::map::lens::Lens;
    let user = std::env::temp_dir().join(format!("bf-shots-lenses-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    let s = session(
        "GBR",
        Date::new(1926, 2, 1),
        bf_sim::data::GameData::load(&root())
            .expect("game data")
            .switches,
    );
    let save = write_campaign(&user, &s, "Lentes", "GBR");
    let mut h = harness(user.clone(), "pt-BR", egui::vec2(1600.0, 900.0));
    open(&mut h, save);
    settle(&mut h);
    for (name, lens) in [
        ("political", Lens::Political),
        ("resource", Lens::Resource(0)),
        ("resource-3", Lens::Resource(3)),
        ("climate", Lens::Climate),
        ("farm", Lens::Farm(0)),
        ("local", Lens::Local(0)),
        ("sea", Lens::Sea),
        (
            "influence",
            Lens::Influence {
                issue: 0,
                on: false,
            },
        ),
        ("blocs", Lens::Blocs(0)),
        ("war", Lens::War),
        ("fronts", Lens::Fronts),
        ("gold", Lens::Gold),
        ("state", Lens::State(1)),
    ] {
        let app = h.state_mut();
        app.shared.hud.layout.map_modes_open = true;
        if let (Some(view), Some(world)) = (&mut app.shared.map_view, &app.shared.world) {
            bf_client::screens::lens_panel::choose(view, world, lens, 1926);
        }
        settle(&mut h);
        shot(&mut h, THEME, &format!("277-{name}"));
    }
    h.state_mut().shared.hud.layout.map_modes_open = false;
    h.key_press(egui::Key::F8);
    settle(&mut h);
    shot(&mut h, THEME, "278-arranging");
    let _ = std::fs::remove_dir_all(&user);
}
