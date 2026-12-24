//! The defence folder (`delegation`, docs/delegation.pt-BR.md, `Switches::folder_delegation`):
//! the military share of the purchases and January's orders move by the AI's rules while the
//! levers are the folder's, a nuclear programme waits for the player, and nothing is kept
//! without a player or with the switch off.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use bf_sim::data::GameData;
use bf_sim::delegation::{FolderMove, Lever, Motive, RareAct, taken};
use bf_sim::game::{GameCommand, GameWorld, Session, Switches};
use bf_sim::save_format::{decode_world, encode_world};
use bf_sim::war::budget::{AiBudget, Plan};
use bf_sim::war::nuclear_ai::{AiNuclear, NuclearAiRules, NuclearAiSetup};
use laplace_schelling::{Command, Date, System, TickCtx};

const TAG: &str = "FRA";
const RULES: &str = "war,crisis,forces,ai_budget,threat_orders,ai_nuclear";
/// A Saturday in the first quarter after the run of [`year`].
const DAY: Date = Date::new(1926, 1, 16);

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

fn session(delegation: bool, player: Option<&str>) -> Session {
    let d = data();
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules_with(switches(delegation))),
    );
    if let Some(tag) = player {
        s.submit(GameCommand::ChoosePlayer { tag: tag.into() });
    }
    s
}

/// The world past its first January, with France played and delegated.
fn year() -> &'static GameWorld {
    static WORLD: OnceLock<GameWorld> = OnceLock::new();
    WORLD.get_or_init(|| {
        let mut s = session(true, Some(TAG));
        s.sim.run_until(DAY);
        s.world().clone()
    })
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

fn purchases(w: &mut GameWorld, goods: Option<u16>, military: Option<u16>) {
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

fn budget(folders: bool) -> AiBudget {
    let r = data().rules_with(switches(folders));
    let (mil, peace) = r.war.clone().unwrap();
    AiBudget {
        setup: r.ai_budget.clone().unwrap(),
        mil,
        peace,
        cat: r.catalogue.clone(),
        communities: r.communities.clone(),
        combat: r.fight.is_some(),
        folders,
    }
}

fn plan_of(b: &AiBudget, w: &GameWorld, ci: usize) -> Option<Plan> {
    b.plans(w, DAY.year)
        .into_iter()
        .find(|p| usize::from(p.country) == ci)
}

/// France after a year without a player, and what the AI left in its military share.
fn unplayed(delegation: bool) -> Session {
    let mut s = session(delegation, None);
    s.sim.run_until(DAY);
    let w = s.world();
    assert!(
        w.levers.of(index(w, TAG)).military.is_some(),
        "the AI set it"
    );
    s
}

/// What the rules of the AI do in April, the next quarter.
fn quarter(b: &AiBudget, w: &mut GameWorld) {
    let ctx = ctx(Date::new(1926, 4, 3));
    let c = b.compute(&ctx, w);
    b.apply(&ctx, c, w);
}

#[test]
fn without_a_player_or_with_the_switch_off_nothing_is_kept() {
    let run = |on, player| {
        let mut s = session(on, player);
        s.sim.run_until(DAY);
        (s.state_hash(), s.world().delegation.clone())
    };
    let ((off, kept), (on, kept_on)) = std::thread::scope(|t| {
        let off = t.spawn(|| run(false, None));
        (off.join().unwrap(), run(true, None))
    });
    assert!(kept.is_empty() && kept_on.is_empty());
    assert_eq!(off, on, "the switch alone moves nothing");
    let mut s = session(false, Some(TAG));
    s.sim.run_until(DAY);
    let w = s.world();
    let ci = index(w, TAG);
    assert!(w.delegation.is_empty());
    assert_eq!(w.levers.of(ci).military, None, "the player's share is left");
}

#[test]
fn a_country_taken_after_years_without_a_player_comes_all_delegated() {
    let mut s = unplayed(true);
    let share = s.world().levers.of(index(s.world(), TAG)).military;
    s.submit(GameCommand::SwitchCountry { tag: TAG.into() });
    let now = s.world().levers.of(index(s.world(), TAG)).military;
    assert_eq!(now, share, "taking the country moves nothing");
    // Past the first Tuesday, when the folders would look at the country by themselves.
    s.sim.run_until(Date::new(1926, 1, 23));
    let w = s.world();
    let ci = index(w, TAG);
    assert_eq!(w.delegation.country.map(usize::from), Some(ci));
    assert_eq!(w.delegation.taken, Vec::<Lever>::new());
}

#[test]
fn folders_open_all_delegated_only_once_and_only_with_the_switch() {
    // Already open, with a lever the player took: refused by the session and by the world.
    let mut s = session(true, Some(TAG));
    s.submit(GameCommand::TakeLever {
        tag: TAG.into(),
        lever: Lever::MilitaryShare,
    });
    let (before, logged) = (s.state_hash(), s.history().len());
    s.submit(GameCommand::OpenFoldersDelegated);
    assert_eq!((s.state_hash(), s.history().len()), (before, logged));
    let mut w = s.world().clone();
    order(&mut w, GameCommand::OpenFoldersDelegated);
    assert_eq!(w.delegation, s.world().delegation);
    // With the switch off, neither the choice of a country nor the command itself opens them.
    let mut s = unplayed(false);
    s.submit(GameCommand::SwitchCountry { tag: TAG.into() });
    let (before, logged) = (s.state_hash(), s.history().len());
    s.submit(GameCommand::OpenFoldersDelegated);
    assert_eq!((s.state_hash(), s.history().len()), (before, logged));
    assert!(s.world().delegation.is_empty());
}

#[test]
fn the_folder_plans_the_share_as_the_ai_would() {
    let w = year();
    let ci = index(w, TAG);
    // The schedule ran it: the share is fixed, and the record says from where, to where and why.
    let share = w.levers.of(ci).military.expect("the folder fixed a share");
    let last = w
        .delegation
        .log
        .iter()
        .rfind(|m| m.lever == Lever::MilitaryShare)
        .expect("the move is recorded");
    assert_eq!(last.to, i32::from(share));
    assert!(matches!(last.motive, Motive::Threat(_)), "{last:?}");
    assert!(!taken(w, ci, Lever::MilitaryShare));
    let on = budget(true);
    let mine = plan_of(&on, w, ci).expect("a plan");
    assert!(plan_of(&budget(false), w, ci).is_none(), "switch off");
    // The same country with nobody playing it, while the share alone reaches the target.
    let mut free = w.clone();
    free.player = None;
    let ai = plan_of(&on, &free, ci).unwrap();
    assert_eq!(ai.levers.purchases, None, "the case needs only the share");
    assert_eq!(
        (mine.target, mine.step, mine.levers.military),
        (ai.target, ai.step, ai.levers.military)
    );
    // The player's purchases and deficit cap stay: the plan works within them.
    let mut b = w.clone();
    purchases(&mut b, Some(500), w.levers.of(ci).military);
    assert!(!taken(&b, ci, Lever::MilitaryShare), "the goods alone");
    let tag = TAG.into();
    order(
        &mut b,
        GameCommand::SetDeficitCap {
            tag,
            per_mille_gdp: Some(10),
        },
    );
    assert!(taken(&b, ci, Lever::Purchases) && taken(&b, ci, Lever::DeficitCap));
    let half = plan_of(&on, &b, ci).unwrap();
    assert_eq!(half.levers.purchases, Some(500));
    assert_eq!(half.levers.deficit_cap, Some(10));
    assert!(half.levers.military > mine.levers.military);
}

#[test]
fn a_share_taken_stays_and_handed_back_moves_again() {
    let w = year();
    let ci = index(w, TAG);
    let lever = Lever::MilitaryShare;
    let on = budget(true);
    let mut b = w.clone();
    take(&mut b, lever);
    assert!(taken(&b, ci, lever));
    // The plan goes on for the treasury's levers, around the share.
    let around = plan_of(&on, &b, ci).unwrap();
    assert_eq!(around.levers, b.levers.of(ci));
    give_back(&mut b, lever);
    assert_eq!(b, *w, "taken and handed back, the world is as it was");
    // Set by hand, it is the player's, and the folder leaves it there.
    purchases(&mut b, None, Some(600));
    assert!(taken(&b, ci, lever));
    let kept = b.delegation.log.clone();
    quarter(&on, &mut b);
    assert_eq!(b.levers.of(ci).military, Some(600));
    assert_eq!(b.delegation.log, kept);
    // Handed back, the folder walks it from there; the year keeps one line.
    give_back(&mut b, lever);
    assert_eq!(b.levers.of(ci).military, Some(600));
    quarter(&on, &mut b);
    let now = b.levers.of(ci).military.unwrap();
    assert!(now < 600, "{now}");
    let lines = |w: &GameWorld| {
        let of = |m: &&bf_sim::delegation::FolderMove| m.lever == lever && m.year == 1926;
        w.delegation.log.iter().filter(of).count()
    };
    assert_eq!(lines(&b), 1);
    quarter(&on, &mut b);
    assert_eq!(lines(&b), 1);
    // Back at the rule by hand is handed back too.
    purchases(&mut b, None, Some(700));
    purchases(&mut b, None, None);
    assert!(!taken(&b, ci, lever));
}

#[test]
fn january_orders_are_the_folders() {
    let w = year();
    let ci = index(w, TAG);
    let lever = Lever::ArmsOrders;
    let ordered: Vec<_> = w
        .delegation
        .log
        .iter()
        // Orders of the January before may be delivered and gone.
        .filter(|m| m.lever == lever && m.year == DAY.year)
        .collect();
    assert!(!ordered.is_empty(), "the folder ordered in January");
    let mil = &data().war.as_ref().unwrap().military;
    for m in &ordered {
        let key = &mil.types[usize::from(m.subject)].key;
        let q = &w.war.countries[ci].queue;
        let there = q
            .iter()
            .any(|o| &o.unit == key && o.ordered.to_int_floor() == i64::from(m.to));
        assert!(there, "{key}, {m:?}: {q:?}");
        assert!(matches!(m.motive, Motive::Spare(s) if s > 0), "{m:?}");
    }
}

fn threat(on: bool) -> GameCommand {
    GameCommand::SetThreatOrders {
        tag: TAG.into(),
        on,
    }
}

/// What the folder ordered, by the log.
fn arms(w: &GameWorld) -> Vec<FolderMove> {
    let log = w.delegation.log.iter();
    log.filter(|m| m.lever == Lever::ArmsOrders)
        .copied()
        .collect()
}

/// The world of [`DAY`], past the second January, with the orders taken on `day` by the command of
/// IU2 (`None`, on the first day, in pause). Between the two the folder orders nothing.
fn taken_from(day: Option<Date>) -> GameWorld {
    let mut s = session(true, Some(TAG));
    if let Some(day) = day {
        s.sim.run_until(day);
    }
    let ci = index(s.world(), TAG);
    let before = arms(s.world());
    assert_eq!(before.is_empty(), day.is_none(), "{before:?}");
    s.submit(threat(false));
    let queue = |w: &GameWorld| w.war.countries[ci].queue.len();
    let waiting = queue(s.world());
    s.sim.run_until(DAY);
    let w = s.world();
    assert!(taken(w, ci, Lever::ArmsOrders));
    assert_eq!(arms(w), before);
    assert!(queue(w) <= waiting);
    w.clone()
}

/// The test above shows that the folder orders in the January of [`DAY`] when the lever is its own.
#[test]
fn orders_taken_stop_the_folder_and_keep_what_it_ordered() {
    // On the first day neither January orders anything.
    let w = taken_from(None);
    assert!(w.war.countries[index(&w, TAG)].queue.is_empty());
    // Mid campaign, the orders of the January before stay in the log and no other comes.
    let w = taken_from(Some(Date::new(1925, 2, 1)));
    assert!(arms(&w).iter().all(|m| (m.year, m.month) == (1925, 1)));
    // The command of IU2 hands them back.
    let mut w = w;
    order(&mut w, threat(true));
    assert!(!taken(&w, index(&w, TAG), Lever::ArmsOrders));
}

#[test]
fn an_order_of_the_first_day_takes_its_lever() {
    let lever = Lever::ArmsOrders;
    let off = || GameCommand::SetThreatOrders {
        tag: TAG.into(),
        on: false,
    };
    // Before the first Tuesday, in pause.
    let mut s = session(true, Some(TAG));
    let ci = index(s.world(), TAG);
    s.submit(off());
    assert!(taken(s.world(), ci, lever));
    assert_eq!(s.world().delegation.taken, vec![lever]);
    // The save and the log carry it.
    let r = data().rules_with(switches(true));
    let mut back = Session::load(&s.save("test", "first day").unwrap(), 2, Some(r)).unwrap();
    assert_eq!(back.state_hash(), s.state_hash());
    for s in [&mut s, &mut back] {
        s.sim.run_until(Date::new(1925, 1, 20));
        assert_eq!(s.world().delegation.taken, vec![lever]);
    }
    assert_eq!(back.state_hash(), s.state_hash());
    // The country left on the first day leaves nothing marked in the next.
    s = session(true, Some(TAG));
    s.submit(off());
    s.submit(GameCommand::SwitchCountry { tag: "GER".into() });
    assert!(s.world().delegation.taken.is_empty());
    // With the switch off nothing is kept.
    let mut s = session(false, Some(TAG));
    s.submit(off());
    assert_eq!(s.world().delegation, Default::default());
}

#[test]
fn a_nuclear_programme_waits_for_the_player() {
    let mut w = year().clone();
    let ci = index(&w, TAG);
    let r = data().rules_with(switches(true)).ai_nuclear.unwrap();
    assert!(r.folders);
    let with = |threat_programme, gdp_floor| AiNuclear {
        setup: Arc::new(NuclearAiSetup {
            rules: NuclearAiRules {
                threat_programme,
                gdp_floor,
                ..r.rules.clone()
            },
            max_share: r.max_share,
            relations: r.relations.clone(),
            cat: r.cat.clone(),
            table: r.table.clone(),
            mil: r.mil.clone(),
            umbrella: r.umbrella,
            ladder: Default::default(),
            fission: None,
            folders: true,
        }),
    };
    let (asks, quiet) = (with(1, 0), with(u32::MAX, 0));
    let january = |s: &AiNuclear, w: &mut GameWorld| {
        let ctx = ctx(Date::new(1927, 1, 10));
        let c = s.compute(&ctx, w);
        s.apply(&ctx, c, w);
        w.delegation.open().map(|o| o.act).collect::<Vec<_>>()
    };
    let share = r.rules.share;
    let act = RareAct::NuclearProgramme { share };
    assert_eq!(january(&asks, &mut w), [act]);
    assert!(w.war.nuclear.of(ci as u16).is_none(), "the folder waits");
    // The act and its motive go through the save.
    let back = decode_world(&encode_world(&w, None).unwrap()).unwrap();
    assert_eq!(back.delegation, w.delegation);
    // Refused, quiet while the reason lasts; back once it passed and returned.
    let tag = TAG.to_owned();
    order(
        &mut w,
        GameCommand::RefuseOffer {
            tag: tag.clone(),
            act,
        },
    );
    assert!(january(&asks, &mut w).is_empty());
    assert!(january(&quiet, &mut w).is_empty());
    assert_eq!(january(&asks, &mut w), [act]);
    // Signed with the programme's own command, it is answered, and not asked again.
    let share = Some(share);
    order(&mut w, GameCommand::NuclearProgramme { tag, share });
    assert!(w.war.nuclear.of(ci as u16).is_some());
    assert_eq!(w.delegation.open().count(), 0);
    assert!(january(&asks, &mut w).is_empty());
}
