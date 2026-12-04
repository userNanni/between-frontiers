//! STUDY PROBE (not to merge): the China–Japan crises every five years.
//! `BF_RULES=<profile> cargo test --release -p bf-sim --test probe_chnjap -- --ignored --nocapture`

use std::collections::BTreeMap;
use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use laplace_schelling::Date;

fn tag(w: &GameWorld, i: u16) -> String {
    w.countries
        .iter()
        .nth(usize::from(i))
        .map_or("?".into(), |(_, c)| c.tag.clone())
}

#[test]
#[ignore]
fn probe_chnjap() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = GameData::load(&root).unwrap();
    let kw = *d.border_rules.state_ids.get("CHN-KWANTUNG").unwrap();
    let until: i32 = std::env::var("PROBE_UNTIL")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(2000);
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        4,
        Some(d.rules()),
    );
    let mut crises: BTreeMap<u32, String> = BTreeMap::new();
    let mut wars: BTreeMap<u32, String> = BTreeMap::new();
    let mut owner = String::new();
    let mut day = s.sim.clock().date;
    while day < Date::new(until, 1, 1) {
        day = Date::from_days(day.to_days() + 7);
        s.sim.run_until(day);
        let w = s.world();
        let pair = |a: u16, b: u16| {
            let (ta, tb) = (tag(w, a), tag(w, b));
            (ta == "CHN" && tb == "JAP") || (ta == "JAP" && tb == "CHN")
        };
        let o: Vec<String> = {
            let mut v: Vec<String> = w
                .econ
                .regions
                .iter()
                .filter(|r| r.state == kw)
                .map(|r| {
                    format!(
                        "{}{}",
                        tag(w, r.market),
                        if r.colony { "(col)" } else { "" }
                    )
                })
                .collect();
            v.sort();
            v.dedup();
            v
        };
        let o = o.join("+");
        if o != owner {
            println!("{day:?} KWANTUNG held by {o}");
            owner = o;
        }
        let mut now = BTreeMap::new();
        for k in &w.war.conflicts.crises {
            if !pair(k.by, k.target) {
                continue;
            }
            let kinds: Vec<String> = k
                .demand
                .clauses
                .iter()
                .map(|c| format!("{:?}", c.kind))
                .collect();
            let line = format!(
                "crisis {} {}→{} {:?} cb={} {}",
                k.id,
                tag(w, k.by),
                tag(w, k.target),
                k.stage,
                k.casus_belli,
                kinds.join("; ")
            );
            if crises.get(&k.id) != Some(&line) {
                println!("{day:?} {line}");
            }
            now.insert(k.id, line);
        }
        for id in crises.keys() {
            if !now.contains_key(id) {
                println!("{day:?} crisis {id} closed");
            }
        }
        crises = now;
        let mut nw = BTreeMap::new();
        for x in &w.war.conflicts.wars {
            let cj = x
                .side_a
                .iter()
                .any(|&a| x.side_b.iter().any(|&b| pair(a, b)));
            if !cj {
                continue;
            }
            let line = format!(
                "war {} {:?}→{:?} since {:?} crisis {}",
                x.id,
                x.side_a.iter().map(|&c| tag(w, c)).collect::<Vec<_>>(),
                x.side_b.iter().map(|&c| tag(w, c)).collect::<Vec<_>>(),
                x.since,
                x.crisis
            );
            if !wars.contains_key(&x.id) {
                println!("{day:?} {line}");
            }
            nw.insert(x.id, line);
        }
        for id in wars.keys() {
            if !nw.contains_key(id) {
                println!("{day:?} war {id} ended");
            }
        }
        wars = nw;
    }
}
