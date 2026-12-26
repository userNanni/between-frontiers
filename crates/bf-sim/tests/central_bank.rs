//! The central bank by cause (DT1, `econ::bank`, `Switches::central_bank_by_cause`): the first
//! Januaries of a real world make autonomous exactly the banks on gold and out of war, a
//! save reads back equal, and off no bank carries a cause.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::delegation::{Lever, taken};
use bf_sim::econ::bank::Door;
use bf_sim::econ::gold::Regime;
use bf_sim::econ::money::CentralBank;
use bf_sim::game::{GameCommand, Session, Switches};
use bf_sim::save_format::{decode_world, encode_world};
use laplace_schelling::Date;

fn run(rules: &str) -> Session {
    let d = GameData::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap();
    let rules = d.rules_with(Switches::shipped().with(rules).unwrap());
    let mut s = Session::new(d.new_world(), 1925, Date::new(1925, 1, 1), 2, Some(rules));
    s.sim.run_until(Date::new(1926, 1, 3));
    s
}

#[test]
fn the_banks_on_gold_are_autonomous() {
    let s = run("payments_settle,gold_standard,central_bank_by_cause");
    let w = s.world();
    let mut open = 0;
    for (mi, m) in w.econ.markets.iter().enumerate() {
        let CentralBank::ByCause(cause) = m.money.bank else {
            panic!("market {mi} is not under the rule");
        };
        let gold = w.gold.countries[mi].regime == Regime::Gold;
        let war = bf_sim::war::budget::at_war(w, mi);
        assert_eq!(cause.door == Door::Gold, gold && !war, "market {mi}");
        assert_eq!(m.money.subordinate(2025), cause.door == Door::Closed);
        assert_eq!(m.money.autonomous_since > 0, cause.door != Door::Closed);
        open += usize::from(cause.door == Door::Gold);
    }
    assert!(open > 0, "somebody is on gold in 1926");
    // What each country's monthly report shows is not saved, so the saves are compared.
    let saved = encode_world(w, None).unwrap();
    let back = decode_world(&saved).unwrap();
    assert_eq!(encode_world(&back, None).unwrap(), saved);
    for (read, kept) in back.econ.markets.iter().zip(&w.econ.markets) {
        assert_eq!(read.money, kept.money);
    }
}

#[test]
fn off_no_bank_has_a_cause() {
    let s = run("payments_settle,gold_standard");
    for m in &s.world().econ.markets {
        assert_eq!(m.money.bank, CentralBank::Historical);
    }
    // The variant is the enum's last: a world of version 101 reads as it was written.
    let mut w = s.world().clone();
    // What is kept only to be shown (110) is not empty: the armies of January.
    w.records = Default::default();
    let saved = encode_world(&w, None).unwrap();
    let mut old = saved.clone();
    old[4..8].copy_from_slice(&101u32.to_le_bytes());
    let back = decode_world(&old).unwrap();
    assert_eq!(encode_world(&back, None).unwrap(), saved);
}

#[test]
fn a_bank_under_the_rule_is_the_folders_and_comes_back_to_the_rule() {
    let mut s = run("payments_settle,gold_standard,central_bank_by_cause,folder_delegation");
    let ruled = |s: &Session, ci: usize| {
        let bank = s.world().econ.markets[ci].money.bank;
        matches!(bank, CentralBank::ByCause(_)).then_some(bank)
    };
    let banks = s.world().econ.markets.len();
    assert!((0..banks).all(|ci| !taken(s.world(), ci, Lever::CentralBank)));
    let on_gold = |c: &CentralBank| matches!(c, CentralBank::ByCause(c) if c.door == Door::Gold);
    let ci = (0..banks)
        .find(|&ci| ruled(&s, ci).is_some_and(|b| on_gold(&b)))
        .expect("somebody is on gold in 1926");
    let tag = s.world().countries.iter().nth(ci).unwrap().1.tag.clone();
    let back = GameCommand::ReturnLever {
        tag: tag.clone(),
        lever: Lever::CentralBank,
    };

    // Handing back what was never taken leaves the door as January left it.
    let january = ruled(&s, ci);
    s.submit(back.clone());
    s.sim.run_until(Date::new(1926, 1, 5));
    assert_eq!(ruled(&s, ci), january);

    s.submit(GameCommand::SetCentralBank {
        tag,
        bank: CentralBank::Autonomous,
    });
    s.sim.run_until(Date::new(1926, 1, 7));
    assert!(taken(s.world(), ci, Lever::CentralBank));

    s.submit(back);
    s.sim.run_until(Date::new(1926, 1, 9));
    assert!(!taken(s.world(), ci, Lever::CentralBank));
    let money = &s.world().econ.markets[ci].money;
    assert!(matches!(money.bank, CentralBank::ByCause(c) if c.door == Door::Closed));
    assert!(money.subordinate(1926));
}
