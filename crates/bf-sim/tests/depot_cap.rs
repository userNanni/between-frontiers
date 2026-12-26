//! D2, the depot's ceiling (switch `depot_cap`, off; docs/war.pt-BR.md, "O teto do depósito
//! (D2)"): the purchases above the needs stop, good by good, at `stock_mille` of the standing
//! formations' equipment; the ammunition at weeks of combat of those formations and of the men a
//! mobilization would call. A depot already over it is not emptied: it wears out week by week.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::Session;
use laplace_schelling::{Date, Fixed};

/// The depot's small arms and the standing formations' at full equipment, France: on the start
/// (after `stock` times the equipment is put in the depot) and on each of `dates`.
fn run(on: bool, stock: i64, dates: &[Date]) -> Vec<(Fixed, Fixed)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let rules = if on {
        "war,forces,depot_cap"
    } else {
        "war,forces"
    };
    let d = GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    let mil = d.war.as_ref().unwrap().military.clone();
    let arms = d.catalogue.good("small_arms").expect("small_arms");
    let mut w = d.new_world();
    let fra = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "FRA")
        .unwrap();
    let read = |c: &bf_sim::war::CountryWar| {
        let depot = c
            .depot
            .iter()
            .find(|(g, _)| *g == arms)
            .map_or(Fixed::ZERO, |e| e.1);
        let kit: Fixed = c
            .formations
            .iter()
            .filter(|f| !f.called_up)
            .flat_map(|f| {
                mil.spec(f.unit, f.generation as usize)
                    .equipment
                    .iter()
                    .filter(|(g, _)| *g == arms)
                    .map(|(_, per)| *per * f.elements)
            })
            .sum();
        (depot, kit)
    };
    let kit = read(&w.war.countries[fra]).1;
    w.war.countries[fra].depot = vec![(arms, kit * stock)];
    let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
    let mut out = vec![read(&s.world().war.countries[fra])];
    for &d in dates {
        s.sim.run_until(d);
        out.push(read(&s.world().war.countries[fra]));
    }
    out
}

#[test]
fn the_depot_stops_at_a_second_set_of_equipment() {
    let dates = [Date::new(1930, 1, 1)];
    let off = run(false, 1, &dates);
    let on = run(true, 1, &dates);
    println!("depot, kit: off {off:?}\non {on:?}");
    assert!(off[1].0 > off[1].1, "off, the depot grows past the kit");
    // The army may shrink a little under a full depot; a hundredth of slack for it.
    assert!(on[1].0 <= on[1].1.mul_ratio(101, 100), "{:?}", on[1]);
}

#[test]
fn a_depot_over_the_ceiling_wears_out_and_does_not_vanish() {
    let dates = [
        Date::new(1925, 2, 1),
        Date::new(1926, 1, 1),
        Date::new(1927, 1, 1),
    ];
    let on = run(true, 5, &dates);
    println!("depot, kit: {on:?}");
    // A month takes less than a twentieth, a year less than a quarter, and it always falls.
    assert!(on[1].0 < on[0].0 && on[1].0 > on[0].0.mul_ratio(95, 100));
    for y in [2, 3] {
        assert!(on[y].0 < on[y - 1].0 && on[y].0 > on[y - 1].0.mul_ratio(75, 100));
    }
}

/// `n` reservists in uniform.
fn called_up(mil: &bf_sim::war::Military, inf: u16, n: u64) -> bf_sim::war::Formation {
    bf_sim::war::Formation {
        unit: inf,
        generation: 0,
        elements: Fixed::from_ratio(n as i64, i64::from(mil.spec(inf, 0).men)),
        colonial: false,
        called_up: true,
        equipment: Vec::new(),
        training: Fixed::ZERO,
        raised: false,
    }
}

/// The ammunition's ceiling of what France's standing formations and the men a
/// mobilization would call fire at war.
#[test]
fn the_ammunition_stops_at_weeks_of_combat() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = GameData::load_with(&root, "war,forces,depot_cap").unwrap_or_else(|e| panic!("{e}"));
    let war = d.war.as_ref().unwrap();
    let mil = war.military.clone();
    let peace = war.peace.as_ref().unwrap();
    let weeks = i64::from(peace.depot_cap.as_ref().unwrap().ammo_weeks);
    let mut w = d.new_world();
    let fra = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "FRA")
        .unwrap();
    w.war.countries[fra].reserve = 500_000;
    let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
    s.sim.run_until(Date::new(1930, 1, 1));
    let c = &s.world().war.countries[fra];
    let ammo = mil.rules.ammunition;
    let get = |l: &[(u16, Fixed)]| {
        l.iter()
            .find(|(g, _)| *g == ammo)
            .map_or(Fixed::ZERO, |e| e.1)
    };
    assert!(c.formations.iter().all(|f| !f.called_up));
    let week =
        |c: &bf_sim::war::CountryWar| get(&bf_sim::war::needs_of(&mil, peace, c, true, None).0);
    let depot = get(&c.depot);
    // The whole reserve called up, as infantry of the first generation.
    let inf = mil.unit("infantry").unwrap();
    let mut all = c.clone();
    all.formations.push(called_up(&mil, inf, c.reserve));
    let (standing, called) = (week(c), week(&all));
    println!("ammunition: depot {depot}, a week of combat {standing}, with the reserve {called}");
    assert!(
        depot > standing * weeks,
        "more than the standing formations' weeks"
    );
    assert!(depot <= (called * weeks).mul_ratio(101, 100));
}

/// What the screen reads (`war::depot_reading`): the depot and the ceiling the purchases stop at,
/// good by good, and nothing with the switch off.
#[test]
fn the_reading_gives_the_depot_and_its_ceiling() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let load = |rules| GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    let d = load("war,forces,depot_cap");
    let war = d.war.as_ref().unwrap();
    let (mil, peace) = (&war.military, war.peace.as_ref().unwrap());
    let arms = d.catalogue.good("small_arms").expect("small_arms");
    let grain = d.catalogue.good("grain").expect("grain");
    let mut w = d.new_world();
    let fra = w
        .countries
        .iter()
        .position(|(_, x)| x.tag == "FRA")
        .unwrap();
    let c = &mut w.war.countries[fra];
    let kit: Fixed = c
        .formations
        .iter()
        .flat_map(|f| {
            mil.spec(f.unit, f.generation as usize)
                .equipment
                .iter()
                .filter(|(g, _)| *g == arms)
                .map(|(_, per)| *per * f.elements)
        })
        .sum();
    // A good no formation uses, beside the arms.
    c.depot = vec![(arms, kit * 3), (grain, Fixed::ONE)];
    c.depot.sort_unstable();
    let lines = bf_sim::war::depot_reading(&w, mil, peace, fra).expect("on");
    let of = |g: u16| lines.iter().find(|l| l.good == g).copied();
    let a = of(arms).expect("the arms");
    assert_eq!((a.held, a.top, a.weeks), (kit * 3, kit, None));
    let g = of(grain).expect("the good without use");
    assert_eq!((g.held, g.top), (Fixed::ONE, Fixed::ZERO));
    let ammo = of(mil.rules.ammunition).expect("the ammunition");
    let weeks = peace.depot_cap.as_ref().unwrap().ammo_weeks;
    assert_eq!((ammo.held, ammo.weeks), (Fixed::ZERO, Some(weeks)));
    assert!(ammo.top.is_positive());
    // Nothing bought: the week only wears the arms. Bought and delivered by half, the half that
    // came in wears with them.
    let wear = mil.rules.maintenance;
    assert_eq!(a.week, Fixed::ZERO - kit * 3 * wear);
    w.war.countries[fra].upgrade = vec![(arms, kit * 2)];
    w.econ.markets[fra].buy_ratio[usize::from(arms)] = Fixed::from_ratio(1, 2);
    let lines = bf_sim::war::depot_reading(&w, mil, peace, fra).expect("on");
    let a = lines.iter().find(|l| l.good == arms).expect("the arms");
    assert_eq!(a.week, kit - (kit * 3 + kit) * wear);

    // The switch off takes the ceiling out of the session's rules, which the screen reads.
    let rules = load("war,forces").rules();
    let (mil, peace) = rules.war.as_ref().expect("war rules");
    assert!(bf_sim::war::depot_reading(&w, mil, peace, fra).is_none());
}

/// The week read counts what the formations that lack equipment draw on the depot, as the tick
/// does: no more than the depot holds, and less what the week's purchases already make good.
#[test]
fn the_week_counts_what_the_formations_draw() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = GameData::load_with(&root, "war,forces,depot_cap").unwrap_or_else(|e| panic!("{e}"));
    let war = d.war.as_ref().unwrap();
    let (mil, peace) = (&war.military, war.peace.as_ref().unwrap());
    let arms = d.catalogue.good("small_arms").expect("small_arms");
    let mut w = d.new_world();
    let fra = {
        let mut all = w.countries.iter();
        all.position(|(_, x)| x.tag == "FRA").expect("FRA")
    };
    // Half the small arms of the formations gone.
    let mut lack = Fixed::ZERO;
    for f in &mut w.war.countries[fra].formations {
        for e in f.equipment.iter_mut().filter(|e| e.0 == arms) {
            let half = e.1 / 2;
            e.1 -= half;
            lack += half;
        }
    }
    assert!(lack.is_positive());
    let read = |w: &bf_sim::game::GameWorld| {
        let lines = bf_sim::war::depot_reading(w, mil, peace, fra).expect("on");
        *lines.iter().find(|l| l.good == arms).expect("the arms")
    };
    let near = |a: Fixed, b: Fixed| {
        let (a, b) = (a.to_f64_lossy(), b.to_f64_lossy());
        assert!((a - b).abs() <= b.abs() * 1e-3, "{a} against {b}");
    };
    let wear = mil.rules.maintenance;
    // A depot too small gives all it has.
    w.war.countries[fra].depot = vec![(arms, lack / 4)];
    near(read(&w).week, Fixed::ZERO - lack / 4);
    // A larger one gives what lacks, and the rest wears.
    w.war.countries[fra].depot = vec![(arms, lack * 3)];
    near(read(&w).week, Fixed::ZERO - lack - lack * 2 * wear);
    // The purchases for the formations come first.
    let mut helped = w.clone();
    helped.war.countries[fra].repair = vec![(arms, lack)];
    helped.econ.markets[fra].buy_ratio[usize::from(arms)] = Fixed::from_ratio(1, 2);
    near(
        read(&helped).week,
        Fixed::ZERO - lack / 2 - (lack * 3 - lack / 2) * wear,
    );
    // The first Monday, with nothing bought the week before, does what was read.
    let before = read(&w);
    let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
    s.sim.run_until(Date::new(1925, 1, 6));
    near(read(s.world()).held, before.held + before.week);
}

/// The ammunition's ceiling counts the men a mobilization would call, in the reserve or already in
/// uniform, and no more than the call-up takes; the equipment's does not count them.
#[test]
fn the_ammunition_counts_the_men_a_mobilization_would_call() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let rules = "war,forces,depot_cap,call_up_by_kit,call_up_from_all";
    let d = GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    let session = d.rules();
    let (mil, peace) = session.war.as_ref().expect("war rules");
    let inf = mil.unit("infantry").unwrap();
    let ammo = mil.rules.ammunition;
    // A few days, so that the ages of the population are there.
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.sim.run_until(Date::new(1925, 2, 3));
    let w = s.sim.world_mut();
    let fra = w
        .countries
        .iter()
        .position(|(_, x)| x.tag == "FRA")
        .unwrap();
    // Kits for `n` thousand men, `reserve` men at home and `up` in uniform: the ceilings of the
    // ammunition and of everything else.
    let mut tops = |peace: &bf_sim::war::PeaceRules, kits: i64, reserve: u64, up: u64| {
        let c = &mut w.war.countries[fra];
        c.formations.retain(|f| !f.called_up);
        if up > 0 {
            c.formations.push(called_up(mil, inf, up));
        }
        c.reserve = reserve;
        let spec = mil.spec(inf, 0);
        let elements = Fixed::from_ratio(kits * 1000, i64::from(spec.men));
        // A hair over the kit, so that the division back to elements does not round down.
        c.depot = spec
            .equipment
            .iter()
            .map(|(g, q)| (*g, (*q * elements).mul_ratio(1001, 1000)))
            .collect();
        c.depot.sort_unstable();
        let lines = bf_sim::war::depot_reading(w, mil, peace, fra).unwrap();
        let top = lines.iter().find(|l| l.good == ammo).unwrap().top;
        let rest: Vec<_> = lines
            .iter()
            .filter(|l| l.good != ammo)
            .map(|l| (l.good, l.top))
            .collect();
        (top, rest)
    };
    let mut alone = bf_sim::war::PeaceRules::clone(peace);
    alone.depot_cap.as_mut().unwrap().ammo_called = false;
    let (standing, kit) = tops(&alone, 500, 400_000, 0);
    let (none, _) = tops(peace, 500, 0, 0);
    let (home, kit_home) = tops(peace, 500, 400_000, 0);
    let (half, _) = tops(peace, 500, 200_000, 200_000);
    let (up, kit_up) = tops(peace, 500, 0, 400_000);
    let (short, _) = tops(peace, 100, 400_000, 0);
    let (endless, _) = tops(peace, 1_000_000, 1_000_000_000, 0);
    println!("{standing} {none} {home} {half} {up} short {short} endless {endless}");
    assert_eq!(
        standing, none,
        "nobody to call: the standing formations alone"
    );
    let close = |a: Fixed, b: Fixed| (a - b).abs() <= b.mul_ratio(1, 1000);
    assert!(home > standing);
    assert!(
        close(half, home) && close(up, home),
        "the same as they report"
    );
    assert!(short > standing && close((short - standing) * 4, home - standing));
    // The men of the metropole not in uniform bound it, not the reserve on paper.
    let regions = w.econ.regions.iter();
    let people: i64 = regions
        .filter(|r| usize::from(r.market) == fra && !r.colony)
        .map(|r| r.population())
        .sum();
    assert!(endless - standing < (home - standing).mul_ratio(people / 2, 400_000));
    assert_eq!(kit, kit_home);
    assert_eq!(kit, kit_up);
}

/// The money the ceilings keep (`war::depot_unspent`), read just before the week's purchase,
/// against what that purchase leaves: the good bought in full gives the money per weight.
#[test]
fn the_reading_gives_the_money_the_ceilings_keep() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let load = |rules| GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"));
    let d = load("war,forces,depot_cap");
    let rules = d.rules();
    let (mil, peace) = rules.war.as_ref().expect("war rules");
    let cat = &d.catalogue;
    let arms = cat.good("small_arms").expect("small_arms");
    let w = d.new_world();
    let fra = w
        .countries
        .iter()
        .position(|(_, x)| x.tag == "FRA")
        .unwrap();
    assert!(bf_sim::war::depot_unspent(&w, mil, peace, cat, fra).is_none());
    let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
    let basket: Vec<(u16, i64)> = cat
        .state_basket
        .iter()
        .copied()
        .filter(|(g, _)| cat.military[usize::from(*g)])
        .collect();
    let total: i64 = basket.iter().map(|(_, w)| w).sum();
    // An empty depot, then one with the arms far over their ceiling.
    let mut kept = Vec::new();
    // The forces order on Mondays.
    for (day, full) in [(8, false), (15, true)] {
        s.sim.run_until(Date::new(1926, 3, day));
        let c = &mut s.sim.world_mut().war.countries[fra];
        c.depot = if full {
            vec![(arms, Fixed::from_int(1_000_000_000))]
        } else {
            Vec::new()
        };
        let read = bf_sim::war::depot_unspent(s.world(), mil, peace, cat, fra).expect("on");
        let price = s.world().econ.markets[fra].price.clone();
        s.sim.step();
        let c = &s.world().war.countries[fra];
        let spent = |g: u16| {
            let q = c.upgrade.iter().find(|(x, _)| *x == g);
            q.map_or(Fixed::ZERO, |(_, q)| *q * price[usize::from(g)])
        };
        let left = basket
            .iter()
            .map(|(g, w)| spent(*g).mul_ratio(total, *w))
            .max()
            .unwrap();
        let unspent = left - basket.iter().map(|(g, _)| spent(*g)).sum::<Fixed>();
        println!("full {full}: read {read:?}, bought: left {left}, unspent {unspent}");
        assert!(left.is_positive());
        let close = |a: Fixed, b: Fixed| (a - b).abs() <= left.mul_ratio(3, 100);
        assert!(close(read.left, left), "left {} {left}", read.left);
        assert!(close(read.unspent, unspent), "{} {unspent}", read.unspent);
        kept.push(read.unspent);
    }
    assert!(kept[1] > kept[0], "{kept:?}");

    let off = load("war,forces").rules();
    let (mil, peace) = off.war.as_ref().expect("war rules");
    assert!(bf_sim::war::depot_unspent(s.world(), mil, peace, cat, fra).is_none());
}
