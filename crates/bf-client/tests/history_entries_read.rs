//! The historical entries in the Agendas (H2): the reading takes the player's country's entries
//! of `data/history/entries.ron`, in their order, with the state of the run beside them; with the
//! switch off there is nothing to read; every entry and milestone has its name in both locales.

use bf_sim::history_entries::{EntriesFile, EntriesState, EntryState};
use laplace_schelling::calendar::Date;

mod common;
use common::layout::root;

fn file() -> EntriesFile {
    let text = std::fs::read_to_string(root().join("data/history/entries.ron")).expect("entries");
    ron::from_str(&text).expect("entries parse")
}

#[test]
fn the_players_entries_read_with_their_state() {
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let mut world = data.new_world();
    let f = file();
    let date = Date::new(1930, 1, 1);
    assert!(
        bf_client::history_view::read_with(&f, &world, None, None, None, "ITA", date).is_none()
    );
    let ita = f
        .entries
        .iter()
        .position(|e| e.country == "ITA")
        .expect("ITA");
    world.history_entries = EntriesState {
        entries: f
            .entries
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let mut s = EntryState {
                    milestones: vec![None; e.milestones.len()],
                    ..EntryState::default()
                };
                if i == ita {
                    s.opened = Some((1925, 2, 1));
                    s.milestones[0] = Some((1926, 4, 1));
                }
                s
            })
            .collect(),
    };
    let v = bf_client::history_view::read_with(&f, &world, None, None, None, "ITA", date)
        .expect("ITA's entries");
    assert_eq!(
        v.entries.len(),
        f.entries.iter().filter(|e| e.country == "ITA").count()
    );
    let e = &v.entries[0];
    assert_eq!(e.key, f.entries[ita].key);
    assert_eq!(e.opened, Some((1925, 2, 1)));
    assert_eq!(e.milestones[0].reached, Some((1926, 4, 1)));
    assert!(e.milestones[1..].iter().all(|m| m.reached.is_none()));
    assert!(e.milestones.iter().all(|m| m.reference.is_some()));
}

#[test]
fn every_entry_and_milestone_has_a_name() {
    let f = file();
    for locale in ["pt-BR", "en"] {
        let dir = root().join("assets/i18n").join(locale);
        let text = std::fs::read_to_string(dir.join("history-entries.ftl")).expect("ftl");
        for e in &f.entries {
            let key = format!("history-entry-{} =", e.key);
            assert!(text.contains(&key), "{locale}: {key}");
            for m in &e.milestones {
                let key = format!("history-milestone-{} =", m.key);
                assert!(text.contains(&key), "{locale}: {key}");
            }
        }
    }
}

#[test]
fn the_pressure_reads_the_players_movements_pushed() {
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let p = data.politics.as_ref().expect("politics");
    let mut world = data.new_world();
    let f = file();
    world.history_entries = EntriesState {
        entries: f
            .entries
            .iter()
            .map(|e| EntryState {
                milestones: vec![None; e.milestones.len()],
                ..EntryState::default()
            })
            .collect(),
    };
    let ita = world
        .countries
        .iter()
        .position(|(_, c)| c.tag == "ITA")
        .expect("ITA");
    let mut factors = vec![vec![0u16; p.movements.len()]; world.countries.len()];
    factors[ita][1] = 500;
    factors[ita + 1][0] = 1000;
    world.history_pressure.factors = factors;
    let date = Date::new(1928, 6, 1);
    let v = bf_client::history_view::read_with(&f, &world, Some(p), None, None, "ITA", date)
        .expect("view");
    assert_eq!(v.pressure, vec![(p.movements[1].key.clone(), 0.5)]);
    let off = bf_client::history_view::read_with(&f, &world, None, None, None, "ITA", date)
        .expect("view");
    assert!(off.pressure.is_empty());
}

/// H5: an open entry's war milestone not reached yet shows as the popular pressure on the AI,
/// with the pairs of the player's country first; none without the setup (switch off).
#[test]
fn the_popular_pressure_of_a_war_milestone() {
    use bf_client::history_view::WarPush;
    use bf_sim::history_pressure::{PressureRule, PressureSetup};
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let p = data.politics.as_ref().expect("politics");
    // Written here: the data has no war milestone without a page source.
    let f: EntriesFile = ron::from_str(
        r#"(entries: [(
            key: "continental_war",
            country: "JAP",
            window: (1931, 1937),
            enter: [],
            exit_years: 3,
            milestones: [
                (key: "war_in_china", when: [Law("universal_service")], reference_date: "1937-07-07", source: "test", casus_belli: Some("CHN")),
            ],
        )])"#,
    )
    .expect("entries parse");
    let mut world = data.new_world();
    let tags: Vec<String> = world.countries.iter().map(|(_, c)| c.tag.clone()).collect();
    let tags: Vec<&str> = tags.iter().map(String::as_str).collect();
    let setup = PressureSetup::new(
        PressureRule { weight: 500 },
        std::sync::Arc::new(f.resolve(p, &tags).expect("resolve")),
        p,
    );
    world.history_entries = EntriesState {
        entries: vec![EntryState {
            opened: Some((1931, 9, 1)),
            milestones: vec![None],
            ..EntryState::default()
        }],
    };
    let date = Date::new(1935, 3, 14);
    let read = |world: &bf_sim::game::GameWorld, tag: &str, s: Option<&PressureSetup>| {
        bf_client::history_view::read_with(&f, world, Some(p), s, None, tag, date)
            .expect("view")
            .war_push
    };
    let pair = WarPush {
        by: "JAP".into(),
        against: "CHN".into(),
        share: 0.5,
    };
    assert_eq!(read(&world, "CHN", Some(&setup)), vec![pair.clone()]);
    // Seen from a third country too: the AI's pressure is news to everyone.
    assert_eq!(read(&world, "GBR", Some(&setup)), vec![pair]);
    assert!(read(&world, "CHN", None).is_empty());
    world.history_entries.entries[0].milestones[0] = Some((1937, 7, 7));
    assert!(read(&world, "CHN", Some(&setup)).is_empty());
}

/// H6: every agenda with its state now, the player's first, then those aimed at the player;
/// none without the setup (switch off).
#[test]
fn the_agendas_of_the_powers() {
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let g = data.agendas.as_deref().expect("agendas");
    let world = data.new_world();
    let f = file();
    let date = Date::new(1925, 2, 1);
    let read = |tag: &str, a| {
        bf_client::history_view::read_with(&f, &world, None, None, a, tag, date)
            .expect("view")
            .agendas
    };
    let ger = read("GER", Some(g));
    assert_eq!(ger.len(), g.agendas.len());
    assert_eq!(ger[0].tag, "GER");
    let active = g.active(&world);
    for a in &ger {
        let i = g
            .agendas
            .iter()
            .position(|d| d.name == a.name)
            .expect("the same agenda");
        assert_eq!(a.active, active[i], "{}", a.tag);
        assert!(!a.name.pt.is_empty() && !a.name.en.is_empty());
    }
    let pol = read("POL", Some(g));
    assert!(
        pol[0].against.iter().any(|t| t == "POL"),
        "aimed at POL first"
    );
    assert!(
        bf_client::history_view::read_with(&f, &world, None, None, None, "GER", date).is_none()
    );
}

/// H7: every character with its state in the run, the player's first; the head of government
/// marked; none with the switch off (no state).
#[test]
fn the_characters() {
    use bf_client::characters_view::{CharacterRole, read_with};
    use bf_sim::characters::{CharacterState, CharactersFile};
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let text =
        std::fs::read_to_string(root().join("data/history/characters.ron")).expect("characters");
    let f: CharactersFile = ron::from_str(&text).expect("characters parse");
    let mut world = data.new_world();
    assert!(read_with(&f, &world, "ITA").is_empty());
    let n = f.characters.len();
    world.characters.characters = vec![CharacterState::default(); n];
    world.characters.heads = vec![None; world.countries.len()];
    let i = f
        .characters
        .iter()
        .position(|c| c.key == "mussolini")
        .expect("mussolini");
    let ita = world
        .countries
        .iter()
        .position(|(_, c)| c.tag == "ITA")
        .expect("ITA");
    world.characters.characters[i].appeared = Some((1925, 1, 1));
    world.characters.heads[ita] = Some(i as u16);
    let v = read_with(&f, &world, "ITA");
    assert_eq!(v.len(), n);
    assert_eq!(v[0].name, "Benito Mussolini");
    assert_eq!(v[0].role, CharacterRole::HeadOfGovernment);
    assert!(v[0].head);
    assert_eq!(v[0].appeared, Some((1925, 1, 1)));
    assert!(v.iter().skip(1).all(|c| !c.head && c.tag != "ITA"));
    let hitler = v.iter().find(|c| c.name == "Adolf Hitler").expect("hitler");
    assert_eq!(hitler.role, CharacterRole::Agitator("revisionism".into()));
    assert_eq!(hitler.wikidata, "Q352");
    // H7b: a group leader reads with its group's key.
    let mut g = f.clone();
    g.characters[i].role = bf_sim::characters::Role::GroupLeader("workers".into());
    let v = read_with(&g, &world, "ITA");
    assert_eq!(v[0].role, CharacterRole::GroupLeader("workers".into()));
    // H7b: the effect is on while it lives, and a group leader carries its laws.
    assert!(v[0].alive());
    g.characters[i].laws = vec!["universal_suffrage".into()];
    let v = read_with(&g, &world, "ITA");
    assert_eq!(v[0].laws, vec!["universal_suffrage".to_string()]);
    world.characters.characters[i].died = Some((1926, 1, 1));
    assert!(!read_with(&g, &world, "ITA")[0].alive());
}

/// H8: the starting rule puts H2 to H7 on together; without it, the screen names the parts on;
/// every part has its name in both locales.
#[test]
fn the_starting_rule() {
    use bf_client::history_view::StartingRule;
    use bf_sim::game::Switches;
    let all = StartingRule::of(&Switches::parse("historical_pressure").expect("rule"));
    assert!(all.on);
    assert_eq!(all.parts, Switches::HISTORICAL_PRESSURE.to_vec());
    let some = StartingRule::of(&Switches::parse("history_entries,characters").expect("rules"));
    assert!(!some.on);
    assert_eq!(some.parts, vec!["characters", "history_entries"]);
    assert_eq!(
        StartingRule::of(&Switches::default()),
        StartingRule::default()
    );
    for locale in ["pt-BR", "en"] {
        let ftl = std::fs::read_to_string(
            root().join(format!("assets/i18n/{locale}/history-entries.ftl")),
        )
        .expect("ftl");
        for p in Switches::HISTORICAL_PRESSURE {
            assert!(
                ftl.contains(&format!("history-rule-part-{p} = ")),
                "{locale}: {p}"
            );
        }
    }
}

/// Each milestone's months ahead of or behind history, the conditions with the value now, and
/// the month an entry closes unfinished.
#[test]
fn the_months_and_the_conditions() {
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let p = data.politics.as_ref().expect("politics");
    let mut world = data.new_world();
    let f = file();
    let at = f
        .entries
        .iter()
        .position(|e| e.key == "revisionist_rise")
        .expect("Germany's entry");
    let mut entries: Vec<EntryState> = f
        .entries
        .iter()
        .map(|e| EntryState {
            milestones: vec![None; e.milestones.len()],
            ..EntryState::default()
        })
        .collect();
    entries[at].opened = Some((1930, 1, 8));
    entries[at].milestones[0] = Some((1932, 4, 8));
    entries[at].milestones[1] = Some((1933, 8, 8));
    world.history_entries = EntriesState { entries };
    let read = |w: &bf_sim::game::GameWorld| {
        let date = Date::new(1935, 3, 1);
        bf_client::history_view::read_with(&f, w, Some(p), None, None, "GER", date).expect("view")
    };
    let v = read(&world);
    let e = &v.entries[0];
    let months: Vec<_> = e.milestones[..3]
        .iter()
        .map(|m| m.months_late(v.month))
        .collect();
    // February 1933, May 1933 and July 1933 in history; the last has not come by March 1935.
    assert_eq!(months, vec![Some(-10), Some(3), Some(20)]);
    assert_eq!(e.enter.len(), 1);
    assert_eq!(e.enter[0].limit(), Some((150, false)));
    assert!(e.enter[0].reading.now.is_some());
    assert_eq!(e.milestones[2].when.len(), 1);
    // The window ends in 1938, and the entry waits two years more.
    assert_eq!(e.closes(), (1941, 1));
    world.history_entries.entries[at].failing_since = Some((1934, 6, 8));
    assert_eq!(read(&world).entries[0].closes(), (1937, 6));
}

/// What came to stand against the player is told once and for a year: the agenda that comes to
/// hold, the pressure that begins and the one that grew by a tenth; what already stood when the
/// campaign opened is no news, but for the pressure of an entry opened in the last year.
#[test]
fn the_news_against_the_player() {
    use bf_client::history_view::{AlertKind, HistoryView, SourceLine, WarPush};
    let data = bf_sim::data::GameData::load(&root()).expect("game data");
    let g = data.agendas.as_deref().expect("agendas");
    let world = data.new_world();
    let f = file();
    let date = Date::new(1930, 1, 1);
    let base = bf_client::history_view::read_with(&f, &world, None, None, Some(g), "POL", date)
        .expect("view");
    // Germany's agenda alone, on or off, and a pressure of `share`.
    let at = |month: (i32, u8), on: bool, share: f64| -> HistoryView {
        let mut v = base.clone();
        v.month = month;
        v.agendas.retain(|a| a.tag == "GER");
        v.agendas[0].active = on;
        v.war_push = vec![WarPush {
            by: "SOV".into(),
            against: "POL".into(),
            share,
        }];
        v
    };
    let kinds = |v: &HistoryView| -> Vec<(String, &'static str, (i32, u8))> {
        v.alerts
            .iter()
            .map(|a| {
                let what = match a.what {
                    AlertKind::Agenda(_) => "agenda",
                    AlertKind::Push => "push",
                    AlertKind::PushGrew => "grew",
                };
                (a.by.clone(), what, a.since)
            })
            .collect()
    };
    let agenda = ("GER".to_owned(), "agenda", (1930, 2));

    // The campaign opens: both stand already.
    let mut open = at((1930, 1), true, 0.2);
    open.follow(None);
    assert!(kinds(&open).is_empty(), "{:?}", open.alerts);
    // The pressure's entry opened last year: the save keeps the day.
    let mut open = at((1930, 1), true, 0.2);
    open.sources = vec![SourceLine {
        entry: "e".into(),
        tag: "SOV".into(),
        proximity: 1.0,
        window: 1.0,
        add: 0.2,
        movements: Vec::new(),
        wars: vec![("m".into(), "POL".into())],
        opened: Some((1929, 6, 8)),
    }];
    open.follow(None);
    assert_eq!(kinds(&open), vec![("SOV".into(), "push", (1929, 6))]);

    // The agenda comes to hold and the pressure begins.
    let mut m1 = at((1930, 1), false, 0.0);
    m1.follow(None);
    let mut m2 = at((1930, 2), true, 0.05);
    m2.follow(Some(&m1));
    let push = ("SOV".to_owned(), "push", (1930, 2));
    assert_eq!(kinds(&m2), vec![agenda.clone(), push.clone()]);
    // Less than a tenth more: the same news, with the value of the month.
    let mut m3 = at((1930, 3), true, 0.14);
    m3.follow(Some(&m2));
    assert_eq!(kinds(&m3), vec![agenda.clone(), push]);
    assert_eq!(m3.alerts[1].share, 0.14);
    // A tenth over what was told, however slowly.
    let mut m4 = at((1930, 4), true, 0.15);
    m4.follow(Some(&m3));
    let grew = ("SOV".to_owned(), "grew", (1930, 4));
    assert_eq!(kinds(&m4), vec![agenda, grew.clone()]);
    // A year later the agenda's news is over; it still holds and is not told again.
    let mut later = at((1931, 2), true, 0.15);
    later.follow(Some(&m4));
    assert_eq!(kinds(&later), vec![grew]);
    // It stops holding and comes back: news again. The pressure gone leaves none.
    let mut off = at((1931, 3), false, 0.0);
    off.follow(Some(&later));
    assert!(kinds(&off).is_empty());
    let mut back = at((1931, 4), true, 0.0);
    back.follow(Some(&off));
    assert_eq!(kinds(&back), vec![("GER".into(), "agenda", (1931, 4))]);
    // One that holds back is no threat, and another player starts afresh.
    let mut held = at((1931, 4), true, 0.0);
    held.agendas[0].weight = -300;
    held.follow(Some(&off));
    assert!(kinds(&held).is_empty());
    let mut other = at((1931, 4), true, 0.0);
    off.tag = "CZE".into();
    other.follow(Some(&off));
    assert!(kinds(&other).is_empty());
}
