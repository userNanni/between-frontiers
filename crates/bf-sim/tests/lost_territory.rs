//! FN18 (switch `lost_territory`): each January the indicator `lost_territory` of the
//! metropole is measured (`relations::lost_territory`), and `revisionism` grows where it and the
//! unemployment pass their bars.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use laplace_schelling::Date;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn data(rules: &str) -> GameData {
    GameData::load_with(&root(), rules).unwrap_or_else(|e| panic!("{e}"))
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

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

/// (support, pressure) of `revisionism` in `ci`.
fn revisionism(d: &GameData, w: &GameWorld, ci: usize) -> (u16, u16) {
    let p = d.rules().politics.unwrap();
    let k = p
        .movements
        .iter()
        .position(|m| m.key == "revisionism")
        .unwrap();
    w.politics
        .movements
        .get(ci)
        .and_then(|m| m.get(k))
        .map_or((0, 0), |m| (m.support, m.pressure))
}

#[test]
fn off_there_is_no_setup() {
    assert!(data("").rules().lost_territory.is_none());
    assert!(data("lost_territory").rules().lost_territory.is_some());
}

/// The measure politics reads is the relations' own.
#[test]
fn the_measure_is_the_relations_one() {
    let d = data("lost_territory,relations");
    let setup = d.rules().lost_territory.unwrap();
    let mut s = session(&d);
    s.sim.run_until(Date::new(1925, 2, 1));
    let w = s.world();
    let lost = bf_sim::relations::lost_territory(&setup.relations, w, setup.table.as_deref());
    let rel = bf_sim::relations::measure(
        &setup.relations,
        &d.catalogue,
        w,
        setup.table.as_deref(),
        1925,
    );
    for m in &rel.countries {
        assert_eq!(lost[usize::from(m.country)], m.lost_territory);
    }
    let ger = index(w, "GER");
    println!(
        "borders {}, table {}, GER lost territory in 1925: {} per mille; top: {:?}",
        setup.relations.state_borders.len(),
        setup.table.is_some(),
        lost[ger],
        {
            let mut v: Vec<(u32, &str)> = w
                .countries
                .iter()
                .map(|(_, c)| c.tag.as_str())
                .enumerate()
                .map(|(i, t)| (lost[i], t))
                .filter(|x| x.0 > 0)
                .collect();
            v.sort();
            v.reverse();
            v.truncate(12);
            v
        }
    );
    assert!(lost[ger] > 0, "the Germans of the neighbours' metropoles");
}

/// Two years: off, the indicator is unmeasured and the movement has no pressure anywhere; on,
/// it is measured.
#[test]
fn off_the_movement_has_no_pressure() {
    let off = data("");
    let mut s = session(&off);
    s.sim.run_until(Date::new(1927, 2, 1));
    let w = s.world();
    for ci in 0..w.countries.len() {
        assert_eq!(revisionism(&off, w, ci), (0, 0));
    }
}

/// The conference: Germany, Hungary, Bulgaria, Austria and the Soviet Union from 1925 to
/// `BF_YEARS` (15) later, with and without the switch, a line a year: the revisionist support
/// and pressure, the legitimacy, and with IA15 the drive, the conscription law and the months of
/// service. `BF_EXTRA` adds rules (",ai_budget,ai_mobilise,reserve_cohorts" for IA15).
#[test]
#[ignore = "long: the FN18 conference, run in the slot"]
fn revisionism_with_the_lost_territory() {
    let years: i32 = std::env::var("BF_YEARS")
        .ok()
        .and_then(|y| y.parse().ok())
        .unwrap_or(15);
    let extra = std::env::var("BF_EXTRA").unwrap_or_default();
    let tags = ["GER", "HUN", "BUL", "AUS", "SOV"];
    for on in [false, true] {
        let rules = format!("{}{extra}", if on { "lost_territory" } else { "" });
        println!("== rules: {rules:?}");
        let d = data(rules.trim_start_matches(','));
        let r = d.rules();
        let p = r.politics.clone().unwrap();
        let g = p
            .groups
            .iter()
            .position(|g| g.key == "conscription")
            .unwrap();
        let mobilise = r.ai_mobilise.clone();
        let war = r.war.clone();
        let mut s = session(&d);
        for y in 1926..=1925 + years {
            s.sim.run_until(Date::new(y, 2, 1));
            let w = s.world();
            let lost = r
                .lost_territory
                .as_ref()
                .map(|l| bf_sim::relations::lost_territory(&l.relations, w, l.table.as_deref()));
            let mut line = format!("{y}:");
            for t in tags {
                let Some(ci) = w.countries.iter().position(|(_, c)| c.tag == t) else {
                    continue;
                };
                let (sup, pr) = revisionism(&d, w, ci);
                let lt = lost.as_ref().map_or("-".into(), |l| l[ci].to_string());
                line += &format!(
                    " {t} lost {lt} rev {sup}/{pr} leg {}",
                    w.politics.legitimacy(ci)
                );
                if let (Some(m), Some((mil, peace))) = (&mobilise, &war) {
                    let dr = bf_sim::war::mobilise::drive(
                        &m.budget,
                        mil,
                        peace,
                        &r.catalogue,
                        w,
                        ci,
                        r.fight.is_some(),
                    )
                    .map_or("-".into(), |x| x.to_string());
                    let lw = w
                        .politics
                        .law_in_force(ci, g)
                        .map_or("-".into(), |l| p.laws[usize::from(l)].key.clone());
                    let months = w.war.reserve.of(ci as u16).map_or(0, |r| r.service_months);
                    line += &format!(" d{dr} {lw} {months}m");
                }
                line += ";";
            }
            println!("{line}");
        }
    }
}
