//! Arms made abroad (AL10) to show the screens with (`tests/arms_abroad_layout.rs`,
//! `tests/shots_arms_abroad.rs`): Germany, played under Versailles, with five fighters above the
//! ban passed in secret, and the Soviet Union giving it a military cooperation clause (as after
//! Rapallo; there is none in the 1925 data); run to March 1925. With `sent`, the breach went to
//! the Soviet Union in January. The data must be loaded with [`RULES`].
#![allow(dead_code)]

use bf_sim::game::{GameCommand, Session};
use bf_sim::treaty::{Agreement, AgreementStatus, ArmsCategory, Clause, ClauseKind, Side};
use laplace_schelling::Fixed;
use laplace_schelling::calendar::Date;

/// The rules the case needs, for `BF_RULES` (the negotiation table for the clause).
pub const RULES: &str = "arms_by_type,arms_secret,arms_abroad,negotiation";

pub fn abroad(d: &bf_sim::data::GameData, sent: bool) -> Session {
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
    w.treaties.sign(Agreement {
        id: 0,
        key: "test_cooperation".into(),
        side_a: vec!["SOV".into()],
        side_b: vec!["GER".into()],
        signed: 1925,
        term_years: None,
        notice_years: 0,
        kept: vec![Clause {
            kind: ClauseKind::MilitaryCooperation,
            giver: Side::Senior,
            receiver: Side::Junior,
            until: None,
            note: None,
        }],
        status: AgreementStatus::InForce,
    });
    let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
    s.submit(GameCommand::ChoosePlayer { tag: "GER".into() });
    s.submit(GameCommand::ConcealArmsBreach {
        tag: "GER".into(),
        category: ArmsCategory::Aircraft,
    });
    if sent {
        s.submit(GameCommand::ArmsAbroad {
            tag: "GER".into(),
            host: Some("SOV".into()),
        });
    }
    s.sim.run_until(Date::new(1925, 3, 2));
    s
}
