//! IU3 (`tests/rival_mobilized_layout.rs`, `tests/shots_rival_mobilized.rs`): Yugoslavia, played,
//! under a demand of Italy that waits, Italy standing mobilized and Yugoslavia not, on the first
//! of January 1925. The data must be loaded with [`RULES`].
#![allow(dead_code)]

use bf_sim::game::{GameCommand, Session};
use bf_sim::treaty::Proposal;
use bf_sim::war::{Crisis, Stage};
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES`.
pub const RULES: &str = "war,crisis,forces";

pub fn rival(d: &bf_sim::data::GameData) -> Session {
    let mut w = d.new_world();
    let index = |w: &bf_sim::game::GameWorld, t: &str| {
        w.countries.iter().position(|(_, c)| c.tag == t).unwrap()
    };
    let (ita, yug) = (index(&w, "ITA"), index(&w, "YUG"));
    w.war.conflicts.crises.push(Crisis {
        id: 1,
        by: ita as u16,
        target: yug as u16,
        demand: Proposal {
            side_a: vec!["ITA".into()],
            side_b: vec!["YUG".into()],
            clauses: Vec::new(),
            term_years: None,
            notice_years: 0,
        },
        weeks_left: 4,
        stage: Stage::Waiting,
        casus_belli: false,
    });
    w.war.countries[ita].mobilized = true;
    let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
    s.submit(GameCommand::ChoosePlayer { tag: "YUG".into() });
    s
}
