//! CV1, the men the economy keeps (switch `essential_men`, off, with `call_up_from_all`;
//! docs/war.pt-BR.md, "O teto da convocação (CV1)"): a mobilization stops with 600 per mille of
//! the men of service age in uniform, and those not called stay in the reserve.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::Session;
use laplace_schelling::{Date, Fixed};

/// France mobilized with a reserve far above its men: the metropole's men in uniform, the reserve
/// and the men of 18 to 45, on each date.
fn run(rules: &str, dates: &[Date]) -> Vec<(i64, i64, i64)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    let mil = d.war.as_ref().unwrap().military.clone();
    let mut w = d.new_world();
    let fra = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "FRA")
        .unwrap();
    w.war.countries[fra].mobilized = true;
    w.war.countries[fra].reserve = 30_000_000;
    let mut s = Session::new(w, 1925, Date::new(1925, 2, 1), 2, Some(d.rules()));
    let rules_of = d.rules();
    let mut out = Vec::new();
    for &date in dates {
        s.sim.run_until(date);
        let w = s.world();
        let c = &w.war.countries[fra];
        let men: Fixed = c
            .formations
            .iter()
            .filter(|f| !f.colonial)
            .map(|f| f.elements * i64::from(mil.spec(f.unit, f.generation as usize).men))
            .sum();
        // Five-year groups, half of them men: two fifths of 15 to 19, all of 20 to 44.
        let of_age: i64 = w
            .econ
            .regions
            .iter()
            .enumerate()
            .filter(|(_, r)| usize::from(r.market) == fra && !r.colony)
            .map(|(i, _)| {
                let a = &w.demography.ages[i];
                a[3] / 5 + a[4..9].iter().sum::<i64>() / 2
            })
            .sum();
        // The screen reads the ceiling the call-up stopped at.
        let room = bf_sim::war::call_up_reading(w, &mil, &rules_of.war.as_ref().unwrap().1, fra);
        let both = rules.contains("call_up_from_all") && rules.contains("essential_men");
        assert_eq!(room.is_some(), both, "{rules}");
        if let Some(r) = room {
            assert_eq!(r.uniform as i64, men.to_int_round());
            let at_work = r.at_work() * 1000 / r.of_age;
            assert!(r.full() && (399..=400).contains(&at_work), "{r:?}");
        }
        out.push((men.to_int_round(), c.reserve as i64, of_age));
    }
    out
}

#[test]
fn the_call_up_leaves_two_in_five_men_at_work() {
    let dates = [Date::new(1925, 6, 1), Date::new(1925, 12, 1)];
    let on = run("war,forces,call_up_from_all,essential_men", &dates);
    let off = run("war,forces,call_up_from_all", &dates);
    // Alone the switch does nothing: the call-up has no ceiling to lower.
    let alone = run("war,forces,essential_men", &dates[..1]);
    println!("in uniform, reserve, of age: on {on:?}\noff {off:?}\nalone {alone:?}");
    for (men, reserve, of_age) in on {
        let share = men * 1000 / of_age;
        assert!((590..=602).contains(&share), "{share} per mille in uniform");
        assert!(reserve > 20_000_000, "the rest stays in the reserve");
    }
    assert!(off[0].0 * 1000 / off[0].2 > 950, "{:?}", off[0]);
    assert!(alone[0].0 > alone[0].2, "{:?}", alone[0]);
}
