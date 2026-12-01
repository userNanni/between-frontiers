//! A secret rearmament to show the screens with (`tests/arms_secret_layout.rs`,
//! `tests/shots_arms.rs`): Germany, played under Versailles, with five fighters above the ban
//! passed in secret (`ConcealArmsBreach`), run to April 1925, when the other parties already
//! suspect (as `bf-sim`'s `tests/arms_by_type.rs` measures with tanks). The data must be loaded
//! with `arms_by_type,arms_secret`.
#![allow(dead_code)]

use bf_sim::game::{GameCommand, Session};
use bf_sim::treaty::ArmsCategory;
use laplace_schelling::Fixed;
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str = "arms_by_type,arms_secret";

pub fn hidden(d: &bf_sim::data::GameData) -> Session {
    let mut w = d.new_world();
    let mil = d.rules().war.expect("war rules").0;
    let gi = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "GER")
        .expect("Germany");
    let mut f = w.war.countries[gi].formations[0].clone();
    f.unit = mil.unit("fighter").expect("fighter");
    f.elements = Fixed::from_int(5);
    w.war.countries[gi].formations.push(f);
    let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
    s.submit(GameCommand::ChoosePlayer { tag: "GER".into() });
    s.submit(GameCommand::ConcealArmsBreach {
        tag: "GER".into(),
        category: ArmsCategory::Aircraft,
    });
    s.sim.run_until(Date::new(1925, 4, 2));
    s
}
