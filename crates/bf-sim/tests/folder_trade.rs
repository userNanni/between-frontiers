//! The trade folder and the acts the folders propose (`delegation`, docs/delegation.pt-BR.md,
//! `Switches::folder_delegation`): the points by partner move by the AI's rule while the lever is
//! the folder's, an embargo and a devaluation wait for the player, and nothing is kept without a
//! player or with the switch off.

use std::path::PathBuf;
use std::sync::OnceLock;

use bf_sim::data::GameData;
use bf_sim::delegation::{FolderWeek, LOG_MAX, Lever, Motive, RareAct, taken, trade_quarter};
use bf_sim::econ::gold::{Change, GoldChoice, Regime};
use bf_sim::game::{GameCommand, GameWorld, Session, Switches};
use bf_sim::pressure::{Move, moves, moves_of};
use bf_sim::save_format::{WORLD_MAGIC, decode_world, encode_world};
use laplace_schelling::{Command, Date, Fixed, System, TickCtx};

const TAG: &str = "FRA";
const RULES: &str = "payments_settle,gold_standard,ai_currency,trade_by_pair,ai_economic_pressure";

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

/// The world after a year of trade with France played and delegated.
fn year() -> &'static GameWorld {
    static WORLD: OnceLock<GameWorld> = OnceLock::new();
    WORLD.get_or_init(|| {
        let mut s = session(true, Some(TAG));
        s.sim.run_until(Date::new(1926, 1, 8));
        s.world().clone()
    })
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

fn tag(w: &GameWorld, i: u16) -> String {
    w.countries
        .iter()
        .nth(usize::from(i))
        .unwrap()
        .1
        .tag
        .clone()
}

const DAY: Date = Date::new(1926, 1, 9);

fn ctx() -> TickCtx {
    TickCtx {
        tick: 0,
        date: DAY,
        seed: 1925,
        stream: 0,
    }
}

fn order(w: &mut GameWorld, c: GameCommand) {
    c.apply(&ctx(), w);
}

fn relations(w: &GameWorld) -> bf_sim::relations::Relations {
    let p = data().rules_with(switches(true)).pressure.unwrap();
    bf_sim::relations::measure(&p.relations, &p.cat, w, p.table.as_deref(), DAY.year)
}

#[test]
fn without_a_player_or_with_the_switch_off_nothing_is_kept() {
    let run = |on, player| {
        let mut s = session(on, player);
        s.sim.run_until(Date::new(1925, 4, 20));
        (s.state_hash(), s.world().delegation.clone())
    };
    let (off, kept) = run(false, None);
    assert!(kept.is_empty());
    let (on, kept) = run(true, None);
    assert!(kept.is_empty());
    assert_eq!(off, on, "the switch alone moves nothing");
    assert!(run(false, Some(TAG)).1.is_empty());
}

#[test]
fn the_folder_moves_the_points_as_the_ai_would() {
    let w = year();
    let ci = index(w, TAG);
    assert_eq!(w.delegation.country, Some(ci as u16));
    // The schedule ran it: a year of quarters left its moves, and the points where they ended.
    assert!(!w.delegation.log.is_empty());
    let mut ends = std::collections::BTreeMap::new();
    for m in &w.delegation.log {
        ends.insert(m.subject, m.to);
    }
    for (partner, to) in ends {
        assert_eq!(i32::from(w.tariffs.countries[ci].points(partner)), to);
    }
    let rules = data().rules_with(switches(true)).pressure.unwrap();
    let rel = relations(w);
    let mine = moves_of(&rules.rules, w, &rel, ci);
    // What the AI does for the same country when nobody plays it.
    let mut free = w.clone();
    free.player = None;
    let ai: Vec<Move> = moves(&rules.rules, &free, &rel)
        .into_iter()
        .filter(
            |m| matches!(m, Move::Tariff(a, ..) | Move::Embargo(a, ..) if usize::from(*a) == ci),
        )
        .collect();
    assert_eq!(mine.iter().map(|(m, _)| m.clone()).collect::<Vec<_>>(), ai);
    assert!(
        !moves(&rules.rules, w, &rel).iter().any(
            |m| matches!(m, Move::Tariff(a, ..) | Move::Embargo(a, ..) if usize::from(*a) == ci)
        ),
        "the AI's own list leaves the player out"
    );
    let partner = (ci as u16 + 1) % w.countries.len() as u16;
    let up = [(
        Move::Tariff(ci as u16, partner, Some(100)),
        Motive::Hostility(200),
    )];
    let mut a = w.clone();
    let from = a.tariffs.table_mut(ci).points(partner);
    trade_quarter(&mut a, ci, &up, DAY);
    assert_eq!(a.tariffs.table_mut(ci).points(partner), 100);
    let last = a.delegation.log.last().unwrap();
    assert_eq!((last.from, last.to), (i32::from(from), 100));
    assert_eq!(last.motive, Motive::Hostility(200));
    // The record is short.
    for _ in 0..2 * LOG_MAX {
        trade_quarter(&mut a, ci, &up, DAY);
    }
    assert_eq!(a.delegation.log.len(), LOG_MAX);
    // Taken, the lever stays where the player left it; handed back, it moves again.
    let mut b = w.clone();
    let lever = Lever::PartnerTariffs;
    order(
        &mut b,
        GameCommand::TakeLever {
            tag: TAG.into(),
            lever,
        },
    );
    assert!(taken(&b, ci, lever));
    trade_quarter(&mut b, ci, &up, DAY);
    assert_eq!(b.tariffs, w.tariffs);
    order(
        &mut b,
        GameCommand::ReturnLever {
            tag: TAG.into(),
            lever,
        },
    );
    assert!(!taken(&b, ci, lever));
    assert_eq!(b, *w, "taken and handed back, the world is as it was");
    // Points set by hand take the lever.
    order(
        &mut b,
        GameCommand::SetPartnerTariff {
            tag: TAG.into(),
            partner: tag(w, partner),
            per_mille: Some(-50),
            breach: false,
        },
    );
    assert!(taken(&b, ci, lever));
}

#[test]
fn an_embargo_waits_for_the_player() {
    let mut w = year().clone();
    let ci = index(&w, TAG);
    let target = index(&w, "GER") as u16;
    let name = "GER".to_owned();
    let me = ci as u16;
    let ask = [(Move::Embargo(me, target, true), Motive::Crisis)];
    let act = RareAct::Embargo { target };
    trade_quarter(&mut w, ci, &ask, DAY);
    assert!(w.tariffs.embargoes.is_empty(), "the folder orders none");
    assert_eq!(
        w.delegation.open().map(|o| o.act).collect::<Vec<_>>(),
        [act]
    );
    // Refused: quiet while the reason lasts, back once it has passed and returned.
    order(
        &mut w,
        GameCommand::RefuseOffer {
            tag: TAG.into(),
            act,
        },
    );
    trade_quarter(&mut w, ci, &ask, DAY);
    assert_eq!(w.delegation.open().count(), 0);
    trade_quarter(&mut w, ci, &[], DAY);
    trade_quarter(&mut w, ci, &ask, DAY);
    assert_eq!(w.delegation.open().count(), 1);
    // Signed: the embargo stands, and its end is offered in its turn.
    let embargo = |on| GameCommand::Embargo {
        tag: TAG.into(),
        target: name.clone(),
        on,
    };
    order(&mut w, embargo(true));
    assert_eq!(w.tariffs.embargoes, [(me, target)]);
    assert_eq!(w.delegation.open().count(), 0);
    let end = [(Move::Embargo(me, target, false), Motive::Peace)];
    trade_quarter(&mut w, ci, &end, DAY);
    assert_eq!(
        w.delegation.open().map(|o| o.act).collect::<Vec<_>>(),
        [RareAct::LiftEmbargo { target }]
    );
    order(&mut w, embargo(false));
    assert!(w.tariffs.embargoes.is_empty() && w.delegation.signed.is_empty());
    // An embargo the player ordered alone is theirs: the folder does not ask to lift it.
    order(&mut w, embargo(true));
    trade_quarter(&mut w, ci, &end, DAY);
    assert_eq!(w.delegation.open().count(), 0);
}

#[test]
fn a_devaluation_is_offered_once_and_moves_the_parity_when_signed() {
    let mut w = year().clone();
    let ci = index(&w, TAG);
    let rules = data().rules_with(switches(true));
    let ai = rules.folders.unwrap().expect("ai_currency is on");
    let week = |w: &mut GameWorld| {
        let s = FolderWeek { ai: Some(ai) };
        let ctx = ctx();
        let c = s.compute(&ctx, w);
        s.apply(&ctx, c, w);
        w.delegation.open().any(|o| o.act == RareAct::Devalue)
    };
    let n = w.countries.len();
    w.ai_currency.rise.resize(n, Fixed::ZERO);
    w.gold.events.retain(|e| usize::from(e.market) != ci);
    let s = &mut w.gold.countries[ci];
    s.regime = Regime::Gold;
    s.weeks_short = ai.weeks;
    assert!(!week(&mut w), "unemployment has not risen");
    w.ai_currency.rise[ci] = ai.rise;
    assert!(week(&mut w));
    let (parity, chosen) = (w.gold.countries[ci].parity, w.gold.countries[ci].chosen);
    order(
        &mut w,
        GameCommand::SetGoldStandard {
            tag: TAG.into(),
            choice: Some(GoldChoice::Devalue),
        },
    );
    assert!(!week(&mut w), "answered");
    assert_eq!(w.gold.countries[ci].chosen, chosen, "no regime was chosen");
    // The week's step moves the parity and stays on gold.
    let gold = rules.gold.unwrap();
    let markets = w.econ.markets.clone();
    bf_sim::econ::gold::step(&gold, &mut w.gold, &w.reserves, &markets, DAY, None);
    let s = &w.gold.countries[ci];
    assert_eq!(s.regime, Regime::Gold);
    assert_eq!(s.parity, parity + parity * gold.devaluation);
    let last = w.gold.events.iter().rfind(|e| usize::from(e.market) == ci);
    assert_eq!(last.unwrap().change, Change::Devalue);
    // Once in a passage through gold.
    w.gold.countries[ci].weeks_short = ai.weeks;
    assert!(!week(&mut w));
}

#[test]
fn another_country_starts_delegated_and_an_old_campaign_keeps_its_points() {
    let mut w = year().clone();
    let deu = index(&w, "GER");
    order(
        &mut w,
        GameCommand::TakeLever {
            tag: TAG.into(),
            lever: Lever::PartnerTariffs,
        },
    );
    w.tariffs.table_mut(deu).set_partner(0, Some(100));
    let mut old = w.clone();
    order(&mut w, GameCommand::SwitchCountry { tag: "GER".into() });
    assert_eq!(w.delegation.country, Some(deu as u16));
    assert!(!taken(&w, deu, Lever::PartnerTariffs), "the AI's points");
    // A campaign from before the folders: whose the points are is not known, so they are kept.
    old.delegation = Default::default();
    old.player = old.country_by_tag("GER");
    trade_quarter(&mut old, deu, &[], DAY);
    assert!(taken(&old, deu, Lever::PartnerTariffs));
}

/// What the folders keep goes through the save, and the version before them opens with none.
#[test]
fn the_folders_survive_a_save() {
    let mut w = year().clone();
    let ci = index(&w, TAG);
    let asks = [
        (Move::Embargo(ci as u16, 0, true), Motive::War),
        (
            Move::Tariff(ci as u16, 1, Some(100)),
            Motive::Hostility(300),
        ),
    ];
    trade_quarter(&mut w, ci, &asks, DAY);
    assert!(!w.delegation.log.is_empty() && !w.delegation.offers.is_empty());
    let back = decode_world(&encode_world(&w, None).unwrap()).unwrap();
    assert_eq!(back.delegation, w.delegation);
    assert_eq!(
        laplace_schelling::hash_of(&back),
        laplace_schelling::hash_of(&w)
    );
    // A save of version 100, a year into the game, ends before the folders' five empty parts.
    w.delegation = Default::default();
    // Nor does it have what is kept only to be shown (110).
    w.records = Default::default();
    let new = encode_world(&w, None).unwrap();
    let mut old = new.clone();
    assert_eq!(old[old.len() - 5..], [0; 5]);
    old.truncate(old.len() - 5);
    let at = WORLD_MAGIC.len();
    old[at..at + 4].copy_from_slice(&100u32.to_le_bytes());
    // Bytes and hash, not `==`: a played world also holds what is only shown and never saved.
    let back = decode_world(&old).unwrap();
    assert!(encode_world(&back, None).unwrap() == new);
    assert_eq!(
        laplace_schelling::hash_of(&back),
        laplace_schelling::hash_of(&w)
    );
}
