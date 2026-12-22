//! Every message and attribute must exist in every shipped locale, and every file must parse.

use std::collections::BTreeMap;
use std::path::PathBuf;

use bf_i18n::{I18n, Locale, message_ids};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/i18n")
}

fn ids(locale: Locale) -> BTreeMap<String, Vec<String>> {
    let dir = root().join(locale.code());
    let mut out = BTreeMap::new();
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|x| x == "ftl") {
            let text = std::fs::read_to_string(&path).unwrap();
            for (id, mut attrs) in message_ids(&text) {
                attrs.sort();
                out.insert(id, attrs);
            }
        }
    }
    out
}

#[test]
fn all_locales_load() {
    for locale in Locale::ALL {
        I18n::load(&root(), locale).unwrap_or_else(|e| panic!("{locale}: {e}"));
    }
}

#[test]
fn all_locales_have_the_same_messages() {
    let reference = ids(Locale::PtBr);
    assert!(!reference.is_empty());
    for locale in Locale::ALL {
        let other = ids(locale);
        let missing: Vec<_> = reference
            .keys()
            .filter(|k| !other.contains_key(*k))
            .collect();
        let extra: Vec<_> = other
            .keys()
            .filter(|k| !reference.contains_key(*k))
            .collect();
        assert!(missing.is_empty(), "{locale} lacks {missing:?}");
        assert!(
            extra.is_empty(),
            "{locale} has messages missing in pt-BR: {extra:?}"
        );
        for (id, attrs) in &reference {
            if let Some(o) = other.get(id) {
                // `.article` may be empty in one language and absent in none; attributes must match.
                assert_eq!(attrs, o, "{locale}: attributes of {id} differ");
            }
        }
    }
}

/// The article and its contraction are one rule (`bf_i18n`'s grammar): a Portuguese message
/// never writes the bare preposition before a country or a sea zone.
#[test]
fn portuguese_messages_join_the_article_through_the_functions() {
    const NAMES: [&str; 9] = [
        "country", "enemy", "enemies", "partner", "partners", "against", "rebels", "zone", "foe",
    ];
    const BARE: [&str; 9] = [
        "de", "em", "a", "por", "com", "contra", "para", "sobre", "entre",
    ];
    let mut found = vec![];
    for entry in std::fs::read_dir(root().join("pt-BR")).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        for (n, line) in text.lines().enumerate() {
            for name in NAMES {
                let holder = format!("{{ ${name} }}");
                for (at, _) in line.match_indices(&holder) {
                    let word = line[..at]
                        .trim_end()
                        .rsplit(|c: char| !c.is_alphabetic())
                        .next()
                        .unwrap_or_default()
                        .to_lowercase();
                    if BARE.contains(&word.as_str()) {
                        found.push(format!("{}:{}: {line}", path.display(), n + 1));
                    }
                }
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn portuguese_names_of_countries_and_seas_take_their_article() {
    let i = I18n::load(&root(), Locale::PtBr).unwrap();
    let with = |id: &str, arg: &str, name: &str| i.tr_args(id, &[(arg, i.tr(name).into())]);
    assert_eq!(with("country-of", "name", "country-ITA"), "da Itália");
    assert_eq!(with("country-of", "name", "country-BRA"), "do Brasil");
    assert_eq!(with("country-of", "name", "country-POR"), "de Portugal");
    assert_eq!(
        with("war-peace", "country", "country-CZE"),
        "Propor paz à Tchecoslováquia…"
    );
    assert_eq!(
        with("fleet-at", "zone", "sea-zone-western_mediterranean"),
        "No Mediterrâneo Ocidental."
    );
    assert_eq!(
        with("fleet-at", "zone", "sea-zone-hudson_bay"),
        "Na Baía de Hudson."
    );
}
