//! The starting rule of a campaign (H8, `SaveMeta::historical_pressure`): created from the form
//! with each option it opens with the right switches, keeps them at a restore point, and a choice
//! nobody touched, or a campaign of before the choice, runs as without the field.

mod common;
use common::layout::*;
#[path = "common/rules_env.rs"]
mod rules_env;

use bf_client::app::Transition;
use bf_client::points::{self, Kind, Point};
use bf_client::saves::{self, Save};
use bf_client::screens::Screen;
use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, Session};
use egui_kittest::kittest::{NodeT, Queryable};
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

const START: Date = Date {
    year: 1925,
    month: 1,
    day: 1,
};
/// Past the monthly step of February, where the switches of H2 to H7 write.
const END: Date = Date {
    year: 1925,
    month: 2,
    day: 10,
};

fn user(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("bf-rule-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn start(data: &GameData) -> Session {
    let mut s = Session::new(data.new_world(), 7, START, 2, Some(data.rules()));
    s.submit(GameCommand::ChoosePlayer { tag: "GER".into() });
    s
}

fn click(h: &mut H, label: &str, role: egui::accesskit::Role) {
    h.query_all(egui_kittest::kittest::by().label_contains(label))
        .find(|n| n.accesskit_node().role() == role)
        .unwrap_or_else(|| panic!("no {label:?}"))
        .click();
    h.run_steps(4);
}

/// A campaign made in the form, with `option` clicked or the choice left alone.
fn create(h: &mut H, dir: &std::path::Path, option: Option<&str>) -> Save {
    let before: Vec<_> = saves::list(dir).into_iter().map(|s| s.dir).collect();
    let ctx = h.ctx.clone();
    h.state_mut().apply(Transition::Saves, &ctx);
    h.run_steps(4);
    if !before.is_empty() {
        click(h, "New campaign", egui::accesskit::Role::Button);
    }
    if let Some(option) = option {
        click(h, option, egui::accesskit::Role::RadioButton);
    }
    click(
        h,
        "Create and choose a country",
        egui::accesskit::Role::Button,
    );
    let mut new = saves::list(dir);
    new.retain(|s| !before.contains(&s.dir));
    assert_eq!(new.len(), 1, "one campaign more");
    new.remove(0)
}

/// Whether the campaign, open on the screen, runs with the starting rule: the historical track
/// of the Agendas, which only the switches of H2 to H7 fill.
fn runs_with_the_rule(h: &mut H, save: &Save) -> bool {
    let ctx = h.ctx.clone();
    h.state_mut().apply(Transition::Game(save.clone()), &ctx);
    h.run_steps(4);
    for _ in 0..200 {
        let Screen::Game(g) = &h.state().screen else {
            panic!("the campaign did not open");
        };
        if let Some(view) = &g.snapshot().history {
            return view.rule.on;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
        h.run_steps(1);
    }
    false
}

#[test]
fn each_option_opens_with_its_switches_and_a_point_keeps_them() {
    let env = rules_env::rules_env();
    for file in [false, true] {
        // With the AI's crises the agendas of the rule show from the first day.
        let rule = if file { ",historical_pressure" } else { "" };
        env.set(&format!("war,crisis,negotiation,ai_peace,ai_crisis{rule}"));
        let user = user(&format!("options-{file}"));
        let dir = user.join("saves");
        let mut h = app(user.clone(), "en", egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        // Left alone, the choice is the files'.
        let untouched = create(&mut h, &dir, None);
        assert_eq!(untouched.meta.historical_pressure, Some(file));
        let other = if file {
            "No historical pressure"
        } else {
            "Historical pressure"
        };
        let chosen = create(&mut h, &dir, Some(other));
        assert_eq!(chosen.meta.historical_pressure, Some(!file));

        for mut save in [untouched, chosen] {
            let rule = save.meta.historical_pressure.expect("chosen");
            save.meta.player = Some("GER".into());
            saves::write(&save).unwrap();
            assert_eq!(runs_with_the_rule(&mut h, &save), rule, "files {file}");
            // The world was made with the switches of the choice.
            let data = saves::game_data(&root(), &save.meta).expect("game data");
            assert_eq!(data.switches.historical_pressure, rule);
            assert_eq!(data.switches.casus_belli, rule);
            let bytes = std::fs::read(save.dir.join(saves::WORLD_FILE)).unwrap();
            let s = Session::load(&bytes, 2, Some(data.rules())).expect("the save reads");
            assert_eq!(s.world().casus_belli.on, rule);

            // A restore point: the campaign's rule stays.
            std::fs::create_dir_all(points::dir(&save)).unwrap();
            std::fs::write(points::save_path(&save, "p1"), &bytes).unwrap();
            points::record(
                &save,
                Point {
                    id: "p1".into(),
                    kind: Kind::Manual,
                    name: None,
                    date: START,
                    written: 1,
                    bytes: 0,
                },
            )
            .unwrap();
            let ctx = h.ctx.clone();
            h.state_mut().apply(Transition::Menu, &ctx);
            points::restore(&mut save, "p1").unwrap();
            let back = saves::list(&dir)
                .into_iter()
                .find(|s| s.dir == save.dir)
                .expect("the campaign");
            assert_eq!(back.meta.historical_pressure, Some(rule));
            assert_eq!(runs_with_the_rule(&mut h, &back), rule, "from the point");
        }
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
}

/// A new campaign whose choice nobody touched has the hash of one without the field.
#[test]
fn an_untouched_choice_keeps_the_hash() {
    let env = rules_env::rules_env();
    for file in [false, true] {
        env.set(if file { "historical_pressure" } else { "" });
        let user = user(&format!("untouched-{file}"));
        let mut h = app(user.clone(), "en", egui::vec2(1600.0, 900.0));
        h.run_steps(4);
        let untouched = create(&mut h, &user.join("saves"), None);
        drop(h);
        let mut without = untouched.meta.clone();
        without.historical_pressure = None;
        let hash = |meta: &saves::SaveMeta| {
            let mut s = start(&saves::game_data(&root(), meta).expect("game data"));
            s.sim.run_until(END);
            s.state_hash()
        };
        let plain = hash(&without);
        assert_eq!(hash(&untouched.meta), plain, "files {file}");
        // The other choice does show in the hash by then.
        let mut other = without;
        other.historical_pressure = Some(!file);
        assert_ne!(hash(&other), plain, "files {file}");
        let _ = std::fs::remove_dir_all(&user);
    }
}

/// A campaign of before the field opens and runs with the game's files, as today.
#[test]
fn an_old_campaign_keeps_the_hash() {
    let env = rules_env::rules_env();
    for file in [false, true] {
        env.set(if file { "historical_pressure" } else { "" });
        let user = user(&format!("old-{file}"));
        let dir = user.join("saves");
        let save = saves::create(&dir, "Antiga", 7, START).unwrap();
        let today = GameData::load(&root()).expect("game data");
        let mut s = start(&today);
        s.sim.run_until(Date::new(1925, 1, 15));
        let bytes = s.save("test", "old").unwrap();
        std::fs::write(save.dir.join(saves::WORLD_FILE), &bytes).unwrap();
        // `campaign.ron` as it was written before the choice.
        let path = save.dir.join("campaign.ron");
        let text = std::fs::read_to_string(&path).unwrap();
        let old: Vec<&str> = text
            .lines()
            .filter(|l| !l.contains("historical_pressure"))
            .collect();
        assert_eq!(old.len() + 1, text.lines().count());
        std::fs::write(&path, old.join("\n")).unwrap();

        let read = saves::list(&dir).remove(0);
        assert_eq!(read.meta.historical_pressure, None);
        let data = saves::game_data(&root(), &read.meta).expect("game data");
        assert_eq!(data.switches, today.switches);
        let bytes = std::fs::read(read.dir.join(saves::WORLD_FILE)).unwrap();
        let mut opened = Session::load(&bytes, 2, Some(data.rules())).expect("the save reads");
        opened.sim.run_until(END);
        s.sim.run_until(END);
        assert_eq!(opened.state_hash(), s.state_hash(), "files {file}");
        let _ = std::fs::remove_dir_all(&user);
    }
}
