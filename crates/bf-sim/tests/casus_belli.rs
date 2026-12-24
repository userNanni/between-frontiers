//! H4 (switch `casus_belli`; `docs/history-rails.pt-BR.md`, HR1 and HR2): a cause, an open claim
//! or an open entry's war milestone gives a casus belli; a demand without one costs general
//! reputation and a grudge of the others that fades. Off, the casus belli is the cause alone and
//! a demand without one is free (W1).

use std::path::PathBuf;
use std::sync::Arc;

use bf_sim::data::GameData;
use bf_sim::game::GameWorld;
use bf_sim::history_entries::{EntriesFile, EntryState};
use bf_sim::treaty::Proposal;
use bf_sim::war::casus_belli::{CasusBelliSetup, Detail, Source, details, gather, month};
use bf_sim::war::crisis::open_crisis;
use laplace_schelling::{Date, Fixed};

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

fn demand(w: &GameWorld, by: u16, to: u16) -> Proposal {
    let tag = |c: u16| {
        w.countries
            .iter()
            .nth(usize::from(c))
            .unwrap()
            .1
            .tag
            .clone()
    };
    Proposal {
        side_a: vec![tag(by)],
        side_b: vec![tag(to)],
        clauses: Vec::new(),
        term_years: None,
        notice_years: 0,
    }
}

const BASE: &str = "war,crisis,forces";
const ON: &str = "war,crisis,forces,reputation,casus_belli";

/// The last crisis opened: its casus belli.
fn last_casus_belli(w: &GameWorld) -> bool {
    w.war.conflicts.crises.last().unwrap().casus_belli
}

#[test]
fn off_the_cause_alone_and_no_cost() {
    let d = data(BASE);
    assert!(d.rules().casus_belli.is_none());
    let mut w = d.new_world();
    assert!(w.casus_belli.is_empty());
    let (ger, pol) = (index(&w, "GER"), index(&w, "POL"));
    // Germany's claim on the Polish Corridor is no casus belli with the switch off.
    let p = demand(&w, ger, pol);
    open_crisis(&mut w, ger, pol, p, None);
    assert!(!last_casus_belli(&w));
    assert!(w.casus_belli.is_empty());
}

/// Germany claims the Polish Corridor from 1925 (`claims.ron`): its demand on Poland has a
/// casus belli and costs nothing. Its demand on France has none: charged next month as
/// reputation (per mille of GDP) and a grudge of 300 that loses 3 % a month.
#[test]
fn a_claim_is_a_casus_belli_and_a_demand_without_one_costs() {
    let d = data(ON);
    let setup = d.rules().casus_belli.expect("on");
    assert_eq!(
        (
            setup.rules.reputation,
            setup.rules.grudge,
            setup.rules.decay
        ),
        (20, 300, 30)
    );
    let mut w = d.new_world();
    assert!(w.casus_belli.on);
    let (ger, pol, fra) = (index(&w, "GER"), index(&w, "POL"), index(&w, "FRA"));
    let at = Date::new(1926, 1, 1);
    w.casus_belli.open = gather(&setup, &w, at);
    assert_eq!(w.casus_belli.of(ger, pol), Some(Source::Claim));
    assert_eq!(w.casus_belli.of(pol, ger), None);

    let p = demand(&w, ger, pol);
    open_crisis(&mut w, ger, pol, p, None);
    assert!(last_casus_belli(&w));
    assert!(w.casus_belli.pending.is_empty());

    let p = demand(&w, ger, fra);
    open_crisis(&mut w, ger, fra, p, None);
    assert!(!last_casus_belli(&w));
    assert_eq!(w.casus_belli.pending, vec![(ger, fra)]);

    let gdp = Fixed::from_int(1000);
    w.econ.markets[usize::from(ger)].gdp_last_year = gdp;
    let ch = month(&setup, &w, Date::new(1926, 2, 1));
    assert_eq!(ch.charged, 1);
    assert_eq!(ch.grudge[usize::from(ger)], 300);
    assert_eq!(ch.grudge[usize::from(fra)], 0);
    assert_eq!(ch.reputation, vec![("GER".to_owned(), Fixed::from_int(20))]);
    w.casus_belli.grudge = ch.grudge;
    w.casus_belli.pending.clear();
    for (t, v) in ch.reputation {
        w.treaties.pretext(&t, v);
    }
    assert_eq!(w.treaties.reputation["GER"].general, Fixed::from_int(20));
    assert_eq!(w.casus_belli.grudge(ger), 300);

    // A month later, nothing new: 3 % lost.
    let ch = month(&setup, &w, Date::new(1926, 3, 1));
    assert_eq!(ch.grudge[usize::from(ger)], 291);
    assert!(ch.reputation.is_empty());
}

/// A war milestone of an open entry (Japan against China, written here: the data has none
/// without a page source) gives a casus belli until the milestone is reached or the entry
/// closes.
#[test]
fn an_entrys_war_milestone_is_a_casus_belli_until_reached() {
    let d = data(ON);
    let rules = d.rules().casus_belli.expect("on");
    let file: EntriesFile = ron::from_str(
        r#"(entries: [(
            key: "continental_war",
            country: "JAP",
            window: (1931, 1945),
            enter: [],
            exit_years: 3,
            milestones: [
                (key: "war_in_china", when: [Law("universal_service")], reference_date: "1937-07-07", source: "test", casus_belli: Some("CHN")),
            ],
        )])"#,
    )
    .unwrap();
    let mut w = d.new_world();
    let tags: Vec<String> = w.countries.iter().map(|(_, c)| c.tag.clone()).collect();
    let tags: Vec<&str> = tags.iter().map(String::as_str).collect();
    let entries = file.resolve(d.politics.as_ref().unwrap(), &tags).unwrap();
    let setup = CasusBelliSetup {
        rules: rules.rules.clone(),
        claims: Vec::new(),
        claim_land: Default::default(),
        entries: Some(Arc::new(entries)),
    };
    let (jap, chn) = (index(&w, "JAP"), index(&w, "CHN"));
    let at = Date::new(1935, 1, 1);
    w.history_entries.entries = vec![EntryState {
        milestones: vec![None],
        ..EntryState::default()
    }];
    // Not open yet: nothing.
    assert!(gather(&setup, &w, at).is_empty());
    w.history_entries.entries[0].opened = Some((1931, 9, 1));
    assert_eq!(gather(&setup, &w, at), vec![(jap, chn, Source::Entry)]);
    let milestone = Detail::Entry {
        entry: 0,
        milestone: 0,
    };
    assert_eq!(details(Some(&setup), &w, at, jap), vec![(chn, milestone)]);
    assert!(details(Some(&setup), &w, at, chn).is_empty());
    assert!(details(None, &w, at, jap).is_empty());
    // Reached: no more.
    w.history_entries.entries[0].milestones[0] = Some((1937, 7, 7));
    assert!(gather(&setup, &w, at).is_empty());
    // Closed before it: none either.
    w.history_entries.entries[0].milestones[0] = None;
    w.history_entries.entries[0].closed = Some(((1936, 1, 1), false));
    assert!(gather(&setup, &w, at).is_empty());
}

/// The details a screen shows are the pairs the month gathers, each with its first source.
#[test]
fn the_details_are_what_the_month_gathers() {
    let d = data(ON);
    let rules = d.rules();
    let setup = rules.casus_belli.as_deref().expect("on");
    let w = d.new_world();
    let at = Date::new(1926, 1, 1);
    let mut all = Vec::new();
    for by in 0..w.countries.len() as u16 {
        for (to, detail) in details(Some(setup), &w, at, by) {
            let source = match detail {
                Detail::Cause => Source::Cause,
                Detail::Claim { .. } => Source::Claim,
                Detail::Entry { .. } => Source::Entry,
            };
            all.push((by, to, source));
        }
    }
    all.dedup_by_key(|x| (x.0, x.1));
    assert_eq!(all, gather(setup, &w, at));
    // The Polish Corridor: to 1934, over the state Poland holds.
    let (ger, pol) = (index(&w, "GER"), index(&w, "POL"));
    let corridor = details(Some(setup), &w, at, ger)
        .into_iter()
        .find(|(to, _)| *to == pol);
    let Some((_, Detail::Claim { until, states })) = corridor else {
        panic!("no claim on Poland: {corridor:?}");
    };
    assert_eq!(until, Some(1934));
    assert_eq!(states.len(), 1);
}
