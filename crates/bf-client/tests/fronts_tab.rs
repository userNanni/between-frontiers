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
    while start.elapsed() < Duration::from_secs(120) {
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
        // Its own enemy's states first, then the other enemies', each with who holds it.
        let own = f.targets.len() - f.others.len();
        let rest: Vec<u16> = f.others.iter().map(|(s, _)| *s).collect();
        assert_eq!(f.targets[own..], rest[..], "{f:?}");
        assert!(f.others.iter().all(|(_, tag)| *tag != f.enemy), "{f:?}");
    }
    assert!(
        v.fronts.iter().any(|f| !f.others.is_empty()),
        "a front next to a second enemy: {:?}",
        v.fronts
    );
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

fn front_against<'a>(s: &'a Snapshot, enemy: &str) -> Option<&'a bf_client::war_view::Front> {
    s.war
        .as_ref()?
        .wars
        .iter()
        .flat_map(|w| &w.fronts)
        .find(|f| f.enemy == enemy)
}

/// One posture in sight: "Atacar" in the war tab sets every front against the enemy at once,
/// paused, and both tabs say so; a front set by hand after it is an exception, and the war tab
/// reads the order the fronts hold.
#[test]
fn the_war_tabs_order_shows_on_both_tabs_at_once() {
    let d = data();
    let rules = d.rules();
    let sim = SimHandle::start(at_war(&d), Some(rules), Default::default(), || {});
    let before = wait(&sim, |s| {
        s.fronts.is_some() && front_against(s, "POL").is_some()
    })
    .expect("the views");
    let f = front_against(&before, "POL").unwrap();
    let (_, m) = f.drawn.expect("the drawn fronts against Poland");
    assert!(m >= 1);
    sim.send(Command::Issue(GameCommand::SetPosture {
        tag: "SOV".into(),
        enemy: "POL".into(),
        attack: f.order() != Some(true),
    }));
    let want = f.order() != Some(true);
    let after = wait(&sim, |s| {
        front_against(s, "POL").is_some_and(|f| f.order() == Some(want))
    })
    .expect("the war tab's order, while paused");
    assert_eq!(after.tick, before.tick, "paused: no tick ran");
    let pol = |s: &Snapshot| -> Vec<bf_client::fronts_view::FrontRow> {
        s.fronts
            .as_ref()
            .unwrap()
            .fronts
            .iter()
            .filter(|f| f.enemy == "POL")
            .cloned()
            .collect()
    };
    let rows = wait(&sim, |s| {
        s.fronts.is_some() && pol(s).iter().all(|f| f.attack == want)
    })
    .map(|s| pol(&s))
    .expect("every front against Poland takes it");
    assert!(rows.iter().all(|f| !f.exception), "{rows:?}");
    // One front set by hand: an exception, and the war tab reads the fronts.
    let one = rows[0].id;
    sim.send(Command::Issue(GameCommand::SetFrontPosture {
        tag: "SOV".into(),
        front: one,
        attack: !want,
    }));
    let set = wait(&sim, |s| {
        s.fronts.is_some() && pol(s).iter().any(|f| f.id == one && f.attack == !want)
    })
    .expect("the front set by hand");
    assert!(pol(&set).iter().any(|f| f.id == one && f.exception));
    let order = wait(&sim, |s| {
        front_against(s, "POL").is_some_and(|f| f.order() != Some(want))
    })
    .map(|s| front_against(&s, "POL").unwrap().order())
    .expect("the war tab reads the fronts");
    if rows.len() == 1 {
        assert_eq!(order, Some(!want));
    } else {
        assert_eq!(order, None, "mixed");
    }
}

/// Without the drawn fronts the war tab reads its own posture, as before.
#[test]
fn off_the_war_tab_reads_its_posture() {
    let mut d = data();
    d.switches.fronts = false;
    let rules = d.rules();
    let sim = SimHandle::start(at_war(&d), Some(rules), Default::default(), || {});
    let s = wait(&sim, |s| front_against(s, "POL").is_some()).expect("the war view");
    let f = front_against(&s, "POL").unwrap();
    assert!(f.drawn.is_none());
    assert_eq!(f.order(), Some(f.attack));
}
