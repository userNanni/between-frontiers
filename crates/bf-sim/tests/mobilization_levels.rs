//! The levels of mobilization (switch `mobilization_levels`, `docs/war.pt-BR.md`, "Níveis de
//! mobilização") on the real scenario: Hungary, played, declares on Czechoslovakia.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use bf_sim::war::budget::AiBudget;
use bf_sim::war::levels::{self, LevelRule, LevelSetup};
use laplace_schelling::{Date, Fixed};

/// The war's end by overrun or collapse off, so that it goes on.
fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    d.enable_crisis();
    d.switches.war = true;
    let c = d.war.as_mut().unwrap().conduct.as_mut().unwrap();
    c.support.overrun = 2000;
    c.support.capital_overrun = 2000;
    c.support.collapse = 0;
    c.support.peace = 0;
    d
}

fn rule(d: &GameData) -> LevelRule {
    let (_, peace) = d.rules().war.unwrap();
    peace.mobilization.clone().expect("the levels on")
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

fn session(d: &GameData) -> Session {
    let start = Date::new(1925, 1, 1);
    Session::new(d.new_world(), 1925, start, 2, Some(d.rules()))
}

/// Hungary, played, with a reserve of 400,000, demands a payment and declares.
fn at_war(d: &GameData) -> Session {
    let mut world = d.new_world();
    let hun = index(&world, "HUN");
    world.war.countries[hun].reserve = 400_000;
    let mut s = Session::new(world, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
    s.submit(GameCommand::ChoosePlayer { tag: "HUN".into() });
    s.sim.run_until(Date::new(1925, 3, 2));
    s.submit(GameCommand::Demand {
        tag: "HUN".into(),
        target: "CZE".into(),
        demand: Proposal {
            side_a: vec!["HUN".into()],
            side_b: vec!["CZE".into()],
            clauses: vec![Clause {
                kind: ClauseKind::Payment {
                    amount: Fixed::from_int(100),
                },
                giver: Side::Junior,
                receiver: Side::Senior,
                until: None,
                note: None,
            }],
            term_years: None,
            notice_years: 0,
        },
        weeks: None,
    });
    s.sim.run_until(Date::new(1925, 3, 20));
    let id = s.world().war.conflicts.crises[0].id;
    s.submit(GameCommand::Declare {
        tag: "HUN".into(),
        crisis: id,
        war: true,
    });
    s.sim.step();
    s
}

fn set(s: &mut Session, tag: &str, level: u8) {
    s.submit(GameCommand::SetMobilization {
        tag: tag.into(),
        level,
    });
}

/// The reservists under arms and those at home, of each country.
fn reservists(d: &GameData, w: &GameWorld) -> Vec<(u64, u64)> {
    let (mil, _) = d.rules().war.unwrap();
    let of = |c| (levels::called_men(&mil, c), c.reserve);
    w.war.countries.iter().map(of).collect()
}

#[test]
fn off_the_command_is_the_old_mobilization() {
    let d = data("");
    assert!(d.rules().war.unwrap().1.mobilization.is_none());
    let run = |command: GameCommand| {
        let mut s = session(&d);
        s.submit(command);
        s.sim.run_until(Date::new(1925, 3, 1));
        assert!(s.world().mobilization.is_empty(), "cleared in the week");
        s.state_hash()
    };
    let old = run(GameCommand::Mobilize {
        tag: "POL".into(),
        on: true,
    });
    let new = run(GameCommand::SetMobilization {
        tag: "POL".into(),
        level: 2,
    });
    assert_eq!(old, new);
}

/// The highest level calls up, man for man, what a mobilization did before the levels.
#[test]
fn the_highest_level_is_the_mobilization_of_before() {
    let (off, on) = (data(""), data("mobilization_levels"));
    let (mut a, mut b) = (at_war(&off), at_war(&on));
    let mut called = 0;
    for day in 0..84 {
        let up: Vec<String> = (b.world().countries.iter())
            .zip(&b.world().war.countries)
            .filter(|(_, c)| c.mobilized)
            .map(|((_, c), _)| c.tag.clone())
            .collect();
        for tag in &up {
            set(&mut b, tag, levels::TOP);
        }
        a.sim.step();
        b.sim.step();
        let (x, y) = (reservists(&off, a.world()), reservists(&on, b.world()));
        assert_eq!(x, y, "day {day}");
        called = x.iter().map(|m| m.0).sum();
    }
    assert!(called > 100_000, "{called} called up");
}

/// A level stops at its share of the reserve; a lower one sends the excess home, and 0 all.
#[test]
fn a_level_stops_at_its_share_and_a_lower_one_sends_home() {
    let d = data("mobilization_levels");
    let r = rule(&d);
    let mut s = at_war(&d);
    let hun = index(s.world(), "HUN");
    let mut until = s.clock().date;
    for level in [1, 2, 1, 0] {
        set(&mut s, "HUN", level);
        for _ in 0..20 * 7 {
            until = until.next_day();
        }
        s.sim.run_until(until);
        assert_eq!(s.world().mobilization.of(hun as u16), Some(level));
        assert_eq!(s.world().war.countries[hun].mobilized, level > 0);
        let (called, home) = reservists(&d, s.world())[hun];
        let share = called * 1000 / (called + home).max(1);
        let goal = u64::from(r.reserve_share(level));
        println!("level {level}: {called} called up, {home} at home");
        assert!(
            share <= goal + goal / 10,
            "level {level}: {share} per mille"
        );
        assert!(share >= goal * 8 / 10, "level {level}: {share} per mille");
    }
}

/// `tag`, played so that no rule moves its level, on 1 February 1925 with a reserve of 400,000
/// and, when `given`, the kit of half of it in the depot.
fn with_reserve(d: &GameData, tag: &str, given: bool) -> (Session, usize) {
    let mut s = session(d);
    s.submit(GameCommand::ChoosePlayer { tag: tag.into() });
    s.sim.run_until(Date::new(1925, 2, 1));
    let (mil, _) = d.rules().war.unwrap();
    let kit = mil.spec(mil.unit("infantry").unwrap(), 0);
    let ci = index(s.world(), tag);
    let c = &mut s.sim.world_mut().war.countries[ci];
    c.reserve = 400_000;
    let units = Fixed::from_ratio(200_000, i64::from(kit.men));
    for &(g, per) in kit.equipment.iter().filter(|_| given) {
        match c.depot.binary_search_by_key(&g, |(k, _)| *k) {
            Ok(i) => c.depot[i].1 = per * units,
            Err(i) => c.depot.insert(i, (g, per * units)),
        }
    }
    (s, ci)
}

fn expected(d: &GameData, w: &GameWorld, ci: usize, level: u8) -> f64 {
    let (mil, peace) = d.rules().war.unwrap();
    let setup = LevelSetup {
        rule: &rule(d),
        mil: &mil,
        peace: &peace,
        cat: &d.catalogue,
        infantry: mil.unit("infantry"),
        colonial: None,
        relations: None,
        communities: None,
    };
    levels::power_at(&setup, w, ci, level).to_f64_lossy()
}

/// The power the AI expects of levels 1 and 2 is, within a fifth, what the army has eight weeks
/// after the call.
#[test]
fn the_power_expected_of_a_level_is_the_power_it_gives() {
    let d = data("mobilization_levels");
    let (mil, _) = d.rules().war.unwrap();
    for tag in ["POL", "FRA", "ITA"] {
        for level in 1..=2 {
            let (mut s, ci) = with_reserve(&d, tag, true);
            let expected = expected(&d, s.world(), ci, level);
            set(&mut s, tag, level);
            s.sim.run_until(Date::new(1925, 3, 29));
            let w = s.world();
            assert_eq!(w.mobilization.of(ci as u16), Some(level), "{tag}");
            let called = levels::called_men(&mil, &w.war.countries[ci]);
            assert!(called > 0, "{tag} level {level}: reservists report");
            let got = bf_sim::war::crisis::combat_power(&mil, &w.war, ci).to_f64_lossy();
            println!("{tag} level {level}: {expected:.0} expected, {got:.0} measured");
            assert!((expected - got).abs() <= got * 0.2, "{tag} level {level}");
        }
    }
}

/// With the same depot, calling up more men is never expected to give less power.
#[test]
fn a_higher_level_is_never_expected_to_be_weaker() {
    let d = data("mobilization_levels");
    for tag in ["POL", "FRA", "ITA"] {
        for given in [true, false] {
            let (s, ci) = with_reserve(&d, tag, given);
            let p: Vec<f64> = (0..=levels::TOP)
                .map(|l| expected(&d, s.world(), ci, l))
                .collect();
            println!("{tag} given {given}: {p:.0?}");
            assert!(p.is_sorted(), "{tag} given {given}: {p:?}");
        }
    }
}

/// At war the military budget never aims under the one of the same country in peace.
#[test]
fn a_war_never_spends_less_than_the_peace() {
    let d = data("ai_budget,mobilization_levels");
    let rules = d.rules();
    let (mil, peace) = rules.war.clone().unwrap();
    let budget = AiBudget {
        setup: rules.ai_budget.clone().unwrap(),
        mil,
        peace,
        cat: rules.catalogue.clone(),
        communities: rules.communities.clone(),
        combat: true,
        folders: false,
    };
    let mut s = at_war(&d);
    s.submit(GameCommand::SwitchCountry { tag: "SWE".into() });
    let mut seen = 0;
    for month in 4..=12 {
        s.sim.run_until(Date::new(1925, month, 8));
        let w = s.world();
        let mut calm = w.clone();
        calm.war.conflicts.wars.clear();
        let still = budget.plans(&calm, 1925);
        for p in budget.plans(w, 1925).iter().filter(|p| p.at_war) {
            let q = still.iter().find(|q| q.country == p.country).unwrap();
            let level = w.mobilization.of(p.country);
            assert!(
                p.target >= q.target,
                "month {month}, {level:?}: {p:?}\n{q:?}"
            );
            seen += 1;
        }
    }
    assert!(seen > 0, "a country at war");
}
