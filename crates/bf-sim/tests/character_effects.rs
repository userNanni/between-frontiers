//! H7b (switch `characters`): an agitator who appeared and lives leads its movement and adds up
//! to 30 % of the margin of a cause that holds; a group leader leads its interest group and
//! moves its backing of the laws it pushes; the dead lead nothing.

use std::path::PathBuf;

use bf_sim::characters::{CharacterState, CharactersFile, GROUP_LEADER_STANCE};
use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use bf_sim::polity::{AGITATOR_SHARE, Pressure, PressureTerm};
use laplace_schelling::Date;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn data(rules: &str) -> GameData {
    GameData::load_with(&root(), rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

/// Hitler, the agitator of `revisionism`: once he appears he leads it and the margin grows by
/// the agitator's share, by name; dead, the movement has no leader and no such term.
#[test]
fn the_agitator_leads_and_adds_to_a_cause_that_holds() {
    let d = data("characters");
    let setup = d.rules().characters.unwrap();
    let file: CharactersFile = ron::from_str(
        &std::fs::read_to_string(root().join("data/history/characters.ron")).unwrap(),
    )
    .unwrap();
    let hitler = file
        .characters
        .iter()
        .position(|c| c.key == "hitler")
        .unwrap();
    let p = d.politics.as_ref().unwrap();
    let k = p.movement("revisionism").unwrap();
    let mut w = d.new_world();
    let ger = index(&w, "GER");
    w.characters.characters = vec![CharacterState::default(); file.characters.len()];
    setup.lead(&mut w);
    assert_eq!(w.politics.movements[ger][k].leader, None);

    w.characters.characters[hitler].appeared = Some((1930, 1, 8));
    setup.lead(&mut w);
    let st = w.politics.movements[ger][k];
    assert_eq!(st.leader, Some(hitler as u32));
    let margin = 200;
    let led = Pressure::new(0, margin, &st, 0);
    assert_eq!(led.total(), margin + margin * AGITATOR_SHARE / 1000);
    assert!(led.terms.contains(&(PressureTerm::Leader, 60)));
    // No cause, no push.
    assert_eq!(Pressure::new(0, 0, &st, 0).total(), 0);
    // The kept pressure reads back by term.
    let mut kept = st;
    kept.pressure = led.total() as u16;
    assert_eq!(Pressure::of(&kept, 0).terms, led.terms);

    w.characters.characters[hitler].died = Some((1936, 1, 8));
    setup.lead(&mut w);
    assert_eq!(w.politics.movements[ger][k].leader, None);
}

/// A group leader (written here: none of the data's six is one) leads its group and pushes its
/// backing of its laws by the design value, of no other law.
#[test]
fn the_group_leader_pushes_the_laws_of_its_agenda() {
    let d = data("characters");
    let p = d.politics.as_ref().unwrap();
    let group = p.interest_groups[0].key.clone();
    let law = p.laws[0].key.clone();
    let file: CharactersFile = ron::from_str(&format!(
        r#"(characters: [(
            key: "leader",
            name: "Test",
            wikidata: "Q1",
            born: "1880-01-01",
            died: "1950-01-01",
            country: "GER",
            role: GroupLeader("{group}"),
            moves: ["revisionist_rise"],
            window: (1925, 1940),
            when: [],
            laws: ["{law}"],
        )])"#
    ))
    .unwrap();
    let mut w = d.new_world();
    let tags: Vec<String> = w.countries.iter().map(|(_, c)| c.tag.clone()).collect();
    let tags: Vec<&str> = tags.iter().map(String::as_str).collect();
    let setup = file.resolve(p, None, &tags, Date::new(1925, 1, 1)).unwrap();
    assert_eq!(setup.group_push(0, 0), GROUP_LEADER_STANCE);
    assert_eq!(setup.group_push(0, 1), 0);
    let ger = index(&w, "GER");
    w.characters.characters = vec![CharacterState {
        appeared: Some((1930, 1, 8)),
        died: None,
    }];
    setup.lead(&mut w);
    assert_eq!(w.politics.leaders[ger][0], Some(0));
    w.characters.characters[0].died = Some((1931, 1, 8));
    setup.lead(&mut w);
    assert_eq!(w.politics.leaders[ger][0], None);
}
