//! D1, the demobilization in installments (switch `demob_follows_war`, off; docs/war.pt-BR.md,
//! "A desmobilização em parcelas"): the reservists a mobilization called up go home in equal
//! installments a month over `demob.months` (3), the economy's soldiers are placed again every
//! week men are called up, and the soldier pop follows them within the month. Off, they all went
//! back in one week and the pop followed a tenth of the gap a month.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::Session;
use laplace_schelling::Date;

/// Switzerland's called-up men (elements × 1000), its soldiers placed in the economy, and its
/// soldier pop's workers.
fn swiss(s: &Session, che: usize) -> (i64, i64, i64) {
    let w = s.world();
    let called: i64 = w.war.countries[che]
        .formations
        .iter()
        .filter(|f| f.called_up)
        .map(|f| (f.elements * 1000).to_int_round())
        .sum();
    let mine = || {
        w.econ
            .regions
            .iter()
            .enumerate()
            .filter(|(_, r)| r.market as usize == che)
    };
    let placed: i64 = mine().map(|(i, _)| w.war.soldiers[i]).sum();
    let pop: i64 = mine()
        .map(|(_, r)| bf_sim::econ::workers(r.pops[bf_sim::econ::prof::SOLDIER].size))
        .sum();
    (called, placed, pop)
}

/// Switzerland (500 000 militiamen in reserve in 1925) mobilized from 1 January 1925 and demobilized on 1 March: its numbers on each date.
fn run(on: bool, dates: &[Date]) -> Vec<(i64, i64, i64)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let rules = if on {
        "war,forces,demob_follows_war"
    } else {
        "war,forces"
    };
    let d = GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    let mut w = d.new_world();
    let che = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "CHE")
        .unwrap();
    w.war.countries[che].mobilized = true;
    let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
    s.sim.run_until(Date::new(1925, 3, 1));
    s.sim.world_mut().war.countries[che].mobilized = false;
    let mut out = vec![swiss(&s, che)];
    for &d in dates {
        s.sim.run_until(d);
        out.push(swiss(&s, che));
    }
    out
}

#[test]
fn the_reservists_go_home_in_three_installments() {
    let dates = [
        Date::new(1925, 3, 10),
        Date::new(1925, 4, 10),
        Date::new(1925, 5, 10),
        Date::new(1925, 6, 10),
        Date::new(1925, 7, 20),
    ];
    let off = run(false, &dates);
    let on = run(true, &dates);
    println!("called, placed, pop on 1 Mar, 10 Mar, 10 Apr, 10 May, 10 Jun, 20 Jul");
    println!("off {off:?}");
    println!("on  {on:?}");
    let peak = on[0].0;
    assert!(peak > 400_000, "Switzerland called up {peak}");
    assert_eq!(off[0].0, peak);
    // Off: all home in the first week.
    assert_eq!(off[1].0, 0);
    // On: none in the week the installment is fixed, then a third a month.
    assert_eq!(on[1].0, peak);
    let step = (peak + 2) / 3;
    let near = |a: i64, b: i64| (a - b).abs() <= peak / 1000;
    assert!(near(on[2].0, peak - step), "{} vs {}", on[2].0, peak - step);
    assert!(
        near(on[3].0, peak - 2 * step),
        "{} vs {}",
        on[3].0,
        peak - 2 * step
    );
    assert_eq!(on[4].0, 0);
    // The economy's soldiers follow each installment the week it goes home.
    assert!(on[2].1 < on[1].1 && on[3].1 < on[2].1 && on[4].1 < on[3].1);
    // The soldier pop follows within the month: a month after the last installment it is at
    // the forces' men, while off it still closes a tenth of the gap a month.
    let gap = |x: (i64, i64, i64)| (x.2 - x.1).abs();
    assert!(
        gap(on[5]) * 100 <= on[5].1,
        "on: pop {} placed {}",
        on[5].2,
        on[5].1
    );
}
