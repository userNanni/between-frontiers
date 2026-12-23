//! Switch `overlord_defends` (`docs/treaties.pt-BR.md`, section 7): a war or a demand against a
//! subject calls its overlord in, by the grade of the bond, for as long as the bond lasts.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use bf_sim::borders::Operation;
use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::scenario::{Status, SubjectKind};
use bf_sim::treaty::{Agreement, AgreementStatus, Clause, ClauseKind, DutyKind, Proposal, Side};
use bf_sim::war::WarOn;
use bf_sim::war::third::{BOND, CallSide, answer, join, on_declaration, who_would_join};
use laplace_schelling::Date;

fn load(on: bool) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = GameData::load(&root).unwrap_or_else(|e| panic!("{e}"));
    d.enable_crisis();
    d.switches.treaties_in_force = true;
    d.switches.overlord_defends = on;
    d
}

fn on() -> &'static GameData {
    static DATA: OnceLock<GameData> = OnceLock::new();
    DATA.get_or_init(|| load(true))
}

fn off() -> &'static GameData {
    static DATA: OnceLock<GameData> = OnceLock::new();
    DATA.get_or_init(|| load(false))
}

fn start(d: &GameData) -> Session {
    Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    )
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

/// Who would defend `attacked`, from the bond or from an agreement.
fn defenders(w: &GameWorld, attacker: &str, attacked: &str) -> Vec<String> {
    who_would_join(w, attacker, attacked)
        .into_iter()
        .filter(|e| e.side == Some(CallSide::Defender) && !e.barred && !e.suspended)
        .map(|e| e.party)
        .collect()
}

fn union(by: &str, target: &str) -> Proposal {
    Proposal {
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
    }
}

fn war_on(w: &mut GameWorld, by: &str, target: &str) {
    let (a, b) = (index(w, by), index(w, target));
    w.war.conflicts.wars.push(WarOn {
        id: 0,
        side_a: vec![a],
        side_b: vec![b],
        crisis: 0,
        demand: union(by, target),
        since: (1925, 3, 2),
    });
    w.war.conflicts.next_id = 1;
}

/// Every subject of 1925 is defended by its overlord, with or without a treaty in the data.
#[test]
fn every_subject_of_1925_is_defended_by_grade() {
    let w = on().new_world();
    let mut seen = 0;
    for c in &on().countries.countries {
        if let Status::Subject { overlord, .. } = &c.status {
            let called = defenders(&w, "ARG", &c.tag);
            assert_eq!(
                called.iter().filter(|t| *t == overlord).count(),
                1,
                "{}: {called:?}",
                c.tag
            );
            seen += 1;
        }
    }
    assert_eq!(seen, 14);
}

/// Off, nobody new is called: the same lists as without the rule, and Mongolia stands alone.
#[test]
fn off_calls_nobody_new() {
    let w = off().new_world();
    assert!(w.borders.defence.is_none());
    assert!(defenders(&w, "CHN", "MGL").is_empty());
    // A sovereign country has the same defenders with the switch on.
    let x = on().new_world();
    assert_eq!(
        who_would_join(&w, "HUN", "CZE"),
        who_would_join(&x, "HUN", "CZE")
    );
}

/// The overlord is not called against itself, nor against another of its subjects.
#[test]
fn not_against_itself_nor_between_its_own() {
    let w = on().new_world();
    assert!(defenders(&w, "SOV", "MGL").is_empty());
    assert!(!defenders(&w, "RAJ", "BHU").contains(&"GBR".to_owned()));
    assert!(defenders(&w, "CHN", "BHU").contains(&"GBR".to_owned()));
    // Nor when only the attacked one's grade is owed defence: the attacker is a subject still.
    let mut w = w;
    let grade = |w: &GameWorld, tag: &str| {
        let c = usize::from(index(w, tag));
        w.borders.bond(c).expect("a subject").kind.clone()
    };
    let (raj, bhu) = (grade(&w, "RAJ"), grade(&w, "BHU"));
    assert_ne!(raj, bhu);
    let mut only = (**w.borders.defence.as_ref().unwrap()).clone();
    only.grades = vec![bhu];
    w.borders.defence = Some(Arc::new(only));
    assert!(!defenders(&w, "RAJ", "BHU").contains(&"GBR".to_owned()));
    assert!(defenders(&w, "CHN", "BHU").contains(&"GBR".to_owned()));
}

/// The breach is in the name of the subject declared on, whoever entered its side meanwhile; and a
/// subject that enters another's war calls nobody by its bond.
#[test]
fn the_breach_names_the_subject_declared_on() {
    let mut w = on().new_world();
    let sov = index(&w, "SOV");
    w.player = w.countries.iter().nth(usize::from(sov)).map(|(id, _)| id);
    let date = Date::new(1925, 3, 2);
    let tuva = index(&w, "TUV");
    let mut first = w.clone();
    war_on(&mut first, "CHN", "MGL");
    on_declaration(&mut first, 0, 2, date);
    // Tuva, another subject of the same overlord, enters before the answer.
    join(&mut first, 0, tuva, CallSide::Defender);
    answer(&mut first, 0, sov, false, date);
    assert_eq!(first.treaties.breaches.len(), 1);
    assert_eq!(first.treaties.breaches[0].harmed, vec!["MGL".to_owned()]);

    war_on(&mut w, "CHN", "ARG");
    on_declaration(&mut w, 0, 2, date);
    join(&mut w, 0, tuva, CallSide::Defender);
    assert!(w.war.conflicts.calls.iter().all(|c| c.agreement != BOND));
}

/// With a defence agreement besides the bond, the overlord is called once, by the agreement.
#[test]
fn an_agreement_besides_the_bond_calls_once() {
    let mut w = on().new_world();
    let id = w.treaties.sign(Agreement {
        id: 0,
        key: "agreement-test".into(),
        side_a: vec!["SOV".into(), "MGL".into()],
        side_b: Vec::new(),
        signed: 1925,
        term_years: None,
        notice_years: 0,
        kept: vec![Clause {
            kind: ClauseKind::Defence,
            giver: Side::All,
            receiver: Side::All,
            until: None,
            note: None,
        }],
        status: AgreementStatus::InForce,
    });
    let calls: Vec<_> = who_would_join(&w, "CHN", "MGL")
        .into_iter()
        .filter(|e| e.party == "SOV" && e.kind == DutyKind::JoinDefender)
        .map(|e| e.agreement)
        .collect();
    assert_eq!(calls, vec![id]);
}

/// China demands Mongolia, hears the refusal and declares: the Soviet Union enters beside it.
#[test]
fn the_soviet_union_enters_beside_mongolia() {
    for d in [on(), off()] {
        let mut s = start(d);
        s.submit(GameCommand::ChoosePlayer { tag: "CHN".into() });
        s.sim.run_until(Date::new(1925, 3, 2));
        s.submit(GameCommand::Demand {
            tag: "CHN".into(),
            target: "MGL".into(),
            demand: union("CHN", "MGL"),
            weeks: None,
        });
        s.sim.run_until(Date::new(1925, 3, 20));
        let id = s.world().war.conflicts.crises[0].id;
        s.submit(GameCommand::Declare {
            tag: "CHN".into(),
            crisis: id,
            war: true,
        });
        s.sim.step();
        let w = s.world();
        let mut side = vec![index(w, "MGL")];
        if d.switches.overlord_defends {
            side.push(index(w, "SOV"));
        }
        assert_eq!(w.war.conflicts.wars[0].side_b, side);
    }
}

/// The defence ends with the bond, and follows it to another overlord. A country freed under an
/// overlord in play is defended by it.
#[test]
fn the_defence_follows_the_bond() {
    let mut s = start(on());
    let status = |tag: &str, overlord: Option<&str>| GameCommand::Borders {
        op: Operation::Status {
            tag: tag.into(),
            overlord: overlord.map(Into::into),
        },
    };
    s.submit(status("MGL", None));
    s.submit(status("KUW", Some("FRA")));
    s.submit(status("TIB", Some("GBR")));
    s.sim.run_until(Date::new(1925, 1, 4));
    let w = s.world();
    assert!(w.borders.refused.is_empty(), "{:?}", w.borders.refused);
    assert!(defenders(w, "CHN", "MGL").is_empty(), "independent");
    assert_eq!(defenders(w, "ARG", "KUW"), vec!["FRA".to_owned()]);
    assert_eq!(defenders(w, "CHN", "TIB"), vec!["GBR".to_owned()]);
    let tib = usize::from(index(w, "TIB"));
    assert_eq!(
        w.borders.subjects[tib].as_ref().map(|x| &x.kind),
        Some(&SubjectKind::Protectorate)
    );
    // The others keep theirs once the bonds are in the world's state.
    assert_eq!(defenders(w, "CHN", "TUV"), vec!["SOV".to_owned()]);
}

/// The player that leaves its subject alone breaks a security promise: the subject gets a cause.
#[test]
fn leaving_the_subject_alone_is_a_breach() {
    let mut s = start(on());
    s.sim.run_until(Date::new(1925, 3, 2));
    let mut w = s.world().clone();
    let sov = index(&w, "SOV");
    w.player = w.countries.iter().nth(usize::from(sov)).map(|(id, _)| id);
    war_on(&mut w, "CHN", "MGL");
    let date = Date::new(1925, 3, 2);
    on_declaration(&mut w, 0, 2, date);
    assert_eq!(w.war.conflicts.calls.len(), 1);
    assert_eq!(w.war.conflicts.calls[0].agreement, BOND);
    let mut honoured = w.clone();
    answer(&mut honoured, 0, sov, true, date);
    assert!(honoured.war.conflicts.wars[0].side_b.contains(&sov));
    assert!(honoured.treaties.breaches.is_empty());
    answer(&mut w, 0, sov, false, date);
    assert!(!w.war.conflicts.wars[0].side_b.contains(&sov));
    let b = &w.treaties.breaches[0];
    assert_eq!((b.by.as_str(), b.agreement), ("SOV", BOND));
    assert_eq!(b.harmed, vec!["MGL".to_owned()]);
    assert!(w.treaties.cause("MGL", "SOV").is_positive());
}

/// The rule is not state: a save written with it off loads with it on, with the same hash, and
/// the bonds it holds are defended from then on; and the other way round.
#[test]
fn an_old_save_takes_the_rule_up() {
    let mut s = start(off());
    s.sim.run_until(Date::new(1925, 1, 10));
    let bytes = s.save("test", "").unwrap();
    let back = Session::load(&bytes, 2, Some(on().rules())).unwrap();
    assert_eq!(back.state_hash(), s.state_hash());
    assert_eq!(
        defenders(back.world(), "CHN", "MGL"),
        vec!["SOV".to_owned()]
    );
    let bytes = back.save("test", "").unwrap();
    let again = Session::load(&bytes, 2, Some(off().rules())).unwrap();
    assert!(defenders(again.world(), "CHN", "MGL").is_empty());
}
