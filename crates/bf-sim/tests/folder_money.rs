//! The money folder's levers (`delegation`, docs/delegation.pt-BR.md, `Switches::folder_delegation`):
//! a lever taken and handed back the same day leaves the world as it was, an autonomous central
//! bank sets its own rate and keeps the government's aside, and without a rate fixed the switch
//! changes nothing.

use std::path::PathBuf;
use std::sync::OnceLock;

use bf_sim::data::GameData;
use bf_sim::delegation::{Lever, taken};
use bf_sim::econ::gold::Posture;
use bf_sim::econ::money::{CentralBank, pct};
use bf_sim::game::{GameCommand, Session, Switches};
use laplace_schelling::Date;

/// The first economy week has run by this date: the gold standard and the capital are laid out.
const START: Date = Date::new(1925, 1, 12);
const TAG: &str = "USA";

fn data() -> &'static GameData {
    static DATA: OnceLock<GameData> = OnceLock::new();
    DATA.get_or_init(|| {
        GameData::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
    })
}

fn session(delegation: bool) -> Session {
    let d = data();
    let mut switches = Switches::shipped()
        .with("payments_settle,gold_standard,capital_follows_rate")
        .unwrap();
    switches.folder_delegation = delegation;
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules_with(switches)),
    );
    s.sim.run_until(START);
    s
}

fn country(s: &Session) -> usize {
    s.world()
        .countries
        .iter()
        .position(|(_, c)| c.tag == TAG)
        .unwrap()
}

/// The command that takes each lever, at a value the rule would not give.
fn take(lever: Lever) -> GameCommand {
    let tag = TAG.to_owned();
    match lever {
        Lever::CentralBank => GameCommand::SetCentralBank {
            tag,
            bank: CentralBank::Autonomous,
        },
        Lever::PolicyRate => GameCommand::SetPolicyRate {
            tag,
            rate: Some(300),
        },
        Lever::Issuance => GameCommand::SetIssuance {
            tag,
            shares: Some([500, 250, 250]),
        },
        Lever::GoldPosture => GameCommand::SetGoldPosture {
            tag,
            posture: Posture::Devalue,
        },
        Lever::CapitalControls => GameCommand::SetCapitalControls { tag, on: true },
        Lever::GoodsTariffs | Lever::PartnerTariffs => {
            unreachable!("the trade folder's, in folder_trade.rs")
        }
    }
}

fn give_back(lever: Lever) -> GameCommand {
    GameCommand::ReturnLever {
        tag: TAG.to_owned(),
        lever,
    }
}

const LATER: Date = Date::new(1925, 2, 9);

#[test]
fn a_lever_taken_and_handed_back_the_same_day_leaves_the_world_as_it_was() {
    let mut untouched = session(true);
    // The store of levers grows to the first country that writes one, and the hash reads its
    // length: here the rule is written over the rule.
    untouched.submit(GameCommand::SetIssuance {
        tag: TAG.to_owned(),
        shares: None,
    });
    untouched.sim.run_until(LATER);
    let mut s = session(true);
    let ci = country(&s);
    for lever in Lever::MONEY {
        s.submit(take(lever));
        s.submit(give_back(lever));
    }
    s.sim.run_until(LATER);
    for lever in Lever::MONEY {
        assert!(!taken(s.world(), ci, lever), "{lever:?}");
    }
    assert_eq!(s.state_hash(), untouched.state_hash());
}

#[test]
fn a_lever_taken_stays_until_it_is_handed_back() {
    let mut s = session(true);
    let ci = country(&s);
    for lever in Lever::MONEY {
        s.submit(take(lever));
    }
    let week = |d: Date| Date::from_days(d.to_days() + 7);
    s.sim.run_until(week(START));
    for lever in Lever::MONEY {
        assert!(taken(s.world(), ci, lever), "{lever:?}");
    }
    // One goes back; the others stay.
    s.submit(give_back(Lever::CapitalControls));
    s.sim.run_until(week(week(START)));
    for lever in Lever::MONEY {
        assert_eq!(
            taken(s.world(), ci, lever),
            lever != Lever::CapitalControls,
            "{lever:?}"
        );
    }
    assert!(!s.world().capital.controls[ci], "the folder opened them");
}

#[test]
fn an_autonomous_bank_sets_its_own_rate_and_keeps_the_governments_aside() {
    let rate = |s: &Session, ci: usize| s.world().econ.markets[ci].money.policy_rate;
    for delegation in [false, true] {
        let mut s = session(delegation);
        let ci = country(&s);
        s.submit(take(Lever::CentralBank));
        s.submit(take(Lever::PolicyRate));
        s.sim.run_until(LATER);
        // Off, the government's 30 % holds with any bank.
        assert_eq!(rate(&s, ci) == pct(300), !delegation, "{delegation}");
        assert_eq!(
            s.world().econ.markets[ci].money.rate_command,
            Some(pct(300)),
            "the choice is kept"
        );
        // Answering to the treasury again, the bank follows the rate the government had chosen.
        s.submit(GameCommand::SetCentralBank {
            tag: TAG.to_owned(),
            bank: CentralBank::Subordinate,
        });
        s.sim.run_until(Date::new(1925, 2, 23));
        assert_eq!(rate(&s, ci), pct(300), "{delegation}");
    }
}

#[test]
fn without_a_rate_fixed_the_switch_changes_nothing() {
    let run = |delegation| {
        let mut s = session(delegation);
        s.sim.run_until(LATER);
        s.state_hash()
    };
    assert_eq!(run(false), run(true));
}
