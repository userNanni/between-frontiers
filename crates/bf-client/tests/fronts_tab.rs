//! The war window's "Frentes" tab (switch `fronts`): the Soviet Union, played, at war with Poland
//! and its allies. The tab opens on the fronts the game laid down at the start (one per enemy,
//! every division on one, the line covered), and a division sent to the reserve while paused
//! shows there in the next snapshot, with its weeks by rail, the tick unchanged.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use bf_client::sim::{Command, SimHandle, Snapshot};
use bf_sim::game::GameCommand;
use bf_sim::war::fronts::Place;

#[path = "common/war_case.rs"]
mod war_case;
use war_case::at_war;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn data() -> bf_sim::data::GameData {
    let mut d = bf_sim::data::GameData::load(&root()).expect("game data");
    d.enable_crisis();
    d.switches.war = true;
    d.switches.fronts = true;
    d
}

fn wait(sim: &SimHandle, ok: impl Fn(&Snapshot) -> bool) -> Option<Snapshot> {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(20) {
        let s = sim.snapshot();
        if ok(&s) {
            return Some(s);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    None
}

#[test]
fn the_tab_reads_the_fronts_and_a_division_sent_shows_at_once() {
    let d = data();
    let rules = d.rules();
    let s = at_war(&d);
    let sim = SimHandle::start(s, Some(rules), Default::default(), || {});
    let before = wait(&sim, |s| s.fronts.is_some()).expect("the fronts' view");
    let v = before.fronts.as_ref().unwrap();
    assert!(v.fronts.len() >= 2, "a front per enemy: {:?}", v.fronts);
    assert!(v.uncovered.is_empty(), "the line covered at the start");
    assert!(!v.divisions.is_empty());
    assert!(!v.line.is_empty());
    assert_eq!(v.weeks.len(), v.places.len());
    for f in &v.fronts {
        assert!(f.km > 0.0, "{f:?}");
        assert!(f.men > 0, "{f:?}");
        assert!(!f.targets.is_empty(), "{f:?}");
    }
    let d0 = v
        .divisions
        .iter()
        .find(|d| matches!(d.place, Place::Front(_)) && d.transit == 0)
        .expect("a division on a front")
        .clone();
    sim.send(Command::Issue(GameCommand::SendDivisions {
        tag: "SOV".into(),
        divisions: vec![d0.id],
        to: Place::Reserve,
    }));
    let after = wait(&sim, |s| {
        s.fronts
            .as_ref()
            .and_then(|v| v.divisions.iter().find(|d| d.id == d0.id))
            .is_some_and(|d| d.place == Place::Reserve)
    })
    .expect("the division in the reserve while paused");
    assert_eq!(after.tick, before.tick, "paused: no tick ran");
    let moved = after
        .fronts
        .as_ref()
        .unwrap()
        .divisions
        .iter()
        .find(|d| d.id == d0.id)
        .unwrap()
        .clone();
    assert!(
        moved.transit > 0 && moved.transit < u16::MAX,
        "its weeks by rail, worked out at once: {moved:?}"
    );
}
