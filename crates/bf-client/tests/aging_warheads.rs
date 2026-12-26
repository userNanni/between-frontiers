//! The views of the forces' ages (FN4, switch `force_aging`) and the warhead cap (FN5, switch
//! `warhead_cap`): the journal warns from October of the ships and aircraft that retire in
//! January, with the cost of replacing them; the nuclear programme's view reads the cap.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use bf_client::sim::{SimHandle, Snapshot};

#[path = "common/aging_case.rs"]
mod aging_case;

fn data(rules: &str) -> bf_sim::data::GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = bf_sim::data::GameData::load_with(&root, rules).expect("game data");
    d.enable_crisis();
    d
}

fn wait(sim: &SimHandle, ok: impl Fn(&Snapshot) -> bool) -> Option<Snapshot> {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(120) {
        let s = sim.snapshot();
        if ok(&s) {
            return Some(s);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    None
}

fn aging(s: &Snapshot) -> Option<&bf_client::journal::Entry> {
    s.journal.as_ref()?.entry("aging")
}

#[test]
fn the_journal_warns_of_the_january_retirements() {
    let d = data(aging_case::RULES);
    let rules = d.rules();
    let s = aging_case::britain_in_october(&d);
    let sim = SimHandle::start(s, Some(rules), Default::default(), || {});
    let snap = wait(&sim, |s| s.journal.is_some()).expect("the journal");
    let e = aging(&snap).expect("the aging entry in October");
    // A type a line, then the cost.
    assert!(e.forces.len() >= 2, "{e:?}");
    let types = &e.forces[..e.forces.len() - 1];
    assert!(
        types
            .iter()
            .all(|f| matches!(f.value, Some(bf_client::journal::Value::Whole(n)) if n > 0.0)),
        "{e:?}"
    );
    let Some(bf_client::journal::Value::Money(cost)) = e.forces.last().and_then(|f| f.value) else {
        panic!("the cost: {e:?}");
    };
    assert!(cost > 0.0, "{e:?}");
    // Off, no entry.
    let d = data("forces,crisis,war");
    let rules = d.rules();
    let s = aging_case::britain_in_october(&d);
    let sim = SimHandle::start(s, Some(rules), Default::default(), || {});
    let snap = wait(&sim, |s| s.journal.is_some()).expect("the journal");
    assert!(aging(&snap).is_none());
}

#[test]
fn the_programme_reads_the_cap() {
    let d = data(aging_case::RULES);
    let rules = d.rules();
    let s = aging_case::capped_programme(&d);
    let sim = SimHandle::start(s, Some(rules), Default::default(), || {});
    let snap = wait(&sim, |s| {
        s.forces.as_ref().is_some_and(|f| f.programme.is_some())
    })
    .expect("the programme's view");
    let p = snap.forces.as_ref().unwrap().programme.as_ref().unwrap();
    assert!(p.cap_rule);
    assert_eq!(p.cap, Some(40));
    let d = data("forces,crisis,war");
    let rules = d.rules();
    let s = aging_case::capped_programme(&d);
    let sim = SimHandle::start(s, Some(rules), Default::default(), || {});
    let snap = wait(&sim, |s| {
        s.forces.as_ref().is_some_and(|f| f.programme.is_some())
    })
    .expect("the programme's view");
    assert!(
        !snap
            .forces
            .as_ref()
            .unwrap()
            .programme
            .as_ref()
            .unwrap()
            .cap_rule
    );
}
