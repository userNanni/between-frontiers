//! FN2 (`war::civil`, `docs/war.pt-BR.md`, "Guerra civil"): the civil war with territory on the
//! real scenario. The movement for a change of regime is put past its mark in Spain by hand (its
//! own path takes years of unemployment and lost legitimacy): the rebels proclaim themselves in
//! the states with the fewest soldiers per person, the war opens the next week as a colonial war
//! inside the country, and it ends one of two ways.

use std::path::PathBuf;
use std::sync::OnceLock;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use bf_sim::war::{civil, colonial};
use laplace_schelling::Date;

fn load(tweak: impl FnOnce(&mut GameData)) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = GameData::load(&root).unwrap_or_else(|e| panic!("{e}"));
    d.enable_crisis();
    d.switches.war = true;
    d.switches.civil_war = true;
    {
        let c = d.war.as_mut().unwrap().conduct.as_mut().unwrap();
        // Legitimacy is measured again every month: the test puts the movement past its mark
        // and leaves legitimacy out.
        c.colonial
            .as_mut()
            .unwrap()
            .civil
            .as_mut()
            .unwrap()
            .legitimacy_max = 1000;
    }
    tweak(&mut d);
    d
}

fn index(w: &GameWorld, tag: &str) -> Option<u16> {
    w.countries
        .iter()
        .position(|(_, c)| c.tag == tag)
        .map(|i| i as u16)
}

fn setup(d: &GameData) -> std::sync::Arc<colonial::ColonialSetup> {
    d.rules()
        .fight
        .as_ref()
        .and_then(|f| f.colonial.clone())
        .expect("the colonial rules in war.ron")
}

fn week(s: &mut Session) {
    for _ in 0..7 {
        s.sim.step();
    }
}

fn holds(w: &GameWorld, m: u16) -> usize {
    w.econ.regions.iter().filter(|r| r.market == m).count()
}

/// A month in, then Spain's movement for a change of regime at `support`; run until the war
/// opens. Returns the session, Spain's index, the rebels' and the states they proclaimed.
fn rising(d: &GameData, support: u16) -> (Session, u16, u16, usize) {
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.sim.run_until(Date::new(1925, 2, 3));
    let k = setup(d);
    let c = k.civil.clone().expect("the civil war's setup");
    let esp = index(s.world(), "ESP").unwrap();
    s.sim.world_mut().politics.movements[usize::from(esp)][c.movement].support = support;
    let mut rebels = None;
    for _ in 0..21 {
        s.sim.step();
        let w = s.world();
        if let Some(n) = index(w, "NSP").filter(|&n| holds(w, n) > 0) {
            rebels = Some(n);
            break;
        }
    }
    let nsp = rebels.expect("the rebels proclaimed themselves");
    let proclaimed = holds(s.world(), nsp);
    week(&mut s);
    (s, esp, nsp, proclaimed)
}

#[test]
fn the_rebels_proclaim_and_the_war_opens() {
    static D: OnceLock<GameData> = OnceLock::new();
    let d = D.get_or_init(|| load(|_| {}));
    let (s, esp, nsp, proclaimed) = rising(d, 600);
    let w = s.world();
    let k = setup(d);
    let c = k.civil.as_ref().unwrap();
    // The capital stays with the government.
    let madrid = c.capitals["ESP"];
    assert!(
        w.econ
            .regions
            .iter()
            .any(|r| r.state == madrid && r.market == esp),
        "Madrid stays"
    );
    // The rebels' people about the movement's share of the country's.
    let people = |m: u16| -> i64 {
        w.econ
            .regions
            .iter()
            .filter(|r| r.market == m && !r.colony)
            .map(|r| r.population())
            .sum()
    };
    let share = people(nsp) * 1000 / (people(nsp) + people(esp));
    eprintln!(
        "NSP: {proclaimed} regions, {share}‰ of the people; ESP {} regions",
        holds(w, esp)
    );
    assert!(share >= 600, "at least the movement's share");
    assert!(w.war.conflicts.at_war(esp, nsp), "the war opened");
    let rec = w
        .war
        .colonial
        .iter()
        .find(|x| x.colony == nsp)
        .expect("fought as a colonial war");
    assert!(rec.by_land);
    assert_eq!(rec.mobilization, 600);
    assert!(k.civil_of(rec).is_some());
    let mil = &d.war.as_ref().unwrap().military;
    let (men, armed) = colonial::irregulars(mil, k.irregular, &w.war.countries[nsp as usize]);
    let army = |m: u16| -> usize { w.war.countries[m as usize].formations.len() };
    eprintln!(
        "NSP irregulars {men} ({armed} armed); formations ESP {} NSP {}",
        army(esp),
        army(nsp)
    );
    assert!(men > 0, "irregulars at birth");
    assert!(army(nsp) > 1, "part of the army went over");
}

/// Below the mark nothing happens, and with the switch off neither.
#[test]
fn below_the_mark_or_off_no_rising() {
    for on in [true, false] {
        let d = load(|d| d.switches.civil_war = on);
        let mut s = Session::new(
            d.new_world(),
            1925,
            Date::new(1925, 1, 1),
            2,
            Some(d.rules()),
        );
        s.sim.run_until(Date::new(1925, 2, 3));
        let esp = index(s.world(), "ESP").unwrap();
        let k = setup(&d);
        let support = if on { 399 } else { 900 };
        let m = politics_movement(&d);
        s.sim.world_mut().politics.movements[usize::from(esp)][m].support = support;
        for _ in 0..3 {
            week(&mut s);
        }
        let w = s.world();
        assert!(
            index(w, "NSP").is_none_or(|n| holds(w, n) == 0),
            "no rising (on {on})"
        );
        assert_eq!(k.civil.is_some(), on);
    }
}

fn politics_movement(d: &GameData) -> usize {
    d.politics
        .as_ref()
        .unwrap()
        .movements
        .iter()
        .position(|m| m.key == "regime_change")
        .unwrap()
}

/// The government gives up: the rebels' regime is Spain's, and their states go back to it.
#[test]
fn the_government_gives_up_and_the_regime_changes() {
    static D: OnceLock<GameData> = OnceLock::new();
    let d = D.get_or_init(|| {
        load(|d| {
            let c = d.war.as_mut().unwrap().conduct.as_mut().unwrap();
            c.support.colonial = 250;
        })
    });
    let (mut s, esp, nsp, _) = rising(d, 600);
    let k = setup(d);
    let c = k.civil.clone().unwrap();
    let mut ended = None;
    for _ in 0..60 {
        week(&mut s);
        if s.world().war.colonial.is_empty() {
            ended = Some(s.sim.clock().date);
            break;
        }
    }
    let at = ended.expect("Spain's government gave up");
    s.sim.step();
    let w = s.world();
    eprintln!("ended {at:?}");
    assert_eq!(holds(w, nsp), 0, "the rebels' states back in Spain");
    assert_eq!(
        w.politics.laws[usize::from(esp)][c.group],
        Some(c.regime),
        "the movement's regime"
    );
    assert!(!w.war.conflicts.at_war(esp, nsp));
}

/// The rebels lose (their support below the peace mark): they ask for the union, Spain signs,
/// and the movement starts again from `after_defeat` of its support.
#[test]
fn the_rebels_lose_and_the_movement_starts_again() {
    static D: OnceLock<GameData> = OnceLock::new();
    let d = D.get_or_init(|| {
        load(|d| {
            let c = d.war.as_mut().unwrap().conduct.as_mut().unwrap();
            c.colonial.as_mut().unwrap().proclaimed = 200;
            c.support.ask_weeks = 1;
            d.switches.negotiation = true;
        })
    });
    let (mut s, esp, nsp, _) = rising(d, 600);
    let k = setup(d);
    let c = k.civil.clone().unwrap();
    let mut over = false;
    for _ in 0..60 {
        week(&mut s);
        if s.world().war.colonial.is_empty() {
            over = true;
            break;
        }
    }
    assert!(over, "the war ended");
    let w = s.world();
    assert_eq!(holds(w, nsp), 0, "the union went through");
    let support = w.politics.movements[usize::from(esp)][c.movement].support;
    eprintln!("movement after the defeat {support}‰");
    assert!(support <= (600 * c.rules.after_defeat / 1000) as u16);
    assert_ne!(w.politics.laws[usize::from(esp)][c.group], Some(c.regime));
}

/// The states proclaimed: the fewest soldiers per person first, never the capital, until the
/// share.
#[test]
fn the_proclaimed_states_follow_the_soldiers() {
    let d = load(|_| {});
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.sim.run_until(Date::new(1925, 2, 3));
    let w = s.world();
    let esp = index(w, "ESP").unwrap();
    let k = setup(&d);
    let cap = k.civil.as_ref().unwrap().capitals["ESP"];
    let small = civil::proclaimed(w, esp, Some(cap), 1);
    let all = civil::proclaimed(w, esp, Some(cap), 1000);
    assert_eq!(small.len(), 1, "one state at least");
    assert!(!all.contains(&cap), "never the capital");
    assert!(all.contains(&small[0]));
}

/// The conference over the natural run (`--ignored`): 25 years with the switch on, a line a
/// year for China and Spain (the movement's support, legitimacy, the regime), and every week a
/// civil war opens or ends.
#[test]
#[ignore]
fn conference() {
    let d = GameData::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap();
    let mut d = d;
    d.enable_crisis();
    d.switches.war = true;
    d.switches.civil_war = true;
    let m = politics_movement(&d);
    let k = setup(&d);
    let c = k.civil.clone().unwrap();
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    let mut going: Vec<(u16, u16)> = Vec::new();
    for w_n in 0..(52 * 25) {
        week(&mut s);
        let w = s.world();
        let dt = s.sim.clock().date;
        let now: Vec<(u16, u16)> = w
            .war
            .colonial
            .iter()
            .filter(|x| k.civil_of(x).is_some())
            .map(|x| (x.owner, x.colony))
            .collect();
        for x in &now {
            if !going.contains(x) {
                let r = w
                    .war
                    .colonial
                    .iter()
                    .find(|y| (y.owner, y.colony) == *x)
                    .unwrap();
                eprintln!(
                    "{dt:?}: civil war opens, {} regions, rebels hold {}, movement {}‰",
                    r.regions.len(),
                    holds(w, x.1),
                    r.mobilization
                );
            }
        }
        for x in &going {
            if !now.contains(x) {
                eprintln!(
                    "{dt:?}: civil war ends; rebels hold {}; regime {:?}",
                    holds(w, x.1),
                    w.politics.laws[usize::from(x.0)][c.group]
                );
            }
        }
        going = now;
        if w_n % 52 == 0 {
            for t in ["CHN", "ESP"] {
                let i = usize::from(index(w, t).unwrap());
                eprintln!(
                    "{} {t}: regime_change {}‰, legitimacy {}‰, regime {:?}",
                    dt.year,
                    w.politics.movements[i][m].support,
                    w.politics.legitimacy[i],
                    w.politics.laws[i][c.group]
                );
            }
        }
    }
}
