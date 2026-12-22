//! OB1b, the conscripts' pay (switch `conscript_payroll`, off; docs/war.pt-BR.md, "O soldo do
//! conscrito (OB1b)"): the treasury pays a conscript the curve's share of the soldier's wage and
//! keeps him in kind; the budget's cap counts the same pay; a new law arrives a class at a time.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::prof;
use bf_sim::game::{GameWorld, Session};
use bf_sim::polity::{Enactor, LawChangeRecord};
use bf_sim::war::conscript::{conscript_reading, law_of_serving};
use laplace_schelling::{Date, Fixed};

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn country(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

/// The soldiers' income over the clergy's, a head, in the metropole of `ci`: both are paid by the
/// same wage with the same weight, and only the tax tells them apart (`off` in the tests).
fn pay(w: &GameWorld, ci: usize) -> Fixed {
    let home = || {
        let r = w.econ.regions.iter();
        r.filter(|r| usize::from(r.market) == ci && !r.colony)
    };
    let head = |pi: usize| {
        let income: Fixed = home().map(|r| r.pops[pi].income).sum();
        let people: i64 = home().map(|r| r.pops[pi].size).sum();
        income * 1000 / people
    };
    head(prof::SOLDIER) / head(prof::CLERGY)
}

fn fed(w: &GameWorld, ci: usize) -> Fixed {
    let home = w.econ.regions.iter();
    home.filter(|r| usize::from(r.market) == ci && !r.colony && r.pops[prof::SOLDIER].size > 0)
        .map(|r| r.pops[prof::SOLDIER].satisfaction[0])
        .min()
        .unwrap()
}

#[test]
fn the_treasury_pays_the_conscript_little_and_keeps_him() {
    let run = |rules: &str, war: bool| {
        let d = data(rules);
        let mut w = d.new_world();
        let fra = country(&w, "FRA");
        if war {
            w.war.countries[fra].mobilized = true;
            w.war.countries[fra].reserve = 3_000_000;
        }
        let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
        s.sim.run_until(Date::new(1925, 7, 1));
        let w = s.world();
        let r = d.rules();
        let (mil, peace) = r.war.as_ref().unwrap();
        let date = s.clock().date;
        let politics = r.politics.as_deref();
        let read = conscript_reading(w, mil, peace, politics, fra, date);
        // The screen's reading: only with the switch, the men called up only in a war.
        assert_eq!(read.is_some(), rules.contains("conscript_payroll"));
        if let Some(x) = read {
            assert!(x.conscripts > 0 && (x.called > 0) == war, "{x:?}");
            assert!(
                (20..=130).contains(&x.pay_mille) && x.family_mille == 300,
                "{x:?}"
            );
        }
        (pay(w, fra), fed(w, fra), w.econ.markets[fra].budget.payroll)
    };
    let off = run("war,forces", false);
    let on = run("war,forces,conscript_payroll", false);
    let called = run("war,forces,conscript_payroll", true);
    println!("pay, food, payroll: off {off:?}\non {on:?}\ncalled up {called:?}");
    let (peace, at_war) = (on.0 / off.0, called.0 / off.0);
    // The volunteers and the cadre of 1925 keep the wage.
    let of = |x: i64| Fixed::from_ratio(x, 100);
    assert!(peace > of(20) && peace < of(80), "{peace}");
    assert!(on.2 < off.2, "the payroll falls");
    // Barracks feed him: he eats no worse than the soldier on a full wage.
    assert!(on.1 >= off.1 - Fixed::from_ratio(5, 100), "{on:?} {off:?}");
    // Called up in numbers, the reservists cost the pay and the allowance: above the floor of
    // the conscript's pay, far below the wage.
    assert!(at_war > of(30) && at_war < peace, "{at_war}");
    assert!(called.2 > on.2, "but the army is many times larger");
}

/// A volunteer army: nothing changes, to the last bit.
#[test]
fn a_volunteer_army_is_paid_as_before() {
    let run = |rules: &str| {
        let d = data(rules);
        let w = d.new_world();
        let gbr = country(&w, "GBR");
        let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
        s.sim.run_until(Date::new(1925, 1, 7));
        s.world().econ.markets[gbr].budget.payroll
    };
    assert_eq!(run("war,forces"), run("war,forces,conscript_payroll"));
}

/// QP1 (`career_cadre`): under a law that takes more men than the army holds, part of the land
/// army stays of career; where volunteers already are more than that, nothing changes.
#[test]
fn part_of_the_army_is_of_career() {
    let run = |rules: &str| {
        let d = data(rules);
        // The ages of the people are counted at the turn of the month.
        let mut s = Session::new(
            d.new_world(),
            1925,
            Date::new(1925, 1, 1),
            2,
            Some(d.rules()),
        );
        s.sim.run_until(Date::new(1925, 3, 1));
        let mut w = s.world().clone();
        let r = d.rules();
        let (mil, peace) = r.war.as_ref().unwrap();
        let p = r.politics.as_deref().expect("politics");
        let pol = country(&w, "POL");
        let date = Date::new(1925, 3, 1);
        let read = |w: &GameWorld| conscript_reading(w, mil, peace, Some(p), pol, date).unwrap();
        let before = read(&w).conscripts;
        // Universal service for the longest time: every man in the army serves his term.
        let law = p.laws.iter().position(|l| l.key == "universal_service");
        let law = law.expect("the law") as u16;
        w.politics.laws[pol][usize::from(p.laws[usize::from(law)].group)] = Some(law);
        let i = w
            .war
            .reserve
            .countries
            .iter()
            .position(|c| usize::from(c.country) == pol);
        let i = i.expect("Poland's reserve");
        w.war.reserve.countries[i].serving_months = 36;
        let land: i64 = w.war.countries[pol]
            .formations
            .iter()
            .filter(|f| {
                let t = &mil.types[f.unit as usize];
                t.domain == bf_sim::war::catalogue::Domain::Land
                    && !(f.called_up || f.raised || f.colonial)
            })
            .map(|f| bf_sim::war::men(mil, f))
            .sum();
        (before, read(&w).conscripts, land)
    };
    let off = run("war,forces,reserve_cohorts,conscript_payroll");
    let on = run("war,forces,reserve_cohorts,conscript_payroll,career_cadre");
    assert_eq!(off.1, off.2, "the law takes the whole army");
    assert_eq!(on.1, on.2 * 850 / 1000, "and leaves the cadre");
    assert_eq!(on.0, off.0.min(on.1), "the cadre is only a floor");
}

/// The law of each class: abolished today, the conscripts under arms leave over their term.
#[test]
fn a_new_law_reaches_the_payroll_a_class_at_a_time() {
    let d = data("war,forces,conscript_payroll");
    let rules = d.rules();
    let p = rules.politics.as_deref().expect("politics");
    let pay = rules.war.as_ref().unwrap().1.conscript_pay.clone().unwrap();
    let mut w = d.new_world();
    let fra = country(&w, "FRA");
    let e = bf_sim::politics::effect_index("conscription").unwrap() as u8;
    let law = |date: Date, w: &GameWorld| law_of_serving(&pay, w, Some(p), fra, date, 24);
    let start = Date::new(1930, 1, 1);
    let before = law(start, &w);
    assert!(before > 0, "France drafts in 1925");
    // The law of the same group without a draft.
    let (g, from) = w.politics.laws[fra]
        .iter()
        .enumerate()
        .filter_map(|(g, l)| l.map(|l| (g, l)))
        .find(|(_, l)| {
            p.laws[usize::from(*l)]
                .effects
                .iter()
                .any(|x| x.0 == e && x.1 >= 300)
        })
        .unwrap();
    let to = (0..p.laws.len())
        .find(|&l| {
            usize::from(p.laws[l].group) == g
                && !p.laws[l]
                    .effects
                    .iter()
                    .any(|x| x.0 == e && x.1 > pay.volunteer_law)
        })
        .expect("a law without a draft") as u16;
    w.politics.laws[fra][g] = Some(to);
    w.politics.changes.push(LawChangeRecord {
        date: start,
        country: fra as u16,
        from,
        to,
        by: Enactor::Command,
    });
    let at = |y, m| law(Date::new(y, m, 1), &w);
    let seen = [
        at(1930, 1),
        at(1930, 7),
        at(1931, 1),
        at(1931, 7),
        at(1932, 1),
    ];
    println!("per mille of the class under arms: {before} then {seen:?}");
    assert_eq!(seen[0], before);
    assert!(seen.windows(2).all(|x| x[1] < x[0]));
    assert!((seen[2] - before / 2).abs() <= before / 50 + 1);
    assert_eq!(seen[4], 0);
}
