//! The monuments' decision in the Agendas (switch `monuments`) fits every walk size in both
//! languages and is worked by its key tips: Brazil orders the statue of Rio in two steps, sees it
//! in works, and the map goes to its place. Its own binary: the rule switches on through
//! `BF_RULES`, which only a process alone may write.

use bf_client::App;
use bf_client::app::Transition;
use bf_client::monuments_view::Standing;
use bf_client::saves;
use bf_client::screens::Screen;
use bf_sim::game::GameCommand;
use egui_kittest::Harness;
use laplace_schelling::calendar::Date;

mod common;
use common::layout::*;

const RULES: &str = "monuments";
const WALK_SIZES: [(f32, f32); 4] = [
    (960.0, 540.0),
    (1280.0, 720.0),
    (1600.0, 900.0),
    (1920.0, 1080.0),
];
const STATUE: &str = "cristo_redentor";

fn steps(h: &mut Harness<'_, App>) {
    for _ in 0..12 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.run_steps(1);
    }
    settle(h);
}

/// Types the key tip of `id` (the leader first); false when no tip for it is on the screen.
fn act(h: &mut Harness<'_, App>, id: &str) -> bool {
    if !h.state().shared.keys.hint_mode() {
        h.key_press(egui::Key::AltLeft);
        h.run_steps(3);
    }
    let Some(code) = h.state().shared.keys.code_of(id).map(str::to_owned) else {
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
        return false;
    };
    for c in code.chars() {
        h.key_press(egui::Key::from_name(&c.to_string()).expect("a key for the code"));
        h.run_steps(4);
    }
    steps(h);
    if h.state().shared.keys.hint_mode() {
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
    }
    true
}

fn standing(h: &Harness<'_, App>) -> Option<Standing> {
    let Screen::Game(g) = &h.state().screen else {
        return None;
    };
    let view = g.snapshot().monuments?;
    let row = view.rows.iter().find(|r| r.key == STATUE)?;
    Some(row.standing)
}

#[test]
fn the_order_fits_and_answers_its_keys() {
    // SAFETY: the only test of this binary; nothing else reads the environment meanwhile.
    unsafe { std::env::set_var("BF_RULES", RULES) };
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let start = Date::new(1925, 1, 1);
    let mut s = bf_sim::game::Session::new(data.new_world(), 1925, start, 2, Some(data.rules()));
    s.submit(GameCommand::ChoosePlayer { tag: "BRA".into() });
    s.sim.run_until(Date::new(1925, 1, 5));
    let mut failures = Vec::new();
    for locale in ["pt-BR", "en"] {
        let user = std::env::temp_dir().join(format!("bf-mon-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let mut save = saves::create(&user.join("saves"), "Monumentos", 7, start).unwrap();
        save.meta.player = Some("BRA".into());
        save.meta.date = s.clock().date;
        let world = s.save("test", "monuments").unwrap();
        std::fs::write(save.dir.join(saves::WORLD_FILE), world).unwrap();
        saves::write(&save).unwrap();
        let mut h = app(user.clone(), locale, egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        let ctx = h.ctx.clone();
        h.state_mut().apply(Transition::Game(save), &ctx);
        assert!(
            until(&mut h, |h| standing(h).is_some()),
            "{locale}: no view"
        );
        steps(&mut h);
        h.key_press(egui::Key::J);
        steps(&mut h);
        let mut walk = |h: &mut Harness<'_, App>, what: &str| {
            for (w, hh) in WALK_SIZES {
                h.set_size(egui::vec2(w, hh));
                steps(h);
                let case = format!("{locale} {w}×{hh} {what}");
                failures.extend(check(h, &case));
                failures.extend(no_overlapping_text(h, &case));
            }
            h.set_size(egui::vec2(1600.0, 900.0));
            steps(h);
        };
        assert!(
            act(&mut h, "journal.decision.monuments"),
            "{locale}: the button"
        );
        assert_eq!(standing(&h), Some(Standing::Open));
        walk(&mut h, "the list");
        assert!(
            act(&mut h, &format!("monuments.build.{STATUE}")),
            "{locale}: build"
        );
        assert_eq!(
            standing(&h),
            Some(Standing::Open),
            "the first step only asks"
        );
        walk(&mut h, "the confirmation");
        assert!(act(&mut h, "monuments.yes"), "{locale}: yes");
        let works = |h: &Harness<'_, App>| matches!(standing(h), Some(Standing::Works(_)));
        assert!(
            until(&mut h, works),
            "{locale}: not in works: {:?}",
            standing(&h)
        );
        steps(&mut h);
        walk(&mut h, "in works");
        let g = h.state();
        let named = bf_client::screens::monuments::work_name(
            &g.shared.i18n,
            g.shared.world.as_ref(),
            "monument",
            g.shared
                .world
                .as_ref()
                .and_then(|w| {
                    let at = w.states.iter().position(|s| s.def.key == "BRA-RJ")?;
                    u16::try_from(at + 1).ok()
                })
                .expect("the state"),
        );
        let statue = if locale == "en" {
            "Christ the Redeemer"
        } else {
            "Cristo Redentor"
        };
        assert_eq!(named, statue, "the works lists call it by its name");
        assert!(
            act(&mut h, &format!("monuments.map.{STATUE}")),
            "{locale}: the map"
        );
        let app = h.state();
        let camera = app.shared.map_view.as_ref().and_then(|v| v.camera);
        let world = app.shared.world.as_ref().expect("the world");
        let (x, y) = bf_client::world::project(&world.map.meta, -43.21, -22.95).unwrap();
        let off = camera.expect("a camera").center.distance(egui::pos2(x, y));
        assert!(off < 1.0, "{locale}: the map is {off} texels away");
        let _ = std::fs::remove_dir_all(&user);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
