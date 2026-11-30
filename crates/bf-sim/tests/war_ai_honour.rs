//! The AI answers a call to war by the account (switch `ai_honour`, the owner's IA4): the price of
//! betraying against the cost of entering. The rate of about 75 % of alliances honoured (Leeds,
//! Long and Mitchell, 2000) checks it.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::treaty::{Clause, ClauseKind, DutyKind, Proposal, Side};
use bf_sim::war::third::{Call, honour_account, who_would_join};
use laplace_schelling::Date;

fn data(on: bool) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = GameData::load(&root).unwrap_or_else(|e| panic!("{e}"));
    d.enable_crisis();
    d.switches.ai_honour = on;
    d
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

/// `by`, played, demands `target` whole, hears the refusal and declares; a week passes.
fn declare(d: &GameData, by: &str, target: &str) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: by.into() });
    s.sim.run_until(Date::new(1925, 3, 2));
    s.submit(GameCommand::Demand {
        tag: by.into(),
        target: target.into(),
        demand: Proposal {
            side_a: vec![by.into()],
            side_b: vec![target.into()],
            clauses: vec![Clause {
                kind: ClauseKind::Union,
                giver: Side::Junior,
                receiver: Side::Senior,
                until: None,
                note: None,
            }],
            term_years: None,
            notice_years: 0,
        },
        weeks: None,
    });
    s.sim.run_until(Date::new(1925, 3, 20));
    let id = s.world().war.conflicts.crises[0].id;
    s.submit(GameCommand::Declare {
        tag: by.into(),
        crisis: id,
        war: true,
    });
    s.sim.run_until(Date::new(1925, 4, 7));
    s
}

/// Off, the AI honours every call at once, as before; on, it answers by the account, and against
/// a weak Hungary Czechoslovakia's allies honour.
#[test]
fn against_a_weak_attacker_the_allies_honour() {
    for on in [false, true] {
        let d = data(on);
        let s = declare(&d, "HUN", "CZE");
        let w = s.world();
        let war = &w.war.conflicts.wars[0];
        assert!(
            war.side_b.len() > 1,
            "allies joined ({on}): {:?}",
            war.side_b
        );
        assert!(w.war.conflicts.calls.is_empty(), "no AI call left waiting");
    }
}

/// On, every AI call is decided by the account: those who stay out break the clause (a breach on
/// record), those who honour are in the war.
#[test]
fn the_account_decides_and_a_betrayal_is_a_breach() {
    let d = data(true);
    let s = declare(&d, "SOV", "POL");
    let w = s.world();
    let war = &w.war.conflicts.wars[0];
    let pol = index(w, "POL");
    let called: Vec<_> = who_would_join(w, "SOV", "POL")
        .into_iter()
        .filter(|e| e.kind != DutyKind::NotAttack && e.side.is_some() && !e.suspended && !e.barred)
        .collect();
    for e in &called {
        let m = index(w, &e.party);
        let joined = war.side_a.contains(&m) || war.side_b.contains(&m);
        let broke = w.treaties.breaches.iter().any(|b| b.by == e.party);
        assert!(
            joined != broke,
            "{}: joined {joined}, broke {broke}",
            e.party
        );
    }
    assert!(war.side_b.contains(&pol));
}

/// The rate of calls honoured over every attack of 1925 that calls an ally, for the doc: against
/// the 75 % of the record. Run: `bf-cargo test --release -p bf-sim --test war_ai_honour --
/// --ignored --nocapture`.
#[test]
#[ignore]
fn the_rate_of_calls_honoured_in_1925() {
    // With the quality of 1925 too (`BF_HONOUR_QUALITY=1`): the readiness falls below 1.
    let mut d = data(true);
    d.switches.forces_1925_quality = std::env::var_os("BF_HONOUR_QUALITY").is_some();
    let rules = d
        .war
        .as_ref()
        .and_then(|w| w.crisis.clone())
        .and_then(|c| c.ai_honour)
        .unwrap();
    let mil = d.rules().war.unwrap().0;
    let base = d.new_world();
    let tags: Vec<String> = base.countries.iter().map(|(_, c)| c.tag.clone()).collect();
    let (mut calls, mut honoured) = (0u32, 0u32);
    let mut lines = Vec::new();
    for a in &tags {
        for b in &tags {
            if a == b {
                continue;
            }
            let entries: Vec<_> = who_would_join(&base, a, b)
                .into_iter()
                .filter(|e| {
                    e.kind != DutyKind::NotAttack && e.side.is_some() && !e.suspended && !e.barred
                })
                .collect();
            if entries.is_empty() {
                continue;
            }
            let mut w = base.clone();
            let (ia, ib) = (index(&w, a), index(&w, b));
            w.war.conflicts.wars.push(bf_sim::war::WarOn {
                id: 0,
                side_a: vec![ia],
                side_b: vec![ib],
                crisis: u32::MAX,
                demand: Proposal {
                    side_a: vec![a.clone()],
                    side_b: vec![b.clone()],
                    clauses: Vec::new(),
                    term_years: None,
                    notice_years: 0,
                },
                since: (1925, 1, 1),
            });
            for e in entries {
                let call = Call {
                    war: 0,
                    party: index(&w, &e.party),
                    side: e.side.unwrap(),
                    agreement: e.agreement,
                    clause: e.clause,
                    weeks_left: 0,
                };
                let h = honour_account(&rules, &mil, &w, &call);
                calls += 1;
                honoured += u32::from(h.honour);
                if !h.honour {
                    lines.push(format!("{} betrays {b} against {a}", e.party));
                }
            }
        }
    }
    println!(
        "{honoured} of {calls} calls honoured ({:.0} %); the record: about 75 %",
        f64::from(honoured) / f64::from(calls.max(1)) * 100.0
    );
    for l in lines.iter().take(40) {
        println!("  {l}");
    }
}
