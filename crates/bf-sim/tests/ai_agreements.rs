//! FN15 (switch `ai_agreements`, with `ai_alliance`; docs/ai.pt-BR.md): besides IA16's mutual
//! defences, the AI guarantees a weaker country with the same main enemy when only the stronger
//! would honour, signs non-aggression with a hostile country whose main enemy is elsewhere, and
//! proposes these agreements to the player at the table, who answers there.

use std::path::PathBuf;

use bf_sim::alliance::{Deal, DealKind, deals};
use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::treaty::ClauseKind;
use laplace_schelling::Date;

const ON: &str = "war,crisis,forces,ai_alliance,ai_agreements";
/// With the negotiation table, where the player answers (FN15 asks the player only with it).
const ON_TABLE: &str = "war,crisis,forces,negotiation,ai_alliance,ai_agreements";

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn session(d: &GameData, player: Option<&str>) -> Session {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    if let Some(p) = player {
        s.submit(GameCommand::ChoosePlayer { tag: p.into() });
    }
    s
}

fn tag(w: &GameWorld, i: u16) -> String {
    w.countries
        .iter()
        .nth(usize::from(i))
        .map(|(_, c)| c.tag.clone())
        .unwrap_or_default()
}

/// The agreements the AI signed, as (kind of the first clause, "A+B").
fn signed(w: &GameWorld) -> Vec<(String, String)> {
    w.treaties
        .agreements
        .iter()
        .filter(|a| a.key.starts_with("agreement-"))
        .map(|a| {
            (
                format!("{:?}", a.kept[0].kind),
                format!("{}+{}", a.side_a.join(","), a.side_b.join(",")),
            )
        })
        .collect()
}

/// This January's deals, as the system works them out (the world on 1 January).
fn january(d: &GameData, s: &Session) -> Vec<Deal> {
    let setup = d.rules().ai_alliance.expect("the alliance system");
    let w = s.world();
    let sh = &setup.shadow;
    let rel = bf_sim::relations::measure(&sh.relations, &sh.cat, w, sh.table.as_deref(), 1925);
    deals(&setup, w, &rel)
}

#[test]
fn it_needs_the_alliances() {
    let d = data("war,crisis,forces,ai_agreements");
    assert!(d.rules().ai_alliance.is_none());
    assert!(!d.rules().ai_alliance.is_some_and(|s| s.more));
    assert!(data(ON).rules().ai_alliance.is_some_and(|s| s.more));
}

/// On, January 1925 brings guarantees or non-aggression pacts besides the alliances; off, only
/// the alliances. The alliances are the same pairs either way or fewer (a country makes one
/// agreement a year).
#[test]
fn guarantees_and_non_aggression_are_signed() {
    let run = |rules: &str| {
        let d = data(rules);
        let mut s = session(&d, None);
        s.sim.run_until(Date::new(1925, 2, 1));
        signed(s.world())
    };
    let off = run("war,crisis,forces,ai_alliance");
    let on = run(ON);
    println!("off {off:?}\non {on:?}");
    assert!(off.iter().all(|(k, _)| k == "Defence"));
    assert!(
        on.iter().any(|(k, _)| k != "Defence"),
        "a guarantee or a non-aggression pact"
    );
    for (k, pair) in &on {
        if k == "Defence" {
            assert!(off.iter().any(|(_, p)| p == pair), "{pair}");
        }
    }
}

/// A guarantee is one way, from the stronger; a non-aggression pact binds both.
#[test]
fn the_clauses_of_each_kind() {
    let d = data(ON);
    let mut s = session(&d, None);
    s.sim.run_until(Date::new(1925, 2, 1));
    let w = s.world();
    for a in w
        .treaties
        .agreements
        .iter()
        .filter(|a| a.key.starts_with("agreement-"))
    {
        let c = &a.kept[0];
        match c.kind {
            ClauseKind::BorderGuarantee => {
                assert_eq!(a.side(&c.giver), vec![a.side_a[0].as_str()]);
                assert_eq!(a.side(&c.receiver), vec![a.side_b[0].as_str()]);
            }
            ClauseKind::NonAggression | ClauseKind::Defence => {
                assert_eq!(a.side(&c.giver).len(), 2, "{a:?}");
            }
            ref k => panic!("unexpected {k:?}"),
        }
    }
}

/// The player is asked at the table: one side of a deal the AI would sign, played, finds the
/// proposal open two weeks later, not signed; the AI's other deals go on.
#[test]
fn the_player_is_asked_at_the_table() {
    let d = data(ON_TABLE);
    let s = session(&d, None);
    let free = january(&d, &s);
    let w = s.world();
    let first = free
        .iter()
        .find(|x| x.kind == DealKind::NonAggression)
        .or(free.first())
        .copied()
        .expect("a deal in January 1925");
    let (ta, tb) = (tag(w, first.a), tag(w, first.b));
    println!("deal {first:?}: {ta} and {tb}");
    let mut s = session(&d, Some(&tb));
    let asked = january(&d, &s);
    let mine: Vec<_> = asked.iter().filter(|x| x.to_player).collect();
    println!("with {tb} played: {asked:?}");
    assert!(!mine.is_empty(), "a deal to the player");
    assert!(asked.iter().all(|x| {
        let p = s
            .world()
            .countries
            .iter()
            .position(|(id, _)| Some(id) == s.world().player)
            .map(|i| i as u16);
        x.to_player == (Some(x.a) == p || Some(x.b) == p)
    }));
    // Inside the table's deadline (four weeks).
    s.sim.run_until(Date::new(1925, 1, 15));
    let w = s.world();
    let open: Vec<_> = w
        .treaties
        .table
        .open
        .iter()
        .filter(|p| p.to == tb)
        .collect();
    println!("open to {tb}: {open:?}");
    assert!(!open.is_empty(), "the proposal waits for the player");
    assert!(
        !signed(w)
            .iter()
            .any(|(_, p)| p.split(['+', ',']).any(|t| t == tb)),
        "nothing signed for the player"
    );
}

/// The conference (`--ignored`): 1925–1950 with the switch, the agreements the AI signs each
/// year by kind, and what is in force at the end. `BF_AI_RULES` adds rules.
#[test]
#[ignore]
fn agreements_1925_1950() {
    let extra = std::env::var("BF_AI_RULES").unwrap_or_default();
    let rules = if extra.is_empty() {
        ON.to_owned()
    } else {
        format!("{ON},{extra}")
    };
    println!("rules: {rules}");
    let d = data(&rules);
    let mut s = session(&d, None);
    let mut seen = std::collections::BTreeSet::new();
    let mut by_kind = std::collections::BTreeMap::<String, u32>::new();
    for y in 1925..1950 {
        s.sim.run_until(Date::new(y, 12, 31));
        let w = s.world();
        for a in w
            .treaties
            .agreements
            .iter()
            .chain(w.treaties.ended.iter())
            .filter(|a| a.key.starts_with("agreement-"))
        {
            if seen.insert(a.key.clone()) {
                let k = format!("{:?}", a.kept[0].kind);
                *by_kind.entry(k.clone()).or_default() += 1;
                println!("{y} {k} {}+{}", a.side_a.join(","), a.side_b.join(","));
            }
        }
    }
    let w = s.world();
    println!("signed by kind: {by_kind:?}");
    println!("in force at the end: {:?}", signed(w));
}

/// Without the negotiation table the player could not answer: the AI proposes nothing to it, and
/// the AI's own agreements are the same as with the table.
#[test]
fn without_the_table_the_player_is_not_asked() {
    let open_to = |rules: &str| {
        let d = data(rules);
        let mut s = session(&d, Some("POL"));
        s.sim.run_until(Date::new(1925, 1, 15));
        let w = s.world();
        let mine = w
            .treaties
            .table
            .open
            .iter()
            .filter(|p| p.to == "POL")
            .count();
        (mine, signed(w))
    };
    let (with_table, signed_with) = open_to(ON_TABLE);
    let (without, signed_without) = open_to(ON);
    println!("open to Poland: with the table {with_table}, without {without}");
    assert!(with_table > 0, "asked with the table");
    assert_eq!(without, 0, "not asked without it");
    assert_eq!(signed_with, signed_without, "the AI's own agreements");
}
