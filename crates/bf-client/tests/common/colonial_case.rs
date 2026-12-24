//! A colonial war to show the resettlement with: Britain, played, and Malaya in revolt, put in
//! by hand as `bf-sim/tests/war_colonial.rs` does (the states the garrison does not hold secede,
//! and the revolt goes into the history); a week on, the colonial war is open
//! (`tests/resettle_decision.rs`, `tests/shots_resettle.rs`).

use std::collections::BTreeSet;

use bf_sim::borders::independence::{How, Record};
use bf_sim::borders::{Operation, Terms};
use bf_sim::game::{GameCommand, Session};
use laplace_schelling::calendar::Date;

/// The session, a week into the colonial war, and the Malay regions Britain kept.
pub fn malaya(d: &bf_sim::data::GameData) -> (Session, Vec<u32>) {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "GBR".into() });
    s.sim.run_until(Date::new(1925, 2, 3));
    let k = d
        .rules()
        .fight
        .as_ref()
        .and_then(|f| f.colonial.clone())
        .expect("the colonial rules");
    let w = s.world();
    let owner = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "GBR")
        .unwrap() as u16;
    let states: BTreeSet<u16> = k.candidates["MYS"].iter().copied().collect();
    let regions: Vec<u32> = w
        .econ
        .regions
        .iter()
        .enumerate()
        .filter(|(_, r)| states.contains(&r.state) && r.market == owner)
        .map(|(i, _)| i as u32)
        .collect();
    let (kept, released) =
        bf_sim::war::colonial::partition(w, &regions, &k.coastal, k.rules.garrison, false);
    let key = |r: u32| {
        let id = w.econ.regions[r as usize].state;
        d.border_rules
            .state_ids
            .iter()
            .find(|(_, v)| **v == id)
            .map(|(k, _)| k.clone())
            .unwrap()
    };
    let states: Vec<String> = released.iter().map(|&r| key(r)).collect();
    s.submit(GameCommand::Borders {
        op: Operation::Secede {
            from: "GBR".into(),
            states,
            tag: "MYS".into(),
            overlord: None,
            signatories: Vec::new(),
            terms: Terms::default(),
        },
    });
    s.sim.step();
    s.sim.world_mut().independence.history.push(Record {
        date: Date::new(1925, 2, 4),
        unit: "MYS".into(),
        owner,
        how: How::Revolt,
    });
    for _ in 0..7 {
        s.sim.step();
    }
    (s, kept)
}
