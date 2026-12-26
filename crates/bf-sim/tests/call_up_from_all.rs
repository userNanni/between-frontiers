//! The call-up from every trade (switch `call_up_from_all`, off; docs/war.pt-BR.md, "A convocação
//! de todos os ofícios"): the soldiers leave every trade of their state and go back to the one
//! they left, their savings with them, and a mobilization stops at the men there are.

use std::path::PathBuf;
use std::sync::Arc;

use bf_sim::data::GameData;
use bf_sim::econ::monthly::Labour;
use bf_sim::econ::{prof, workers};
use bf_sim::game::{GameWorld, Session};
use bf_sim::save_format::{WORLD_MAGIC, WORLD_VERSION, decode_world, encode_world};
use bf_sim::war::place_soldiers;
use laplace_schelling::schedule::{System, TickCtx};
use laplace_schelling::{Date, Fixed};

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn month(d: &GameData, w: &mut GameWorld, month: u8) {
    let l = Labour {
        cat: Arc::clone(&d.catalogue),
        jobs_follow_use: false,
        laid_off_wait: false,
        colony_distance: false,
        colony_one_road: false,
        soldiers_follow: false,
        to_vacancy: false,
        savings_follow: true,
        from_all: true,
        lost_living: false,
        own_food: false,
        farm_pay: None,
    };
    let ctx = TickCtx {
        date: Date::new(1925, month, 1),
        tick: 1,
        seed: 7,
        stream: 0,
    };
    let c = l.compute(&ctx, w);
    l.apply(&ctx, c, w);
}

fn savings(w: &GameWorld) -> i128 {
    let pops = w.econ.regions.iter().flat_map(|r| &r.pops);
    pops.map(|p| i128::from(p.savings.raw())).sum()
}

/// A call-up larger than the peasants of any state: every soldier the forces placed left a
/// trade, every trade gives some, and the money of the world is the same after they come home.
#[test]
fn every_soldier_left_a_trade_and_goes_back_to_it() {
    let d = data("war,forces");
    let mut w = d.new_world();
    month(&d, &mut w, 1);
    let (peace, money) = (w.war.soldiers.clone(), savings(&w));
    let clerks = |w: &GameWorld| -> i64 {
        w.econ
            .regions
            .iter()
            .map(|r| r.pops[prof::CLERK].size)
            .sum()
    };
    let before = clerks(&w);
    // A quarter of every state's people, five eighths of its workers.
    w.war.soldiers = w
        .econ
        .regions
        .iter()
        .map(|r| workers(r.population()) * 5 / 8)
        .collect();
    month(&d, &mut w, 2);
    for (r, &men) in w.econ.regions.iter().zip(&w.war.soldiers) {
        let pop = workers(r.pops[prof::SOLDIER].size);
        assert!((pop - men).abs() <= 1, "{pop} in the pop, {men} in arms");
    }
    let during = clerks(&w);
    assert!(during < before * 3 / 4, "{before} clerks, {during} at war");
    assert!(!w.called.is_empty());
    w.war.soldiers = peace;
    month(&d, &mut w, 3);
    let after = clerks(&w);
    assert!(after > before * 9 / 10, "{before} clerks, {after} at home");
    assert_eq!(savings(&w), money);
}

/// Mobilized with a reserve far above its men, a country calls up no more than those of service
/// age; what does not fit stays in the reserve. Off, all of it reports.
#[test]
fn a_mobilization_stops_at_the_men_there_are() {
    let run = |rules: &str| {
        let d = data(rules);
        let mut w = d.new_world();
        let fra = w
            .countries
            .iter()
            .position(|(_, c)| c.tag == "FRA")
            .unwrap();
        w.war.countries[fra].mobilized = true;
        w.war.countries[fra].reserve = 30_000_000;
        let mut s = Session::new(w, 1925, Date::new(1925, 2, 1), 2, Some(d.rules()));
        s.sim.run_until(Date::new(1925, 6, 1));
        let w = s.world();
        let c = &w.war.countries[fra];
        let called: Fixed = c
            .formations
            .iter()
            .filter(|f| f.called_up)
            .map(|f| f.elements)
            .sum();
        let metro = w.econ.regions.iter().enumerate();
        let of_age: i64 = metro
            .filter(|(_, r)| usize::from(r.market) == fra && !r.colony)
            .map(|(i, _)| w.demography.ages[i][3..10].iter().sum::<i64>())
            .sum();
        (called.to_int_round() * 1000, c.reserve as i64, of_age)
    };
    let (called, left, both_sexes) = run("war,forces,call_up_from_all");
    // The groups of 15 to 49, both sexes: an upper bound of twice the men of 18 to 45.
    assert!(
        called > 1_000_000 && called < both_sexes / 2 + 100_000,
        "{called} of {both_sexes}"
    );
    assert!(called + left >= 29_900_000, "the rest stays in the reserve");
    let (called, _, _) = run("war,forces");
    assert!(called > 25_000_000, "off: {called}");
}

/// The colonial troops count once: they stand in the colonies, all of them, and the men called up
/// stand in the metropole.
#[test]
fn the_colonial_troops_count_once() {
    let d = data("war,forces,call_up_from_all");
    let w = d.new_world();
    let fra = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "FRA")
        .unwrap();
    let placed = |w: &GameWorld| {
        let s = place_soldiers(&d.war.as_ref().unwrap().military, &w.war.countries, &w.econ);
        let mine = w.econ.regions.iter().zip(s);
        mine.filter(|(r, _)| usize::from(r.market) == fra).fold(
            (0, 0),
            |(metro, colony), (r, n)| {
                if r.colony {
                    (metro, colony + n)
                } else {
                    (metro + n, colony)
                }
            },
        )
    };
    let (metro, colony) = placed(&w);
    assert!(
        metro > 0 && colony > 0,
        "{metro} at home, {colony} overseas"
    );
    let mut called = w.clone();
    let mut f = called.war.countries[fra]
        .formations
        .iter()
        .find(|f| !f.colonial && f.elements.is_positive())
        .unwrap()
        .clone();
    f.called_up = true;
    called.war.countries[fra].formations.push(f.clone());
    let men = placed(&called).0 - metro;
    assert!(men > 0);
    assert_eq!(placed(&called).1, colony, "a call-up moved the colonies");
    // The same formation, colonial, goes overseas and leaves the metropole as it was.
    called.war.countries[fra]
        .formations
        .last_mut()
        .unwrap()
        .colonial = true;
    assert_eq!(placed(&called), (metro, colony + men));
}

/// A save of version 81 has every field but the last three: it opens with nobody on record.
#[test]
fn a_save_of_81_opens() {
    let d = data("war,forces");
    let w = d.new_world();
    assert!(w.called.is_empty());
    let mut b = encode_world(&w, None).unwrap();
    let at = WORLD_MAGIC.len();
    assert_eq!(b[at..at + 4], WORLD_VERSION.to_le_bytes());
    // The empty folders of the government (101, five bytes), pace of the tractor (100), monuments (99), land of the farms (98), custom of small families (97), rivalry (96), training (95), land's pay (94), rearmament (93), tension (92), claim memory (91), remainders (90), mood (89), shares (88), livings (87), switches (86), years of the drive (84), farms (83) and
    // record (82), the last twenty-three bytes.
    for _ in 0..23 {
        assert_eq!(b.pop(), Some(0));
    }
    b[at..at + 4].copy_from_slice(&81u32.to_le_bytes());
    assert_eq!(decode_world(&b).unwrap(), w);
}
