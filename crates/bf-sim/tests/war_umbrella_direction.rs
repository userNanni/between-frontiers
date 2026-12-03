//! NU1 (switch `umbrella_direction`, the owner, 2026-12-03): in the war a country declares, or
//! the crisis where it demands, the bomb of an ally that only defends it does not count in the
//! balance; only the allies that would join its attack do. The umbrella (N9) holds for the side
//! attacked. The AI reads the same balance (`shadow::escalation_chance`). The case of #525:
//! Poland demands of the Soviet Union under the American umbrella.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use bf_sim::treaty::{Agreement, AgreementStatus, Clause, ClauseKind, Side};
use bf_sim::war::Formation;
use bf_sim::war::balance::{balance, balance_by};
use bf_sim::war::nuclear::Rung;
use laplace_schelling::Fixed;

fn data(on: bool) -> &'static GameData {
    static OFF: OnceLock<GameData> = OnceLock::new();
    static ON: OnceLock<GameData> = OnceLock::new();
    let rules = if on {
        "war,forces,crisis,umbrella_direction"
    } else {
        "war,forces,crisis"
    };
    (if on { &ON } else { &OFF }).get_or_init(|| {
        GameData::load_with(
            &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."),
            rules,
        )
        .unwrap_or_else(|e| panic!("{e}"))
    })
}

fn mil(on: bool) -> Arc<bf_sim::war::Military> {
    data(on).rules().war.expect("the war rules").0
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

/// The case of #525: the United States (600 thermonuclear warheads on 300 bombers, tested)
/// defend Poland by agreement; the Soviet Union holds 40 warheads on 20 bombers. With
/// `offence`, the United States also join a war Poland starts.
fn world(on: bool, offence: bool) -> GameWorld {
    let m = mil(on);
    let mut w = data(on).new_world();
    for (tag, key, g, n) in [
        ("USA", "nuclear_warhead", 1, 600),
        ("USA", "strategic_bomber", 0, 300),
        ("SOV", "nuclear_warhead", 0, 40),
        ("SOV", "strategic_bomber", 0, 20),
    ] {
        let c = usize::from(index(&w, tag));
        w.war.countries[c].formations.push(Formation {
            unit: m.unit(key).unwrap(),
            generation: g,
            elements: Fixed::from_int(n),
            colonial: false,
            called_up: false,
            equipment: Vec::new(),
            training: Fixed::ONE,
            raised: true,
        });
    }
    let usa = index(&w, "USA");
    w.war.nuclear.tested.push(usa);
    w.war.nuclear.tested.sort_unstable();
    let clause = |kind| Clause {
        kind,
        giver: Side::Senior,
        receiver: Side::Junior,
        until: None,
        note: None,
    };
    let mut kept = vec![clause(ClauseKind::Defence)];
    if offence {
        kept.push(clause(ClauseKind::Offence {
            against: Vec::new(),
        }));
    }
    w.treaties.sign(Agreement {
        id: 0,
        key: "test_umbrella".into(),
        side_a: vec!["USA".into()],
        side_b: vec!["POL".into()],
        signed: 1924,
        term_years: None,
        notice_years: 0,
        kept,
        status: AgreementStatus::InForce,
    });
    w
}

/// Poland's side as Poland reads it in a war `attacker` opens: (warheads, allies, ceiling).
fn poland(on: bool, w: &GameWorld, attacker: &str) -> (u64, Vec<u16>, Rung) {
    let m = mil(on);
    let (pol, sov) = (index(w, "POL"), index(w, "SOV"));
    let b = balance_by(&m, w, pol, sov, Some(pol), Some(index(w, attacker))).expect("a balance");
    (
        b.sides[0].warheads,
        b.sides[0].protectors.clone(),
        b.limits.ceiling[0],
    )
}

#[test]
fn the_umbrella_holds_for_the_side_attacked_only() {
    for on in [false, true] {
        let w = world(on, false);
        let usa = index(&w, "USA");
        let (attack, attacked) = (poland(on, &w, "POL"), poland(on, &w, "SOV"));
        let chance =
            bf_sim::shadow::escalation_chance(&mil(on), &w, index(&w, "POL"), index(&w, "SOV"), 52);
        eprintln!(
            "umbrella_direction {on}: Poland demands: {} warheads, allies {:?}, ceiling {:?}, \
             escalation {chance} per mille; the Soviet Union attacks: {} warheads, allies {:?}, \
             ceiling {:?}",
            attack.0, attack.1, attack.2, attacked.0, attacked.1, attacked.2
        );
        // Attacked, Poland is under the American umbrella either way.
        assert!(attacked.1.contains(&usa));
        assert_eq!(attacked.0, 600);
        if on {
            // Demanding, the American bomb that only defends it does not count.
            assert!(!attack.1.contains(&usa));
            assert_eq!(attack.0, 0);
            assert_eq!(chance, 0, "one side nuclear: no escalation risk");
        } else {
            assert!(attack.1.contains(&usa));
            assert_eq!(attack.0, 600);
            assert!(chance > 0);
        }
        // `balance` reads the first country as the attacker.
        let m = mil(on);
        let (pol, sov) = (index(&w, "POL"), index(&w, "SOV"));
        assert_eq!(
            balance(&m, &w, pol, sov, Some(pol)).map(|b| b.sides[0].warheads),
            Some(attack.0)
        );
    }
}

/// With an offence clause the United States join Poland's attack: their bomb counts again.
#[test]
fn an_ally_that_joins_the_attack_counts() {
    let w = world(true, true);
    let usa = index(&w, "USA");
    let (warheads, allies, _) = poland(true, &w, "POL");
    assert!(allies.contains(&usa));
    assert_eq!(warheads, 600);
}
