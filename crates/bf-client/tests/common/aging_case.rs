//! The cases of the forces' ages (FN4) and the warhead cap (FN5) (`tests/aging_warheads.rs`,
//! `tests/aging_warheads_layout.rs`, `tests/shots_aging_warheads.rs`). The data must be loaded
//! with [`RULES`].
#![allow(dead_code)]

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use laplace_schelling::Fixed;
use laplace_schelling::calendar::Date;

/// The rules the cases need, for `BF_RULES`.
pub const RULES: &str = "forces,crisis,war,force_aging,warhead_cap";

fn session(d: &GameData, tag: &str, until: Date) -> Session {
    session_in(d, d.new_world(), tag, until)
}

fn session_in(d: &GameData, w: GameWorld, tag: &str, until: Date) -> Session {
    let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
    s.submit(GameCommand::ChoosePlayer { tag: tag.into() });
    while s.clock().date < until {
        s.sim.step();
    }
    s
}

/// Britain, played, on 10 October 1925: its ships and aircraft of the cohort that reaches its
/// life retire next January.
pub fn britain_in_october(d: &GameData) -> Session {
    session(d, "GBR", Date::new(1925, 10, 10))
}

/// The United States, played, in March 1925 with a programme of 0.5 % of GDP and a cap of 40
/// warheads.
pub fn capped_programme(d: &GameData) -> Session {
    let mut s = session(d, "USA", Date::new(1925, 1, 8));
    s.submit(GameCommand::NuclearProgramme {
        tag: "USA".into(),
        share: Some(5),
    });
    s.submit(GameCommand::WarheadCap {
        tag: "USA".into(),
        cap: Some(40),
    });
    while s.clock().date < Date::new(1925, 3, 2) {
        s.sim.step();
    }
    s
}

/// The United States, played, in March 1925 with a programme of 0.5 % of GDP and 40 warheads
/// never tested: the test and the end of the programme can both be asked.
pub fn untested_warheads(d: &GameData) -> Session {
    let mil = &d.war.as_ref().expect("war data").military;
    let mut w = d.new_world();
    let usa = w.countries.iter().position(|(_, c)| c.tag == "USA");
    w.war.countries[usa.expect("the United States")]
        .formations
        .push(bf_sim::war::Formation {
            unit: mil.unit("nuclear_warhead").expect("warheads"),
            generation: 0,
            elements: Fixed::from_int(40),
            colonial: false,
            called_up: false,
            equipment: Vec::new(),
            training: Fixed::ONE,
            raised: true,
        });
    let mut s = session_in(d, w, "USA", Date::new(1925, 1, 8));
    s.submit(GameCommand::NuclearProgramme {
        tag: "USA".into(),
        share: Some(5),
    });
    while s.clock().date < Date::new(1925, 3, 2) {
        s.sim.step();
    }
    s
}
