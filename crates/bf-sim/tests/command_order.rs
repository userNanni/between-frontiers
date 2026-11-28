//! The order of `GameCommand`'s variants is part of the save: the command log is postcard, which
//! writes a variant by its index. A variant inserted in the middle shifts every one after it, and a
//! save made before reads the wrong command or does not load (the fronts' five commands, #394, and
//! `SetMethod`, #391, did that). New variants go at the end. `tests/schema/commands.txt` keeps the
//! order; `BF_BLESS=1 cargo test -p bf-sim --test command_order` appends the new ones at the end and
//! never rewrites an existing line.

use std::path::PathBuf;

use bf_sim::game::GameCommand;
use serde::de::{self, Deserialize, Deserializer, Visitor};

/// A deserializer that only records the variant names serde gives for an enum, in index order.
struct Probe;

#[derive(Debug)]
struct Seen(Vec<String>);

impl std::fmt::Display for Seen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

impl std::error::Error for Seen {}

impl de::Error for Seen {
    fn custom<T: std::fmt::Display>(_: T) -> Self {
        Seen(Vec::new())
    }
}

impl<'de> Deserializer<'de> for Probe {
    type Error = Seen;

    fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Seen> {
        Err(Seen(Vec::new()))
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        variants: &'static [&'static str],
        _: V,
    ) -> Result<V::Value, Seen> {
        Err(Seen(variants.iter().map(|v| (*v).to_owned()).collect()))
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option
        unit unit_struct newtype_struct seq tuple tuple_struct map struct identifier ignored_any
    }
}

fn variants() -> Vec<String> {
    match GameCommand::deserialize(Probe) {
        Err(Seen(v)) => v,
        Ok(_) => panic!("the probe does not deserialize"),
    }
}

#[test]
fn game_commands_keep_their_order() {
    let now = variants();
    let file = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/schema/commands.txt");
    let saved: Vec<String> = std::fs::read_to_string(&file)
        .unwrap_or_default()
        .replace("\r\n", "\n")
        .lines()
        .filter_map(|l| l.split_once(' ').map(|(_, n)| n.to_owned()))
        .collect();
    for (i, name) in saved.iter().enumerate() {
        assert_eq!(
            now.get(i),
            Some(name),
            "GameCommand's variant {i} was {name}: a new variant goes at the end of the enum, \
             never in the middle (the saves read commands by index; docs/saves.pt-BR.md)"
        );
    }
    if now.len() > saved.len() {
        assert!(
            std::env::var_os("BF_BLESS").is_some(),
            "new GameCommand variants at the end ({:?}): bless them with BF_BLESS=1 cargo test -p \
             bf-sim --test command_order",
            &now[saved.len()..]
        );
        let text: String = now
            .iter()
            .enumerate()
            .map(|(i, n)| format!("{i} {n}\n"))
            .collect();
        std::fs::write(&file, text).unwrap();
    }
}

/// The commands of the owner's saves of `ec971c03` (48 variants) keep their index: a save made then
/// with `AddWork` or `QueueWork` in its log reads the same command now. Postcard writes the index as
/// the first byte of the command.
#[test]
fn the_commands_of_the_saves_of_ec971c03_keep_their_index() {
    let now = variants();
    let at = |name: &str| now.iter().position(|v| v == name);
    assert_eq!(at("AddWork"), Some(32));
    assert_eq!(at("CancelWork"), Some(33));
    assert_eq!(at("SetScorchedEarth"), Some(46));
    assert_eq!(at("QueueWork"), Some(47));
    let bytes = laplace_schelling::save::encode_snapshot(&GameCommand::SetScorchedEarth {
        tag: "HUN".into(),
        enemy: "CZE".into(),
        on: true,
    })
    .unwrap();
    assert_eq!(bytes[0], 46, "postcard writes the variant's index first");
}

/// A save with a public work in its log loads back with the same hash and the same commands. The
/// session logs `AddWork` as `QueueWork` (#392); the saves of `61a1918e` hold `AddWork`, whose index
/// the test above keeps.
#[test]
fn a_save_with_work_commands_loads_back() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = bf_sim::data::GameData::load(&root).unwrap_or_else(|e| panic!("{e}"));
    let mut s = bf_sim::game::Session::new(
        d.new_world(),
        1925,
        laplace_schelling::Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "HUN".into() });
    s.submit(GameCommand::AddWork {
        tag: "HUN".into(),
        region: 0,
        kind: 0,
    });
    s.submit(GameCommand::QueueWork {
        tag: "HUN".into(),
        work: bf_sim::econ::state::Project {
            region: 0,
            kind: 0,
            method: 0,
            public: true,
            points: laplace_schelling::Fixed::ONE,
            left: laplace_schelling::Fixed::ONE,
        },
    });
    s.sim.run_until(laplace_schelling::Date::new(1925, 1, 20));
    let bytes = s.save("test", "commands").unwrap();
    let back = bf_sim::game::Session::load(&bytes, 2, Some(d.rules())).unwrap();
    assert_eq!(back.state_hash(), s.state_hash());
    let text: String = back
        .history()
        .entries()
        .iter()
        .map(|c| format!("{c:?}"))
        .collect();
    assert!(text.contains("QueueWork"), "{text}");
}
