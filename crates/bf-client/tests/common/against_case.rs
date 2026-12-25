//! What stands against the player (`tests/against_you_layout.rs`, `tests/shots_against_you.rs`):
//! China, played, in February 1925, the target of Japan's agenda (H6) and of a popular pressure
//! for war (H5). The data has no war milestone without a page source, so the case runs on a copy
//! of `data/` whose Japanese entry of 1925 (`peace_preservation`) carries one against China; the
//! names on screen are that entry's.
//! Unix only: the game root links the real assets.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

use bf_client::{App, paths::Paths, saves};
use bf_sim::game::{GameCommand, Session};
use egui_kittest::Harness;
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str = "war,crisis,relations,negotiation,ai_peace,ai_crisis,ai_join_war,\
                         casus_belli,history_agendas,history_entries,history_pressure,\
                         history_war_push";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            std::fs::copy(e.path(), dest).unwrap();
        }
    }
}

/// The case's game root, with `BF_ROOT` on it until it drops. The caller holds the rules lock.
pub struct Game(pub PathBuf);

impl Game {
    pub fn new(dir: PathBuf) -> Self {
        let _ = std::fs::remove_dir_all(&dir);
        copy_dir(&root().join("data"), &dir.join("data"));
        std::os::unix::fs::symlink(
            root().join("assets").canonicalize().unwrap(),
            dir.join("assets"),
        )
        .unwrap();
        let file = dir.join("data/history/entries.ron");
        let text = std::fs::read_to_string(&file).unwrap();
        let milestone = r#"source: "Peace Preservation Law of 22 April 1925")"#;
        assert!(text.contains(milestone), "the Japanese milestone");
        let text = text.replace(
            milestone,
            r#"source: "Peace Preservation Law of 22 April 1925", casus_belli: Some("CHN"))"#,
        );
        std::fs::write(file, text).unwrap();
        // SAFETY: the client's entries come from `BF_ROOT`; the caller holds the rules lock.
        unsafe { std::env::set_var("BF_ROOT", &dir) };
        Self(dir)
    }

    /// China on the second of February 1925.
    pub fn session(&self) -> Session {
        let data = bf_sim::data::GameData::load_with(&self.0, RULES).expect("game data");
        let start = Date::new(1925, 1, 1);
        let mut s = Session::new(data.new_world(), 1925, start, 2, Some(data.rules()));
        s.submit(GameCommand::ChoosePlayer { tag: "CHN".into() });
        while s.clock().date < Date::new(1925, 2, 2) {
            s.sim.step();
        }
        s
    }

    /// The campaign of `s` open in `h`'s user folder, ready for `Transition::Game`.
    pub fn save(&self, user: &Path, s: &Session) -> saves::Save {
        let start = Date::new(1925, 1, 1);
        let mut save = saves::create(&user.join("saves"), "China", 7, start).unwrap();
        save.meta.player = Some("CHN".into());
        save.meta.date = s.clock().date;
        let world = s.save("test", "against you").unwrap();
        std::fs::write(save.dir.join(saves::WORLD_FILE), world).unwrap();
        saves::write(&save).unwrap();
        save
    }

    /// The client on the case's root; `gpu` for prints.
    pub fn app(
        &self,
        user: &Path,
        locale: &str,
        size: egui::Vec2,
        gpu: bool,
    ) -> Harness<'static, App> {
        std::fs::create_dir_all(user).unwrap();
        std::fs::write(
            user.join("settings.ron"),
            format!("(locale: \"{locale}\", ui_scale: 100, map_labels: true, autosave: Off)"),
        )
        .unwrap();
        let paths = Paths::new(&self.0, user.to_path_buf(), user.to_path_buf());
        let b = Harness::builder().with_size(size);
        let b = if gpu { b.wgpu() } else { b };
        b.build_eframe(move |cc| App::new(cc, paths))
    }
}

impl Drop for Game {
    fn drop(&mut self) {
        // SAFETY: as above; the lock is still held.
        unsafe { std::env::remove_var("BF_ROOT") };
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Selects `tag` on the map, as a click does.
pub fn select(h: &mut Harness<'static, App>, tag: &str) {
    let i = h
        .state()
        .shared
        .world
        .as_ref()
        .and_then(|w| w.countries.iter().position(|c| c.tag() == tag));
    assert!(i.is_some(), "{tag} on the map");
    if let bf_client::screens::Screen::Game(g) = &mut h.state_mut().screen {
        g.select(i);
    }
    h.run_steps(4);
}
