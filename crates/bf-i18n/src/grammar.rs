//! Portuguese prepositions before a name that takes a definite article: "da Itália", "no Brasil",
//! "à França", "de Portugal".
//!
//! The one place of the rule. A name takes the article its message declares (`.article`, in
//! `countries.ftl` and in the sea zones), and the messages call `DE($country)`, `EM($zone)`,
//! `A($country)`, `POR($country)` or, where nothing contracts ("contra", "com", "para"),
//! `ART($country)`. `caps: 1` starts a sentence. The names are found by their text, so the caller
//! passes the name alone; one already written with its article ("a Itália") and a list ("França e
//! Itália") work too, and any other text only gets the bare preposition.

use std::collections::HashMap;
use std::sync::Arc;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentResource, FluentValue};

/// The article of each name, by the name as it is shown.
type Articles = HashMap<String, String>;

/// A function's name in the messages, the bare word, and the word joined to "o", "a", "os", "as".
type Joined = (&'static str, &'static str, [&'static str; 4]);

const FUNCTIONS: [Joined; 5] = [
    ("DE", "de", ["do", "da", "dos", "das"]),
    ("EM", "em", ["no", "na", "nos", "nas"]),
    ("A", "a", ["ao", "à", "aos", "às"]),
    ("POR", "por", ["pelo", "pela", "pelos", "pelas"]),
    ("ART", "", ["o", "a", "os", "as"]),
];

const ARTICLES: [&str; 4] = ["o", "a", "os", "as"];

pub(crate) fn add_functions(bundle: &mut FluentBundle<FluentResource>, names: Articles) {
    let names = Arc::new(names);
    for (id, bare, joined) in FUNCTIONS {
        let names = Arc::clone(&names);
        bundle
            .add_function(id, move |args, named| {
                let Some(FluentValue::String(name)) = args.first() else {
                    return FluentValue::Error;
                };
                let text = join(&names, bare, joined, name);
                FluentValue::from(if named.get("caps").is_some() {
                    capitalised(&text)
                } else {
                    text
                })
            })
            .expect("each function is added once");
    }
}

fn join(names: &Articles, bare: &str, joined: [&str; 4], text: &str) -> String {
    if let Some(one) = one(names, bare, joined, text) {
        return one;
    }
    list(names, bare, joined, text).unwrap_or_else(|| before(bare, text))
}

/// One known name, with or without its article already in front.
fn one(names: &Articles, bare: &str, joined: [&str; 4], text: &str) -> Option<String> {
    let (name, article) = match names.get(text) {
        Some(article) => (text, article),
        None => {
            let (article, name) = text.split_once(' ')?;
            (name, names.get(name).filter(|a| *a == article)?)
        }
    };
    Some(match ARTICLES.iter().position(|a| a == article) {
        Some(i) => before(joined[i], name),
        None => before(bare, name),
    })
}

/// "França, Bélgica e Itália", when every part is a known name.
fn list(names: &Articles, bare: &str, joined: [&str; 4], text: &str) -> Option<String> {
    let (first, last) = text.rsplit_once(" e ").unwrap_or((text, ""));
    let parts = first
        .split(", ")
        .map(|n| one(names, bare, joined, n))
        .collect::<Option<Vec<_>>>()?;
    if last.is_empty() {
        return Some(parts.join(", "));
    }
    let end = one(names, bare, joined, last)?;
    Some(format!("{} e {end}", parts.join(", ")))
}

fn before(word: &str, name: &str) -> String {
    if word.is_empty() {
        name.to_owned()
    } else {
        format!("{word} {name}")
    }
}

fn capitalised(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |c| {
        c.to_uppercase().chain(chars).collect::<String>()
    })
}
