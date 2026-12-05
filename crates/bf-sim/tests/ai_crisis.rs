//! IA13, the AI's crises and wars (switch `ai_crisis`, off; docs/ai.pt-BR.md): an AI country makes
//! the demand the shadow would make, for a territorial claim whose states `claims.ron` names; the
//! target answers as the AI does (W3); refused, the demander declares or backs down.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use laplace_schelling::Date;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn regions_of(w: &GameWorld, tag: &str) -> usize {
    let m = w.countries.iter().position(|(_, c)| c.tag == tag).unwrap();
    w.econ
        .regions
        .iter()
        .filter(|r| usize::from(r.market) == m)
        .count()
}

/// Germany claims the Saar (1925–1935, the League's commission) and, the shadow says, demands
/// it: the demand is the Saar's union, read as such (the clause names the Saar), so the Saar
/// weighs an existential demand, refuses, and Germany declares; the Saar, far weaker, asks for
/// the peace of the union, which Germany accepts (IA14), and the Saar is German by July 1925.
/// Off, nobody demands.
#[test]
fn the_ai_demands_a_claim_and_the_target_weighs_it() {
    let run = |rules: &str| -> (usize, bool) {
        let d = data(rules);
        let mut s = Session::new(
            d.new_world(),
            1925,
            Date::new(1925, 1, 1),
            2,
            Some(d.rules()),
        );
        let mut war = false;
        let mut day = Date::new(1925, 1, 1).to_days();
        while Date::from_days(day) < Date::new(1925, 7, 1) {
            day += 7;
            s.sim.run_until(Date::from_days(day));
            let w = s.world();
            let ix = |t: &str| w.countries.iter().position(|(_, c)| c.tag == t).unwrap() as u16;
            war |= w.war.conflicts.wars.iter().any(|x| {
                x.side_a.first() == Some(&ix("GER"))
                    && x.side_b.first() == Some(&ix("SAA"))
                    && bf_sim::war::crisis::states_asked(&x.demand).1
            });
        }
        (regions_of(s.world(), "SAA"), war)
    };
    let start = regions_of(&data("war,crisis,forces").new_world(), "SAA");
    assert!(start > 0);
    let off = run("war,crisis,forces");
    let on = run("war,crisis,forces,negotiation,ai_peace,ai_crisis");
    println!("the Saar: start {start} regions, off {off:?}, on {on:?}");
    assert_eq!(off, (start, false), "off, nobody demands");
    assert_eq!(
        on,
        (0, true),
        "on, Germany demands the Saar's union, declares, and the peace gives it the Saar"
    );
}

/// IA13 needs the table (`negotiation`) and the AI's peace (`ai_peace`; the owner's NEG1).
#[test]
fn ai_crisis_needs_the_table() {
    for rules in [
        "war,crisis,forces,ai_crisis",
        "war,crisis,forces,negotiation,ai_crisis",
        "war,crisis,forces,ai_peace,ai_crisis",
    ] {
        assert!(data(rules).rules().ai_crisis.is_none(), "{rules}");
    }
    assert!(
        data("war,crisis,forces,negotiation,ai_peace,ai_crisis")
            .rules()
            .ai_crisis
            .is_some()
    );
}

/// The century with the AI acting, for the PR: by decade, the crises the AI opened, the wars
/// declared, and the pairs; with `BF_AI_RULES` added (e.g. `forces_1925_quality,forces_1925_standard`).
/// Run in the slot: `bf-cargo test --release -p bf-sim --test ai_crisis -- --ignored century --nocapture`.
#[test]
#[ignore = "long: a century, run in the slot"]
fn a_century_of_ai_crises() {
    let extra = std::env::var("BF_AI_RULES").unwrap_or_default();
    let rules = if extra.is_empty() {
        "war,crisis,forces,negotiation,ai_peace,ai_crisis".to_owned()
    } else {
        format!("war,crisis,forces,negotiation,ai_peace,ai_crisis,{extra}")
    };
    let d = data(&rules);
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    let mut seen_crises = std::collections::BTreeSet::new();
    let mut seen_ids = 0u32;
    let mut seen_wars = std::collections::BTreeSet::new();
    let mut by_decade: std::collections::BTreeMap<i32, (u32, u32)> = Default::default();
    let mut lines = Vec::new();
    let tag = |w: &GameWorld, c: u16| {
        w.countries
            .iter()
            .nth(usize::from(c))
            .map(|(_, x)| x.tag.clone())
            .unwrap_or_default()
    };
    let mut day = Date::new(1925, 1, 1).to_days();
    while Date::from_days(day) < Date::new(2026, 1, 1) {
        day += 7;
        s.sim.run_until(Date::from_days(day));
        let w = s.world();
        let year = Date::from_days(day).year;
        let e = by_decade.entry(year / 10 * 10).or_default();
        // Every crisis opened counts, also one the target accepted in the same week (its id).
        let next = w.war.conflicts.next_id;
        for id in seen_ids..next {
            if !w.war.conflicts.crises.iter().any(|k| k.id == id) {
                e.0 += 1;
                lines.push(format!(
                    "{year} crisis {id} opened and closed within the week"
                ));
            }
        }
        seen_ids = next;
        for k in &w.war.conflicts.crises {
            if seen_crises.insert(k.id) {
                e.0 += 1;
                lines.push(format!(
                    "{year} crisis {} -> {}",
                    tag(w, k.by),
                    tag(w, k.target)
                ));
            }
        }
        for war in &w.war.conflicts.wars {
            if seen_wars.insert(war.id) {
                e.1 += 1;
                lines.push(format!(
                    "{year} war {:?} against {:?}",
                    war.side_a.iter().map(|c| tag(w, *c)).collect::<Vec<_>>(),
                    war.side_b.iter().map(|c| tag(w, *c)).collect::<Vec<_>>()
                ));
            }
        }
    }
    println!("rules: {rules}");
    println!("by decade: crises opened / wars declared");
    for (d, (c, w)) in &by_decade {
        println!("  {d}s: {c} / {w}");
    }
    for l in &lines {
        println!("  {l}");
    }
}

/// The AI's demands read by the crisis (`war::crisis::states_asked`, `money_asked`): the clauses
/// name the target (`Side::Parties`), and the states and the money asked are read; before the fix
/// the demand read as empty.
#[test]
fn the_ai_demand_is_read_with_its_named_target() {
    use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
    use laplace_schelling::Fixed;
    let demand = |kind: ClauseKind, giver: Side| Proposal {
        side_a: vec!["GER".into()],
        side_b: vec!["SAA".into()],
        clauses: vec![Clause {
            kind,
            giver,
            receiver: Side::Parties(vec!["GER".into()]),
            until: None,
            note: None,
        }],
        term_years: None,
        notice_years: 0,
    };
    let cede = ClauseKind::CedeStates {
        states: vec!["SAA-SAAR".into()],
    };
    let ceded = demand(cede.clone(), Side::Parties(vec!["SAA".into()]));
    let (states, union) = bf_sim::war::crisis::states_asked(&ceded);
    assert_eq!(states, vec!["SAA-SAAR"]);
    assert!(!union);
    let united = demand(ClauseKind::Union, Side::Parties(vec!["SAA".into()]));
    assert!(bf_sim::war::crisis::states_asked(&united).1);
    let pay = ClauseKind::Payment {
        amount: Fixed::from_int(500),
    };
    assert_eq!(
        bf_sim::war::crisis::money_asked(
            &demand(pay.clone(), Side::Parties(vec!["SAA".into()])),
            1
        ),
        Fixed::from_int(500)
    );
    // The demander giving is not the target giving.
    assert_eq!(
        bf_sim::war::crisis::money_asked(&demand(pay, Side::Parties(vec!["GER".into()])), 1),
        Fixed::ZERO
    );
    let senior = demand(cede, Side::Senior);
    assert!(bf_sim::war::crisis::states_asked(&senior).0.is_empty());
}

/// The conference of IA13 from 1925 to 1950 (`--ignored`): every crisis the AI opened with what
/// it asks (states, union, money), every war, and every state that changed hands with whether a
/// war between the two was under way (no war: the target yielded).
#[test]
#[ignore = "long: 25 years, run in the slot"]
fn ai_crises_1925_1950() {
    let extra = std::env::var("BF_AI_RULES").unwrap_or_default();
    let rules = if extra.is_empty() {
        "war,crisis,forces,negotiation,ai_peace,ai_crisis".to_owned()
    } else {
        format!("war,crisis,forces,negotiation,ai_peace,ai_crisis,{extra}")
    };
    println!("rules: {rules}");
    let d = data(&rules);
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    let tag = |w: &GameWorld, c: u16| {
        w.countries
            .iter()
            .nth(usize::from(c))
            .map(|(_, x)| x.tag.clone())
            .unwrap_or_default()
    };
    let key = |id: u16| {
        d.border_rules
            .state_ids
            .iter()
            .find(|(_, v)| **v == id)
            .map(|(k, _)| k.clone())
            .unwrap_or_default()
    };
    let mut seen = std::collections::BTreeSet::new();
    let mut wars = std::collections::BTreeSet::new();
    let mut pairs = std::collections::BTreeSet::new();
    let mut live = std::collections::BTreeSet::new();
    let mut owners: Vec<(u16, u16)> = s
        .world()
        .econ
        .regions
        .iter()
        .map(|r| (r.state, r.market))
        .collect();
    let mut next = s.world().war.conflicts.next_id;
    let (mut crises, mut quick, mut yielded, mut by_war) = (0, 0, 0, 0);
    let mut day = Date::new(1925, 1, 1).to_days();
    while Date::from_days(day) < Date::new(1950, 1, 1) {
        day += 7;
        s.sim.run_until(Date::from_days(day));
        let w = s.world();
        let dt = Date::from_days(day);
        for k in &w.war.conflicts.crises {
            if seen.insert(k.id) {
                crises += 1;
                let (st, union) = bf_sim::war::crisis::states_asked(&k.demand);
                let money = bf_sim::war::crisis::money_asked(&k.demand, 1);
                println!(
                    "{}-{:02} crisis {} {} -> {}: states {:?}, union {union}, money {}",
                    dt.year,
                    dt.month,
                    k.id,
                    tag(w, k.by),
                    tag(w, k.target),
                    st,
                    money.to_int_floor()
                );
            }
        }
        for id in next..w.war.conflicts.next_id {
            if !seen.contains(&id) && !w.war.conflicts.wars.iter().any(|x| x.id == id) {
                quick += 1;
                println!(
                    "{}-{:02} crisis {id} opened and closed within the week",
                    dt.year, dt.month
                );
            }
        }
        next = w.war.conflicts.next_id;
        for x in &w.war.conflicts.wars {
            for &p in &x.side_a {
                for &q in &x.side_b {
                    pairs.insert((p.min(q), p.max(q)));
                }
            }
            if wars.insert(x.id) {
                println!(
                    "{}-{:02} war {:?} against {:?} (crisis {})",
                    dt.year,
                    dt.month,
                    x.side_a.iter().map(|c| tag(w, *c)).collect::<Vec<_>>(),
                    x.side_b.iter().map(|c| tag(w, *c)).collect::<Vec<_>>(),
                    x.crisis
                );
            }
        }
        for id in live.iter().copied().collect::<Vec<_>>() {
            if !w.war.conflicts.wars.iter().any(|x| x.id == id) {
                live.remove(&id);
                let signed = w
                    .treaties
                    .table
                    .closed
                    .iter()
                    .rev()
                    .find(|c| c.date.to_days() > day - 14)
                    .map(|c| format!("{} -> {}: {:?}", c.from, c.to, c.outcome));
                println!(
                    "{}-{:02} war {id} ended; last at the table: {signed:?}",
                    dt.year, dt.month
                );
            }
        }
        for x in &w.war.conflicts.wars {
            live.insert(x.id);
        }
        let now: Vec<(u16, u16)> = w.econ.regions.iter().map(|r| (r.state, r.market)).collect();
        if now.len() == owners.len() {
            for (a, b) in owners.iter().zip(&now) {
                if a.1 != b.1 {
                    let fought = pairs.contains(&(a.1.min(b.1), a.1.max(b.1)));
                    if fought {
                        by_war += 1;
                    } else {
                        yielded += 1;
                    }
                    println!(
                        "{}-{:02} {} {} -> {}{}",
                        dt.year,
                        dt.month,
                        key(b.0),
                        tag(w, a.1),
                        tag(w, b.1),
                        if fought { " (a war between them)" } else { "" }
                    );
                }
            }
        }
        owners = now;
    }
    println!(
        "1925-1950: {crises} crises seen open, {quick} closed within the week, {} wars; regions changed hands {yielded} without war, {by_war} at war",
        wars.len()
    );
}

/// War item 5 (`claim_held`): China claims Kwantung from Japan (`claims.ron`, from 1931, no end).
/// The claim moves a demand while Japan holds the state; once China holds it, not any more (off,
/// China demanded it again every five years and declared on a refusal Japan could not undo).
#[test]
fn a_claim_won_is_not_demanded_again() {
    let rules = "war,crisis,forces,negotiation,ai_peace,ai_crisis,claim_held";
    let d = data(rules);
    let setup = d.rules().ai_crisis.expect("ai_crisis");
    assert!(setup.rules.claim_held);
    assert!(
        !data("war,crisis,forces,negotiation,ai_peace,ai_crisis")
            .rules()
            .ai_crisis
            .unwrap()
            .rules
            .claim_held
    );
    let mut w = d.new_world();
    let ix =
        |w: &GameWorld, t: &str| w.countries.iter().position(|(_, c)| c.tag == t).unwrap() as u16;
    let (chn, jap) = (ix(&w, "CHN"), ix(&w, "JAP"));
    assert!(bf_sim::shadow::target_holds(&setup, &w, chn, jap));
    let kw = *d.border_rules.state_ids.get("CHN-KWANTUNG").unwrap();
    for r in w.econ.regions.iter_mut().filter(|r| r.state == kw) {
        r.market = chn;
    }
    assert!(!bf_sim::shadow::target_holds(&setup, &w, chn, jap));
    // A pair without a claim on states counts as held: the claim's dates decide.
    assert!(bf_sim::shadow::target_holds(&setup, &w, jap, chn));
}

/// 3 (`crisis_after_peace`): a pair bound by a treaty signed at the table opens no crisis while
/// it holds, nor `cooldown_months` (60) after it ends. Off, the month of the pair's cycle alone
/// brought China and Japan's war back every five years on 2 June (1947 to 2022, the full
/// profile, docs/calibration-war.pt-BR.md).
#[test]
fn the_peace_holds_the_pair() {
    use bf_sim::shadow::peace_holds;
    use bf_sim::treaty::{Agreement, AgreementStatus};
    let base = "war,crisis,forces,negotiation,ai_peace,ai_crisis";
    assert!(
        data(&format!("{base},crisis_after_peace"))
            .rules()
            .ai_crisis
            .unwrap()
            .rules
            .after_peace
    );
    assert!(!data(base).rules().ai_crisis.unwrap().rules.after_peace);
    let d = data(base);
    let mut w = d.new_world();
    let peace = |status| Agreement {
        id: 0,
        key: "agreement-7".into(),
        side_a: vec!["JAP".into()],
        side_b: vec!["CHN".into()],
        signed: 1947,
        term_years: None,
        notice_years: 0,
        kept: Vec::new(),
        status,
    };
    let at = |y, m| Date::new(y, m, 1);
    assert!(!peace_holds(&w, at(1948, 1), 60, "CHN", "JAP"));
    w.treaties.sign(peace(AgreementStatus::InForce));
    assert!(peace_holds(&w, at(1948, 1), 60, "CHN", "JAP"));
    assert!(peace_holds(&w, at(2020, 1), 60, "JAP", "CHN"));
    assert!(!peace_holds(&w, at(1948, 1), 60, "CHN", "MGL"));
    // Ended in 1950: held to the end of 1955, free from 1956.
    w.treaties.agreements.clear();
    w.treaties
        .ended
        .push(peace(AgreementStatus::Ended { year: 1950 }));
    assert!(peace_holds(&w, at(1955, 6), 60, "CHN", "JAP"));
    assert!(!peace_holds(&w, at(1956, 6), 60, "CHN", "JAP"));
    // A treaty of 1925 (not signed at the table) does not hold the pair.
    w.treaties.ended.clear();
    let mut old = peace(AgreementStatus::InForce);
    old.key = "nine_power_treaty".into();
    w.treaties.sign(old);
    assert!(!peace_holds(&w, at(1948, 1), 60, "CHN", "JAP"));
}
