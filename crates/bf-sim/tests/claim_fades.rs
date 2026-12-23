//! Switch `claim_fades` (RV2, `docs/relations.pt-BR.md`, "Reivindicações"): the part of the
//! hostility an ended claim leaves falls month by month, faster with the land handed over than
//! with the claim closed while the target holds it. Off, it vanishes with the claim.

use std::path::PathBuf;

use bf_sim::claim_memory::month;
use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use bf_sim::treaty::{Agreement, AgreementStatus, BreachCause, Clause, ClauseKind, Side};
use bf_sim::war::casus_belli::{Source, gather};
use laplace_schelling::{Date, Fixed};

const BASE: &str = "war,crisis,forces,reputation,casus_belli,claim_land,claim_treaty";

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

fn hand(d: &GameData, w: &mut GameWorld, state: &str, to: u16) {
    let id = d.border_rules.state_ids[state];
    for r in w.econ.regions.iter_mut().filter(|r| r.state == id) {
        r.market = to;
    }
}

/// The claim's term of the pair's hostility in `year`.
fn term(d: &GameData, w: &GameWorld, a: &str, b: &str, year: i32) -> i32 {
    let s = d.relations_setup().unwrap();
    let rel = bf_sim::relations::measure(&s, &d.catalogue, w, d.community_table.as_deref(), year);
    rel.pair(index(w, a), index(w, b))
        .map_or(0, |p| p.terms.claim)
}

/// `n` months of the rule in `year`.
fn months(d: &GameData, w: &mut GameWorld, year: i32, n: u32) {
    let setup = d.rules().claim_memory.unwrap();
    for _ in 0..n {
        w.claim_memory = month(&setup, w, year);
    }
}

#[test]
fn land_handed_over_halves_the_part_in_two_years() {
    let d = data(&format!("{BASE},claim_fades"));
    let mut w = d.new_world();
    let (ger, pol) = (index(&w, "GER"), index(&w, "POL"));
    months(&d, &mut w, 1926, 1);
    assert_eq!(term(&d, &w, "GER", "POL", 1926), 1000);
    hand(&d, &mut w, "POL-POMORZE", ger);
    months(&d, &mut w, 1926, 1);
    assert_eq!(term(&d, &w, "GER", "POL", 1926), 970);
    // The claim itself is over: only the hostility remembers.
    let open = gather(&d.rules().casus_belli.unwrap(), &w, Date::new(1926, 1, 1));
    assert!(!open.contains(&(ger, pol, Source::Claim)));
    months(&d, &mut w, 1926, 23);
    let half = term(&d, &w, "GER", "POL", 1926);
    assert!((470..500).contains(&half), "{half}");
    // The land taken back: whole again.
    hand(&d, &mut w, "POL-POMORZE", pol);
    months(&d, &mut w, 1926, 1);
    assert_eq!(term(&d, &w, "GER", "POL", 1926), 1000);
}

/// Germany's claim closes in 1934 with the Corridor still Polish: the slow pace.
#[test]
fn a_claim_closed_by_its_date_halves_in_seventeen_years() {
    let d = data(&format!("{BASE},claim_fades"));
    let mut w = d.new_world();
    months(&d, &mut w, 1934, 1);
    months(&d, &mut w, 1935, 24);
    let two = term(&d, &w, "GER", "POL", 1935);
    assert!((915..930).contains(&two), "{two}");
    months(&d, &mut w, 1935, 180);
    let half = term(&d, &w, "GER", "POL", 1935);
    assert!((490..510).contains(&half), "{half}");
}

/// With `claim_treaty`: Germany recognises the border while the Corridor is still Polish. The
/// claim is over at once, its part of the hostility falls at the slow pace, and Germany breaking
/// the treaty brings the whole of it back.
#[test]
fn a_claim_renounced_by_treaty_halves_in_seventeen_years_until_it_is_broken() {
    let d = data(&format!("{BASE},claim_fades"));
    let mut w = d.new_world();
    let (ger, pol) = (index(&w, "GER"), index(&w, "POL"));
    let casus_belli = |w: &GameWorld| {
        gather(&d.rules().casus_belli.unwrap(), w, Date::new(1926, 1, 1)).contains(&(
            ger,
            pol,
            Source::Claim,
        ))
    };
    months(&d, &mut w, 1926, 1);
    assert_eq!(term(&d, &w, "GER", "POL", 1926), 1000);
    assert!(casus_belli(&w));
    let id = w.treaties.sign(Agreement {
        id: 0,
        key: "test".into(),
        side_a: vec!["GER".into()],
        side_b: vec!["POL".into()],
        signed: 1926,
        term_years: None,
        notice_years: 0,
        kept: vec![Clause {
            kind: ClauseKind::Recognition { border: true },
            giver: Side::Senior,
            receiver: Side::Junior,
            until: None,
            note: None,
        }],
        status: AgreementStatus::InForce,
    });
    months(&d, &mut w, 1926, 1);
    assert_eq!(term(&d, &w, "GER", "POL", 1926), 996);
    assert!(!casus_belli(&w));
    // Two years on it is far from half, the pace of land handed over.
    months(&d, &mut w, 1926, 23);
    let two = term(&d, &w, "GER", "POL", 1926);
    assert!((915..930).contains(&two), "{two}");
    months(&d, &mut w, 1926, 180);
    let half = term(&d, &w, "GER", "POL", 1926);
    assert!((490..510).contains(&half), "{half}");
    w.treaties
        .record_breach(
            id,
            0,
            "GER",
            Fixed::ONE,
            Date::new(1926, 1, 1),
            BreachCause::TestFailed,
        )
        .unwrap();
    assert_eq!(term(&d, &w, "GER", "POL", 1926), 1000);
    assert!(casus_belli(&w));
    months(&d, &mut w, 1926, 1);
    assert_eq!(term(&d, &w, "GER", "POL", 1926), 1000);
}

/// Off, no memory is kept and the part goes with the claim; a claim that had ended before the
/// switch (an old save) leaves nothing.
#[test]
fn off_or_ended_before_nothing_is_left() {
    let off = data(BASE);
    assert!(off.rules().claim_memory.is_none());
    let mut w = off.new_world();
    let ger = index(&w, "GER");
    hand(&off, &mut w, "POL-POMORZE", ger);
    assert_eq!(term(&off, &w, "GER", "POL", 1926), 0);
    let on = data(&format!("{BASE},claim_fades"));
    months(&on, &mut w, 1926, 1);
    assert_eq!(term(&on, &w, "GER", "POL", 1926), 0);
}
