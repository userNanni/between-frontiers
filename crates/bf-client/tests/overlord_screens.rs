//! What a campaign of the United Kingdom reads of its empire: each subject by its own bond after
//! the borders move, the GDP the shares are taken over, the people the figures count, and no
//! accounts of the year before the campaign.

mod common;
use common::layout::*;
#[path = "common/shots.rs"]
mod shots;

use bf_client::screens::Screen;
use bf_sim::borders::op::OwnersView;
use bf_sim::scenario::{Status, SubjectKind};
use laplace_schelling::calendar::Date;

type H = egui_kittest::Harness<'static, bf_client::App>;

fn says(h: &H, part: &str) -> bool {
    nodes(h).iter().any(|n| n.label.contains(part))
}

fn kind_of(h: &H, tag: &str) -> Option<SubjectKind> {
    let world = h.state().shared.world.as_ref()?;
    let c = world.countries.iter().find(|c| c.tag() == tag)?;
    match &c.def.status {
        Status::Subject { kind, .. } => Some(kind.clone()),
        Status::Sovereign => None,
    }
}

#[test]
fn the_empire_reads_by_its_bonds_and_its_whole_gdp() {
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let s = shots::session("GBR", Date::new(1925, 3, 2), data.switches);
    let rules = data.rules();
    let mut owners = OwnersView::read(s.world(), rules.borders.as_deref().expect("borders"));
    // As after any border operation, wherever it was.
    owners.changes += 1;
    for (locale, whole, base, partner, none) in [
        (
            "pt-BR",
            "País inteiro, com as colônias",
            "com as colônias: US$",
            " · Domínio",
            "Ainda sem um ano cheio de contas externas",
        ),
        (
            "en",
            "Whole country, colonies included",
            "colonies included: ",
            " · Dominion",
            "external accounts",
        ),
    ] {
        let user = std::env::temp_dir().join(format!("bf-empire-{locale}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&user);
        let save = shots::write_campaign(&user, &s, "Império", "GBR");
        let mut h: H = app(user.clone(), locale, egui::vec2(1280.0, 720.0));
        shots::open(&mut h, save);
        let ready = until(&mut h, |h| {
            matches!(&h.state().screen, Screen::Game(g) if g.snapshot().government.is_some())
                && h.state().shared.world.is_some()
        });
        assert!(ready, "{locale}: no campaign");
        let world = h.state_mut().shared.world.as_mut().expect("world");
        assert!(world.apply_owners(&owners), "{locale}: nothing applied");
        for (tag, kind) in [
            ("CAN", SubjectKind::Dominion),
            ("IRQ", SubjectKind::Mandate),
            ("KUW", SubjectKind::Protectorate),
        ] {
            assert_eq!(kind_of(&h, tag), Some(kind), "{locale}: {tag}");
        }
        assert_eq!(kind_of(&h, "FRA"), None, "{locale}: France is sovereign");

        h.key_press(egui::Key::Y);
        assert!(until(&mut h, |h| says(h, whole)), "{locale}: no {whole:?}");
        h.key_press(egui::Key::Y);
        h.run_steps(6);
        let mut failures = Vec::new();
        for (key, shift, texts) in [
            (egui::Key::B, false, vec![base]),
            (egui::Key::M, false, vec![base, none]),
            (egui::Key::T, true, vec![partner]),
        ] {
            let mods = egui::Modifiers {
                shift,
                ..Default::default()
            };
            h.key_press_modifiers(mods, key);
            h.run_steps(8);
            for t in texts {
                if !says(&h, t) {
                    failures.push(format!("{locale}, {key:?}: no {t:?}"));
                }
            }
            let case = format!("{locale} {key:?}");
            failures.extend(check(&h, &case));
            failures.extend(no_overlapping_text(&h, &case));
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
        drop(h);
        let _ = std::fs::remove_dir_all(&user);
    }
}
