//! The resettlement's decision (GC7, switch `resettlement`): Britain, played, with Malaya in
//! revolt. The war view lists the Malay states Britain holds with their human costs foreseen;
//! an order sent while paused shows at once, out of the candidates and in the orders, waiting
//! for the weekly step, the tick unchanged. Off, the view has no resettlement.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use bf_client::sim::{Command, SimHandle, Snapshot};
use bf_sim::game::GameCommand;

#[path = "common/colonial_case.rs"]
mod colonial_case;

fn data(on: bool) -> bf_sim::data::GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = bf_sim::data::GameData::load(&root).expect("game data");
    d.enable_crisis();
    d.switches.war = true;
    d.switches.resettlement = on;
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

fn resettle(s: &Snapshot) -> Option<&bf_client::war_view::Resettle> {
    s.war
        .as_ref()?
        .wars
        .iter()
        .find_map(|w| w.resettle.as_ref())
}

#[test]
fn the_costs_before_and_the_order_at_once() {
    let d = data(true);
    let rules = d.rules();
    let (s, kept) = colonial_case::malaya(&d);
    let sim = SimHandle::start(s, Some(rules), Default::default(), || {});
    let before = wait(&sim, |s| resettle(s).is_some()).expect("the resettlement's view");
    let r = resettle(&before).unwrap();
    assert_eq!(r.colony, "MYS");
    assert!(r.unit_people > 0 && r.moved_share == 0, "{r:?}");
    assert!(r.orders.is_empty());
    let c = r
        .candidates
        .iter()
        .find(|c| kept.contains(&c.region))
        .expect("a kept state to resettle")
        .clone();
    assert!(c.people > 0 && c.cost > 0.0 && c.rise > 0.0, "{c:?}");
    assert_eq!(
        c.deaths_year,
        c.people * u64::from(r.deaths_per_mille) / 1000
    );
    sim.send(Command::Issue(GameCommand::Resettle {
        tag: "GBR".into(),
        region: c.region,
    }));
    let after = wait(&sim, |s| resettle(s).is_some_and(|r| !r.orders.is_empty()))
        .expect("the order while paused");
    assert_eq!(after.tick, before.tick, "paused: no tick ran");
    let r = resettle(&after).unwrap();
    assert!(r.candidates.iter().all(|x| x.region != c.region));
    let o = &r.orders[0];
    assert_eq!(
        (o.region, o.target, o.moved, o.dead),
        (c.region, c.people, 0, 0)
    );
    assert!(o.waiting && o.weeks_left == r.weeks, "{o:?}");
}

#[test]
fn off_there_is_no_resettlement() {
    let d = data(false);
    let rules = d.rules();
    let (s, _) = colonial_case::malaya(&d);
    let sim = SimHandle::start(s, Some(rules), Default::default(), || {});
    let snap = wait(&sim, |s| s.war.is_some()).expect("the war's view");
    assert!(resettle(&snap).is_none());
}
