//! The colonial war (G6, `docs/war.pt-BR.md`, "Guerra colonial") on the real scenario: Algeria
//! revolts against France. The revolt is put in by hand (the independence's path to it takes
//! decades of a movement): the states the garrison does not hold secede, and the revolt's record
//! goes into the history, as `borders::independence` writes them.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::OnceLock;

use bf_sim::borders::independence::{How, Record};
use bf_sim::borders::{Operation, Terms};
use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::war::colonial;
use laplace_schelling::{Date, Fixed};

fn load(tweak: impl FnOnce(&mut GameData)) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = GameData::load(&root).unwrap_or_else(|e| panic!("{e}"));
    d.enable_crisis();
    d.switches.war = true;
    tweak(&mut d);
    d
}

fn data() -> &'static GameData {
    static DATA: OnceLock<GameData> = OnceLock::new();
    DATA.get_or_init(|| load(|_| {}))
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

fn setup(d: &GameData) -> std::sync::Arc<colonial::ColonialSetup> {
    d.rules()
        .fight
        .as_ref()
        .and_then(|f| f.colonial.clone())
        .expect("the colonial rules in war.ron")
}

/// Algeria's regions.
fn algeria(d: &GameData, w: &GameWorld) -> Vec<u32> {
    let states: BTreeSet<u16> = ["DZA-ALGER", "DZA-CONSTANTINE", "DZA-ORAN", "DZA-SUD"]
        .iter()
        .map(|s| d.border_rules.state_ids[*s])
        .collect();
    w.econ
        .regions
        .iter()
        .enumerate()
        .filter(|(_, r)| states.contains(&r.state))
        .map(|(i, _)| i as u32)
        .collect()
}

fn week(s: &mut Session) {
    for _ in 0..7 {
        s.sim.step();
    }
}

fn state_key(d: &GameData, w: &GameWorld, r: u32) -> String {
    let id = w.econ.regions[r as usize].state;
    d.border_rules
        .state_ids
        .iter()
        .find(|(_, v)| **v == id)
        .map(|(k, _)| k.clone())
        .unwrap()
}

/// A month in, with the soldiers placed; then Algeria revolts: the garrison's states stay
/// French, the rest secede as DZA, and the record goes into the history.
fn revolt(d: &GameData) -> (Session, Vec<u32>, Vec<u32>) {
    revolt_of(d, "DZA", "FRA")
}

/// The regions of candidate `unit` held by `owner`.
fn unit_regions(d: &GameData, w: &GameWorld, unit: &str, owner: u16) -> Vec<u32> {
    let k = setup(d);
    let states: BTreeSet<u16> = k.candidates[unit].iter().copied().collect();
    w.econ
        .regions
        .iter()
        .enumerate()
        .filter(|(_, r)| states.contains(&r.state) && r.market == owner)
        .map(|(i, _)| i as u32)
        .collect()
}

fn revolt_of(d: &GameData, unit: &str, owner_tag: &str) -> (Session, Vec<u32>, Vec<u32>) {
    revolt_at(d, unit, owner_tag, Date::new(1925, 2, 3))
}

/// [`revolt_of`] on `date`.
fn revolt_at(
    d: &GameData,
    unit: &str,
    owner_tag: &str,
    date: Date,
) -> (Session, Vec<u32>, Vec<u32>) {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.sim.run_until(date);
    let k = setup(d);
    let w = s.world();
    let owner = index(w, owner_tag);
    let regions = unit_regions(d, w, unit, owner);
    let (kept, released) = colonial::partition(
        w,
        &regions,
        &k.coastal,
        k.rules.garrison,
        d.switches.colony_port_held,
    );
    let states: Vec<String> = released.iter().map(|&r| state_key(d, w, r)).collect();
    s.submit(GameCommand::Borders {
        op: Operation::Secede {
            from: owner_tag.into(),
            states,
            tag: unit.into(),
            overlord: None,
            signatories: Vec::new(),
            terms: Terms::default(),
        },
    });
    s.sim.step();
    s.sim.world_mut().independence.history.push(Record {
        date: Date::from_days(date.to_days() + 1),
        unit: unit.into(),
        owner,
        how: How::Revolt,
    });
    (s, kept, released)
}

/// The conferences to the end (G6 criteria): a colonial war run until it ends or `years` pass,
/// a line a year: support of both sides, the unit's regions each holds (by control), the
/// irregulars armed, the men landed, the casualties of each side.
fn to_the_end(d: &GameData, unit: &str, owner: &str, years: i32) {
    let (mut s, kept, released) = revolt_of(d, unit, owner);
    let w = s.world();
    let names = |rs: &[u32]| rs.iter().map(|&r| state_key(d, w, r)).collect::<Vec<_>>();
    eprintln!(
        "{unit}: kept {:?}, proclaimed {:?}",
        names(&kept),
        names(&released)
    );
    let o = index(w, owner);
    let c = index(w, unit);
    let all: Vec<u32> = kept.iter().chain(&released).copied().collect();
    let k = setup(d);
    let mil = &d.war.as_ref().unwrap().military;
    eprintln!(
        "date | support {owner} {unit} | regions {owner}/{unit} | irregulars (armed) | landed | tied (‰ of the army ×2) | casualties {owner} {unit} | FN20 value / cost a year, % of last year's GDP"
    );
    let mut end = None;
    for week_n in 0..(52 * years) {
        week(&mut s);
        let w = s.world();
        let going = w.war.colonial.iter().any(|x| x.colony == c && !x.peace);
        if week_n % 52 == 0 || !going {
            let sup = |m: u16| w.war.fighting.support_of(m).map_or(-1, |x| x.value);
            let held = |m: u16| {
                all.iter()
                    .filter(|&&r| {
                        w.war
                            .fighting
                            .controller(r, w.econ.regions[r as usize].market)
                            == m
                    })
                    .count()
            };
            let (men, armed) = w
                .war
                .countries
                .get(c as usize)
                .map_or((0, 0), |cw| colonial::irregulars(mil, k.irregular, cw));
            let rec = w.war.colonial.iter().find(|x| x.colony == c);
            let landed = rec.map_or(0, |x| x.landed);
            let (tied, commitment) = rec.map_or((0, 0), |x| (x.tied, x.commitment));
            // FN20: what the colony is worth to the metropole and what the war costs it.
            let account = rec
                .and_then(|x| colonial::cost_account(&k, w, x))
                .map_or_else(
                    || "-".to_string(),
                    |(v, c)| {
                        let gdp = w.econ.markets[o as usize].gdp_last_year.to_f64_lossy();
                        format!(
                            "{:.3} / {:.3}",
                            v.to_f64_lossy() / gdp * 100.0,
                            c.to_f64_lossy() / gdp * 100.0
                        )
                    },
                );
            // FN20b: the value term by term, % of the metropole's GDP.
            let terms = rec
                .and_then(|x| colonial::value_terms(&k, w, x))
                .map_or_else(String::new, |t| {
                    let gdp = w.econ.markets[o as usize].gdp_last_year.to_f64_lossy();
                    let p = |v: Fixed| v.to_f64_lossy() / gdp * 100.0;
                    format!(
                        " [tribute {:.3} trade {:.3} capital {:.3} settlers {:.3}]",
                        p(t.tribute),
                        p(t.trade),
                        p(t.capital),
                        p(t.settlers)
                    )
                });
            let lost = |m: u16| {
                w.war
                    .fighting
                    .losses
                    .iter()
                    .find(|(x, _)| *x == m)
                    .map_or(0, |(_, l)| *l)
            };
            let dt = s.sim.clock().date;
            eprintln!(
                "{}-{:02} | {} {} | {}/{} | {} ({}) | {} | {} ({}) | {} {} | {}{}",
                dt.year,
                dt.month,
                sup(o),
                sup(c),
                held(o),
                held(c),
                men,
                armed,
                landed,
                tied,
                commitment,
                lost(o),
                lost(c),
                account,
                terms
            );
        }
        if !going {
            end = Some(s.sim.clock().date);
            break;
        }
    }
    let w = s.world();
    let owner_holds = all
        .iter()
        .filter(|&&r| w.econ.regions[r as usize].market == o)
        .count();
    eprintln!(
        "{unit}: ended {end:?}; {owner} owns {owner_holds} of {} regions",
        all.len()
    );
}

fn g8() -> &'static GameData {
    static D: OnceLock<GameData> = OnceLock::new();
    D.get_or_init(|| {
        load(|d| {
            let c = d.war.as_mut().unwrap().conduct.as_mut().unwrap();
            c.support.duration_by_commitment = true;
        })
    })
}

fn dosed(g8: bool) -> GameData {
    load(|d| {
        let c = d.war.as_mut().unwrap().conduct.as_mut().unwrap();
        c.support.duration_by_commitment = g8;
        c.colonial.as_mut().unwrap().cover_target = 1000;
    })
}

#[test]
#[ignore = "long: the G6 conference, the expedition dosed to the cover of O3"]
fn dosed_to_the_end() {
    for g8 in [false, true] {
        let d = dosed(g8);
        eprintln!("== dosed, G8 {g8}");
        to_the_end(&d, "DZA", "FRA", 15);
        to_the_end(&d, "MYS", "GBR", 15);
    }
}

#[test]
#[ignore = "long: the G6 conference, run in the slot"]
fn algeria_to_the_end() {
    to_the_end(data(), "DZA", "FRA", 15);
}

#[test]
#[ignore = "long: the G6 conference, run in the slot"]
fn malaya_to_the_end() {
    to_the_end(data(), "MYS", "GBR", 15);
}

/// FN20: the conferences with the metropole's account (`Switches::colonial_cost`).
fn cost() -> &'static GameData {
    static D: OnceLock<GameData> = OnceLock::new();
    D.get_or_init(|| load(|d| d.switches.colonial_cost = true))
}

#[test]
#[ignore = "long: the G6 conference with FN20 (the metropole's account), run in the slot"]
fn algeria_to_the_end_cost() {
    to_the_end(cost(), "DZA", "FRA", 15);
}

#[test]
#[ignore = "long: the G6 conference with FN20 (the metropole's account), run in the slot"]
fn malaya_to_the_end_cost() {
    to_the_end(cost(), "MYS", "GBR", 15);
}

/// FN20b: the account with the colony's whole value (`Switches::colonial_value`).
fn value() -> &'static GameData {
    static D: OnceLock<GameData> = OnceLock::new();
    D.get_or_init(|| {
        load(|d| {
            d.switches.colonial_cost = true;
            d.switches.colonial_value = true;
        })
    })
}

#[test]
#[ignore = "long: the G6 conference with FN20b (the colony's whole value), run in the slot"]
fn algeria_to_the_end_value() {
    to_the_end(value(), "DZA", "FRA", 15);
}

#[test]
#[ignore = "long: the G6 conference with FN20b (the colony's whole value), run in the slot"]
fn malaya_to_the_end_value() {
    to_the_end(value(), "MYS", "GBR", 15);
}

/// FN20b: the colony's value reads more than the tribute, and each term is its own.
#[test]
fn the_colony_is_worth_more_than_its_tribute() {
    let d = value();
    let (mut s, _, _) = revolt_of(d, "DZA", "FRA");
    week(&mut s);
    let w = s.world();
    let k = setup(d);
    let c = w.war.colonial.first().expect("the colonial war");
    let t = colonial::value_terms(&k, w, c).expect("the rule is on");
    eprintln!("{t:?}");
    assert!(t.tribute.is_positive());
    assert!(t.trade.is_positive() && t.capital.is_positive() && t.settlers.is_positive());
    let (value, _) = colonial::cost_account(&k, w, c).unwrap();
    assert_eq!(value, t.total());
    // Without the child switch the value is the tribute alone.
    let off = cost();
    let (mut s, _, _) = revolt_of(off, "DZA", "FRA");
    week(&mut s);
    let w = s.world();
    let k = setup(off);
    let c = w.war.colonial.first().unwrap();
    assert!(colonial::value_terms(&k, w, c).is_none());
}

#[test]
#[ignore = "long: the G6 conference with G8 (duration by commitment), run in the slot"]
fn algeria_to_the_end_g8() {
    to_the_end(g8(), "DZA", "FRA", 15);
}

#[test]
#[ignore = "long: the G6 conference with G8 (duration by commitment), run in the slot"]
fn malaya_to_the_end_g8() {
    to_the_end(g8(), "MYS", "GBR", 15);
}

/// FN20: with the metropole's account, Britain gives up Malaya once the war costs it more a
/// year than the colony sends it; without it, Britain still fights on that week. The colony
/// takes every region.
#[test]
fn the_metropole_gives_up_a_war_that_costs_more_than_the_colony() {
    let run = |d: &GameData| {
        let (mut s, _, _) = revolt_of(d, "MYS", "GBR");
        let c = index(s.world(), "MYS");
        let k = setup(d);
        let mut last = None;
        for _ in 0..80 {
            week(&mut s);
            let w = s.world();
            match w.war.colonial.iter().find(|x| x.colony == c && !x.peace) {
                Some(x) => last = colonial::cost_account(&k, w, x),
                None => return (Some(s.sim.clock().date), last, s),
            }
        }
        (None, last, s)
    };
    let (ended, last, s) = run(cost());
    let at = ended.expect("Britain gave up");
    // The account of the week before the end (the decision reads the week's own).
    let (value, cost) = last.expect("the account with the switch");
    eprintln!("ended {at:?}; the week before: value {value:?}, cost {cost:?}");
    let w = s.world();
    let gbr = index(w, "GBR");
    let mys = index(w, "MYS");
    assert!(!w.war.conflicts.at_war(gbr, mys));
    // Off: the same week, the war goes on.
    let (mut off, _, _) = revolt_of(data(), "MYS", "GBR");
    off.sim.run_until(at);
    let w = off.world();
    assert!(
        w.war.colonial.iter().any(|x| x.colony == mys && !x.peace),
        "without the account Britain fights on"
    );
}

/// FN8: the data with the memory of war (`Switches::war_memory`).
fn memory() -> &'static GameData {
    static D: OnceLock<GameData> = OnceLock::new();
    D.get_or_init(|| {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut d = GameData::load_with(&root, "war_memory").unwrap_or_else(|e| panic!("{e}"));
        d.enable_crisis();
        d.switches.war = true;
        d
    })
}

/// FN8: the war leaves a memory on both sides, against the other's leader, of their dead (the
/// French-held states are France's in law: no Algerian people count as under the enemy). Off,
/// nothing is remembered.
#[test]
fn the_war_leaves_a_memory_on_both_sides() {
    let (mut s, _, _) = revolt(memory());
    for _ in 0..20 {
        week(&mut s);
    }
    let w = s.world();
    let (fra, dza) = (index(w, "FRA"), index(w, "DZA"));
    let f = *w.war_memory.of(fra, dza).expect("France remembers");
    let a = *w.war_memory.of(dza, fra).expect("Algeria remembers");
    eprintln!("France: {f:?}; Algeria: {a:?}");
    assert!(f.losses > 0);
    assert!(a.losses > 0);
    assert!(w.war_memory.term(fra, dza) > 0);
    let (mut off, _, _) = revolt(data());
    for _ in 0..20 {
        week(&mut off);
    }
    assert!(off.world().war_memory.is_empty());
}

/// FN8, the measure: Algeria's war to its end and thirty years after, a line a year: each side's
/// memory (losses and occupation, per mille), the pair's hostility term and its weight, the
/// month's deaths per million, and Algeria's revisionism (support and pressure).
#[test]
#[ignore = "long: FN8's measure, run in the slot"]
fn memory_measure() {
    let d = memory();
    let (mut s, _, _) = revolt(d);
    let rev = d
        .politics
        .as_ref()
        .unwrap()
        .movements
        .iter()
        .position(|m| m.key == "revisionism")
        .unwrap();
    let weight = d.relations.as_ref().unwrap().weights.memory;
    eprintln!(
        "date | at war | FRA→DZA losses occupation | DZA→FRA losses occupation | term (×{weight}‰) | deaths per million a month FRA DZA | DZA revisionism support pressure"
    );
    for year in 0..36 {
        for _ in 0..52 {
            week(&mut s);
        }
        let w = s.world();
        let (fra, dza) = (index(w, "FRA"), index(w, "DZA"));
        let m = |a: u16, b: u16| {
            w.war_memory
                .of(a, b)
                .map_or((0, 0), |m| (m.losses / 1000, m.occupation / 1000))
        };
        let deaths = bf_sim::war::memory::deaths_per_million(w);
        let mv = w
            .politics
            .movements
            .get(dza as usize)
            .and_then(|v| v.get(rev))
            .map_or((0, 0), |m| (m.support, m.pressure));
        let dt = s.sim.clock().date;
        eprintln!(
            "{}-{:02} | {} | {:?} | {:?} | {} | {} {} | {:?}",
            dt.year,
            dt.month,
            w.war.conflicts.at_war(fra, dza),
            m(fra, dza),
            m(dza, fra),
            w.war_memory.term(fra, dza),
            deaths[fra as usize],
            deaths[dza as usize],
            mv
        );
        let _ = year;
    }
}

/// At the revolt the garrison holds the ports first; the interior (the Sahara) proclaims.
#[test]
fn the_garrison_keeps_the_ports() {
    let d = data();
    let (s, kept, released) = revolt(d);
    let w = s.world();
    let k = setup(d);
    let names = |rs: &[u32]| rs.iter().map(|&r| state_key(d, w, r)).collect::<Vec<_>>();
    eprintln!("kept {:?}, proclaimed {:?}", names(&kept), names(&released));
    assert!(!released.is_empty(), "the movement takes a state at least");
    for &r in &kept {
        assert!(
            k.coastal.contains(&w.econ.regions[r as usize].state),
            "{} kept before a port",
            state_key(d, w, r)
        );
    }
    assert!(names(&released).contains(&"DZA-SUD".to_owned()));
}

/// The revolt opens a war: France demands the union, Algeria fights with irregulars, half
/// armed; France starts at the colonial support, Algeria at the proclaimed's.
#[test]
fn a_revolt_opens_a_colonial_war() {
    let d = data();
    let (mut s, kept, _) = revolt(d);
    s.sim.run_until(Date::new(1925, 2, 17));
    let w = s.world();
    let (fra, dza) = (index(w, "FRA"), index(w, "DZA"));
    let war = w
        .war
        .conflicts
        .wars
        .iter()
        .find(|x| x.side_a == [fra] && x.side_b == [dza])
        .expect("a colonial war");
    let c = w.war.colonial.iter().find(|c| c.war == war.id).unwrap();
    assert_eq!(c.kept, kept);
    let k = setup(d);
    let mil = &d.war.as_ref().unwrap().military;
    let (men, armed) = colonial::irregulars(mil, k.irregular, &w.war.countries[dza as usize]);
    let want = colonial::combatants(&k.rules, mil, w, dza, 800);
    eprintln!(
        "irregulars {men} ({armed} armed) of {want}; landed {}",
        c.landed
    );
    assert!(men > 0 && armed < men, "irregulars, not all armed");
    let fs = w.war.fighting.support_of(fra).unwrap().value;
    let ds = w.war.fighting.support_of(dza).unwrap().value;
    eprintln!("support FRA {fs}, DZA {ds}");
    assert!(fs < ds, "the metropole starts below the proclaimed");
}

/// With the levels of mobilization the metropole calls up no more than a colonial war asks for,
/// and the men still sail; without them it calls up its whole reserve.
#[test]
fn a_colonial_war_does_not_call_up_the_whole_reserve() {
    let run = |on: bool| {
        let d = load(|d| {
            d.switches.mobilization_levels = on;
        });
        let mil = d.war.as_ref().unwrap().military.clone();
        let rule = d.rules().war.unwrap().1.mobilization.clone();
        assert_eq!(rule.is_some(), on);
        let (mut s, _, _) = revolt(&d);
        let (fra, dza) = (index(s.world(), "FRA"), index(s.world(), "DZA"));
        s.sim.world_mut().war.countries[fra as usize].reserve = 4_000_000;
        s.sim.run_until(Date::new(1925, 2, 17));
        let mut top = 0;
        for _ in 0..20 {
            week(&mut s);
            let w = s.world();
            assert!(!w.war.colonial.is_empty(), "the war goes on");
            if let Some(r) = &rule {
                let level = w.mobilization.of(fra).expect("France at war");
                assert!(level <= r.colonial_max, "{:?}: {level}", s.clock().date);
                assert_eq!(w.mobilization.of(dza), Some(r.top()), "the new country");
                top = top.max(level);
            }
        }
        let w = s.world();
        let called = bf_sim::war::levels::called_men(&mil, &w.war.countries[fra as usize]);
        let landed = w.war.colonial[0].landed;
        println!("levels {on}: top {top}, {called} called up, {landed} landed");
        (called, landed)
    };
    let (all, landed_all) = run(false);
    let (some, landed) = run(true);
    assert!(all > 1_000_000, "{all} called up without the levels");
    assert!(some < all / 2, "{some} of {all} called up");
    assert!(
        landed * 10 >= landed_all * 9,
        "{landed} of {landed_all} landed"
    );
}

/// France lands men by the ports it holds, a thousand a port a week, up to the cap; on the
/// colonial segments it fights with no more than the garrison and the men landed.
#[test]
fn the_expedition_lands_by_the_ports() {
    let d = data();
    let (mut s, kept, _) = revolt(d);
    s.sim.run_until(Date::new(1925, 2, 10));
    let landed0 = s.world().war.colonial[0].landed;
    s.sim.run_until(Date::new(1925, 4, 14));
    let w = s.world();
    let k = setup(d);
    let c = &w.war.colonial[0];
    let ports = kept
        .iter()
        .filter(|&&r| {
            let reg = &w.econ.regions[r as usize];
            reg.market == c.owner && k.coastal.contains(&reg.state)
        })
        .count() as u64;
    eprintln!(
        "landed {landed0} → {} with {ports} ports; theatre {:?}",
        c.landed,
        colonial::theatre_men(w, c)
    );
    let mil = &d.war.as_ref().unwrap().military;
    let land: i64 = w.war.countries[c.owner as usize]
        .formations
        .iter()
        .filter(|f| mil.types[f.unit as usize].domain == bf_sim::war::Domain::Land)
        .map(|f| bf_sim::war::men(mil, f))
        .sum();
    eprintln!(
        "France's land men {land}; the cap {}",
        land * i64::from(k.rules.expedition_cap) / 1000
    );
    assert!(!c.by_land, "Algeria is overseas");
    assert!(c.landed > landed0, "men land");
    assert!(c.landed - landed0 <= 9 * ports * u64::from(k.rules.men_per_port_week));
    // France's losses on the colonial segments come out of the theatre's men only.
    let theatre = colonial::theatre_men(w, c).unwrap();
    let lost: u64 = w
        .war
        .fighting
        .last_week
        .iter()
        .map(|g| {
            if (g.a, g.b) == (c.owner, c.colony) {
                g.outcome.losses[0]
            } else if (g.b, g.a) == (c.owner, c.colony) {
                g.outcome.losses[1]
            } else {
                0
            }
        })
        .sum();
    assert!(lost <= theatre, "{lost} lost of a theatre of {theatre}");
}

/// People and money of the world, and every region with a living owner.
fn sums(w: &GameWorld) -> (i64, i128) {
    for r in &w.econ.regions {
        assert!(
            (r.market as usize) < w.countries.len(),
            "an orphan region (market {})",
            r.market
        );
    }
    let people = w.econ.regions.iter().map(|r| r.population()).sum();
    let money = w
        .econ
        .markets
        .iter()
        .map(|m| i128::from(m.treasury.raw()))
        .sum();
    (people, money)
}

/// The metropole gives up (its support below the peace mark): the states it still holds in
/// Algeria go to the new country, which it recognises. No region is left without its owner, and
/// the transfer moves no one and no money.
#[test]
fn the_metropole_gives_up_and_the_colony_takes_the_rest() {
    static D: OnceLock<GameData> = OnceLock::new();
    let d = D.get_or_init(|| {
        load(|d| {
            let c = d.war.as_mut().unwrap().conduct.as_mut().unwrap();
            c.support.colonial = 250;
        })
    });
    let (mut s, kept, _) = revolt(d);
    let fra = index(s.world(), "FRA");
    let dza = index(s.world(), "DZA");
    s.sim.run_until(Date::new(1925, 2, 10));
    let mut ended = None;
    for _ in 0..30 {
        week(&mut s);
        if s.world().war.colonial.is_empty() {
            ended = Some(s.sim.clock().date);
            break;
        }
    }
    let at = ended.expect("France gave up");
    let before = sums(s.world());
    s.sim.step();
    let w = s.world();
    let after = sums(w);
    for &r in &kept {
        assert_eq!(w.econ.regions[r as usize].market, dza, "a kept state goes");
    }
    assert!(
        w.treaties.recognition.recognises(fra, dza),
        "France recognises it"
    );
    assert!(!w.war.conflicts.at_war(fra, dza));
    eprintln!("ended {at:?}; people {before:?} → {after:?}");
    assert_eq!(before, after, "the transfer moves no one and no money");
}

/// Algeria loses (its support below the peace mark): it asks for the union, France signs, and
/// the unit is a French colony again, its movement starting at half the mark of the revolt (GC5).
#[test]
fn the_colony_loses_and_is_a_colony_again() {
    static D: OnceLock<GameData> = OnceLock::new();
    let d = D.get_or_init(|| {
        load(|d| {
            let c = d.war.as_mut().unwrap().conduct.as_mut().unwrap();
            c.colonial.as_mut().unwrap().proclaimed = 200;
            c.support.ask_weeks = 1;
            // The peace goes through the treaties' table.
            d.switches.negotiation = true;
        })
    });
    let (mut s, _, _) = revolt(d);
    let fra = index(s.world(), "FRA");
    let regions = algeria(d, s.world());
    // The week the war ends, then day by day to the union: the day it goes through moves no
    // one and no money.
    let mut moved = None;
    for _ in 0..40 {
        week(&mut s);
        if s.world().war.colonial.iter().any(|c| c.peace) {
            for _ in 0..7 {
                let before = sums(s.world());
                s.sim.step();
                let w = s.world();
                if regions
                    .iter()
                    .all(|&r| w.econ.regions[r as usize].market == fra)
                {
                    moved = Some((before, sums(w)));
                    break;
                }
            }
            break;
        }
    }
    let (before, after) = moved.expect("the union went through");
    eprintln!("union: {before:?} → {after:?}");
    assert_eq!(before, after, "people and money close");
    week(&mut s);
    let done = s.world().war.colonial.is_empty();
    assert!(done, "the union went through");
    let w = s.world();
    for &r in &regions {
        assert!(w.econ.regions[r as usize].colony, "a colony again");
    }
    let u = w
        .independence
        .units
        .iter()
        .find(|u| u.key == "DZA")
        .expect("the unit again");
    let k = setup(d);
    assert_eq!(
        u.movement.support,
        (u32::from(k.revolt) * k.rules.movement_after_reconquest / 1000) as u16
    );
    sums(w);
}

/// The combatants in absolute numbers against the sources: Algeria's ALN (15,000 to 40,000) and
/// Malaya's MNLA (5,000 to 10,000). Measured on the 1925 people; the doc scales them.
#[test]
fn combatants_against_the_sources() {
    let d = data();
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.sim.run_until(Date::new(1925, 2, 3));
    let w = s.world();
    let k = setup(d);
    let mil = &d.war.as_ref().unwrap().military;
    for (tag, owner) in [("DZA", "FRA"), ("MYS", "GBR")] {
        let o = index(w, owner);
        let n = colonial::combatants_in(&k.rules, mil, w, &k.candidates[tag], o, 800);
        eprintln!("{tag}: {n} combatants at support 800 (1925 people)");
        assert!(n > 0);
    }
}

/// The front lost, the guerrilla goes on (G6): France takes the Sahara, Algeria holds no land,
/// and the war goes on in the states France holds, costing it men every week and keeping its
/// garrison tied there.
#[test]
fn the_guerrilla_goes_on_after_the_front() {
    let d = data();
    let (mut s, _, _) = revolt(d);
    for _ in 0..30 {
        week(&mut s);
    }
    let lost = |w: &GameWorld, m: u16| {
        w.war
            .fighting
            .losses
            .iter()
            .find(|(x, _)| *x == m)
            .map_or(0, |(_, l)| *l)
    };
    let w = s.world();
    let (fra, dza) = (index(w, "FRA"), index(w, "DZA"));
    let before = lost(w, fra);
    let c = w
        .war
        .colonial
        .iter()
        .find(|c| c.colony == dza)
        .expect("still at war");
    assert!(
        c.regions.iter().all(|&r| w
            .war
            .fighting
            .controller(r, w.econ.regions[r as usize].market)
            == fra),
        "France holds the whole unit"
    );
    assert!(c.armed > 0 && c.tied > 0);
    for _ in 0..4 {
        week(&mut s);
    }
    let w = s.world();
    assert!(w.war.conflicts.at_war(fra, dza), "the war goes on");
    assert!(lost(w, fra) > before, "the guerrilla costs France men");
}

/// `exact_front_fire`: the men of an ambush under half a thousandth of France's army leave its
/// formations. Off, the week takes what it always took: the share rounded to a thousandth, nobody.
#[test]
fn a_small_ambush_leaves_the_formations() {
    use bf_sim::war::catalogue::Domain;
    use bf_sim::war::fight::take_losses;
    use bf_sim::war::state::{CountryWar, men};
    let d = data();
    let mil = &d.war.as_ref().unwrap().military;
    let (mut s, _, _) = revolt(d);
    for _ in 0..10 {
        week(&mut s);
    }
    let base = s.world();
    let fra = index(base, "FRA");
    let army = |w: &GameWorld| w.war.countries[usize::from(fra)].clone();
    let land = |c: &CountryWar| -> (i64, i64) {
        c.formations
            .iter()
            .filter(|f| mil.types[f.unit as usize].domain == Domain::Land)
            .fold((0, 0), |(m, e), f| (m + men(mil, f), e + f.elements.raw()))
    };
    let lost = |w: &GameWorld| {
        let of = w.war.fighting.losses.iter().find(|(c, _)| *c == fra);
        of.map_or(0, |(_, l)| *l as i64)
    };
    let ambush = |exact: bool| {
        let mut k = (*setup(d)).clone();
        k.rules.ambush = 1;
        k.exact_losses = exact;
        let mut w = base.clone();
        colonial::week(&k, mil, &mut w, "1925-04-20");
        w
    };
    let (off, on) = (ambush(false), ambush(true));
    let fallen = lost(&off) - lost(base);
    let (all, elements) = land(&army(base));
    assert!(fallen > 0 && fallen * 2_000 < all, "{fallen} of {all}");
    assert_eq!(lost(&on), lost(&off), "both count the same men");

    let mut today = army(base);
    take_losses(mil, &mut today, Fixed::from_ratio(fallen, all));
    assert_eq!(army(&off), today, "off, today's number");
    assert_eq!(land(&today).1, elements, "which is nobody");

    let taken = elements - land(&army(&on)).1;
    assert!((taken - elements * fallen / all).abs() <= 1, "{taken}");
    assert!(taken > 0);
}

/// A colony with no one left under arms has lost (G6): the union goes through.
#[test]
fn a_colony_without_arms_surrenders() {
    static D: OnceLock<GameData> = OnceLock::new();
    let d = D.get_or_init(|| {
        load(|d| {
            let c = d.war.as_mut().unwrap().conduct.as_mut().unwrap();
            let k = c.colonial.as_mut().unwrap();
            k.recruit_week = 0;
            k.exchange_base = 400_000;
            c.support.ask_weeks = 1;
        })
    });
    let (mut s, _, _) = revolt(d);
    let fra = index(s.world(), "FRA");
    let regions = algeria(d, s.world());
    for _ in 0..30 {
        week(&mut s);
    }
    let w = s.world();
    assert!(
        regions
            .iter()
            .all(|&r| w.econ.regions[r as usize].market == fra),
        "the union went through"
    );
}

/// The player's order: France orders 20,000 men to Algeria and the landed men go there, a
/// week's capacity at a time, past the AI's rule or short of it; `None` returns to the rule.
#[test]
fn the_player_orders_the_expedition() {
    let d = data();
    let (mut s, _, _) = revolt(d);
    for _ in 0..20 {
        week(&mut s);
    }
    let w = s.world();
    let c = w.war.colonial.iter().find(|c| !c.peace).unwrap().clone();
    let rule = c.goal;
    s.submit(GameCommand::SetExpedition {
        tag: "FRA".into(),
        war: c.war,
        men: Some(20_000),
    });
    for _ in 0..60 {
        week(&mut s);
    }
    let k = s
        .world()
        .war
        .colonial
        .iter()
        .find(|k| k.war == c.war)
        .unwrap();
    eprintln!(
        "rule {rule}, ordered 20,000: landed {} (goal {})",
        k.landed, k.goal
    );
    assert_eq!(k.wanted, Some(20_000));
    assert_eq!(k.goal, 20_000);
    assert_eq!(k.landed, 20_000, "the landed men reach the order");
    s.submit(GameCommand::SetExpedition {
        tag: "FRA".into(),
        war: c.war,
        men: None,
    });
    week(&mut s);
    let k = s
        .world()
        .war
        .colonial
        .iter()
        .find(|k| k.war == c.war)
        .unwrap();
    assert_eq!(k.wanted, None);
    assert!(k.goal > 20_000, "the rule again: {}", k.goal);
}

/// G9: Algeria to the end with the people under the enemy counted all at once, the rule before
/// the owner's (b) (measured 2026-11-19: the same 5.9 years either way).
#[test]
#[ignore = "long: the G9 conference, run in the slot"]
fn algeria_to_the_end_g9() {
    let d = load(|d| {
        let c = d.war.as_mut().unwrap().conduct.as_mut().unwrap();
        c.support.occupation_by_advance = false;
    });
    to_the_end(&d, "DZA", "FRA", 15);
}

fn gc8(on: bool) -> GameData {
    load(|d| {
        d.switches.guerrilla_garrison = on;
    })
}

/// GC8: where the metropole's men fall short of the cover the irregulars recruit faster. At the
/// revolt of Algeria the Sahara is the new country's and the garrison is the calm one, so the
/// guerrilla grows faster with the switch; off, nothing changes.
#[test]
fn the_guerrilla_grows_where_the_garrison_is_short() {
    let armed_after = |on: bool| {
        let d = gc8(on);
        let (mut s, _, _) = revolt_of(&d, "DZA", "FRA");
        week(&mut s);
        let w = s.world();
        let c = w
            .war
            .colonial
            .iter()
            .find(|x| !x.peace)
            .expect("the colonial war opened")
            .clone();
        let short = colonial::shortfall(&setup(&d).rules, w, &c);
        assert!(short > 0, "Algeria starts short of the cover: {short}");
        for _ in 0..8 {
            week(&mut s);
        }
        let w = s.world();
        let mil = &d.war.as_ref().unwrap().military;
        let dza = index(w, "DZA");
        colonial::irregulars(mil, setup(&d).irregular, &w.war.countries[dza as usize]).0
    };
    let (off, on) = (armed_after(false), armed_after(true));
    assert!(on > off, "irregulars after 8 weeks: {off} off, {on} on");
}

/// Off, the switch changes nothing: the rule is zero.
#[test]
fn off_the_shortfall_does_not_count() {
    assert_eq!(setup(&gc8(false)).rules.shortfall_recruit, 0);
    assert!(setup(&gc8(true)).rules.shortfall_recruit > 0);
}

/// The GC8 conference (the owner's, 2026-11-19): Malaya, Algeria, Kenya and northern Indochina
/// to the end, off and on. Checked, not set: on 19/11 the GC8 alone changed no outcome (in Malaya
/// the garrison does not fall short; the metropole leaves because the support at home falls).
#[test]
#[ignore = "long: the GC8 conference, run in the slot"]
fn gc8_to_the_end() {
    for on in [false, true] {
        let d = gc8(on);
        eprintln!("== GC8 {on}");
        to_the_end(&d, "MYS", "GBR", 15);
        to_the_end(&d, "DZA", "FRA", 15);
        to_the_end(&d, "KEN", "GBR", 15);
        to_the_end(&d, "VNM", "FRA", 15);
    }
}

fn gc7(on: bool) -> GameData {
    load(|d| {
        d.switches.resettlement = on;
    })
}

/// GC7: Britain resettles the rural people of the Federated Malay States, which its garrison
/// kept at the revolt. In half a year a quarter of them are moved, at a cost in money (from the
/// treasury to the savers: the world's money is the same) and in lives, and the guerrilla has
/// fewer recruits than without the order. Off, the order is kept and does nothing.
#[test]
fn resettlement_moves_people_and_costs() {
    let run = |on: bool, order: bool| {
        let d = gc7(on);
        let (mut s, kept, _) = revolt_of(&d, "MYS", "GBR");
        week(&mut s);
        let fms = *kept.first().expect("the kept state");
        if order {
            s.submit(GameCommand::Resettle {
                tag: "GBR".into(),
                region: fms,
            });
        }
        let gbr = index(s.world(), "GBR") as usize;
        let money0 = sums(s.world()).1;
        let treasury0 = s.world().econ.markets[gbr].treasury;
        for _ in 0..26 {
            week(&mut s);
        }
        let w = s.world();
        let mil = &d.war.as_ref().unwrap().military;
        let mys = index(w, "MYS");
        let (men, _) =
            colonial::irregulars(mil, setup(&d).irregular, &w.war.countries[mys as usize]);
        (
            w.war.resettled.first().cloned(),
            men,
            treasury0 - w.econ.markets[gbr].treasury,
            money0,
            sums(w).1,
        )
    };
    let (none, men_without, ..) = run(true, false);
    assert!(none.is_none());
    let (x, men_with, ..) = run(true, true);
    let x = x.expect("the order is kept");
    assert!(x.target > 0, "{x:?}");
    assert!(x.moved * 4 >= x.target && x.moved < x.target, "{x:?}");
    assert!(x.dead > 0 && x.spent.is_positive(), "{x:?}");
    println!(
        "half a year: {} of {} moved, {} dead, {:.0} spent; irregulars {men_with} with, {men_without} without",
        x.moved,
        x.target,
        x.dead,
        x.spent.to_f64_lossy()
    );
    assert!(
        men_with < men_without,
        "{men_with} with, {men_without} without"
    );
    let (off, ..) = run(false, true);
    let off = off.expect("kept off too");
    assert_eq!((off.moved, off.dead), (0, 0), "off it does nothing");
}

/// GC6 (`loyal_local_forces`, with `community_support`): in Malaya's colonial war, the loyal
/// communities' local forces count in the garrison at half a soldier, and the share of the people
/// short of the cover falls; off, there are none.
#[test]
fn the_loyal_local_forces_count_in_the_garrison() {
    let measure = |on: bool| -> (u64, u32) {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let rules = if on {
            "independence,community_support,loyal_local_forces"
        } else {
            "independence,community_support"
        };
        let mut d = GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
        d.enable_crisis();
        d.switches.war = true;
        // A year on, so that the communities' support is measured before the revolt.
        let (mut s, _, _) = revolt_at(&d, "MYS", "GBR", Date::new(1926, 1, 20));
        s.sim.run_until(Date::new(1926, 4, 1));
        let w = s.world();
        let k = setup(&d);
        let Some(c) = w.war.colonial.iter().find(|c| c.unit == "MYS") else {
            return (0, 0);
        };
        (
            colonial::local_forces(&k.rules, w, c),
            colonial::shortfall(&k.rules, w, c),
        )
    };
    let (off, on) = (measure(false), measure(true));
    println!("Malaya, local forces and the share short of cover: off {off:?}, on {on:?}");
    assert_eq!(off.0, 0);
    assert!(on.0 > 0, "{on:?}");
    assert!(on.1 <= off.1, "{on:?} against {off:?}");
}

/// `colony_fights_on`: with `ai_peace` the colony surrenders in weeks to the size of the
/// metropole's army; with the switch it is still at war half a year later.
#[test]
fn the_colony_does_not_surrender_to_the_size_of_an_army() {
    let at_war = |on: bool| {
        let d = load(|d| {
            d.switches.ai_peace = true;
            d.switches.colony_fights_on = on;
        });
        let (mut s, _, _) = revolt(&d);
        week(&mut s);
        assert!(s.world().war.colonial.iter().any(|c| !c.peace), "it opened");
        for _ in 0..26 {
            week(&mut s);
        }
        s.world().war.colonial.iter().any(|c| !c.peace)
    };
    assert!(!at_war(false), "off, the colony surrendered");
    assert!(at_war(true), "on, it fights on");
}

/// `colonial_war_any_day`: of the seven days of a week, one opens no war without the switch.
#[test]
fn a_revolt_opens_its_war_whatever_the_day() {
    let opened = |on: bool| -> Vec<i64> {
        let d = load(|d| d.switches.colonial_war_any_day = on);
        (0..7)
            .filter(|day| {
                let date = Date::from_days(Date::new(1925, 2, 3).to_days() + day);
                let (mut s, _, _) = revolt_at(&d, "DZA", "FRA", date);
                // As in the game: the independence records the revolt on the day that ran, after
                // the forces.
                let ran = Date::from_days(s.sim.clock().date.to_days() - 1);
                let history = &mut s.sim.world_mut().independence.history;
                history.last_mut().unwrap().date = ran;
                week(&mut s);
                week(&mut s);
                !s.world().war.colonial.is_empty()
            })
            .collect()
    };
    let (off, on) = (opened(false), opened(true));
    println!("days that open a war: off {off:?}, on {on:?}");
    assert_eq!((off.len(), on.len()), (6, 7));
}

/// `colony_port_held`: Belgium has no colonial troops in the data of 1925, so the whole Congo goes
/// with its port and nobody ever lands; with the switch the port stays and the men land.
#[test]
fn the_metropole_without_a_garrison_keeps_the_port_and_lands() {
    let landed = |on: bool| {
        let d = load(|d| d.switches.colony_port_held = on);
        let (mut s, kept, released) = revolt_at(&d, "COD", "BEL", Date::new(1925, 2, 3));
        let kept: Vec<String> = kept.iter().map(|&r| state_key(&d, s.world(), r)).collect();
        for _ in 0..4 {
            week(&mut s);
        }
        let landed = s.world().war.colonial.iter().map(|c| c.landed).max();
        (kept, released.len(), landed)
    };
    assert_eq!(landed(false), (vec![], 4, Some(0)), "off");
    let (kept, released, men) = landed(true);
    assert_eq!(
        (kept, released),
        (vec!["COD-CONGO-KASAI".to_owned()], 3),
        "on"
    );
    assert!(men.unwrap() > 0, "on, the men land");
}
