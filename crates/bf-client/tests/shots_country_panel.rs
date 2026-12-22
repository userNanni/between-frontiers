//! Prints of the country panel of the United States on the smallest logical screen, 960 × 540:
//! the longest headline numbers beside each other (print 265).
//! `cargo test -p bf-client --release --test shots_country_panel -- --ignored`; images in
//! `target/screenshots/country-panel/`.

#[path = "common/shots.rs"]
mod shots;

use bf_client::saves;
use laplace_schelling::calendar::Date;
use shots::*;

#[test]
#[ignore = "needs a GPU (or software Vulkan) and the generated map; run with --ignored"]
fn country_panel_on_the_smallest_screen() {
    let user = std::env::temp_dir().join(format!("bf-shots-panel-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&user);
    for (locale, name) in [("pt-BR", "pt"), ("en", "en")] {
        let home = user.join(name);
        let mut save =
            saves::create(&home.join("saves"), "Painel", 1925, Date::new(1925, 1, 1)).unwrap();
        save.meta.player = Some("USA".into());
        saves::write(&save).unwrap();
        let mut h = harness(home, locale, egui::vec2(960.0, 540.0));
        open(&mut h, save);
        h.key_press(egui::Key::C);
        h.run_steps(8);
        shot(
            &mut h,
            "country-panel",
            &format!("265-country-panel-{name}"),
        );
    }
    let _ = std::fs::remove_dir_all(&user);
}
