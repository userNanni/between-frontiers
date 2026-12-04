//! H8, the deviation tests (`docs/history-rails.pt-BR.md`, "O teste do desvio"), with the
//! starting rule `historical_pressure` on: one condition changed at the start, and the rule is
//! the direction of the change and the term that explains it, never a number to hit.
//!
//! Of the five of the table, three have their mechanism: Japan with oil of its own (H6), the land
//! reform in China and deposit insurance with a lender for the United States (the confidence,
//! C3). The other two wait for theirs: German reparations forgiven (no `debt` term in the German
//! interest yet) and no American aid in 1948 (no aid yet).

use std::path::PathBuf;

use bf_sim::agendas::dependence;
use bf_sim::data::GameData;
use bf_sim::econ::confidence::MarketConfidence;
use bf_sim::game::{GameCommand, GameWorld, Session, Switches};
use bf_sim::polity::{Pressure, PressureTerm};
use laplace_schelling::{Date, Fixed};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn data(rules: &str) -> GameData {
    GameData::load_with(&root(), rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

const AI: &str =
    "war,crisis,negotiation,ai_peace,ai_crisis,ai_join_war,ai_budget,ai_mobilise,ai_alliance";

/// The starting rule puts H2 to H7 on, by name and from `data/rules.ron` alike; off, none.
#[test]
fn the_starting_rule_switches_the_phase_on() {
    let on = Switches::parse("historical_pressure").unwrap();
    let alone = Switches {
        historical_pressure: true,
        ..Switches::default()
    };
    assert_eq!(alone.bundled(), on);
    for name in Switches::HISTORICAL_PRESSURE {
        assert!(
            Switches::parse(name).unwrap() != Switches::default(),
            "{name}"
        );
        let text = ron::to_string(&on).unwrap();
        assert!(text.contains(&format!("{name}:true")), "{name}: {text}");
    }
    let rules = data(&format!("{AI},historical_pressure")).rules();
    assert!(rules.history_entries.is_some());
    assert!(rules.history_pressure.is_some());
    assert!(rules.characters.is_some());
    let crisis = rules.ai_crisis.expect("ai_crisis");
    assert!(crisis.push.is_some() && crisis.agendas.is_some());
    let off = data(AI).rules();
    assert!(off.history_entries.is_none() && off.history_pressure.is_none());
    assert!(off.characters.is_none());
}

/// "Japão com acesso garantido a petróleo": the continental agenda holds while half the oil
/// comes from abroad and goes with oil of its own; the term on China and in the drive to rearm
/// goes with it.
#[test]
fn japan_with_oil_of_its_own() {
    let d = data(&format!("{AI},historical_pressure"));
    let g = d.agendas.clone().expect("loaded");
    let mut w = d.new_world();
    let (jap, chn) = (index(&w, "JAP"), index(&w, "CHN"));
    let oil = d.catalogue.good("crude_oil").unwrap();
    let m = &mut w.econ.markets[jap];
    m.demand[usize::from(oil)] = Fixed::from_int(100);
    m.net_import[usize::from(oil)] = Fixed::from_int(80);
    let mobilise = d.rules().ai_mobilise.expect("ai_mobilise");
    let before = (
        g.pairs(&g.active(&w))
            .get(&(jap as u16, chn as u16))
            .copied(),
        mobilise.agenda(&w, jap),
    );
    assert_eq!(before, (Some(200), 200));

    w.econ.markets[jap].net_import[usize::from(oil)] = Fixed::ZERO;
    assert_eq!(dependence(&w, jap, oil), 0);
    let after = (
        g.pairs(&g.active(&w))
            .get(&(jap as u16, chn as u16))
            .copied(),
        mobilise.agenda(&w, jap),
    );
    assert_eq!(after, (None, 0));
}

/// "Reforma agrária na China em 1930": with the reform in force the agrarian movement has no
/// cause left, its pressure is zero, and the historical pressure, which only multiplies the
/// margin there is, adds nothing to it. In the 1925 world the cause does not hold without the
/// reform either (its weakest condition is the landowners' share of income, below 350): the
/// direction shows once the calibration gives China its landlords (calibration).
#[test]
fn land_reform_in_china() {
    let d = data("historical_pressure");
    let p = d.politics.clone().expect("politics");
    let k = p.movement("agrarian_reform").unwrap();
    let reform = p.law("land_reform").unwrap();
    let run = |reformed: bool| {
        let mut s = Session::new(d.new_world(), 7, Date::new(1925, 1, 1), 1, Some(d.rules()));
        if reformed {
            s.submit(GameCommand::SetLaw {
                tag: "CHN".into(),
                law: reform as u16,
            });
        }
        s.sim.run_until(Date::new(1925, 1, 15));
        let w = s.world();
        let chn = index(w, "CHN");
        let st = w.politics.movements[chn][k];
        (st, w.history_pressure.factor(chn, k))
    };
    let (before, _) = run(false);
    let (after, history) = run(true);
    assert!(
        after.pressure <= before.pressure,
        "{} > {}",
        after.pressure,
        before.pressure
    );
    assert_eq!(after.pressure, 0);
    // Even at the full factor, a zero margin stays zero.
    let full = Pressure::new(after.weakest, 0, &after, history.max(1000));
    assert_eq!(full.total(), 0);
    assert!(
        !full
            .terms
            .iter()
            .any(|(t, v)| *t == PressureTerm::History && *v != 0)
    );
}

/// "Estados Unidos com seguro de depósito e emprestador desde 1925": the United States enact
/// deposit insurance in January 1925 (`banking_law`), and their central bank lends as a last
/// resort (no law for it yet: set on the market). The same scare of the households (−700, below
/// the run's −600) runs on the banks without them, and with them there is no run: the banks keep
/// lending, the households keep buying bonds and no deposit is lost. The term that explains the
/// shallower depression is the run's, absent.
#[test]
fn united_states_with_deposit_insurance_and_a_lender() {
    let d = data(&format!("{AI},confidence,banking_law,historical_pressure"));
    let p = d.politics.clone().expect("politics");
    let insurance = p.law("deposit_insurance").expect("banking_law") as u16;
    let run = |covered: bool| {
        let mut s = Session::new(d.new_world(), 7, Date::new(1925, 1, 1), 1, Some(d.rules()));
        if covered {
            s.submit(GameCommand::SetLaw {
                tag: "USA".into(),
                law: insurance,
            });
        }
        s.sim.run_until(Date::new(1925, 2, 2));
        let usa = index(s.world(), "USA");
        let w = s.sim.world_mut();
        assert!(
            !w.confidence.is_empty(),
            "the first month fills the confidence"
        );
        let c = &mut w.confidence.markets[usa];
        *c = MarketConfidence {
            household: -700,
            lender: covered,
            ..c.clone()
        };
        s.sim.run_until(Date::new(1925, 3, 2));
        s.world().confidence.markets[usa].clone()
    };
    let bare = run(false);
    let covered = run(true);
    assert!(!bare.insured && covered.insured);
    assert!(bare.run, "household {}", bare.household);
    assert_eq!(bare.effects.lending, Fixed::ZERO);
    assert_eq!(bare.effects.home_absorb, Fixed::ZERO);
    assert!(bare.effects.deposit_loss > Fixed::ZERO);
    assert!(!covered.run);
    assert!(covered.effects.lending > Fixed::ZERO);
    assert!(covered.effects.home_absorb > Fixed::ZERO);
    assert_eq!(covered.effects.deposit_loss, Fixed::ZERO);
}
