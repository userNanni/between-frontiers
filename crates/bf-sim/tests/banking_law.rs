//! C3a, the banking laws (switch `banking_law`, `docs/confidence.pt-BR.md`): every country of
//! 1925 holds uninsured deposits; the player enacts deposit insurance with `SetLaw`, and the
//! confidence then counts the country's deposits as insured, so its households do not run.

use std::path::PathBuf;
use std::sync::OnceLock;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, Session, Switches};
use laplace_schelling::Date;

fn data() -> &'static GameData {
    static DATA: OnceLock<GameData> = OnceLock::new();
    DATA.get_or_init(|| {
        GameData::load_with(
            &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."),
            "banking_law",
        )
        .unwrap()
    })
}

#[test]
fn deposit_insurance_enacted_by_the_player_insures_only_that_country() {
    let d = data();
    let p = d.politics.as_ref().unwrap();
    let group = p.group("banking").expect("banking group with the switch");
    let insured_law = p.law("deposit_insurance").unwrap();
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules_with(Switches {
            banking_law: true,
            confidence: true,
            ..Switches::shipped()
        })),
    );
    let usa = s
        .world()
        .countries
        .iter()
        .position(|(_, c)| c.tag == "USA")
        .unwrap();
    // Nobody insured deposits in 1925.
    assert!(
        s.world()
            .politics
            .laws
            .iter()
            .all(|l| l[group].is_some_and(|x| p.laws[usize::from(x)].key == "uninsured_deposits"))
    );
    s.submit(GameCommand::SetLaw {
        tag: "USA".into(),
        law: insured_law as u16,
    });
    s.sim.run_until(Date::new(1925, 3, 2));
    let w = s.world();
    assert_eq!(w.politics.laws[usa][group], Some(insured_law as u16));
    let insured: Vec<usize> = w
        .confidence
        .markets
        .iter()
        .enumerate()
        .filter(|(_, c)| c.insured)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(insured, vec![usa]);
}

#[test]
fn off_the_catalogue_is_mains() {
    let d = GameData::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap();
    assert!(!d.rules().switches.banking_law, "ships off");
    let p = d.politics.as_ref().unwrap();
    assert!(p.group("banking").is_none());
    assert!(p.law("deposit_insurance").is_none());
    assert!(!p.movements.iter().any(|m| m.key == "deposit_guarantee"));
}

/// `Politics::declared_one`, which the confidence reads every month for the insurance, is
/// `declared` of that effect: for every country's laws of 1925, with the insurance enacted in
/// each, every effect and both scopes.
#[test]
fn one_effect_reads_as_the_whole_vector() {
    use bf_sim::politics::Scope;
    let d = data();
    let p = d.politics.as_ref().unwrap();
    let world = d.new_world();
    let group = p.group("banking").unwrap();
    let insured = p.law("deposit_insurance").unwrap() as u16;
    let mut checked = 0;
    for laws in &world.politics.laws {
        let mut with = laws.clone();
        if group < with.len() {
            with[group] = Some(insured);
        }
        for l in [laws, &with] {
            for scope in [Scope::Metropole, Scope::Targeted, Scope::Colonies] {
                let all = p.declared(l, scope);
                for (e, v) in all.iter().enumerate() {
                    assert_eq!(p.declared_one(l, scope, e), *v, "effect {e}");
                    checked += 1;
                }
                assert_eq!(p.declared_one(l, scope, all.len()), None);
            }
        }
    }
    assert!(checked > 1000);
}
