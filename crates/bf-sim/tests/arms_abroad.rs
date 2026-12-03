//! AL10 (switch `arms_abroad`, with `arms_by_type` and `arms_secret`): a secret breach kept on the
//! territory of a partner that gives a military cooperation clause (Lipetsk and Kama, after
//! Rapallo) grows a third of the evidence it would at home.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::treaty::{
    Agreement, AgreementStatus, ArmsCategory, BreachCause, Clause, ClauseKind, Side,
};
use laplace_schelling::{Date, Fixed};

fn data(rules: &str) -> GameData {
    GameData::load_with(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."),
        rules,
    )
    .unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

/// The Soviet Union gives Germany a military cooperation clause (as after Rapallo, 1926).
fn cooperation(w: &mut GameWorld) {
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
}

/// Germany, played, with five tank elements above Versailles's ban, passed in secret; with the
/// clause signed when `signed`, and the breach sent to the Soviet Union when `abroad`.
fn session(d: &GameData, signed: bool, abroad: bool) -> Session {
    let mut w = d.new_world();
    let mil = d.rules().war.unwrap().0;
    let gi = index(&w, "GER");
    let mut f = w.war.countries[gi].formations[0].clone();
    f.unit = mil.unit("armor").unwrap();
    f.elements = Fixed::from_int(5);
    w.war.countries[gi].formations.push(f);
    if signed {
        cooperation(&mut w);
    }
    let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
    s.submit(GameCommand::ChoosePlayer { tag: "GER".into() });
    s.submit(GameCommand::ConcealArmsBreach {
        tag: "GER".into(),
        category: ArmsCategory::Armor,
    });
    if abroad {
        s.submit(GameCommand::ArmsAbroad {
            tag: "GER".into(),
            host: Some("SOV".into()),
        });
    }
    s
}

#[test]
fn off_the_rule_has_no_abroad() {
    let abroad = |r: &str| {
        data(r)
            .rules()
            .arms
            .and_then(|a| a.secret.clone())
            .and_then(|s| s.abroad)
            .is_some()
    };
    assert!(!abroad("arms_by_type,arms_secret"));
    assert!(abroad("arms_by_type,arms_secret,arms_abroad"));
}

/// Without the clause the order is refused; with it, Germany's breach goes to the Soviet Union,
/// and back home on `None`.
#[test]
fn the_order_needs_the_clause() {
    let d = data("arms_by_type,arms_secret,arms_abroad");
    let mut s = session(&d, false, true);
    s.sim.step();
    assert!(
        s.world().arms_abroad.is_empty(),
        "no clause, no breach abroad"
    );
    let mut s = session(&d, true, true);
    s.sim.step();
    let w = s.world();
    let (ger, sov) = (index(w, "GER") as u16, index(w, "SOV") as u16);
    assert_eq!(w.arms_abroad.host_of(ger), Some(sov));
    s.submit(GameCommand::ArmsAbroad {
        tag: "GER".into(),
        host: None,
    });
    s.sim.step();
    assert!(s.world().arms_abroad.is_empty());
}

/// Month by month, Germany's evidence at home and abroad, nobody finding it (`found_per_mille`
/// 0): abroad, a third.
#[test]
fn abroad_the_evidence_grows_a_third() {
    let mut d = data("arms_by_type,arms_secret,arms_abroad");
    let mut a = (*d.arms.clone().unwrap()).clone();
    a.secret.as_mut().unwrap().found_per_mille = 0;
    d.arms = Some(std::sync::Arc::new(a));
    let evidence = |abroad: bool| {
        let mut s = session(&d, true, abroad);
        let mut out = Vec::new();
        for m in 2..=5 {
            s.sim.run_until(Date::new(1925, m, 15));
            let w = s.world();
            out.push(
                w.arms
                    .evidence_of(index(w, "GER") as u16, ArmsCategory::Armor)
                    .0,
            );
        }
        out
    };
    let (home, away) = (evidence(false), evidence(true));
    println!("evidence by month: home {home:?}, abroad {away:?}");
    for (h, x) in home.iter().zip(&away) {
        assert!(h.is_positive());
        // A third, to the rounding of a per mille.
        let third = h.mul_ratio(333, 1000);
        assert!((*x - third).abs() <= Fixed::ONE, "{x} against {third}");
    }
}

/// The conference: the month Germany's secret tanks are found, at home and in the Soviet Union,
/// with the data's chance (the control commission at work until 31 January 1927).
#[test]
fn found_later_abroad() {
    let d = data("arms_by_type,arms_secret,arms_abroad");
    let found = |abroad: bool| {
        let mut s = session(&d, true, abroad);
        let mut day = Date::new(1925, 1, 1).to_days();
        let mut months = 0;
        while months < 60 {
            day += 30;
            months += 1;
            s.sim.run_until(Date::from_days(day));
            let w = s.world();
            if w.treaties
                .breaches
                .iter()
                .any(|b| b.by == "GER" && b.cause == BreachCause::TestFailed)
            {
                return Some(Date::from_days(day));
            }
        }
        None
    };
    let (home, away) = (found(false), found(true));
    println!("found: at home {home:?}, abroad {away:?}");
    assert!(home.is_some());
    assert!(away.is_none_or(|a| home.is_some_and(|h| a >= h)));
}
