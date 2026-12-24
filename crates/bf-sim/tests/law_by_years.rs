//! MB1 (switch `law_by_years`, with `ai_budget` and `ai_mobilise`): the AI's conscription law
//! waits for a drive that stays high, or low, for some Januaries in a row.

use std::path::PathBuf;
use std::sync::Arc;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use bf_sim::polity::{Enactor, LawChangeRecord};
use bf_sim::save_format::{WORLD_MAGIC, WORLD_VERSION, decode_world, encode_world};
use bf_sim::war::mobilise::{AiMobilise, next_run};
use laplace_schelling::Date;

const BASE: &str = "ai_budget,ai_mobilise";

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn session(d: &GameData) -> Session {
    Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    )
}

/// The system with every country's drive read as high (`high`) or as low, and no group in the way.
fn system(d: &GameData, high: bool) -> AiMobilise {
    let r = d.rules();
    let (mil, peace) = r.war.clone().unwrap();
    let mut setup = (*r.ai_mobilise.clone().unwrap()).clone();
    setup.rule.up_backing = -1000;
    let y = setup.law_years.as_mut().unwrap();
    y.down_backing = -1000;
    if high {
        setup.rule.law_up = 0;
    } else {
        setup.rule.law_up = 1000;
        y.low = 1001;
    }
    AiMobilise {
        setup: Arc::new(setup),
        mil,
        peace,
        cat: r.catalogue.clone(),
        politics: r.politics.clone(),
        tree: r.tree.clone(),
        combat: r.fight.is_some(),
    }
}

fn asks(sys: &AiMobilise, w: &GameWorld, year: i32) -> Vec<(u16, u16)> {
    sys.steps(w, year)
        .iter()
        .filter_map(|s| s.law.map(|l| (s.country, l)))
        .collect()
}

#[test]
fn it_needs_the_switch_and_ai_mobilise() {
    assert!(data("law_by_years").rules().ai_mobilise.is_none());
    let off = data(BASE).rules().ai_mobilise.unwrap();
    assert!(off.law_years.is_none());
    let on = data(&format!("{BASE},law_by_years")).rules();
    assert!(on.ai_mobilise.unwrap().law_years.is_some());
}

#[test]
fn the_count_starts_again_between_the_thresholds() {
    let run = |ds: &[u32]| {
        ds.iter()
            .fold(0, |before, &d| next_run(before, d, 500, 300, false))
    };
    assert_eq!(run(&[600, 700, 501]), 3);
    assert_eq!(run(&[600, 700, 400, 600]), 1);
    assert_eq!(run(&[600, 700, 200]), -1);
    assert_eq!(run(&[299, 0, 100]), -3);
    assert_eq!(run(&[0, 0, 300]), 0);
    // War is no quiet year, whatever the budget reads.
    assert_eq!(next_run(-4, 0, 500, 300, true), 0);
    assert_eq!(next_run(i16::MAX, 600, 500, 300, false), i16::MAX);
}

/// A high drive asks for nothing until the years are up; the last January counts itself.
#[test]
fn a_stronger_law_waits_for_the_years() {
    let d = data(&format!("{BASE},law_by_years"));
    let mut s = session(&d);
    s.sim.run_until(Date::new(1926, 2, 1));
    let sys = system(&d, true);
    let n = sys.setup.law_years.unwrap().up_years;
    let mut w = s.world().clone();
    assert_eq!(
        w.drive_years.run.len(),
        w.countries.len(),
        "January counted"
    );
    w.drive_years.run.fill(n - 2);
    assert!(asks(&sys, &w, 1940).is_empty());
    w.drive_years.run.fill(n - 1);
    assert!(!asks(&sys, &w, 1940).is_empty());
}

/// Quiet years take back only what was raised: a country under its first law keeps it.
#[test]
fn a_quiet_country_goes_back_to_its_first_law_and_no_further() {
    let d = data(&format!("{BASE},law_by_years"));
    let mut s = session(&d);
    s.sim.run_until(Date::new(1926, 2, 1));
    let sys = system(&d, false);
    let n = sys.setup.law_years.unwrap().down_years;
    let p = d.rules().politics.unwrap();
    let g = p
        .groups
        .iter()
        .position(|g| g.key == "conscription")
        .unwrap();
    let laws = p.groups[g].laws.clone();
    let mut w = s.world().clone();
    w.politics
        .changes
        .retain(|r| usize::from(p.laws[usize::from(r.to)].group) != g);
    w.drive_years.run.fill(1 - n);
    assert!(asks(&sys, &w, 1940).is_empty(), "nobody changed its law");
    // A country under the middle law, which it reached from the weakest one.
    let ci = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "BRA")
        .unwrap();
    assert_eq!(w.politics.law_in_force(ci, g), Some(laws[1]));
    w.politics.changes.push(LawChangeRecord {
        date: Date::new(1930, 1, 10),
        country: ci as u16,
        from: laws[0],
        to: laws[1],
        by: Enactor::Command,
    });
    assert_eq!(asks(&sys, &w, 1940), [(ci as u16, laws[0])]);
    // One quiet year short, or still in the politics' rest: it waits.
    assert!(asks(&sys, &w, 1933).is_empty());
    w.drive_years.run.fill(2 - n);
    assert!(asks(&sys, &w, 1940).is_empty());
}

/// The years between two steps: the count goes on after the first, so the second waits as long
/// again, never less than the politics' rest, and each way has its own wait.
#[test]
fn the_second_step_waits_as_long_as_the_first() {
    let d = data(&format!("{BASE},law_by_years"));
    let mut s = session(&d);
    s.sim.run_until(Date::new(1926, 2, 1));
    let p = d.rules().politics.unwrap();
    let g = p
        .groups
        .iter()
        .position(|g| g.key == "conscription")
        .unwrap();
    let laws = p.groups[g].laws.clone();
    let mut w = s.world().clone();
    w.politics
        .changes
        .retain(|r| usize::from(p.laws[usize::from(r.to)].group) != g);
    let ci = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "BRA")
        .unwrap();
    assert_eq!(w.politics.law_in_force(ci, g), Some(laws[1]));
    w.politics.changes.push(LawChangeRecord {
        date: Date::new(1930, 1, 10),
        country: ci as u16,
        from: laws[0],
        to: laws[1],
        by: Enactor::Command,
    });
    // The first year from 1931 in which Brazil asks, with a count that is long up.
    let mut first = |high: bool, up: i16, down: i16| {
        let mut sys = system(&d, high);
        let mut setup = (*sys.setup).clone();
        let y = setup.law_years.as_mut().unwrap();
        (y.up_years, y.down_years) = (up, down);
        sys.setup = Arc::new(setup);
        w.drive_years.run.fill(if high { 20 } else { -20 });
        (1931..1950).find(|&y| asks(&sys, &w, y).iter().any(|a| usize::from(a.0) == ci))
    };
    assert_eq!(first(false, 5, 8), Some(1938), "a weaker law");
    assert_eq!(first(true, 8, 5), Some(1938), "a stronger law");
    assert_eq!(first(true, 2, 2), Some(1935), "never under the rest");
    assert_eq!(first(true, 5, 8), Some(1935), "each way has its own wait");
}

/// Without the switch the count is empty, one of the save's last fields: a save of version 83, which
/// lacks it, opens as the same world.
#[test]
fn a_save_of_83_opens() {
    let w = data("").new_world();
    assert!(w.drive_years.is_empty());
    let mut b = encode_world(&w, None).unwrap();
    let at = WORLD_MAGIC.len();
    assert_eq!(b[at..at + 4], WORLD_VERSION.to_le_bytes());
    // The empty folders of the government (101, five bytes), pace of the tractor (100), monuments (99), land of the farms (98), custom of small families (97), rivalry (96), training (95), land's pay (94), rearmament (93), tension (92), claim memory (91), remainders (90), mood (89), shares (88), livings (87), switches of method (86) and count (84),
    // the last twenty-one bytes.
    assert_eq!(std::array::from_fn(|_| b.pop()), [Some(0); 21]);
    b[at..at + 4].copy_from_slice(&83u32.to_le_bytes());
    assert_eq!(decode_world(&b).unwrap(), w);
}
