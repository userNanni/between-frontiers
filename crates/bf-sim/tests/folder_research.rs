//! The research and works folders of the player's country (`delegation`, docs/delegation.pt-BR.md,
//! `Switches::folder_delegation`): the military focus of `ai_mobilise` moves while the lever is the
//! folder's, and the weights and the order of the works go back to the rule when handed back.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use bf_sim::data::GameData;
use bf_sim::delegation::{Lever, Motive, NO_FOCUS, taken};
use bf_sim::econ::public::DEFAULT_PRIORITY;
use bf_sim::game::{GameCommand, GameWorld, Session, Switches};
use bf_sim::save_format::{WORLD_MAGIC, decode_world, encode_world};
use bf_sim::treaty::Proposal;
use bf_sim::war::crisis::War;
use bf_sim::war::mobilise::{AiMobilise, MobiliseSetup};
use laplace_schelling::{Command, Date, System, TickCtx};

const RULES: &str = "war,crisis,forces,ai_budget,ai_mobilise,reserve_cohorts";
const TAG: &str = "FRA";

fn data() -> &'static GameData {
    static DATA: OnceLock<GameData> = OnceLock::new();
    DATA.get_or_init(|| {
        GameData::load_with(
            &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."),
            RULES,
        )
        .unwrap()
    })
}

fn switches(delegation: bool) -> Switches {
    let mut s = Switches::shipped().with(RULES).unwrap();
    s.folder_delegation = delegation;
    s
}

fn ctx(date: Date) -> TickCtx {
    TickCtx {
        tick: 0,
        date,
        seed: 1925,
        stream: 0,
    }
}

fn order(w: &mut GameWorld, c: GameCommand) {
    c.apply(&ctx(Date::new(1926, 2, 1)), w);
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

/// February 1926, with France played from the first day and delegated.
fn year() -> GameWorld {
    static WORLD: OnceLock<GameWorld> = OnceLock::new();
    WORLD
        .get_or_init(|| {
            let d = data();
            let start = Date::new(1925, 1, 1);
            let rules = d.rules_with(switches(true));
            let mut s = Session::new(d.new_world(), 1925, start, 2, Some(rules));
            s.submit(GameCommand::ChoosePlayer { tag: TAG.into() });
            s.sim.run_until(Date::new(1926, 2, 1));
            s.world().clone()
        })
        .clone()
}

/// [`year`] with the country at war, whose drive is full whatever its budget.
fn at_war() -> (GameWorld, usize) {
    let mut w = year();
    let (a, b) = (index(&w, TAG), index(&w, "GER"));
    w.war.conflicts.wars.push(War {
        id: 9000,
        side_a: vec![a as u16],
        side_b: vec![b as u16],
        crisis: 9000,
        demand: Proposal {
            side_a: Vec::new(),
            side_b: Vec::new(),
            clauses: Vec::new(),
            term_years: None,
            notice_years: 0,
        },
        since: (1926, 1, 1),
    });
    (w, a)
}

/// The January step, with the rules `edit` changes.
fn january(delegation: bool, edit: impl Fn(&mut MobiliseSetup)) -> AiMobilise {
    let r = data().rules_with(switches(delegation));
    let (mil, peace) = r.war.clone().unwrap();
    let mut setup = (*r.ai_mobilise.clone().expect("ai_mobilise on")).clone();
    edit(&mut setup);
    AiMobilise {
        setup: Arc::new(setup),
        mil,
        peace,
        cat: r.catalogue.clone(),
        politics: r.politics.clone(),
        tree: r.tree.clone(),
        combat: r.fight.is_some(),
    }
}

fn run(s: &AiMobilise, w: &mut GameWorld, year: i32) {
    let ctx = ctx(Date::new(year, 1, 5));
    let c = s.compute(&ctx, w);
    s.apply(&ctx, c, w);
}

fn set(w: &mut GameWorld, tech: Option<u16>) {
    let tag = TAG.into();
    order(w, GameCommand::SetResearch { tag, tech });
}

fn give_back(w: &mut GameWorld, lever: Lever) {
    let tag = TAG.into();
    order(w, GameCommand::ReturnLever { tag, lever });
}

/// A technology of another field than the military one.
fn civil() -> u16 {
    let r = data().rules_with(switches(true));
    let tree = r.tree.clone().unwrap();
    let military = bf_sim::research::FIELDS
        .iter()
        .position(|f| *f == "military")
        .unwrap() as u8;
    tree.techs.iter().position(|t| t.field != military).unwrap() as u16
}

#[test]
fn the_folder_picks_the_focus_the_ai_would() {
    for in_time in [false, true] {
        let (mut w, ci) = at_war();
        set(&mut w, None);
        let on = january(true, |s| s.focus_in_time = in_time);
        // The same country with nobody playing it.
        let mut free = w.clone();
        free.player = None;
        run(
            &january(false, |s| s.focus_in_time = in_time),
            &mut free,
            1927,
        );
        run(&on, &mut w, 1927);
        assert_eq!(w.research.focus[ci], free.research.focus[ci], "{in_time}");
        let Some(focus) = w.research.focus[ci] else {
            assert!(in_time, "without the switch there is always one");
            continue;
        };
        let m = *w
            .delegation
            .log
            .iter()
            .rfind(|m| m.lever == Lever::ResearchFocus)
            .expect("the move is recorded");
        assert_eq!((m.from, m.to), (NO_FOCUS, i32::from(focus)));
        assert_eq!(m.motive, Motive::WarTime);
        let back = decode_world(&encode_world(&w, None).unwrap()).unwrap();
        assert_eq!(back.delegation, w.delegation);
    }
}

#[test]
fn a_focus_out_of_its_time_is_let_go_with_its_reason() {
    let (mut w, ci) = at_war();
    set(&mut w, None);
    run(&january(true, |s| s.focus_in_time = false), &mut w, 1927);
    assert!(w.research.focus[ci].is_some());
    // Long before any military science, nothing is in its time.
    run(
        &january(true, |s| {
            s.focus_in_time = true;
            s.rule.first_year = 1800;
        }),
        &mut w,
        1800,
    );
    assert_eq!(w.research.focus[ci], None);
    let m = w.delegation.log.last().unwrap();
    assert_eq!(
        (m.lever, m.motive, m.to),
        (Lever::ResearchFocus, Motive::NothingInTime, NO_FOCUS)
    );
}

#[test]
fn a_focus_the_player_chose_stays_until_handed_back() {
    let (mut w, ci) = at_war();
    let (step, tech) = (january(true, |s| s.focus_in_time = false), civil());
    set(&mut w, Some(tech));
    assert!(taken(&w, ci, Lever::ResearchFocus));
    run(&step, &mut w, 1927);
    assert_eq!(w.research.focus[ci], Some(tech), "the player's");
    // Both ways of handing it back.
    for by_command in [false, true] {
        let mut w = w.clone();
        if by_command {
            set(&mut w, None);
        } else {
            give_back(&mut w, Lever::ResearchFocus);
        }
        assert!(!taken(&w, ci, Lever::ResearchFocus));
        assert_eq!(w.research.focus[ci], None);
        run(&step, &mut w, 1928);
        assert!(w.research.focus[ci].is_some_and(|t| t != tech));
    }
}

#[test]
fn a_focus_chosen_on_the_first_day_is_the_players() {
    let d = data();
    let start = Date::new(1925, 1, 1);
    let rules = d.rules_with(switches(true));
    let mut s = Session::new(d.new_world(), 1925, start, 2, Some(rules));
    s.submit(GameCommand::ChoosePlayer { tag: TAG.into() });
    // In pause, before the folders' first Tuesday.
    s.submit(GameCommand::SetResearch {
        tag: TAG.into(),
        tech: Some(civil()),
    });
    let ci = index(s.world(), TAG);
    assert!(taken(s.world(), ci, Lever::ResearchFocus));
    s.sim.run_until(Date::new(1925, 1, 20));
    assert!(taken(s.world(), ci, Lever::ResearchFocus));
}

#[test]
fn without_the_folders_the_focus_is_left_alone() {
    let (mut w, ci) = at_war();
    set(&mut w, None);
    let log = w.delegation.log.clone();
    run(&january(false, |s| s.focus_in_time = false), &mut w, 1927);
    assert_eq!(w.research.focus[ci], None);
    assert_eq!(w.delegation.log, log);
}

#[test]
fn works_handed_back_go_by_the_rule() {
    let mut w = year();
    let ci = index(&w, TAG);
    let tag = || TAG.to_owned();
    assert!(!taken(&w, ci, Lever::WorksWeights) && !taken(&w, ci, Lever::WorksOrder));
    // "Only my list" counts as taking the weights.
    let weights = [0; DEFAULT_PRIORITY.len()];
    order(
        &mut w,
        GameCommand::SetPublicPriority {
            tag: tag(),
            weights,
        },
    );
    assert!(taken(&w, ci, Lever::WorksWeights) && !taken(&w, ci, Lever::WorksOrder));
    let first = Some(Vec::new());
    order(
        &mut w,
        GameCommand::SetWorksOrder {
            tag: tag(),
            order: first,
        },
    );
    assert!(taken(&w, ci, Lever::WorksOrder));
    give_back(&mut w, Lever::WorksWeights);
    assert!(!taken(&w, ci, Lever::WorksWeights));
    assert_eq!(w.econ.markets[ci].budget.priority, DEFAULT_PRIORITY);
    assert!(taken(&w, ci, Lever::WorksOrder), "each lever by itself");
    give_back(&mut w, Lever::WorksOrder);
    assert_eq!(w.levers.order(ci), None);
    // Taken at the rule's own weights, they are the player's all the same.
    let lever = Lever::WorksWeights;
    order(&mut w, GameCommand::TakeLever { tag: tag(), lever });
    assert!(taken(&w, ci, lever));
    assert_eq!(w.econ.markets[ci].budget.priority, DEFAULT_PRIORITY);
}

#[test]
fn what_was_set_before_these_folders_is_the_players() {
    let mut w = year();
    let ci = index(&w, TAG);
    assert!(w.delegation.country.is_some(), "the folders are open");
    let old = |w: &GameWorld| {
        let mut b = encode_world(w, None).unwrap();
        let at = WORLD_MAGIC.len();
        b[at..at + 4].copy_from_slice(&105u32.to_le_bytes());
        decode_world(&b).unwrap()
    };
    w.research.focus[ci] = None;
    let still = old(&w);
    assert!(!taken(&still, ci, Lever::ResearchFocus));
    assert!(!taken(&still, ci, Lever::WorksWeights));
    w.econ.markets[ci].budget.priority = [1; DEFAULT_PRIORITY.len()];
    // As version 105 left it: chosen, and nobody marked.
    w.research.focus[ci] = Some(civil());
    assert!(!taken(&w, ci, Lever::ResearchFocus));
    let back = old(&w);
    assert!(taken(&back, ci, Lever::ResearchFocus) && taken(&back, ci, Lever::WorksWeights));
    assert_eq!(back.research.focus[ci], Some(civil()));
}
