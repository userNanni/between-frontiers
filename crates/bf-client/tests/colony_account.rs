//! The colony's account in the war view (FN20, switch `colonial_cost`; FN20b, switch
//! `colonial_value`): Britain, played, with Malaya in revolt. The expedition reads what the
//! colony is worth a year, term by term, against what the war costs; without the rules, no
//! account.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use bf_client::sim::{SimHandle, Snapshot};

#[path = "common/colonial_case.rs"]
mod colonial_case;

fn data(cost: bool, value: bool) -> bf_sim::data::GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut rules = vec!["forces", "crisis", "war"];
    if cost {
        rules.push("colonial_cost");
    }
    if value {
        rules.push("colonial_value");
    }
    let mut d = bf_sim::data::GameData::load_with(&root, &rules.join(",")).expect("game data");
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

fn expedition(s: &Snapshot) -> Option<&bf_client::war_view::Expedition> {
    s.war
        .as_ref()?
        .wars
        .iter()
        .find_map(|w| w.expedition.as_ref())
}

/// (cost rule, value rule) → the account read.
fn account(cost: bool, value: bool) -> Option<bf_client::war_view::ColonyAccount> {
    let d = data(cost, value);
    let rules = d.rules();
    let (s, _) = colonial_case::malaya(&d);
    let sim = SimHandle::start(s, Some(rules), Default::default(), || {});
    let snap = wait(&sim, |s| expedition(s).is_some()).expect("the expedition's view");
    expedition(&snap).unwrap().account.clone()
}

#[test]
fn the_account_reads_the_value_and_the_cost() {
    let a = account(true, true).expect("the account with the rules");
    eprintln!("{a:?}");
    assert!(a.value > 0.0 && a.cost > 0.0, "{a:?}");
    let t = a.terms.expect("the value's terms with colonial_value");
    let sum: f64 = t.iter().sum();
    assert!(
        (sum - a.value).abs() <= a.value * 0.01 + 1.0,
        "{t:?} vs {}",
        a.value
    );
    let a = account(true, false).expect("the account with colonial_cost alone");
    assert!(a.terms.is_none() && a.value > 0.0, "{a:?}");
    assert!(account(false, false).is_none());
}
