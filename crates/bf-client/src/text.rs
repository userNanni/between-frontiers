//! Formatting helpers on top of the message bundle. No user-visible text is built elsewhere.

use bf_i18n::{Arg, I18n};
use laplace_schelling::calendar::Date;

use crate::world::{Country, Source, World};

pub fn date_long(i18n: &I18n, date: Date) -> String {
    i18n.tr_args(
        "date-long",
        &[
            ("day", Arg::Num(date.day as f64)),
            (
                "month",
                Arg::String(i18n.tr(&format!("month-{}", date.month))),
            ),
            ("year", Arg::String(date.year.to_string())),
        ],
    )
}

/// What the objects on the table say on that day.
pub fn desk(i18n: &I18n, date: Date) -> crate::map::table::Desk {
    crate::map::table::Desk {
        year: date.year,
        day: u32::from(date.day),
        month: i18n.tr(&format!("month-{}", date.month)),
        folders: [1, 2, 3].map(|n| i18n.tr(&format!("desk-folder-{n}"))),
        telegram: i18n.tr("desk-telegram"),
    }
}

/// "2 mar. 1925": the date with the month short, where the long one has no room.
pub fn date_short(i18n: &I18n, date: Date) -> String {
    i18n.tr_args(
        "date-short",
        &[
            ("day", Arg::String(date.day.to_string())),
            (
                "month",
                Arg::String(i18n.tr(&format!("month-short-{}", date.month))),
            ),
            ("year", Arg::String(date.year.to_string())),
        ],
    )
}

/// "mar. 1925", of `(year, month)`.
pub fn month_year(i18n: &I18n, (year, month): (i32, u8)) -> String {
    i18n.tr_args(
        "date-month-year",
        &[
            (
                "month",
                Arg::String(i18n.tr(&format!("month-short-{month}"))),
            ),
            ("year", Arg::String(year.to_string())),
        ],
    )
}

pub fn country_name(i18n: &I18n, tag: &str) -> String {
    i18n.tr(&format!("country-{tag}"))
}

/// A state's name in the interface language (`state-<KEY>` in `states.ftl`), or the map's.
pub fn state_name(i18n: &I18n, def: &bf_sim::scenario::StateDef) -> String {
    let id = format!("state-{}", def.key);
    if i18n.has(&id) {
        i18n.tr(&id)
    } else {
        def.name.clone()
    }
}

pub fn country_article(i18n: &I18n, tag: &str) -> String {
    i18n.attr(&format!("country-{tag}"), "article")
        .unwrap_or_default()
}

/// The country's name after "of", with the article contracted ("da Polônia", "dos Estados
/// Unidos", "de Portugal"; "the Soviet Union"), from `.article` and `country-of` in `ui.ftl`.
pub fn of_country(i18n: &I18n, tag: &str) -> String {
    i18n.tr_args(
        "country-of",
        &[
            ("name", bf_i18n::Arg::String(country_name(i18n, tag))),
            ("article", bf_i18n::Arg::String(country_article(i18n, tag))),
        ],
    )
}

/// The country's name with its definite article for running text ("a Polônia", "the Soviet
/// Union"; "Portugal" alone), from `.article` in `countries.ftl`: for titles such as "contra X".
pub fn with_article(i18n: &I18n, tag: &str) -> String {
    let name = country_name(i18n, tag);
    let article = country_article(i18n, tag);
    if article.trim().is_empty() {
        name
    } else {
        format!("{} {name}", article.trim())
    }
}

/// "a Polônia, a Romênia e a França".
pub fn and_list(i18n: &I18n, mut parts: Vec<String>) -> String {
    match parts.pop() {
        None => String::new(),
        Some(last) if parts.is_empty() => last,
        Some(last) => i18n.tr_args(
            "list-and",
            &[
                ("first", Arg::String(parts.join(", "))),
                ("last", Arg::String(last)),
            ],
        ),
    }
}

pub fn money(i18n: &I18n, value: f64) -> String {
    i18n.tr_args(
        "money-intl-dollars",
        &[("value", Arg::String(i18n.compact(value)))],
    )
}

/// "US$ 59 bi": a sum for a narrow column.
pub fn money_short(i18n: &I18n, value: f64) -> String {
    i18n.tr_args(
        "money-intl-dollars",
        &[("value", Arg::String(i18n.compact_short(value)))],
    )
}

pub fn money_exact(i18n: &I18n, value: f64) -> String {
    i18n.tr_args(
        "money-intl-dollars",
        &[("value", Arg::String(i18n.int(value.round() as i64)))],
    )
}

pub fn status_line(i18n: &I18n, world: &World, country: &Country) -> String {
    match (&country.def.status, country.overlord) {
        (bf_sim::scenario::Status::Subject { kind, .. }, Some(o)) => {
            let overlord = world.countries[o].tag();
            i18n.tr_args(
                "country-status-subject",
                &[
                    (
                        "kind",
                        Arg::String(i18n.tr(&format!("subject-kind-{kind:?}"))),
                    ),
                    ("overlord", Arg::String(country_name(i18n, overlord))),
                    ("article", Arg::String(country_article(i18n, overlord))),
                ],
            )
        }
        _ => i18n.tr("country-status-sovereign"),
    }
}

/// Difficulty from the economic rank among sovereign countries on the start date: it describes
/// the position the player took, so it does not move with the simulation.
pub fn difficulty_key(world: &World, country: &Country) -> &'static str {
    if country.is_subject() {
        return "difficulty-subject";
    }
    let own = world
        .countries
        .iter()
        .position(|c| c.tag() == country.tag())
        .map_or(0.0, |i| world.scenario.countries[i].total_gdp());
    let rank = world
        .countries
        .iter()
        .zip(&world.scenario.countries)
        .filter(|(c, f)| !c.is_subject() && f.total_gdp() > own)
        .count()
        + 1;
    match rank {
        1..=8 => "difficulty-great",
        9..=20 => "difficulty-major",
        _ => "difficulty-minor",
    }
}

/// The unit money is counted in, for the tooltips: the scenario's and the simulation's dollars
/// are not the same and never mix.
pub fn money_unit(i18n: &I18n, source: Source) -> String {
    match source {
        Source::Scenario => i18n.tr("unit-scenario"),
        Source::Live { .. } => i18n.tr("unit-live"),
    }
}

/// Where economic figures come from, with the year the simulation's GDP belongs to.
pub fn economy_source(i18n: &I18n, source: Source) -> Vec<String> {
    match source {
        Source::Scenario => vec![i18n.tr("source-economy")],
        Source::Live { gdp_year } => vec![
            i18n.tr("source-live"),
            match gdp_year {
                Some(year) => i18n.tr_args(
                    "source-live-gdp-year",
                    &[("year", Arg::String(year.to_string()))],
                ),
                None => i18n.tr("source-live-gdp-calibration"),
            },
        ],
    }
}

/// Where literacy and urbanization come from.
pub fn social_source(i18n: &I18n, source: Source) -> String {
    match source {
        Source::Scenario => i18n.tr("source-social"),
        Source::Live { .. } => i18n.tr("source-live"),
    }
}

/// A number already written for `i18n` followed by its percent sign as the language writes it
/// ("12,5 %" in Portuguese, the two on one line, "12.5%" in English).
pub fn pct_text(i18n: &bf_i18n::I18n, value: String) -> String {
    i18n.tr_args("gov-pct", &[("value", bf_i18n::Arg::String(value))])
}

/// A percentage read in a sentence or beside others: one decimal, left out when it is zero
/// ("100 %", "34,2 %", "3 %").
pub fn pct_read(i18n: &bf_i18n::I18n, percent: f64) -> String {
    let digits = usize::from((percent * 10.0).round() % 10.0 != 0.0);
    pct_text(i18n, i18n.decimal(percent, digits))
}

/// A share of 1 as a percentage with `digits` decimals. A positive share never reads as zero: a
/// small one gets a decimal, and one too small for it reads "menos de 0,1 %".
pub fn share_text(i18n: &bf_i18n::I18n, share: f64, digits: usize) -> String {
    let percent = share * 100.0;
    let digits = if percent > 0.0 && percent < 0.5 {
        digits.max(1)
    } else {
        digits
    };
    let least = 10f64.powi(-(digits as i32));
    if percent > 0.0 && percent < least / 2.0 {
        let value = i18n.decimal(least, digits);
        return i18n.tr_args("gov-pct-under", &[("value", bf_i18n::Arg::String(value))]);
    }
    pct_text(i18n, i18n.decimal(percent, digits))
}

/// Lower case without accents: "Sao" finds "São".
pub fn folded(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ě' | 'ę' => 'e',
            'í' | 'ì' | 'î' | 'ï' | 'ī' | 'ı' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => 'o',
            'ú' | 'ù' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' => 'u',
            'ç' | 'ć' | 'č' => 'c',
            'ñ' | 'ń' | 'ň' => 'n',
            'ś' | 'š' | 'ş' | 'ș' => 's',
            'ź' | 'ż' | 'ž' => 'z',
            'ý' => 'y',
            'ł' => 'l',
            'ř' => 'r',
            'ğ' => 'g',
            'ť' | 'ţ' | 'ț' => 't',
            'đ' | 'ď' => 'd',
            c => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_of_a_list_comes_after_and() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/i18n");
        for (locale, two, three) in [
            (bf_i18n::Locale::PtBr, "a e b", "a, b e c"),
            (bf_i18n::Locale::En, "a and b", "a, b and c"),
        ] {
            let i18n = I18n::load(&dir, locale).unwrap();
            let list = |s: &[&str]| and_list(&i18n, s.iter().map(|s| (*s).to_owned()).collect());
            assert_eq!(list(&[]), "");
            assert_eq!(list(&["a"]), "a");
            assert_eq!(list(&["a", "b"]), two);
            assert_eq!(list(&["a", "b", "c"]), three);
        }
    }

    #[test]
    fn a_percentage_drops_a_decimal_that_says_nothing() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/i18n");
        let i18n = I18n::load(&dir, bf_i18n::Locale::PtBr).unwrap();
        for (percent, digits) in [
            (100.0, "100"),
            (99.96, "100"),
            (34.2, "34,2"),
            (3.0, "3"),
            (0.4, "0,4"),
            (0.0, "0"),
            (-2.5, "−2,5"),
        ] {
            let expected = pct_text(&i18n, digits.to_owned());
            assert_eq!(pct_read(&i18n, percent), expected, "{percent}");
        }
    }
}
