//! IA15 (switch `ai_mobilise`): each January a country without a player moves its conscription
//! law, its months of service and its research focus by its military budget over its forces'
//! floor (the drive, `war::mobilise`).

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use bf_sim::war::mobilise::{AiMobilise, drive};
use laplace_schelling::Date;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn data(rules: &str) -> GameData {
    GameData::load_with(&root(), rules).unwrap_or_else(|e| panic!("{e}"))
}

fn session(d: &GameData) -> Session {
    Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    )
}

fn system(d: &GameData) -> AiMobilise {
    let r = d.rules();
    let (mil, peace) = r.war.clone().unwrap();
    AiMobilise {
        setup: r.ai_mobilise.clone().expect("ai_mobilise on"),
        mil,
        peace,
        cat: r.catalogue.clone(),
        politics: r.politics.clone(),
        tree: r.tree.clone(),
        combat: r.fight.is_some(),
    }
}

/// The conscription law in force of `ci`, by key.
fn law(d: &GameData, w: &GameWorld, ci: usize) -> String {
    let p = d.rules().politics.unwrap();
    let g = p
        .groups
        .iter()
        .position(|g| g.key == "conscription")
        .unwrap();
    w.politics
        .law_in_force(ci, g)
        .map_or("-".into(), |l| p.laws[usize::from(l)].key.clone())
}

#[test]
fn off_there_is_no_system_and_it_needs_the_budget() {
    assert!(data("").rules().ai_mobilise.is_none());
    assert!(data("ai_mobilise").rules().ai_mobilise.is_none());
    assert!(data("ai_budget").rules().ai_mobilise.is_none());
    assert!(data("ai_budget,ai_mobilise").rules().ai_mobilise.is_some());
}

/// A drive above `law_up` asks for the next stronger law where the groups do not block it, and
/// one at `research_up` turns the new science to military technology.
#[test]
fn a_full_drive_asks_for_conscription_and_military_research() {
    let d = data("ai_budget,ai_mobilise,reserve_cohorts");
    let mut s = session(&d);
    // A year, so that the budget has fixed its levers.
    s.sim.run_until(Date::new(1926, 2, 1));
    let sys = system(&d);
    let mut setup = (*sys.setup).clone();
    // Everyone at a full drive: law_up and research_up at 0.
    setup.rule.law_up = 0;
    setup.rule.research_up = 0;
    setup.rule.up_backing = -1000;
    let sys = AiMobilise {
        setup: std::sync::Arc::new(setup),
        ..sys
    };
    let w = s.world();
    let steps = sys.steps(w, 1926);
    let laws = steps.iter().filter(|s| s.law.is_some()).count();
    let focus = steps
        .iter()
        .filter(|s| matches!(s.focus, Some(Some(_))))
        .count();
    println!(
        "{} countries step: {laws} ask for a law, {focus} turn to military research",
        steps.len()
    );
    assert!(laws > 0);
    assert!(focus > 0);
}

/// A century with the switch: each decade, the conscription laws the AI asked for, the months
/// of service and the military focus of the great powers. `BF_AI_RULES` adds rules.
#[test]
#[ignore]
fn a_century_of_mobilisation() {
    let extra = std::env::var("BF_AI_RULES").unwrap_or_default();
    let rules = format!("ai_budget,ai_mobilise,reserve_cohorts{extra}");
    println!("rules: {rules}");
    let d = data(&rules);
    let sys = system(&d);
    let mut s = session(&d);
    let tags = [
        "GER", "FRA", "GBR", "ITA", "SOV", "USA", "JAP", "POL", "CHN",
    ];
    let years: i32 = std::env::var("BF_YEARS")
        .ok()
        .and_then(|y| y.parse().ok())
        .unwrap_or(100);
    let tree = d.rules().tree.unwrap();
    for y in 1926..=1925 + years {
        s.sim.run_until(Date::new(y, 2, 1));
        if y % 5 != 1 && y > 1945 {
            continue;
        }
        let w = s.world();
        let mut line = format!("{y}:");
        for t in tags {
            let Some(ci) = w.countries.iter().position(|(_, c)| c.tag == t) else {
                continue;
            };
            let dr = drive(
                &sys.setup.budget,
                &sys.mil,
                &sys.peace,
                &sys.cat,
                w,
                ci,
                sys.combat,
            )
            .map_or("-".into(), |x| x.to_string());
            let months = w.war.reserve.of(ci as u16).map_or(0, |r| r.service_months);
            let focus =
                w.research.focus[ci].map_or("-".into(), |f| tree.techs[usize::from(f)].key.clone());
            let lw = law(&d, w, ci);
            line += &format!(" {t} d{dr} {lw} {months}m {focus};");
        }
        println!("{line}");
    }
    let w = s.world();
    let p = d.rules().politics.unwrap();
    let g = p
        .groups
        .iter()
        .position(|g| g.key == "conscription")
        .unwrap() as u16;
    println!("conscription law changes:");
    for r in w
        .politics
        .changes
        .iter()
        .filter(|r| p.laws[usize::from(r.to)].group == g)
    {
        println!(
            "  {} {} {} -> {} ({:?})",
            r.date.year,
            w.countries
                .iter()
                .nth(usize::from(r.country))
                .unwrap()
                .1
                .tag,
            p.laws[usize::from(r.from)].key,
            p.laws[usize::from(r.to)].key,
            r.by
        );
    }
}
