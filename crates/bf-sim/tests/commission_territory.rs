//! AL11 (switch `commission_territory`, with `arms_by_type`, `arms_secret` and `arms_abroad`):
//! the control commission inspects only the country's own territory, so a secret breach kept on a
//! partner's territory (AL10) is found at the intelligence's rate, without the commission's
//! factor.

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

const BASE: &str = "arms_by_type,arms_secret,arms_abroad";

#[test]
fn off_the_commission_sees_abroad() {
    let blind = |r: &str| {
        data(r)
            .rules()
            .arms
            .and_then(|a| a.secret.clone())
            .and_then(|s| s.abroad)
            .is_some_and(|a| a.commission_blind)
    };
    assert!(!blind(BASE));
    assert!(blind(&format!("{BASE},commission_territory")));
    // Without AL10 there is no breach abroad for the switch to hide.
    assert!(!blind("arms_by_type,arms_secret,commission_territory"));
}

/// The month Germany's secret tanks are found within five years, from 1925.
fn found(d: &GameData, abroad: bool) -> Option<Date> {
    let mut s = session(d, true, abroad);
    let mut day = Date::new(1925, 1, 1).to_days();
    for _ in 0..60 {
        day += 30;
        s.sim.run_until(Date::from_days(day));
        if s.world()
            .treaties
            .breaches
            .iter()
            .any(|b| b.by == "GER" && b.cause == BreachCause::TestFailed)
        {
            return Some(Date::from_days(day));
        }
    }
    None
}

/// The conference: with the commission at work until 31 January 1927, the month the breach is
/// found at home and in the Soviet Union, with and without the switch. At home the switch changes
/// nothing; abroad the chance is never larger with it, on the same draws, so it is found no
/// earlier.
#[test]
fn abroad_the_commission_does_not_see() {
    let off = data(BASE);
    let on = data(&format!("{BASE},commission_territory"));
    let (home_off, home_on) = (found(&off, false), found(&on, false));
    let (away_off, away_on) = (found(&off, true), found(&on, true));
    println!(
        "found: at home {home_off:?} / {home_on:?}; abroad {away_off:?} / {away_on:?} (off / on)"
    );
    assert_eq!(home_off, home_on);
    assert!(away_on.is_none_or(|a| away_off.is_some_and(|o| a >= o)));
}

/// The chance the breach kept in the Soviet Union is found while the commission works (to 31
/// January 1927), from the month's evidence with nobody finding it (`found_per_mille` 0 in the
/// world, the data's 50 per mille and factor 10 in the account), with and without the switch.
#[test]
fn the_chance_while_the_commission_works() {
    let mut d = data(BASE);
    let mut a = (*d.arms.clone().unwrap()).clone();
    let sec = a.secret.clone().unwrap();
    a.secret.as_mut().unwrap().found_per_mille = 0;
    d.arms = Some(std::sync::Arc::new(a));
    let mut s = session(&d, true, true);
    // (survival off, survival on), in parts per million.
    let (mut off, mut on) = (1_000_000f64, 1_000_000f64);
    let mut months = 0;
    for y in 1925..=1927 {
        for m in 1..=12 {
            if (y, m) > (1927, 1) {
                break;
            }
            s.sim.run_until(Date::new(y, m, 20));
            let w = s.world();
            let e = w
                .arms
                .evidence_of(index(w, "GER") as u16, ArmsCategory::Armor)
                .0
                .to_int_floor() as f64;
            let base = (e * f64::from(sec.found_per_mille)).min(1e6) / 1e6;
            let seen = (base * f64::from(sec.inspection_factor)).min(1.0);
            off *= 1.0 - seen;
            on *= 1.0 - base;
            months += 1;
        }
    }
    let (p_off, p_on) = (100.0 - off / 1e4, 100.0 - on / 1e4);
    println!("found by the end of January 1927 ({months} months): {p_off:.1}% off, {p_on:.1}% on");
    assert!(p_on < p_off);
}
