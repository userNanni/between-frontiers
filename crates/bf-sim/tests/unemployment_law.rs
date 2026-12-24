//! PV1, the unemployment law apart from social insurance (switch `unemployment_law_apart`,
//! `docs/politics.pt-BR.md`): the pension of each country stays, the benefit of the jobless comes
//! from the country's own law of 1925, and a save of before takes the law its social insurance
//! gave.

use std::path::{Path, PathBuf};

use bf_sim::data::GameData;
use bf_sim::game::{Session, Switches};
use bf_sim::politics::{Politics, Scope, effect_index};
use laplace_schelling::Date;

const BANKING: &str = "banking_law";
const APART: &str = "unemployment_law_apart";

fn data(rules: &str) -> GameData {
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap()
}

fn switches(names: &str) -> Switches {
    let mut s = Switches::shipped();
    for n in names.split(',').filter(|n| !n.is_empty()) {
        s.switch_on(n).unwrap();
    }
    s
}

fn effects(p: &Politics, laws: &[Option<u16>], keys: &[&str]) -> Vec<i32> {
    let all = p.effects(laws, Scope::Metropole);
    keys.iter().map(|k| all[effect_index(k).unwrap()]).collect()
}

#[test]
fn off_the_catalogue_is_mains() {
    let d = data("");
    assert!(!d.rules().switches.unemployment_law_apart, "ships off");
    let p = d.politics.as_ref().unwrap();
    assert!(p.group("unemployment_insurance").is_none());
    assert!(p.law("compulsory_insurance").is_none());
    assert!(!p.movements.iter().any(|m| m.key == "unemployment_pay"));
    let l = p.law("social_security").unwrap();
    assert_eq!(
        p.law_effect(l, effect_index("unemployment_benefit").unwrap()),
        400
    );
}

#[test]
fn the_pension_stays_and_the_benefit_is_the_law_of_1925() {
    let (off, on) = (data(""), data(APART));
    let (p, q) = (
        off.politics.as_ref().unwrap(),
        on.politics.as_ref().unwrap(),
    );
    let (a, b) = (
        off.laws_1925.as_ref().unwrap(),
        on.laws_1925.as_ref().unwrap(),
    );
    let group = q.group("unemployment_insurance").unwrap();
    let mut held = std::collections::BTreeMap::<&str, usize>::new();
    for (c, country) in on.countries.countries.iter().enumerate() {
        assert_eq!(
            effects(p, &a.laws[c], &["pension"]),
            effects(q, &b.laws[c], &["pension"]),
            "{}",
            country.tag
        );
        let law = &q.laws[usize::from(b.laws[c][group].unwrap())];
        *held.entry(&law.key).or_default() += 1;
        if country.tag == "CHE" {
            assert_eq!(law.key, "no_unemployment_pay");
        }
    }
    assert_eq!(
        held.into_iter().collect::<Vec<_>>(),
        [
            ("compulsory_insurance", 6),
            ("no_unemployment_pay", 64),
            ("unemployment_relief", 6),
            ("voluntary_funds", 7),
        ]
    );
}

/// Every law named in `added` is of the group: with the switch off an unknown one is skipped.
#[test]
fn every_added_law_is_in_the_catalogue() {
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/scenario/1925/laws.ron"),
    )
    .unwrap();
    let file: bf_sim::politics::ScenarioLawsFile = ron::from_str(&text).unwrap();
    let d = data(APART);
    let p = d.politics.as_ref().unwrap();
    let group = p.group("unemployment_insurance").unwrap();
    for a in &file.added {
        let l = p
            .law(&a.law)
            .unwrap_or_else(|| panic!("{}: {}", a.tag, a.law));
        assert_eq!(usize::from(p.laws[l].group), group, "{}", a.tag);
    }
}

/// A save of before opens with the switch: each country gets what its social insurance gave the
/// jobless, so no effect changes on the day of the load, and the year goes on.
#[test]
fn a_save_of_before_takes_the_law_its_insurance_gave() {
    let before = data(BANKING);
    let mut s = Session::new(
        before.new_world(),
        1925,
        Date::new(1925, 12, 1),
        2,
        Some(before.rules_with(switches(BANKING))),
    );
    s.sim.run_until(Date::new(1925, 12, 3));
    let bytes = s.save("test", "pv1").unwrap();
    let both = format!("{BANKING},{APART}");
    let after = data(&both);
    let mut t = Session::load(&bytes, 2, Some(after.rules_with(switches(&both)))).unwrap();
    let (p, q) = (
        before.politics.as_ref().unwrap(),
        after.politics.as_ref().unwrap(),
    );
    assert_eq!(q.groups.len(), p.groups.len() + 1);
    let n = s.world().politics.laws.len();
    assert!(n > 80);
    for c in 0..n {
        let (x, y) = (&s.world().politics.laws[c], &t.world().politics.laws[c]);
        for scope in [Scope::Metropole, Scope::Targeted, Scope::Colonies] {
            assert_eq!(p.effects(x, scope), q.effects(y, scope), "country {c}");
        }
        assert_eq!(t.world().politics.movements[c].len(), q.movements.len());
    }
    // The first of January moves the movements and reads every group.
    t.sim.run_until(Date::new(1926, 1, 3));
    assert_eq!(t.world().politics.movements[0].len(), q.movements.len());

    // The other way the laws have no place: the save is refused, not misread.
    let bytes = t.save("test", "pv1").unwrap();
    let back = Session::load(&bytes, 2, Some(before.rules_with(switches(BANKING))));
    assert!(back.is_err());
}

/// The check at load changes nothing for the catalogue a save was made with: the switches as
/// `data/rules.ron` ships them, those that add laws or movements, and the measured profile.
#[test]
fn a_save_of_the_same_catalogue_loads_as_it_was() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let rd1 = GameData::profile(&folder, "rd1").unwrap();
    for rules in ["", BANKING, "anti_war", "banking_law,anti_war", &rd1] {
        let d = data(rules);
        assert!(!d.rules().switches.unemployment_law_apart);
        let mut s = Session::new(
            d.new_world(),
            1925,
            Date::new(1925, 1, 1),
            2,
            Some(d.rules()),
        );
        s.sim.run_until(Date::new(1925, 2, 3));
        let bytes = s.save("test", "pv1").unwrap();
        let t = Session::load(&bytes, 2, Some(d.rules())).unwrap();
        assert_eq!(s.world().politics, t.world().politics, "{rules}");
        assert_eq!(s.state_hash(), t.state_hash(), "{rules}");
    }
}

/// Off, the banking laws taken up by a save made without them: each country gets the first law.
#[test]
fn a_save_without_the_banking_laws_opens_with_them() {
    let (before, after) = (data(""), data(BANKING));
    let mut s = Session::new(
        before.new_world(),
        1925,
        Date::new(1925, 12, 1),
        2,
        Some(before.rules_with(switches(""))),
    );
    s.sim.run_until(Date::new(1925, 12, 3));
    let bytes = s.save("test", "pv1").unwrap();
    let mut t = Session::load(&bytes, 2, Some(after.rules_with(switches(BANKING)))).unwrap();
    let p = after.politics.as_ref().unwrap();
    let group = p.group("banking").unwrap();
    let first = p.law("uninsured_deposits").unwrap() as u16;
    assert!(
        t.world()
            .politics
            .laws
            .iter()
            .all(|l| l[group] == Some(first))
    );
    t.sim.run_until(Date::new(1926, 1, 3));
}
