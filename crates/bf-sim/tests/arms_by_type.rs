//! Treaty caps by type of arms (switch `arms_by_type`, off; docs/war.pt-BR.md, "Limites de armas
//! por tipo nos tratados"): tanks, military aircraft and submarines as categories of
//! `arms_limit`, and Versailles's bans on them; the caps in force (the owner's AL1–AL4, AL6, AL7):
//! the player's orders cut to the cap unless confirmed, the breach each month, the denunciation.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, Session};
use bf_sim::treaty::ArmsCategory;
use bf_sim::treaty::BreachCause;
use bf_sim::war::ai_orders::{caps, holdings, orders};
use laplace_schelling::{Date, Fixed};

fn data(on: bool) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, if on { "arms_by_type" } else { "" })
        .unwrap_or_else(|e| panic!("{e}"))
}

const BY_TYPE: [ArmsCategory; 3] = [
    ArmsCategory::Armor,
    ArmsCategory::Aircraft,
    ArmsCategory::Submarines,
];

fn germany_played(d: &GameData) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "GER".into() });
    s
}

fn order_tanks(s: &mut Session) {
    s.submit(GameCommand::OrderForces {
        tag: "GER".into(),
        unit: "armor".into(),
        elements: 2,
        colonial: false,
    });
}

fn armor_ordered(s: &Session) -> Fixed {
    let w = s.world();
    let gi = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "GER")
        .unwrap();
    w.war.countries[gi]
        .queue
        .iter()
        .filter(|o| o.unit == "armor")
        .map(|o| o.ordered)
        .sum()
}

/// Off, Versalhes caps Germany's men only, as before; on, it also bans tanks, military aircraft
/// and submarines (arts. 171, 198, 191).
#[test]
fn versailles_bans_tanks_aircraft_and_submarines() {
    for on in [false, true] {
        let d = data(on);
        let w = d.new_world();
        let ger = caps(&w, "GER");
        assert!(ger.contains(&(ArmsCategory::Army, 100_000)), "{ger:?}");
        for cat in BY_TYPE {
            let capped = ger.iter().any(|&(k, max)| k == cat && max == 0);
            assert_eq!(capped, on, "{cat:?} ({on}): {ger:?}");
        }
        // No one else gets a cap by type from the 1925 treaties.
        let gbr = caps(&w, "GBR");
        assert!(gbr.iter().all(|(k, _)| !k.by_type()), "{gbr:?}");
    }
}

/// Germany of 1925 starts within the bans (the conference): no tank, aircraft or submarine in
/// `forces.ron`. And the AI orders none of them.
#[test]
fn germany_starts_within_the_bans_and_the_ai_orders_none() {
    let d = data(true);
    let w = d.new_world();
    let mil = d.rules().war.unwrap().0;
    let gi = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "GER")
        .unwrap();
    let cw = &w.war.countries[gi];
    for cat in BY_TYPE {
        assert_eq!(holdings(&mil, cw, cat), Fixed::ZERO, "{cat:?}");
    }
    let m = &w.econ.markets[gi];
    let ger = caps(&w, "GER");
    let list = orders(
        &mil,
        cw,
        m.gdp_last_year / 10,
        (500, 500),
        &ger,
        &m.price,
        &|_| Some(0),
    );
    for o in &list {
        let t = mil.unit(&o.unit).unwrap();
        let ty = &mil.types[t as usize];
        let cat = bf_sim::war::ai_orders::category(&ty.key, ty.domain);
        assert!(
            !cat.is_some_and(|c| c.by_type()),
            "Germany orders {} under the ban",
            o.unit
        );
    }
    assert!(!list.is_empty(), "it still orders ships the treaty allows");
}

/// AL3: honouring is the default. Germany, played, orders tanks under the ban: the order is cut to
/// the cap (none). Confirming the breach first (the second step), the order stands.
#[test]
fn a_players_order_above_the_cap_is_cut_unless_confirmed() {
    let d = data(true);
    let mut honour = germany_played(&d);
    order_tanks(&mut honour);
    honour.sim.run_until(Date::new(1925, 1, 20));
    assert_eq!(armor_ordered(&honour), Fixed::ZERO, "cut to the ban");
    let mut breach = germany_played(&d);
    breach.submit(GameCommand::AllowArmsBreach {
        tag: "GER".into(),
        category: ArmsCategory::Armor,
    });
    order_tanks(&mut breach);
    breach.sim.run_until(Date::new(1925, 1, 20));
    assert_eq!(
        armor_ordered(&breach),
        Fixed::from_int(2),
        "the confirmed order stands"
    );
}

/// AL4: forces in service above a cap break the clause, each month, worth a thousandth of the
/// breaker's GDP; the other signatories get a cause against it.
#[test]
fn forces_above_the_cap_break_the_clause() {
    let d = data(true);
    let mut w = d.new_world();
    let mil = d.rules().war.unwrap().0;
    let rules = d.rules().arms.expect("arms.ron");
    let gi = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "GER")
        .unwrap();
    assert!(
        bf_sim::war::arms::breaches(&rules, &mil, &w).is_empty(),
        "1925 within the bans"
    );
    // A battalion of tanks in service.
    let armor = mil.unit("armor").unwrap();
    let mut f = w.war.countries[gi].formations[0].clone();
    f.unit = armor;
    f.elements = Fixed::ONE;
    w.war.countries[gi].formations.push(f);
    let list = bf_sim::war::arms::breaches(&rules, &mil, &w);
    assert!(!list.is_empty());
    let gdp = w.econ.markets[gi].gdp_last_year;
    for (_, _, by, value) in &list {
        assert_eq!(by, "GER");
        assert_eq!(*value, gdp.mul_ratio(1, 1000));
    }
}

/// AL6: denouncing drops Germany's caps by type at once; the week's step records a breach of each
/// clause, worth twelve months above the cap.
#[test]
fn denouncing_drops_the_caps_and_breaks_each_clause() {
    let d = data(true);
    let mut s = germany_played(&d);
    let w = s.world();
    let versailles = w
        .treaties
        .agreements
        .iter()
        .find(|a| {
            a.kept.iter().any(|c| match &c.kind {
                bf_sim::treaty::ClauseKind::ArmsLimit { caps } => caps
                    .iter()
                    .any(|x| x.party == "GER" && x.category.by_type()),
                _ => false,
            })
        })
        .map(|a| a.id)
        .expect("Versailles");
    s.submit(GameCommand::DenounceArms {
        tag: "GER".into(),
        agreement: versailles,
    });
    s.sim.run_until(Date::new(1925, 1, 20));
    let w = s.world();
    assert!(
        caps(w, "GER").iter().all(|(k, _)| !k.by_type()),
        "the caps by type fell"
    );
    assert!(
        caps(w, "GER").contains(&(ArmsCategory::Army, 100_000)),
        "the men's cap stays"
    );
    let denounced: Vec<_> = w
        .treaties
        .breaches
        .iter()
        .filter(|b| b.by == "GER" && b.cause == BreachCause::Denounced)
        .collect();
    assert!(!denounced.is_empty());
    assert!(denounced.iter().all(|b| b.value.is_positive()));
    assert!(w.arms.denounced.is_empty(), "priced and cleared");
}
