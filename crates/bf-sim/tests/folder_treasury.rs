//! The treasury folder (`delegation`, docs/delegation.pt-BR.md, `Switches::folder_delegation`):
//! the deficit cap and the purchases move by the AI's budget (`war::budget`) in the same step as
//! the defence folder's share, each lever the player took stays, and the levers without a rule of
//! the AI are the player's when they have a value.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use bf_sim::data::GameData;
use bf_sim::delegation::{FolderMove, Lever, Motive, taken};
use bf_sim::econ::levers::{Levers, MILITARY_MILLE, SurplusUse};
use bf_sim::game::{GameCommand, GameWorld, Session, Switches};
use bf_sim::save_format::{WORLD_MAGIC, decode_world, encode_world};
use bf_sim::treaty::Proposal;
use bf_sim::war::budget::{AiBudget, AiBudgetRule, Plan};
use bf_sim::war::crisis::War;
use laplace_schelling::{Command, Date, System, TickCtx};

const TAG: &str = "FRA";
const RULES: &str = "war,crisis,forces,ai_budget";
const DAY: Date = Date::new(1926, 1, 16);
/// Out of the quarter's months: only the countries at war plan.
const MAY: Date = Date::new(1926, 5, 3);
const JULY: Date = Date::new(1926, 7, 3);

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

/// The world past its first January, with France played and delegated.
fn year() -> GameWorld {
    static WORLD: OnceLock<GameWorld> = OnceLock::new();
    WORLD
        .get_or_init(|| {
            let d = data();
            let rules = d.rules_with(switches(true));
            let start = Date::new(1925, 1, 1);
            let mut s = Session::new(d.new_world(), 1925, start, 2, Some(rules));
            s.submit(GameCommand::ChoosePlayer { tag: TAG.into() });
            s.sim.run_until(DAY);
            s.world().clone()
        })
        .clone()
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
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
    c.apply(&ctx(DAY), w);
}

fn take(w: &mut GameWorld, lever: Lever) {
    let tag = TAG.into();
    order(w, GameCommand::TakeLever { tag, lever });
}

fn give_back(w: &mut GameWorld, lever: Lever) {
    let tag = TAG.into();
    order(w, GameCommand::ReturnLever { tag, lever });
}

fn set_cap(w: &mut GameWorld, per_mille_gdp: Option<u16>) {
    let tag = TAG.into();
    order(w, GameCommand::SetDeficitCap { tag, per_mille_gdp });
}

fn set_purchases(w: &mut GameWorld, goods: Option<u16>, military: Option<u16>) {
    let tag = TAG.into();
    order(
        w,
        GameCommand::SetStatePurchases {
            tag,
            goods,
            military,
        },
    );
}

/// The monthly step, with the rule `edit` changes.
fn budget_with(folders: bool, edit: impl Fn(&mut AiBudgetRule), gap: bool) -> AiBudget {
    let r = data().rules_with(switches(folders));
    let (mil, peace) = r.war.clone().unwrap();
    let mut setup = (*r.ai_budget.clone().unwrap()).clone();
    edit(&mut setup.rule);
    let mut peace = (*peace).clone();
    peace.budget_gap |= gap;
    peace.budget_pace |= gap;
    AiBudget {
        setup: Arc::new(setup),
        mil,
        peace: Arc::new(peace),
        cat: r.catalogue.clone(),
        communities: r.communities.clone(),
        combat: r.fight.is_some(),
        folders,
    }
}

fn budget() -> AiBudget {
    budget_with(true, |_| {}, false)
}

/// A war budget no military share reaches by itself.
fn total_war() -> AiBudget {
    let edit = |r: &mut AiBudgetRule| {
        r.war_cap = 1000;
        r.war_step = 1000;
    };
    budget_with(true, edit, false)
}

fn at_war(w: &mut GameWorld, with: &str) {
    let (a, b) = (index(w, TAG) as u16, index(w, with) as u16);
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

fn step(b: &AiBudget, w: &mut GameWorld, date: Date) {
    let c = b.compute(&ctx(date), w);
    b.apply(&ctx(date), c, w);
}

fn plan_of(b: &AiBudget, w: &GameWorld) -> Option<Plan> {
    let ci = index(w, TAG);
    b.plans(w, DAY.year)
        .into_iter()
        .find(|p| usize::from(p.country) == ci)
}

/// The plan of the same country with nobody playing it.
fn ai_plan(b: &AiBudget, w: &GameWorld) -> Plan {
    let mut free = w.clone();
    free.player = None;
    plan_of(b, &free).expect("the AI plans")
}

fn levers(w: &GameWorld) -> Levers {
    w.levers.of(index(w, TAG))
}

fn moves(w: &GameWorld, lever: Lever) -> Vec<FolderMove> {
    let log = w.delegation.log.iter();
    log.filter(|m| m.lever == lever).copied().collect()
}

fn war_deficit() -> u16 {
    budget().setup.rule.war_deficit
}

#[test]
fn all_delegated_the_plan_is_the_ais_in_peace_and_at_war() {
    let mut w = year();
    let b = budget();
    assert_eq!(plan_of(&b, &w), Some(ai_plan(&b, &w)));
    assert!(plan_of(&budget_with(false, |_| {}, false), &w).is_none());
    at_war(&mut w, "GER");
    assert_eq!(plan_of(&b, &w), Some(ai_plan(&b, &w)));
    let all = plan_of(&total_war(), &w).unwrap();
    assert_eq!(all, ai_plan(&total_war(), &w));
    assert_eq!(all.levers.deficit_cap, Some(war_deficit()));
    assert_eq!(all.levers.military, Some(MILITARY_MILLE.1));
    assert!(all.levers.purchases > Some(1000), "{:?}", all.levers);
}

/// With the levels of mobilization a war of the army in service does not open the player's cap;
/// a level above it does, and going back to it closes the cap. The AI's opens in any war.
#[test]
fn the_cap_waits_for_the_mobilization_with_the_levels() {
    // The rules of the levels leave with the data loaded without their switch.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = GameData::load_with(&root, &format!("{RULES},mobilization_levels")).unwrap();
    let mut on = switches(true);
    on.mobilization_levels = true;
    let mut b = budget();
    b.peace = d.rules_with(on).war.unwrap().1;
    assert!(b.peace.mobilization.is_some());
    let mut w = year();
    let ci = index(&w, TAG) as u16;
    at_war(&mut w, "GER");
    for (level, date, cap) in [
        (0, MAY, None),
        (1, Date::new(1926, 6, 3), Some(war_deficit())),
        (0, JULY, None),
    ] {
        w.mobilization.set(ci, level);
        step(&b, &mut w, date);
        assert_eq!(levers(&w).deficit_cap, cap, "level {level}");
        assert_eq!(ai_plan(&b, &w).levers.deficit_cap, Some(war_deficit()));
    }
}

/// The first use of the old `share_only`: the cap.
#[test]
fn the_cap_opens_in_any_war_and_closes_after_it() {
    let b = budget();
    // The share the player's or the folder's, the cap moves the same.
    for share_taken in [false, true] {
        let mut w = year();
        let (ci, lever) = (index(&w, TAG), Lever::DeficitCap);
        assert_eq!(levers(&w).deficit_cap, None);
        if share_taken {
            set_purchases(&mut w, None, Some(300));
        }
        at_war(&mut w, "GER");
        step(&b, &mut w, MAY);
        assert_eq!(levers(&w).deficit_cap, Some(war_deficit()));
        assert!(!taken(&w, ci, lever), "the folder moved it");
        let opened = moves(&w, lever);
        assert_eq!(opened.len(), 1, "{opened:?}");
        let m = opened[0];
        assert_eq!((m.from, m.to), (50, i32::from(war_deficit())));
        assert_eq!((m.motive, m.year, m.month), (Motive::WarTime, 1926, 5));
        // A second month at the same cap is no news.
        step(&b, &mut w, Date::new(1926, 6, 3));
        assert_eq!(moves(&w, lever).len(), 1);
        w.war.conflicts.wars.clear();
        step(&b, &mut w, JULY);
        assert_eq!(levers(&w).deficit_cap, None);
        let closed = *moves(&w, lever).last().unwrap();
        assert_eq!((closed.from, closed.to), (i32::from(war_deficit()), 50));
        assert_eq!(closed.motive, Motive::Peace);
        if share_taken {
            assert_eq!(levers(&w).military, Some(300));
        }
    }
}

#[test]
fn a_cap_taken_stays_in_war_and_the_plan_fits_in_it() {
    let b = total_war();
    let mut w = year();
    let lever = Lever::DeficitCap;
    set_cap(&mut w, Some(20));
    let ci = index(&w, TAG);
    assert!(taken(&w, ci, lever) && !taken(&w, ci, Lever::Purchases));
    at_war(&mut w, "GER");
    step(&b, &mut w, MAY);
    assert_eq!(levers(&w).deficit_cap, Some(20));
    assert!(moves(&w, lever).is_empty());
    assert_eq!(
        levers(&w).military,
        Some(MILITARY_MILLE.1),
        "the share goes on"
    );
    // Handed back it is the rule's at once, and the war's in the next plan.
    give_back(&mut w, lever);
    assert_eq!(levers(&w).deficit_cap, None);
    assert!(!taken(&w, ci, lever));
    step(&b, &mut w, Date::new(1926, 6, 3));
    assert_eq!(levers(&w).deficit_cap, Some(war_deficit()));
    // Taken where the folder left it, it stays after the war.
    take(&mut w, lever);
    w.war.conflicts.wars.clear();
    step(&b, &mut w, JULY);
    assert_eq!(levers(&w).deficit_cap, Some(war_deficit()));
    // The rule's value by hand hands it back.
    set_cap(&mut w, None);
    assert!(!taken(&w, ci, lever));
}

/// The third use: the purchases.
#[test]
fn the_purchases_pass_the_rule_only_with_the_folder_and_the_largest_share() {
    let b = total_war();
    let mut w = year();
    at_war(&mut w, "GER");
    let (ci, lever) = (index(&w, TAG), Lever::Purchases);
    let before = w.clone();
    step(&b, &mut w, MAY);
    let bought = levers(&w).purchases.expect("over the rule's");
    assert!(bought > 1000);
    let m = *moves(&w, lever).last().unwrap();
    assert_eq!((m.from, m.to), (1000, i32::from(bought)));
    assert!(matches!(m.motive, Motive::WarSupport(_)), "{m:?}");
    // The player's stay, and the share stops at its largest.
    let mut w = before.clone();
    set_purchases(&mut w, Some(700), levers(&before).military);
    assert!(taken(&w, ci, lever) && !taken(&w, ci, Lever::MilitaryShare));
    step(&b, &mut w, MAY);
    assert_eq!(levers(&w).purchases, Some(700));
    assert_eq!(levers(&w).military, Some(MILITARY_MILLE.1));
    assert_eq!(levers(&w).deficit_cap, Some(war_deficit()));
    assert!(moves(&w, lever).is_empty());
    // With the share the player's, the purchases go no further than the rule's.
    let mut w = before;
    set_purchases(&mut w, None, Some(200));
    step(&b, &mut w, MAY);
    assert_eq!(
        (levers(&w).purchases, levers(&w).military),
        (None, Some(200))
    );
}

/// The second use: the fund of a fast rearmament in peace, with its surcharge and its debt.
#[test]
fn in_peace_the_folder_raises_neither_taxes_nor_debt_to_rearm() {
    let edit = |r: &mut AiBudgetRule| {
        r.threat_full = 1;
        r.peace_cap = 200;
        r.gap_share = 1000;
    };
    let b = budget_with(true, edit, true);
    let mut w = year();
    let ci = index(&w, TAG) as u16;
    let ai = ai_plan(&b, &w);
    assert!(ai.fund.extra > 0, "the AI rearms with a fund: {ai:?}");
    let mine = plan_of(&b, &w).unwrap();
    assert_eq!(mine.fund, Default::default());
    assert_eq!(mine.levers.deficit_cap, None);
    assert!(mine.step < ai.step);
    let rates = w.econ.markets[usize::from(ci)].budget.tax_rates;
    step(&b, &mut w, Date::new(1927, 1, 3));
    assert_eq!(w.rearmament.of(ci), Default::default());
    assert_eq!(w.econ.markets[usize::from(ci)].budget.tax_rates, rates);
}

#[test]
fn with_the_three_levers_taken_there_is_no_plan() {
    let mut w = year();
    at_war(&mut w, "GER");
    for lever in [Lever::DeficitCap, Lever::Purchases, Lever::MilitaryShare] {
        assert!(plan_of(&budget(), &w).is_some());
        take(&mut w, lever);
    }
    assert!(plan_of(&budget(), &w).is_none());
}

#[test]
fn what_the_ai_never_moves_is_the_players_when_it_has_a_value() {
    let mut w = year();
    let ci = index(&w, TAG);
    let tag = || TAG.to_owned();
    let set = [
        (
            Lever::Payroll,
            GameCommand::SetPayroll {
                tag: tag(),
                per_mille: Some([12, 2]),
            },
        ),
        (
            Lever::PublicPay,
            GameCommand::SetPublicPay {
                tag: tag(),
                per_mille: Some(900),
            },
        ),
        (
            Lever::Treasury,
            GameCommand::SetTreasury {
                tag: tag(),
                reserve_weeks: Some(20),
                surplus: Some(SurplusUse::Keep),
            },
        ),
        (
            Lever::Propaganda,
            GameCommand::SetPropaganda {
                tag: tag(),
                per_million_gdp: Some(1000),
            },
        ),
    ];
    let delegated = w.delegation.clone();
    for (lever, c) in set {
        assert!(!taken(&w, ci, lever), "{lever:?}");
        order(&mut w, c);
        assert!(taken(&w, ci, lever), "{lever:?}");
        give_back(&mut w, lever);
        assert!(!taken(&w, ci, lever), "{lever:?}");
    }
    assert_eq!(levers(&w).payroll, None);
    assert_eq!(levers(&w).reserve_weeks, None);
    assert_eq!(w.delegation, delegated, "no mark is kept of these");
}

/// The world as a save of `version` holds it.
fn from_save_of(w: &GameWorld, version: u32) -> GameWorld {
    let mut b = encode_world(w, None).unwrap();
    let at = WORLD_MAGIC.len();
    b[at..at + 4].copy_from_slice(&version.to_le_bytes());
    decode_world(&b).unwrap()
}

#[test]
fn a_cap_and_purchases_fixed_before_this_folder_are_the_players() {
    let mut w = year();
    let ci = index(&w, TAG);
    assert!(w.delegation.country.is_some(), "the folders are open");
    let both = [Lever::DeficitCap, Lever::Purchases];
    for version in [105, 106, 107] {
        let back = from_save_of(&w, version);
        assert!(both.iter().all(|l| !taken(&back, ci, *l)), "nothing fixed");
    }
    // As version 107 left them: fixed, and nobody marked.
    w.levers.set(&mut w.econ.markets, ci, |l| {
        l.deficit_cap = Some(30);
        l.purchases = Some(800);
    });
    assert!(both.iter().all(|l| !taken(&w, ci, *l)));
    for version in [105, 106, 107] {
        let mut back = from_save_of(&w, version);
        assert!(both.iter().all(|l| taken(&back, ci, *l)), "save {version}");
        // The folder leaves them there, in war too.
        at_war(&mut back, "GER");
        step(&budget(), &mut back, MAY);
        assert_eq!(levers(&back).deficit_cap, Some(30));
        assert_eq!(levers(&back).purchases, Some(800));
    }
    // This version says whose they are.
    let bytes = encode_world(&w, None).unwrap();
    let now = decode_world(&bytes).unwrap();
    assert!(both.iter().all(|l| !taken(&now, ci, *l)));
    // Bytes, not `==`: a played world also holds what is only shown and never saved.
    assert!(encode_world(&now, None).unwrap() == bytes);
}
