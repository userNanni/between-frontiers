//! Monuments built by decision (switch `monuments`, off; docs/monuments.pt-BR.md).

use std::path::PathBuf;
use std::sync::Arc;

use bf_sim::data::GameData;
use bf_sim::econ::construction::{MIN_WEEKS, Waiting, deliver, queue_want};
use bf_sim::econ::levers::WorkKey;
use bf_sim::econ::money::borrowing_room;
use bf_sim::econ::state::{Market, Project};
use bf_sim::game::{GameCommand, GameWorld, Rules, Session};
use bf_sim::monuments::{MonumentsSetup, Refusal, Wait, begins, waits};
use bf_sim::treaty::Proposal;
use bf_sim::war::crisis::War;
use bf_sim::war::memory::{Memory, MemoryRules, month};
use bf_sim::war::support::Inputs;
use laplace_schelling::hash::hash_of;
use laplace_schelling::{Date, Fixed};

const ALL: &str = "monuments,war,forces,war_memory,civil_war";

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn setup(d: &GameData) -> Arc<MonumentsSetup> {
    d.rules().monuments.expect("the switch is on")
}

fn session(d: &GameData, rules: Rules, tag: &str) -> Session {
    let start = Date::new(1925, 1, 1);
    let mut s = Session::new(d.new_world(), 1925, start, 2, Some(rules));
    s.submit(GameCommand::ChoosePlayer { tag: tag.into() });
    s.sim.run_until(Date::new(1925, 1, 3));
    s
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

fn build(s: &mut Session, tag: &str, monument: &str) {
    s.submit(GameCommand::BuildMonument {
        tag: tag.into(),
        monument: monument.into(),
    });
    let next = s.clock().date.next_day();
    s.sim.run_until(next);
}

/// The works of monuments in the queue of `tag`.
fn works(s: &Session, kind: u16, tag: &str) -> Vec<Project> {
    let w = s.world();
    let queue = &w.econ.markets[index(w, tag)].queue;
    queue.iter().filter(|p| p.kind == kind).cloned().collect()
}

#[test]
fn the_list_resolves_and_the_switch_brings_its_building() {
    let off = data("");
    assert!(off.rules().monuments.is_none());
    assert!(off.catalogue.building("monument").is_none());
    let on = data("monuments");
    let s = setup(&on);
    assert_eq!(s.monuments.len(), 20);
    assert_eq!(usize::from(s.kind) + 1, on.catalogue.buildings.len());
    assert_eq!(
        off.catalogue.buildings.len() + 1,
        on.catalogue.buildings.len()
    );
    // Nothing of it stands in the world of 1925, which is the same with the switch on.
    let (a, b) = (off.new_world(), on.new_world());
    assert!(b.monuments.is_empty());
    assert_eq!(hash_of(&a), hash_of(&b));
}

/// The work never takes less than its own weeks, and the works beside it keep the half year.
#[test]
fn a_monument_takes_its_historical_time() {
    let work = |region: u32, kind: u16| Project {
        region,
        kind,
        method: 0,
        public: true,
        points: Fixed::from_int(2600),
        left: Fixed::from_int(2600),
    };
    let mut m = Market {
        queue: vec![work(0, 7), work(1, 7), work(0, 3)],
        ..Market::empty(0)
    };
    let slow = [(0, 100), (1, 52)];
    let w = Waiting {
        slow: Some((7, &slow)),
        ..Waiting::default()
    };
    assert_eq!(queue_want(&m, w), Fixed::from_int(26 + 50 + 100));
    let mut ends = Vec::new();
    for week in 1..=100 {
        for p in deliver(&mut m, Fixed::ONE, Fixed::ONE, w).done {
            ends.push((p.region, p.kind, week));
        }
    }
    assert_eq!(ends, [(0, 3, MIN_WEEKS), (1, 7, 52), (0, 7, 100)]);
}

#[test]
fn the_player_builds_one_once_and_may_cancel_it() {
    let d = data("monuments");
    let kind = setup(&d).kind;
    let mut s = session(&d, d.rules(), "BRA");
    // Another's monument, and an unknown one, do nothing.
    build(&mut s, "BRA", "gateway_arch");
    build(&mut s, "BRA", "obelisk");
    assert!(s.world().monuments.is_empty());
    // In any year: 1925 is before the window.
    build(&mut s, "BRA", "cristo_redentor");
    build(&mut s, "BRA", "cristo_redentor");
    let queued = works(&s, kind, "BRA");
    assert_eq!(queued.len(), 1);
    assert_eq!(queued[0].points, Fixed::from_int(288));
    let begun = s.world().monuments.of("cristo_redentor").unwrap().clone();
    assert_eq!(begun.finished, None);
    // It survives a save.
    let bytes = s.save("test", "monuments").unwrap();
    let again = Session::load(&bytes, 2, Some(d.rules())).unwrap();
    assert_eq!(again.world().monuments, s.world().monuments);
    assert_eq!(again.state_hash(), s.state_hash());
    // Cancelled, it may begin again.
    s.submit(GameCommand::CancelWork {
        tag: "BRA".into(),
        work: WorkKey::of(&queued[0]),
    });
    let next = s.clock().date.next_day();
    s.sim.run_until(next);
    assert!(s.world().monuments.is_empty());
    assert!(works(&s, kind, "BRA").is_empty());
    build(&mut s, "BRA", "cristo_redentor");
    assert_eq!(works(&s, kind, "BRA").len(), 1);
}

/// Finished, it stands: no level opens, and it does not begin again. The work follows the land to
/// its new owner, who finishes it.
#[test]
fn it_is_finished_by_whoever_owns_the_land() {
    let d = data("monuments");
    let mut rules = d.rules();
    let mut quick = (*setup(&d)).clone();
    let mut list = (*quick.monuments).clone();
    for m in &mut list {
        m.weeks = 6;
        m.points = Fixed::from_int(12);
    }
    quick.monuments = Arc::new(list);
    let kind = quick.kind;
    rules.monuments = Some(Arc::new(quick));
    let mut s = session(&d, rules, "BRA");
    build(&mut s, "BRA", "cristo_redentor");
    let state = &s.world().monuments;
    let region = state.of("cristo_redentor").unwrap().region as usize;
    let begun = s.clock().date;
    s.sim.run_until(Date::new(1925, 1, 20));
    s.submit(GameCommand::Borders {
        op: bf_sim::borders::Operation::Transfer {
            from: "BRA".into(),
            to: "ARG".into(),
            states: vec!["BRA-RJ".into()],
            colony: None,
            terms: Default::default(),
        },
    });
    s.sim.run_until(Date::new(1925, 1, 22));
    let arg = index(s.world(), "ARG");
    assert_eq!(usize::from(s.world().econ.regions[region].market), arg);
    assert!(works(&s, kind, "BRA").is_empty());
    assert_eq!(works(&s, kind, "ARG").len(), 1);
    // At the end of its queue, it waits for the works ahead when the market is short of points.
    s.sim.run_until(Date::new(1926, 3, 1));
    let w = s.world();
    let done = w.monuments.of("cristo_redentor").unwrap();
    let ((y, m, day), by) = done.finished.expect("a year is enough");
    assert_eq!(usize::from(by), arg);
    assert!(
        Date::new(y, m, day) >= Date::from_days(begun.to_days() + 35),
        "{y}-{m}-{day}"
    );
    assert!(works(&s, kind, "ARG").is_empty());
    assert!(w.econ.regions[region].plants.iter().all(|p| p.kind != kind));
    build(&mut s, "ARG", "cristo_redentor");
    assert!(works(&s, kind, "ARG").is_empty());
}

fn war(a: usize, b: usize) -> War {
    War {
        id: 1,
        side_a: vec![a as u16],
        side_b: vec![b as u16],
        crisis: 1,
        demand: Proposal {
            side_a: Vec::new(),
            side_b: Vec::new(),
            clauses: Vec::new(),
            term_years: None,
            notice_years: 0,
        },
        since: (1925, 1, 1),
    }
}

/// The AI begins inside the window, at peace, one at a time, with the money for all of it; the
/// player's country decides for itself.
#[test]
fn the_ai_begins_when_it_can() {
    let d = data(ALL);
    let s = setup(&d);
    let cg = usize::from(d.catalogue.construction.unwrap());
    let mut w = d.new_world();
    let (bra, usa) = (index(&w, "BRA"), index(&w, "USA"));
    let keys = |w: &GameWorld, year: i32| -> Vec<&str> {
        begins(&s, w, year, cg)
            .iter()
            .map(|(i, _)| s.monuments[*i].key.as_str())
            .collect()
    };
    let rates: Vec<Fixed> = w.econ.markets.iter().map(|m| m.money.bond_rate).collect();
    for m in &mut w.econ.markets {
        m.treasury = Fixed::ZERO;
        // Bonds so dear that nothing more is borrowed.
        m.money.bond_rate = Fixed::from_int(20);
    }
    let why = |w: &GameWorld, year: i32, key: &str| -> Option<Wait> {
        let mut all = waits(&s, w, year, cg).into_iter();
        all.find(|(i, _)| s.monuments[*i].key == key).map(|w| w.1)
    };
    assert!(keys(&w, 1931).is_empty(), "without money or credit");
    assert_eq!(why(&w, 1931, "cristo_redentor"), Some(Wait::Money));
    assert_eq!(why(&w, 1925, "cristo_redentor"), None, "before its years");
    let mut credit = w.clone();
    let m = &mut credit.econ.markets[bra];
    m.money.bond_rate = rates[bra];
    let cost = s.monument("cristo_redentor").unwrap().points * m.price[cg];
    let reserve = m.budget.revenue_avg * m.levers.reserve_weeks();
    let room = borrowing_room(m);
    assert!(room > Fixed::ZERO);
    m.treasury = reserve + cost - room;
    assert_eq!(
        keys(&credit, 1931),
        ["cristo_redentor"],
        "MN8: with what it may borrow"
    );
    credit.econ.markets[bra].treasury -= Fixed::ONE;
    assert!(keys(&credit, 1931).is_empty());
    w.econ.markets[bra].treasury = Fixed::from_int(1_000_000_000);
    assert!(keys(&w, 1925).is_empty(), "before the window");
    assert_eq!(keys(&w, 1931), ["cristo_redentor"]);
    // One a country at a time: the first of the list whose conditions hold.
    let m = &mut w.econ.markets[usa];
    let cost = s.monument("empire_state").unwrap().points * m.price[cg];
    // Its reserve comes first; short of money for one, it takes the next it can pay.
    m.treasury = m.budget.revenue_avg * m.levers.reserve_weeks() + cost - Fixed::ONE;
    assert_eq!(keys(&w, 1931), ["cristo_redentor", "mount_rushmore"]);
    w.econ.markets[usa].treasury += Fixed::ONE;
    assert_eq!(keys(&w, 1931), ["cristo_redentor", "empire_state"]);
    let mut at_war = w.clone();
    at_war.war.conflicts.wars.push(war(bra, usa));
    assert!(keys(&at_war, 1931).is_empty(), "at war");
    assert_eq!(why(&at_war, 1931, "cristo_redentor"), Some(Wait::AtWar));
    w.player = w.country_by_tag("BRA");
    assert_eq!(keys(&w, 1931), ["empire_state"]);
    assert_eq!(why(&w, 1931, "cristo_redentor"), Some(Wait::NotTheAi));
    // A private work the state authorises takes no turn (MN9 = A); one of the state does.
    let order = |w: &mut GameWorld, key: &str| {
        let m = s.monument(key).unwrap();
        let region = s.check(w, 1931, usa, m).unwrap();
        bf_sim::monuments::queue(w, &m.key, s.work(m, region), Date::new(1931, 1, 1));
    };
    w.econ.markets[usa].treasury *= Fixed::from_int(3);
    let mut state_work = w.clone();
    order(&mut state_work, "mount_rushmore");
    assert_eq!(keys(&state_work, 1931), ["empire_state"]);
    order(&mut state_work, "empire_state");
    assert!(keys(&state_work, 1931).is_empty());
    order(&mut w, "empire_state");
    assert_eq!(
        keys(&w, 1931),
        ["hoover_dam"],
        "the turn of the state is free"
    );
    assert_eq!(why(&w, 1931, "empire_state"), None, "begun already");
}

#[test]
fn a_monument_waits_for_the_land_and_its_conditions() {
    let d = data(ALL);
    let s = setup(&d);
    let mut w = d.new_world();
    let (bra, arg) = (index(&w, "BRA"), index(&w, "ARG"));
    let check = |w: &GameWorld, year: i32, ci: usize, key: &str| {
        s.check(w, year, ci, s.monument(key).unwrap())
    };
    let region = check(&w, 1925, bra, "cristo_redentor").unwrap();
    assert_eq!(
        check(&w, 1925, arg, "cristo_redentor"),
        Err(Refusal::NotTheirs)
    );
    w.war.fighting.control.push((region, arg as u16));
    assert_eq!(
        check(&w, 1925, bra, "cristo_redentor"),
        Err(Refusal::Occupied)
    );
    // The technology, the year, and the law.
    let (jpn, tur, rus) = (index(&w, "JAP"), index(&w, "TUR"), index(&w, "SOV"));
    assert_eq!(
        check(&w, 1957, jpn, "tokyo_tower"),
        Err(Refusal::Condition(0))
    );
    let tv = d.tree.as_ref().unwrap().tech("television").unwrap();
    w.research.stage[jpn][tv] = bf_sim::research::Stage::Industrial;
    assert!(check(&w, 1957, jpn, "tokyo_tower").is_ok());
    assert_eq!(
        check(&w, 1937, tur, "anitkabir"),
        Err(Refusal::Condition(0))
    );
    assert!(check(&w, 1938, tur, "anitkabir").is_ok());
    let m = s.monument("moscow_university").unwrap();
    let region = check(&w, 1949, rus, &m.key).unwrap();
    // One a state at a time.
    bf_sim::monuments::queue(&mut w, &m.key, s.work(m, region), Date::new(1949, 1, 1));
    assert_eq!(
        check(&w, 1949, rus, "palace_of_soviets"),
        Err(Refusal::Busy)
    );
}

/// A tribute to a war waits for a war lived in the game, and for its end; without the record of
/// wars it goes by the year.
#[test]
fn a_tribute_waits_for_its_war() {
    let d = data(ALL);
    let s = setup(&d);
    let mut w = d.new_world();
    let (rus, deu) = (index(&w, "SOV"), index(&w, "GER"));
    let mother = s.monument("motherland_calls").unwrap();
    let can = |s: &MonumentsSetup, w: &GameWorld, year: i32| s.check(w, year, rus, mother).is_ok();
    assert!(!can(&s, &w, 1960));
    let mut memory = Memory {
        country: rus as u16,
        against: deu as u16,
        losses: 249_000,
        occupation: 0,
    };
    w.war_memory.pairs = vec![memory];
    assert!(!can(&s, &w, 1960), "a small war");
    memory.occupation = 250_000;
    w.war_memory.pairs = vec![memory];
    assert!(can(&s, &w, 1930), "whatever the year");
    w.war.conflicts.wars.push(war(deu, rus));
    assert!(!can(&s, &w, 1960), "still under way");
    let unrecorded = data("monuments");
    let s = setup(&unrecorded);
    let w = unrecorded.new_world();
    assert!(!can(&s, &w, 1942));
    assert!(can(&s, &w, 1943));
}

/// The civil war's tribute asks for a memory against the country's own rebels. The limit of
/// today's record (`war::memory`): a country in two wars at once keeps the memory of the first
/// alone, so a civil war opened during another war leaves none.
#[test]
fn a_civil_war_opened_during_another_leaves_no_record() {
    let d = data(ALL);
    let s = setup(&d);
    let mut w = d.new_world();
    let (esp, fra) = (index(&w, "ESP"), index(&w, "FRA"));
    // The rebels are born in play: a country of 1925 stands for them.
    let nsp = index(&w, "POR");
    let id = w.country_by_tag("POR").unwrap();
    w.countries.get_mut(id).unwrap().tag = "NSP".into();
    let civil = |w: &GameWorld| {
        let c = s.monument("valley_of_the_fallen").unwrap().when[0];
        s.holds(c, w, 1950, esp)
    };
    let after = |wars: Vec<War>| {
        let mut w = w.clone();
        w.war.conflicts.wars = wars;
        w.war.record.inputs = vec![(
            esp as u16,
            Inputs {
                start: 0,
                killed_per_million: 10,
                weeks: 100,
                deprivation: 0,
                occupied: 0,
                momentum: Fixed::ZERO,
            },
        )];
        w.war_memory = month(
            &MemoryRules {
                killed_full: 30_000,
            },
            &w,
        );
        assert!(!w.war_memory.is_empty());
        assert!(!civil(&w) || w.war.conflicts.wars.is_empty(), "under way");
        w.war.conflicts.wars.clear();
        civil(&w)
    };
    assert!(!civil(&w));
    assert!(after(vec![war(nsp, esp)]), "of any size");
    assert!(!after(vec![war(fra, esp)]), "another country's war");
    assert!(after(vec![war(nsp, esp), war(fra, esp)]));
    assert!(!after(vec![war(fra, esp), war(nsp, esp)]));
}

/// A finished monument lifts the legitimacy, less each month until it is gone; several stay under
/// the ceiling, and one whose state was lost counts for nobody.
#[test]
fn a_finished_monument_gives_a_legitimacy_that_fades() {
    use bf_sim::monuments::{FADES, LEGITIMACY, MOST, legitimacy};
    let d = data("monuments");
    let s = setup(&d);
    let mut w = d.new_world();
    let (usa, bra) = (index(&w, "USA"), index(&w, "BRA"));
    let at = |w: &GameWorld, ci: usize, year: i32| legitimacy(w, ci, Date::new(year, 6, 1));
    for (n, key) in ["empire_state", "golden_gate", "hoover_dam"]
        .iter()
        .enumerate()
    {
        let m = s.monument(key).unwrap();
        let region = s.check(&w, 1931, usa, m).unwrap();
        let day = Date::new(1931, 6, 1);
        w.monuments.begin(key, &s.work(m, region), day);
        assert_eq!(
            at(&w, usa, 1931),
            (n as i32 * LEGITIMACY).min(MOST),
            "in works"
        );
        assert!(w.monuments.finish(region, s.kind, day, usa as u16));
        let all = (n as i32 + 1) * LEGITIMACY;
        assert_eq!(at(&w, usa, 1931), all.min(MOST));
        assert_eq!(at(&w, usa, 1932), (all * (FADES - 12) / FADES).min(MOST));
    }
    assert_eq!(at(&w, bra, 1931), 0);
    assert_eq!(at(&w, usa, 1931 + FADES / 12), 0);
    for r in &mut w.econ.regions {
        r.market = bra as u16;
    }
    assert_eq!((at(&w, usa, 1931), at(&w, bra, 1931)), (0, 0));
}
