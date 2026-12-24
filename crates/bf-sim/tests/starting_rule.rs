//! The starting rule a campaign chose (H8, `GameData::switches_starting`) over the game's files.
//! One test: `BF_RULES` is the whole process's.

use bf_sim::data::GameData;
use bf_sim::game::Switches;

#[test]
fn the_choice_of_a_campaign_over_the_files() {
    let dir = std::env::temp_dir().join(format!("bf-starting-rule-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let of = |file: &str, rules: &str, choice: Option<bool>| {
        std::fs::write(dir.join("rules.ron"), file).unwrap();
        // SAFETY: the only test of this binary; nothing else reads the environment meanwhile.
        unsafe { std::env::set_var("BF_RULES", rules) };
        GameData::switches_starting(&dir, choice).unwrap()
    };
    let parse = |names: &str| Switches::parse(names).unwrap();
    let whole = parse("historical_pressure");

    // The files' own rule chosen, or nothing chosen: the same switches.
    for (file, rules) in [
        ("()", ""),
        ("(relations: true, characters: true)", "crisis"),
        ("(historical_pressure: true)", "crisis"),
        ("()", "crisis, historical_pressure"),
    ] {
        let today = of(file, rules, None);
        assert_eq!(GameData::switches_in(&dir).unwrap(), today);
        assert_eq!(of(file, rules, Some(today.historical_pressure)), today);
    }

    // On puts H2 to H7 on together; off takes them out, wherever the rule was named.
    assert_eq!(of("()", "", Some(true)), whole);
    assert_eq!(
        of("(historical_pressure: true)", "", Some(false)),
        parse("")
    );
    assert_eq!(
        of("()", "crisis, historical_pressure", Some(false)),
        parse("crisis")
    );
    // A part named on its own stays on.
    assert_eq!(
        of(
            "(historical_pressure: true, casus_belli: true)",
            "historical_pressure,characters",
            Some(false)
        ),
        parse("casus_belli,characters")
    );

    // SAFETY: as above.
    unsafe { std::env::remove_var("BF_RULES") };
    let _ = std::fs::remove_dir_all(&dir);
}
