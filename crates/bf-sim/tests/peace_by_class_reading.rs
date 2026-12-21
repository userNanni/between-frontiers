//! 1a and 3b on screen (`war::by_class_reading`): what the army in peace by the class reads on
//! the last day of a year is what the next January does. The size the tick gives each country
//! is the target, held to a class's step either way and, with 3b, to the room the class leaves.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::Session;
use bf_sim::war::{Domain, by_class_reading, men};
use laplace_schelling::{Date, Fixed};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn land_men(s: &Session, mil: &bf_sim::war::Military, ci: usize) -> i64 {
    s.world().war.countries[ci]
        .formations
        .iter()
        .filter(|f| {
            mil.types[f.unit as usize].domain == Domain::Land
                && !f.called_up
                && !f.raised
                && !f.colonial
        })
        .map(|f| men(mil, f))
        .sum()
}

fn check(rules: &str) -> (usize, usize) {
    let d = GameData::load_with(&root(), rules).unwrap_or_else(|e| panic!("{e}"));
    let r = d.rules();
    let (mil, peace) = r.war.clone().expect("war data");
    assert!(peace.by_class.is_some(), "1a on");
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(r.clone()),
    );
    let n = s.world().war.countries.len();
    let (mut checked, mut moved) = (0, 0);
    for year in 1925..1931 {
        while s.clock().date < Date::new(year, 12, 31) {
            s.sim.step();
        }
        let read: Vec<_> = (0..n)
            .map(|ci| by_class_reading(s.world(), &mil, &peace, r.politics.as_deref(), ci, None))
            .collect();
        // The AI moves its law and its months in January too (`ai_mobilise`): the reading of
        // the last day holds for a country that changed neither, as the player's.
        let decided = |s: &Session| -> Vec<_> {
            (0..n)
                .map(|ci| {
                    let w = s.world();
                    let laws = w.politics.laws.get(ci).cloned();
                    let months = w
                        .war
                        .reserve
                        .of(ci as u16)
                        .map(|r| (r.service_months, r.serving_months));
                    (laws, months)
                })
                .collect()
        };
        let before = decided(&s);
        while s.clock().date < Date::new(year + 1, 1, 8) {
            s.sim.step();
        }
        let after = decided(&s);
        for (ci, x) in read.iter().enumerate() {
            let Some((here, p)) = x else {
                continue;
            };
            if before[ci] != after[ci] {
                continue;
            }
            let here_f = Fixed::from_int(*here);
            let mut up = here_f + p.step;
            if let Some(room) = p.room {
                up = up.min(here_f + Fixed::from_int(room));
            }
            let want = p
                .target
                .max(here_f - p.step)
                .min(up)
                .max(Fixed::ZERO)
                .to_int_floor();
            let got = land_men(&s, &mil, ci);
            // The tick scales the formations' elements by `target / here`: men round per
            // formation.
            let tolerance = (want / 1000).max(50);
            assert!(
                (got - want).abs() <= tolerance,
                "{rules}: country {ci}, January {}: read {want} (here {here}, {p:?}), got {got}",
                year + 1
            );
            checked += 1;
            if want != *here {
                moved += 1;
            }
        }
    }
    (checked, moved)
}

#[test]
fn the_reading_is_what_january_does() {
    let (checked, moved) = check("ai_budget,ai_mobilise,peace_army_by_class");
    assert!(checked > 100, "{checked} readings");
    assert!(moved > 0, "a law moved some army");
}

#[test]
fn the_reading_with_the_refill_is_what_january_does() {
    let (checked, moved) =
        check("ai_budget,ai_mobilise,reserve_cohorts,peace_army_by_class,peace_refill_by_class");
    assert!(checked > 100, "{checked} readings");
    assert!(moved > 0, "a law moved some army");
}
