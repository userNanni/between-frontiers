//! FN6 (switch `officer_school`): the staff school as a line of the military budget
//! (`docs/war.pt-BR.md`, "Escola de estado-maior"). The government fixes a share of its military
//! budget for the school, bought in services before the rest; the class of each year comes out
//! as fast as that share over the reference (up to `max_speed`), and an army without a recorded
//! tradition founds one.

use std::path::PathBuf;
use std::sync::OnceLock;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use laplace_schelling::{Date, Fixed};

fn data(on: bool) -> &'static GameData {
    static OFF: OnceLock<GameData> = OnceLock::new();
    static ON: OnceLock<GameData> = OnceLock::new();
    let rules = if on {
        "war,forces,crisis,officer_school"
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

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

/// A world whose French schools teach the new doctrine (`armored_warfare` made), with France's
/// school at `share` (`None`: the rule), run to `until`.
fn france(on: bool, share: Option<u16>, until: Date) -> Session {
    let d = data(on);
    let mut w = d.new_world();
    let fra = usize::from(index(&w, "FRA"));
    let tree = d.tree.as_ref().unwrap();
    let t = tree.tech("armored_warfare").unwrap();
    w.research.stage[fra][t] = bf_sim::research::Stage::Industrial;
    let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
    if share.is_some() {
        s.submit(GameCommand::SetOfficerSchool {
            tag: "FRA".into(),
            share,
        });
    }
    s.sim.run_until(until);
    s
}

fn intent(s: &Session, tag: &str) -> Fixed {
    let c = index(s.world(), tag);
    s.world()
        .war
        .fighting
        .doctrine_of(c)
        .map(|d| d.intent)
        .expect("the army's doctrine")
}

fn services(s: &Session, tag: &str) -> Fixed {
    let d = data(true);
    let g = d.catalogue.good("services").unwrap();
    s.world().war.countries[usize::from(index(s.world(), tag))]
        .orders
        .iter()
        .filter(|(x, _)| *x == g)
        .map(|(_, q)| *q)
        .sum()
}

/// Off, the rule has no school: the share is kept and does nothing.
#[test]
fn off_the_share_does_nothing() {
    let d = data(false);
    let mil = d.rules().war.expect("war").0;
    assert!(mil.rules.command.school.is_none());
    let until = Date::new(1927, 2, 10);
    let rule = france(false, None, until);
    let fixed = france(false, Some(60), until);
    assert_eq!(intent(&rule, "FRA"), intent(&fixed, "FRA"));
    assert_eq!(services(&rule, "FRA"), services(&fixed, "FRA"));
}

/// On, the school buys services out of the military budget before the rest.
#[test]
fn the_school_buys_services_from_the_budget() {
    let until = Date::new(1925, 1, 20);
    let rule = france(true, None, until);
    let fixed = france(true, Some(60), until);
    assert!(
        services(&fixed, "FRA") > services(&rule, "FRA"),
        "{:?} against {:?}",
        services(&fixed, "FRA"),
        services(&rule, "FRA")
    );
}

/// The class comes out at the rule's pace at the reference share (20 ‰), three times as fast
/// at 60 ‰ (the most), and not at all with nothing in the school.
#[test]
fn the_share_sets_the_pace() {
    let until = Date::new(1927, 2, 10);
    // From France's tradition of 1925 (200 ‰): the class of January 1925 already goes by the
    // share.
    let gain =
        |share: Option<u16>| intent(&france(true, share, until), "FRA") - Fixed::from_ratio(1, 5);
    let (rule, reference, triple, beyond, none) = (
        gain(None),
        gain(Some(20)),
        gain(Some(60)),
        gain(Some(200)),
        gain(Some(0)),
    );
    eprintln!("gains: rule {rule:?}, 20 {reference:?}, 60 {triple:?}, 200 {beyond:?}, 0 {none:?}");
    assert!(rule.is_positive());
    assert_eq!(reference, rule);
    assert!(
        triple > rule * Fixed::from_int(2),
        "{triple:?} against {rule:?}"
    );
    assert_eq!(beyond, triple, "max_speed caps the pace");
    assert_eq!(none, Fixed::ZERO);
}

/// Poland has no recorded tradition: funding a school founds one, from the corps it has (half
/// its people's schooling), and its reading no longer says "no tradition".
#[test]
fn an_army_without_a_tradition_founds_a_school() {
    let d = data(true);
    let mil = d.rules().war.expect("war").0;
    let reading = |s: &Session| {
        bf_sim::war::army::army_reading(
            s.world(),
            &mil,
            d.politics.as_deref(),
            d.tree.as_deref(),
            &[],
            usize::from(index(s.world(), "POL")),
            s.clock().date.to_days(),
        )
    };
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.sim.run_until(Date::new(1925, 2, 10));
    let before = reading(&s);
    assert!(!before.tradition);
    s.submit(GameCommand::SetOfficerSchool {
        tag: "POL".into(),
        share: Some(20),
    });
    s.sim.run_until(Date::new(1925, 3, 10));
    let pol = index(s.world(), "POL");
    let kept = *s.world().war.fighting.doctrine_of(pol).unwrap();
    assert!(kept.tradition);
    let after = reading(&s);
    assert!(after.tradition);
    assert!(after.inputs.officer_education.is_positive());
    // The founded school starts from the corps it had.
    let diff = (after.inputs.officer_education - before.inputs.officer_education).abs();
    assert!(diff < Fixed::from_ratio(1, 100), "{diff:?}");
}
