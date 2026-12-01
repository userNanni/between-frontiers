//! Colonies by community to show the grant of the citizen's status with (CM3,
//! `tests/status_layout.rs`, `tests/shots_status.rs`): Britain, played, run past January 2nd
//! 1926, when the support by community has its first lines (the community rows of the
//! demography are written on the 15th of every month, so January 2nd 1925 finds none). The data must be loaded with
//! `independence,community_support`.
#![allow(dead_code)]

use bf_sim::game::{GameCommand, Session};
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str = "independence,community_support";

pub fn colonies(d: &bf_sim::data::GameData) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "GBR".into() });
    s.sim.run_until(Date::new(1926, 1, 3));
    s
}

/// The unit of Britain's the screen shows first (the strongest movement), and its most numerous
/// community still without the status: (unit, community).
pub fn first_grantable(s: &Session) -> (String, u16) {
    let w = s.world();
    let gbr = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "GBR")
        .expect("Britain") as u16;
    // In the screen's order: the strongest movement first.
    let mut units: Vec<&bf_sim::borders::independence::Unit> = w
        .independence
        .units
        .iter()
        .filter(|u| {
            u.owner == gbr
                && w.community_support
                    .units
                    .get(&u.key)
                    .is_some_and(|v| !v.is_empty())
        })
        .collect();
    units.sort_by(|a, b| {
        b.movement
            .support
            .cmp(&a.movement.support)
            .then(b.mobilized.cmp(&a.mobilized))
            .then(a.key.cmp(&b.key))
    });
    units
        .into_iter()
        .take(1)
        .find_map(|u| {
            let people = bf_sim::borders::independence::community_support(w, &u.key);
            w.community_support
                .units
                .get(&u.key)?
                .iter()
                .filter(|l| !l.citizen && l.id != bf_sim::demography::communities::OTHERS)
                .max_by_key(|l| people.iter().find(|p| p.0 == l.id).map_or(0, |p| p.1))
                .map(|l| (u.key.clone(), l.id))
        })
        .expect("a community of Britain's colonies without the status")
}

/// As [`colonies`], with the status granted to [`first_grantable`] and not yet acted on.
pub fn granted(d: &bf_sim::data::GameData) -> (Session, String) {
    let mut s = colonies(d);
    let (unit, community) = first_grantable(&s);
    s.submit(GameCommand::GrantStatus {
        unit: unit.clone(),
        community,
    });
    s.sim.run_until(Date::new(1926, 1, 5));
    assert!(
        s.world()
            .community_support
            .grants
            .iter()
            .any(|(u, c)| *u == unit && *c == community),
        "the grant waits for January 2nd"
    );
    (s, unit)
}
