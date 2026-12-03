//! FN10 (switch `ai_cause`, with `ai_crisis`): with no territorial motive, the AI demands a
//! reparation for the breaches the other committed against it in the last `years`, else for its
//! NB1 grievance, under IA13's thresholds.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::shadow::{Motive, reparation};
use bf_sim::treaty::{Breach, BreachCause, ClauseKind};
use laplace_schelling::{Date, Fixed};

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

const BASE: &str = "war,crisis,forces,negotiation,ai_peace,ai_crisis";

fn breach(by: &str, harmed: &[&str], value: i64, year: i32) -> Breach {
    Breach {
        id: 0,
        agreement: 0,
        clause: 0,
        by: by.into(),
        harmed: harmed.iter().map(|t| (*t).into()).collect(),
        value: Fixed::from_int(value),
        date: Date::new(year, 3, 1),
        cause: BreachCause::ServiceUnpaid,
    }
}

#[test]
fn off_there_is_no_reparation() {
    let cause = |r: &str| data(r).rules().ai_crisis.and_then(|s| s.rules.cause);
    assert!(cause(BASE).is_none());
    assert!(cause(&format!("{BASE},ai_cause")).is_some());
    // The shadow (record only) keeps the territorial motives alone.
    assert!(
        data("war,crisis,forces,shadow_ai,ai_cause")
            .rules()
            .shadow
            .and_then(|s| s.rules.cause)
            .is_none()
    );
}

/// The breach's share of the harmed, within `years`; else the grievance from its floor.
#[test]
fn the_reparation_asked() {
    let d = data(&format!("{BASE},ai_cause"));
    let c = d.rules().ai_crisis.unwrap().rules.cause.unwrap();
    let mut w = d.new_world();
    let (fra, ger, usa) = (index(&w, "FRA"), index(&w, "GER"), index(&w, "USA"));
    w.treaties
        .breaches
        .push(breach("GER", &["FRA", "GBR"], 100, 1925));
    assert_eq!(
        reparation(&c, &w, fra, ger, 1925),
        Some((Motive::Cause, Fixed::from_int(50)))
    );
    assert_eq!(
        reparation(&c, &w, fra, ger, 1925 + c.years - 1).map(|x| x.0),
        Some(Motive::Cause)
    );
    assert_eq!(reparation(&c, &w, fra, ger, 1925 + c.years), None);
    assert_eq!(reparation(&c, &w, ger, fra, 1925), None, "only the harmed");
    // The grievance: below its floor nothing, at 600 its share of the money.
    w.econ.markets[usize::from(usa)].gdp_last_year = Fixed::from_int(1_000_000);
    w.grievance.pairs = vec![bf_sim::war::grievance::Grievance {
        neutral: usa,
        against: ger,
        value: c.grievance_min - 1,
    }];
    assert_eq!(reparation(&c, &w, usa, ger, 1925), None);
    w.grievance.pairs[0].value = 600;
    let want = Fixed::from_int(1_000_000)
        .mul_ratio(i64::from(c.grievance_money), 1000)
        .mul_ratio(600, 1000);
    assert_eq!(
        reparation(&c, &w, usa, ger, 1925),
        Some((Motive::Grievance, want))
    );
}

/// The AI acts: France, with every threshold of IA13 opened (the test is of the motive, not of
/// the thresholds), demands of Siam, the player, the reparation for a breach Siam committed
/// against it; off, nothing.
#[test]
fn france_demands_the_reparation() {
    let run = |rules: &str| -> Option<Fixed> {
        let mut d = data(rules);
        let sh = d.shadow.as_mut().unwrap();
        sh.hostility_min = -1000;
        sh.power_ratio = 0;
        sh.threat_max = u32::MAX;
        sh.value_weight = 1_000_000;
        sh.cooldown_months = 1;
        sh.stake_min = 1;
        let mut w = d.new_world();
        let gdp = w.econ.markets[usize::from(index(&w, "FRA"))].gdp_last_year;
        // A tenth of France's GDP.
        let value = (gdp / 10).to_int_floor().max(1);
        w.treaties
            .breaches
            .push(breach("SIA", &["FRA"], value, 1925));
        let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
        s.submit(GameCommand::ChoosePlayer { tag: "SIA".into() });
        s.sim.run_until(Date::new(1925, 3, 1));
        let w = s.world();
        let (fra, sia) = (index(w, "FRA"), index(w, "SIA"));
        let asked = w
            .war
            .conflicts
            .crises
            .iter()
            .find(|k| k.by == fra && k.target == sia)
            .and_then(|k| {
                k.demand.clauses.iter().find_map(|c| match c.kind {
                    ClauseKind::Payment { amount } => Some(amount),
                    _ => None,
                })
            });
        println!("{rules}: France asks Siam {asked:?} (breach {value})");
        asked
    };
    assert_eq!(run(BASE), None);
    assert!(run(&format!("{BASE},ai_cause")).is_some_and(|a| a.is_positive()));
}

/// The conference, 1925 to `BF_YEARS` (25) later, with the data's thresholds, with and without
/// the switch (with `clause_tests` and `blockade_grievance`, the sources of the causes, and
/// `BF_AI_RULES` added): every crisis opened, with what it asked, and every war.
#[test]
#[ignore = "long: two runs of 25 years, run in the slot"]
fn crises_by_cause() {
    let years: i32 = std::env::var("BF_YEARS")
        .ok()
        .and_then(|y| y.parse().ok())
        .unwrap_or(25);
    let extra = std::env::var("BF_AI_RULES").unwrap_or_default();
    for on in [false, true] {
        let mut rules = format!("{BASE},clause_tests,blockade_grievance");
        if on {
            rules += ",ai_cause";
        }
        if !extra.is_empty() {
            rules += ",";
            rules += &extra;
        }
        println!("== rules: {rules}");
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
        let (mut crises, mut wars) = (
            std::collections::BTreeSet::new(),
            std::collections::BTreeSet::new(),
        );
        let mut breaches = 0;
        let mut day = Date::new(1925, 1, 1).to_days();
        let end = Date::new(1925 + years, 1, 1);
        while Date::from_days(day) < end {
            // Daily around the first of the month, when IA13 acts, so a crisis the AI answers in
            // the week is seen.
            day += 1;
            let date = Date::from_days(day);
            if date.day > 8 {
                continue;
            }
            s.sim.run_until(date);
            let w = s.world();
            for k in &w.war.conflicts.crises {
                if crises.insert(k.id) {
                    let what: Vec<String> = k
                        .demand
                        .clauses
                        .iter()
                        .map(|c| match &c.kind {
                            ClauseKind::Payment { amount } => {
                                let gdp = w.econ.markets[usize::from(k.by)].gdp_last_year;
                                format!(
                                    "payment {:.1} ‰ of its GDP",
                                    if gdp.is_positive() {
                                        (*amount / gdp).to_f64_lossy() * 1000.0
                                    } else {
                                        0.0
                                    }
                                )
                            }
                            ClauseKind::CedeStates { states } => format!("states {states:?}"),
                            other => format!("{other:?}"),
                        })
                        .collect();
                    println!(
                        "  {}-{:02} crisis {} {} -> {}: {}",
                        date.year,
                        date.month,
                        k.id,
                        tag(w, k.by),
                        tag(w, k.target),
                        what.join(", ")
                    );
                }
            }
            for war in &w.war.conflicts.wars {
                if wars.insert(war.id) {
                    println!(
                        "  {}-{:02} war {:?} against {:?}",
                        date.year,
                        date.month,
                        war.side_a.iter().map(|c| tag(w, *c)).collect::<Vec<_>>(),
                        war.side_b.iter().map(|c| tag(w, *c)).collect::<Vec<_>>()
                    );
                }
            }
            breaches = w.treaties.breaches.len();
        }
        let w = s.world();
        let grievances = w.grievance.pairs.iter().filter(|g| g.value > 0).count();
        println!(
            "  at the end: {} crises seen, {} wars, {breaches} breaches, {grievances} grievances",
            crises.len(),
            wars.len()
        );
    }
}
