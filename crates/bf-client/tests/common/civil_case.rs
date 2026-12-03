//! A civil war with territory to show (FN2; `tests/civil_war_layout.rs`,
//! `tests/shots_civil_war.rs`): Spain, played; its movement for a change of regime is put past its
//! mark by hand, as `bf-sim`'s `tests/civil_war.rs` does (its own path takes years of
//! unemployment and lost legitimacy), and the rebels (Nationalist Spain) proclaim themselves in
//! the states with the fewest soldiers per person; a week on, the war is open. The government's
//! legitimacy is set at 400 ‰, under the rule's 500 ‰, as at a proclamation. The data must be
//! loaded with [`RULES`].
#![allow(dead_code)]

use bf_sim::game::{GameCommand, Session};
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str = "forces,crisis,war,civil_war";

fn index(s: &Session, tag: &str) -> Option<u16> {
    s.world()
        .countries
        .iter()
        .position(|(_, c)| c.tag == tag)
        .map(|i| i as u16)
}

/// The session a week into the civil war. It changes the civil war's rule in `d` (the
/// legitimacy): load a copy for the case alone.
pub fn rising(d: &mut bf_sim::data::GameData) -> Session {
    // Legitimacy is measured again every month: the case puts the movement past its mark and
    // leaves legitimacy out until the war is open.
    d.war
        .as_mut()
        .and_then(|w| w.conduct.as_mut())
        .and_then(|c| c.colonial.as_mut())
        .and_then(|c| c.civil.as_mut())
        .expect("the civil war's rules")
        .legitimacy_max = 1000;
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "ESP".into() });
    s.sim.run_until(Date::new(1925, 2, 3));
    let c = d
        .rules()
        .fight
        .as_ref()
        .and_then(|f| f.colonial.clone())
        .and_then(|k| k.civil.clone())
        .expect("the civil war's setup");
    let esp = index(&s, "ESP").expect("Spain");
    s.sim.world_mut().politics.movements[usize::from(esp)][c.movement].support = 450;
    let mut open = false;
    for _ in 0..35 {
        s.sim.step();
        if s.world().war.colonial.iter().any(|k| k.owner == esp) {
            open = true;
            break;
        }
    }
    assert!(open, "the civil war opened");
    for _ in 0..7 {
        s.sim.step();
    }
    s.sim.world_mut().politics.legitimacy[usize::from(esp)] = 400;
    s
}
