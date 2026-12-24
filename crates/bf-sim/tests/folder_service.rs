//! The months of service and the conscription law of the player's defence folder (`delegation`,
//! docs/delegation.pt-BR.md, `Switches::folder_delegation`, with `ai_mobilise`): the months move
//! in January while the lever is the folder's, the law waits for the player, and the research
//! focus is another folder's (`folder_research`).

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use bf_sim::data::GameData;
use bf_sim::delegation::{FolderMove, Lever, Motive, RareAct, taken};
use bf_sim::game::{GameCommand, GameWorld, Session, Switches};
use bf_sim::save_format::{decode_world, encode_world};
use bf_sim::treaty::Proposal;
use bf_sim::war::crisis::War;
use bf_sim::war::mobilise::{AiMobilise, MobiliseSetup};
use laplace_schelling::{Command, Date, System, TickCtx};

const RULES: &str = "war,crisis,forces,ai_budget,ai_mobilise,reserve_cohorts";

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

/// A year on, played as `tag`, with its folders at work.
fn year(tag: &str) -> GameWorld {
    static WORLD: OnceLock<GameWorld> = OnceLock::new();
    let mut w = WORLD
        .get_or_init(|| {
            let d = data();
            let rules = d.rules_with(switches(true));
            let start = Date::new(1925, 1, 1);
            let mut s = Session::new(d.new_world(), 1925, start, 2, Some(rules));
            s.sim.run_until(Date::new(1926, 2, 1));
            s.world().clone()
        })
        .clone();
    order(&mut w, GameCommand::ChoosePlayer { tag: tag.into() });
    // What `Session::submit` sends before a player's first order; here the orders go straight to
    // the world.
    order(&mut w, GameCommand::OpenFolders);
    w
}

/// The January step, with the rules `edit` changes.
fn january(delegation: bool, edit: impl Fn(&mut MobiliseSetup)) -> AiMobilise {
    let r = data().rules_with(switches(delegation));
    let (mil, peace) = r.war.clone().unwrap();
    let mut setup = (*r.ai_mobilise.clone().expect("ai_mobilise on")).clone();
    assert_eq!(setup.folders, delegation);
    // No interest group blocks a stronger law.
    setup.rule.up_backing = -1000;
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

fn ctx(date: Date) -> TickCtx {
    TickCtx {
        tick: 0,
        date,
        seed: 1925,
        stream: 0,
    }
}

fn run(s: &AiMobilise, w: &mut GameWorld) {
    let ctx = ctx(Date::new(1927, 1, 5));
    let c = s.compute(&ctx, w);
    s.apply(&ctx, c, w);
}

fn order(w: &mut GameWorld, c: GameCommand) {
    c.apply(&ctx(Date::new(1926, 2, 1)), w);
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

fn months(w: &GameWorld, ci: usize) -> u16 {
    w.war.reserve.of(ci as u16).unwrap().service_months
}

/// The last the folders moved `lever`: the same January also moves the research focus.
fn last(w: &GameWorld, lever: Lever) -> FolderMove {
    let mut log = w.delegation.log.iter().rev();
    *log.find(|m| m.lever == lever).unwrap()
}

/// At war the drive is full, whatever the budget.
fn at_war(w: &mut GameWorld, a: &str, b: &str) {
    let (a, b) = (index(w, a) as u16, index(w, b) as u16);
    w.war.conflicts.wars.push(War {
        id: 9000,
        side_a: vec![a],
        side_b: vec![b],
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
}

#[test]
fn the_months_move_until_the_player_takes_them() {
    let tag = "FRA";
    let lever = Lever::ServiceMonths;
    let mut w = year(tag);
    let ci = index(&w, tag);
    let before = months(&w, ci);
    assert!(before > 0, "France has conscription");
    let rise = january(true, |s| s.rule.months_full = 36);
    at_war(&mut w, tag, "GER");
    let calm = w.clone();
    run(&rise, &mut w);
    let after = months(&w, ci);
    assert!(after > before, "{before} to {after}");
    let m = last(&w, lever);
    assert_eq!(m.motive, Motive::WarTime);
    assert_eq!((m.from, m.to), (i32::from(before), i32::from(after)));
    // In peace, with nothing over the law's length, back to it a step a year.
    w.war.conflicts.wars.clear();
    let still = january(true, |s| s.budget.peace_cap = 1_000_000);
    run(&still, &mut w);
    assert!(months(&w, ci) < after);
    assert_eq!(last(&w, lever).motive, Motive::ServiceLaw);
    let back = decode_world(&encode_world(&w, None).unwrap()).unwrap();
    assert_eq!(back.delegation, w.delegation);
    // Set by hand, they are the player's, and the folder leaves them; handed back, it goes on.
    let mut w = calm;
    order(
        &mut w,
        GameCommand::SetServiceMonths {
            tag: tag.into(),
            months: 12,
        },
    );
    assert!(taken(&w, ci, lever));
    run(&rise, &mut w);
    assert_eq!(months(&w, ci), 12);
    order(
        &mut w,
        GameCommand::ReturnLever {
            tag: tag.into(),
            lever,
        },
    );
    assert!(!taken(&w, ci, lever) && months(&w, ci) == 12);
    run(&rise, &mut w);
    assert!(months(&w, ci) > 12);
}

#[test]
fn a_conscription_law_waits_for_the_player() {
    let tag = "GBR";
    let mut w = year(tag);
    let ci = index(&w, tag);
    at_war(&mut w, tag, "GER");
    let ask = january(true, |_| {});
    run(&ask, &mut w);
    let open: Vec<_> = w.delegation.open().copied().collect();
    let [offer] = open[..] else {
        panic!("one offer: {open:?}")
    };
    let RareAct::ConscriptionLaw { law } = offer.act else {
        panic!("{offer:?}")
    };
    assert_eq!(offer.motive, Motive::WarTime);
    let asked = |w: &GameWorld| w.politics.pending_laws(ci).any(|l| l == law);
    assert!(!asked(&w), "the folder waits");
    // Refused, quiet while the reason lasts; back once it passed and returned.
    let act = offer.act;
    order(
        &mut w,
        GameCommand::RefuseOffer {
            tag: tag.into(),
            act,
        },
    );
    run(&ask, &mut w);
    assert_eq!(w.delegation.open().count(), 0);
    run(&january(true, |s| s.rule.up_backing = 2000), &mut w);
    run(&ask, &mut w);
    assert_eq!(w.delegation.open().count(), 1);
    // Signed with the law's own command.
    order(
        &mut w,
        GameCommand::SetLaw {
            tag: tag.into(),
            law,
        },
    );
    assert!(asked(&w));
    assert_eq!(w.delegation.open().count(), 0);
}

#[test]
fn without_the_folders_the_player_is_left_alone() {
    for tag in ["FRA", "GBR"] {
        let mut w = year(tag);
        let ci = index(&w, tag);
        at_war(&mut w, tag, "GER");
        let off = january(false, |s| s.rule.months_full = 36);
        let steps = off.steps(&w, 1927);
        assert!(!steps.is_empty());
        assert!(steps.iter().all(|s| usize::from(s.country) != ci));
        // The other countries' steps are the same with the folders on.
        let on = january(true, |s| s.rule.months_full = 36).steps(&w, 1927);
        let others: Vec<_> = on
            .into_iter()
            .filter(|s| usize::from(s.country) != ci)
            .collect();
        assert_eq!(others, steps);
    }
}

/// A session with the folders on, before any player.
fn session() -> Session {
    let d = data();
    let rules = d.rules_with(switches(true));
    Session::new(d.new_world(), 1925, Date::new(1925, 1, 1), 2, Some(rules))
}

#[test]
fn months_set_before_the_folders_first_week_stay() {
    let tag = "FRA";
    let lever = Lever::ServiceMonths;
    let mut s = session();
    s.sim.run_until(Date::new(1925, 2, 1));
    s.submit(GameCommand::ChoosePlayer { tag: tag.into() });
    let ci = index(s.world(), tag);
    assert_eq!(months(s.world(), ci), 18);
    // In pause, before the first Tuesday: the choice of the country opened the folders.
    assert_eq!(s.world().delegation.country.map(usize::from), Some(ci));
    assert!(!taken(s.world(), ci, lever));
    s.submit(GameCommand::SetServiceMonths {
        tag: tag.into(),
        months: 12,
    });
    assert_eq!(months(s.world(), ci), 12);
    assert!(taken(s.world(), ci, lever));
    s.sim.run_until(Date::new(1925, 2, 20));
    assert!(taken(s.world(), ci, lever));
    let mut w = s.world().clone();
    at_war(&mut w, tag, "GER");
    // A January that would raise them.
    let rise = january(true, |s| s.rule.months_full = 36);
    let mut free = w.clone();
    order(
        &mut free,
        GameCommand::ReturnLever {
            tag: tag.into(),
            lever: Lever::ServiceMonths,
        },
    );
    run(&rise, &mut free);
    assert!(months(&free, ci) > 12);
    run(&rise, &mut w);
    assert_eq!(months(&w, ci), 12);
}

/// A save with a player from before the folders: what is fixed in it is the player's, and the first
/// order opens the folders that way (`OpenFolders`), not all delegated.
#[test]
fn a_save_played_without_the_folders_keeps_what_the_player_fixed() {
    let tag = "FRA";
    let d = data();
    let start = Date::new(1925, 1, 1);
    let rules = d.rules_with(switches(false));
    let mut s = Session::new(d.new_world(), 1925, start, 2, Some(rules));
    s.submit(GameCommand::ChoosePlayer { tag: tag.into() });
    s.submit(GameCommand::SetStatePurchases {
        tag: tag.into(),
        goods: None,
        military: Some(300),
    });
    s.sim.run_until(Date::new(1925, 2, 1));
    let bytes = s.save("test", "before the folders").unwrap();
    let rules = d.rules_with(switches(true));
    let mut s = Session::load(&bytes, 2, Some(rules)).unwrap();
    let ci = index(s.world(), tag);
    assert_eq!(s.world().delegation.country, None);
    s.submit(GameCommand::SetServiceMonths {
        tag: tag.into(),
        months: 12,
    });
    let own = &s.world().delegation.taken;
    assert_eq!(*own, vec![Lever::MilitaryShare, Lever::ServiceMonths]);
    assert_eq!(s.world().levers.of(ci).military, Some(300));
}

/// The reserve by cohort is made on the first Monday. Before it there are no months to set and the
/// screens do not offer them: an order then changes nothing, and does not take the lever either.
#[test]
fn months_ordered_before_there_is_a_reserve_take_nothing() {
    let tag = "FRA";
    let mut s = session();
    s.submit(GameCommand::ChoosePlayer { tag: tag.into() });
    let ci = index(s.world(), tag);
    assert!(s.world().war.reserve.is_empty());
    s.submit(GameCommand::SetServiceMonths {
        tag: tag.into(),
        months: 12,
    });
    assert!(!taken(s.world(), ci, Lever::ServiceMonths));
    s.sim.run_until(Date::new(1925, 1, 20));
    assert_eq!(months(s.world(), ci), 18);
    assert!(!taken(s.world(), ci, Lever::ServiceMonths));
}
