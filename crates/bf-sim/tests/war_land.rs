//! The war on land in the tick (phase 5, slice C) on the real scenario: a declared war has fronts
//! where the two sides touch, a week of combat on each segment, losses taken from the
//! formations, and a posture the player sets.

use std::path::PathBuf;
use std::sync::OnceLock;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use laplace_schelling::{Date, Fixed};

fn data() -> &'static GameData {
    static DATA: OnceLock<GameData> = OnceLock::new();
    DATA.get_or_init(|| {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut d = GameData::load(&root).unwrap_or_else(|e| panic!("{e}"));
        d.enable_crisis();
        d.switches.war = true;
        no_overrun(&mut d);
        d
    })
}

/// These tests follow the front: Hungary overrun must not end the war (`war_support` covers
/// that rule).
fn no_overrun(d: &mut GameData) {
    if let Some(c) = d.war.as_mut().and_then(|w| w.conduct.as_mut()) {
        c.support.overrun = 2000;
        c.support.capital_overrun = 2000;
    }
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

/// Hungary, played, demands Czechoslovakia whole, hears the refusal and declares.
fn at_war() -> Session {
    let d = data();
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "HUN".into() });
    s.sim.run_until(Date::new(1925, 3, 2));
    s.submit(GameCommand::Demand {
        tag: "HUN".into(),
        target: "CZE".into(),
        demand: Proposal {
            side_a: vec!["HUN".into()],
            side_b: vec!["CZE".into()],
            clauses: vec![Clause {
                kind: ClauseKind::Union,
                giver: Side::Junior,
                receiver: Side::Senior,
                until: None,
                note: None,
            }],
            term_years: None,
            notice_years: 0,
        },
        weeks: None,
    });
    s.sim.run_until(Date::new(1925, 3, 20));
    let id = s.world().war.conflicts.crises[0].id;
    s.submit(GameCommand::Declare {
        tag: "HUN".into(),
        crisis: id,
        war: true,
    });
    s.sim.step();
    s
}

/// The war has segments along the Hungarian–Czechoslovak border, and a week of combat on them.
#[test]
fn a_declared_war_has_fronts_and_combat() {
    let d = data();
    let s = at_war();
    let w = s.world();
    let (hun, cze) = (index(w, "HUN"), index(w, "CZE"));
    let rules = d.rules();
    let week = bf_sim::war::fight::fight_week(
        rules
            .fight
            .as_ref()
            .expect("the war switch builds the setup"),
        &d.war.as_ref().unwrap().military,
        w,
        s.clock().date,
        &Default::default(),
    );
    let border: Vec<_> = week
        .segments
        .iter()
        .filter(|g| (g.a, g.b) == (hun.min(cze), hun.max(cze)))
        .collect();
    assert!(!border.is_empty(), "segments along the border");
}

/// Attacking takes losses on both sides; holding with no attacker does not.
#[test]
fn the_player_attacks_and_both_sides_lose_men() {
    let mut s = at_war();
    let (hun, cze) = (index(s.world(), "HUN"), index(s.world(), "CZE"));
    s.submit(GameCommand::SetPosture {
        tag: "HUN".into(),
        enemy: "CZE".into(),
        attack: true,
    });
    // The first week of combat (the front of a thin Hungary does not last long).
    s.sim.run_until(Date::new(1925, 3, 31));
    // The screen reads the week the tick fought, without working it out again.
    assert!(
        s.world()
            .war
            .fighting
            .last_week
            .iter()
            .any(|g| (g.a, g.b) == (hun.min(cze), hun.max(cze)) && g.outcome.engaged),
        "the last week's segments are kept"
    );
    s.sim.run_until(Date::new(1925, 6, 1));
    let w = s.world();
    assert_eq!(w.war.fighting.posture(hun, cze), Some(true));
    let lost = |c: u16| {
        w.war
            .fighting
            .losses
            .iter()
            .find(|(k, _)| *k == c)
            .map_or(0, |(_, l)| *l)
    };
    assert!(
        lost(hun) > 0 && lost(cze) > 0,
        "{:?}",
        w.war.fighting.losses
    );
}

/// Without the war switch a declared war only mobilizes: no fighting state.
#[test]
fn off_a_declared_war_only_mobilizes() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = GameData::load(&root).unwrap();
    d.enable_crisis();
    assert!(!d.switches.war);
    assert!(d.rules().fight.is_none());
    let _ = Fixed::ZERO;
}

/// Hungary, losing, proposes peace at the treaties' table with a payment to Czechoslovakia; the
/// AI accepts, the war ends, the occupation between them ends and both go home.
#[test]
fn a_peace_signed_at_the_table_ends_the_war() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = GameData::load(&root).unwrap();
    d.enable_crisis();
    d.switches.war = true;
    d.switches.negotiation = true;
    no_overrun(&mut d);
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "HUN".into() });
    s.sim.run_until(Date::new(1925, 3, 2));
    let union = |by: &str, to: &str| Proposal {
        side_a: vec![by.into()],
        side_b: vec![to.into()],
        clauses: vec![Clause {
            kind: ClauseKind::Union,
            giver: Side::Junior,
            receiver: Side::Senior,
            until: None,
            note: None,
        }],
        term_years: None,
        notice_years: 0,
    };
    s.submit(GameCommand::Demand {
        tag: "HUN".into(),
        target: "CZE".into(),
        demand: union("HUN", "CZE"),
        weeks: None,
    });
    s.sim.run_until(Date::new(1925, 3, 20));
    let id = s.world().war.conflicts.crises[0].id;
    s.submit(GameCommand::Declare {
        tag: "HUN".into(),
        crisis: id,
        war: true,
    });
    s.sim.run_until(Date::new(1925, 6, 1));
    let (hun, cze) = (index(s.world(), "HUN"), index(s.world(), "CZE"));
    assert!(
        !s.world().war.fighting.control.is_empty(),
        "the front moved"
    );
    s.submit(GameCommand::ProposeTreaty {
        tag: "HUN".into(),
        to: "CZE".into(),
        proposal: Proposal {
            side_a: vec!["HUN".into()],
            side_b: vec!["CZE".into()],
            clauses: vec![Clause {
                kind: ClauseKind::Payment {
                    amount: Fixed::from_int(50),
                },
                giver: Side::Senior,
                receiver: Side::Junior,
                until: None,
                note: None,
            }],
            term_years: None,
            notice_years: 0,
        },
    });
    s.sim.run_until(Date::new(1925, 7, 1));
    let w = s.world();
    assert!(
        !w.war.conflicts.at_war(hun, cze),
        "peace: {:?}",
        w.treaties.table.closed
    );
    assert!(
        w.war
            .fighting
            .control
            .iter()
            .all(|(r, by)| { (*by, w.econ.regions[*r as usize].market) != (cze, hun) }),
        "the occupation ended"
    );
    assert!(!w.war.countries[hun as usize].mobilized);
    assert!(!w.war.countries[cze as usize].mobilized);
}

/// `peace_of_the_war`: a pact signed the day the war began, before it, does not end it; the war's
/// demand given that same day does, and so does any agreement signed later. Off, all of them do.
#[test]
fn only_an_agreement_of_the_war_ends_it() {
    use bf_sim::treaty_table::{Closed, Outcome};
    use bf_sim::war::fight::peace_signed;
    let s = at_war();
    let base = s.world();
    let (hun, cze) = (index(base, "HUN"), index(base, "CZE"));
    let war = base
        .war
        .conflicts
        .wars
        .iter()
        .find(|w| w.side_a[0] == hun && w.side_b[0] == cze)
        .unwrap()
        .clone();
    let began = Date::new(war.since.0, war.since.1, war.since.2).to_days();
    let mut pact = war.demand.clone();
    pact.clauses[0].kind = ClauseKind::NonAggression;
    let ends = |proposal: &Proposal, day: i64, on: bool| {
        let mut w = base.clone();
        w.treaties.table.closed = vec![Closed {
            id: 1,
            from: "CZE".into(),
            to: "HUN".into(),
            proposal: proposal.clone(),
            date: Date::from_days(began + day),
            outcome: Outcome::Signed(1),
        }];
        peace_signed(&w, Date::from_days(began + 7), on).contains(&war.id)
    };
    assert!(ends(&pact, 0, false), "off, a pact of the day ends the war");
    assert!(!ends(&pact, 0, true), "a pact of the day is not its peace");
    assert!(ends(&war.demand, 0, true), "its demand, given that day");
    assert!(ends(&pact, 1, true), "any agreement signed later");
}

/// `exact_front_fire`: 713 men landed from an army of 3.04 million fire. Off, their share rounds
/// to nothing.
#[test]
fn a_small_landing_of_a_large_army_fires() {
    use bf_sim::war::fight::fire_part;
    let (fire, men, army) = (Fixed::from_int(100_000), 713, 3_040_938);
    assert_eq!(fire_part(false, fire, men, army), Fixed::ZERO);
    let exact = fire_part(true, fire, men, army);
    assert!(exact > Fixed::from_int(23) && exact < Fixed::from_int(24));
    // The segments of one army add up to its fire, and an empty force has none.
    assert_eq!(fire_part(true, fire, army, army), fire);
    assert_eq!(fire_part(true, fire, 0, 0), Fixed::ZERO);
}

/// `exact_front_fire`: a week's losses under half a thousandth of the army leave the formations,
/// men and equipment. Off, they never do.
#[test]
fn small_losses_leave_the_formations() {
    use bf_sim::war::catalogue::Domain;
    use bf_sim::war::fight::{take_losses, take_men};
    let d = data();
    let mil = &d.war.as_ref().unwrap().military;
    let s = at_war();
    let army = &s.world().war.countries[index(s.world(), "FRA") as usize];
    let land = |c: &bf_sim::war::state::CountryWar| -> (i64, i64, i64) {
        let of = c
            .formations
            .iter()
            .filter(|f| mil.types[f.unit as usize].domain == Domain::Land);
        of.fold((0, 0, 0), |(m, e, g), f| {
            let goods: i64 = f.equipment.iter().map(|(_, n)| n.raw()).sum();
            let men = bf_sim::war::state::men(mil, f);
            (m + men, e + f.elements.raw(), g + goods)
        })
    };
    let (men, elements, goods) = land(army);
    let lost = men / 5_000;
    assert!(lost > 50, "France has a large army: {men}");

    let mut off = army.clone();
    take_losses(mil, &mut off, Fixed::from_ratio(lost, men));
    assert_eq!(land(&off), (men, elements, goods), "off, nobody falls");

    let mut on = army.clone();
    take_men(mil, &mut on, lost as u64);
    let (_, e, g) = land(&on);
    let near = |taken: i64, all: i64| (taken - all * lost / men).abs() <= 1 + all / 1_000_000;
    assert!(near(elements - e, elements), "{} elements", elements - e);
    // One remainder for each good.
    assert!(
        (goods - g - goods * lost / men).abs() <= 40,
        "{}",
        goods - g
    );
    assert!(goods > g);

    // Everybody lost: no formation on land is left.
    take_men(mil, &mut on, u64::MAX);
    assert_eq!(land(&on), (0, 0, 0));
}

/// The killed leave the soldiers' pops and the pyramid's groups of 20 to 39, where the country's
/// soldiers are; the population falls by them.
#[test]
fn the_killed_leave_the_population() {
    let s = at_war();
    let mut w = s.world().clone();
    let hun = index(&w, "HUN");
    let people = |w: &GameWorld| -> i64 {
        w.econ
            .regions
            .iter()
            .filter(|r| r.market == hun)
            .map(|r| r.population())
            .sum()
    };
    let young = |w: &GameWorld| -> i64 {
        w.econ
            .regions
            .iter()
            .enumerate()
            .filter(|(_, r)| r.market == hun)
            .filter_map(|(i, _)| w.demography.ages.get(i))
            .map(|a| a[4..8].iter().sum::<i64>())
            .sum()
    };
    let (before, young_before) = (people(&w), young(&w));
    bf_sim::war::fight::bury(&mut w, hun, 1000);
    assert_eq!(people(&w), before - 1000);
    assert_eq!(young(&w), young_before - 1000);
}

/// At war, the forces order the ammunition of combat, and the side's supply is the share of it
/// the market delivered.
#[test]
fn at_war_the_forces_order_the_ammunition_of_combat() {
    let d = data();
    let mil = &d.war.as_ref().unwrap().military;
    let s = at_war();
    let w = s.world();
    let hun = index(w, "HUN") as usize;
    let c = &w.war.countries[hun];
    let (peace, _) = bf_sim::war::needs_of(
        mil,
        &d.war.as_ref().unwrap().peace.clone().unwrap(),
        c,
        false,
        None,
    );
    let (war, _) = bf_sim::war::needs_of(
        mil,
        &d.war.as_ref().unwrap().peace.clone().unwrap(),
        c,
        true,
        None,
    );
    let ammo = |l: &[(u16, Fixed)]| {
        l.iter()
            .find(|(g, _)| *g == mil.rules.ammunition)
            .map_or(Fixed::ZERO, |(_, q)| *q)
    };
    assert!(
        ammo(&war) > ammo(&peace) * 5,
        "{:?} {:?}",
        ammo(&war),
        ammo(&peace)
    );
}

/// The army moves at the pace of most of its land men: foot infantry holds back the armour, the
/// garrisons do not count, and a tie goes to the slower (passo 3 of the front's pace).
#[test]
fn the_army_moves_at_the_pace_of_most_of_its_men() {
    use bf_sim::war::Formation;
    use bf_sim::war::catalogue::Mobility;
    use bf_sim::war::fight::majority_mobility;
    let mil = &data().war.as_ref().unwrap().military;
    let f = |key: &str, thousands: i64| Formation {
        unit: mil.unit(key).unwrap(),
        generation: 0,
        elements: Fixed::from_int(thousands),
        colonial: false,
        called_up: false,
        equipment: Vec::new(),
        training: Fixed::ONE,
        raised: false,
    };
    // France 1940 on the German side: most men walked behind the panzers.
    assert_eq!(
        majority_mobility(mil, &[f("infantry", 100), f("armor", 30)]),
        Mobility::Foot
    );
    assert_eq!(
        majority_mobility(mil, &[f("infantry", 20), f("mechanized", 50)]),
        Mobility::Wheeled
    );
    // Garrisons hold their posts.
    assert_eq!(
        majority_mobility(mil, &[f("garrison", 500), f("cavalry", 10)]),
        Mobility::Horse
    );
    // A tie: the slower one.
    assert_eq!(
        majority_mobility(mil, &[f("cavalry", 10), f("mechanized", 10)]),
        Mobility::Horse
    );
    assert_eq!(majority_mobility(mil, &[]), Mobility::Foot);
}

fn land_shares(w: &GameWorld, mil: &bf_sim::war::Military, ci: usize) -> (i64, i64, i64) {
    use bf_sim::war::catalogue::{Domain, Mobility};
    let (mut wheels, mut tracks, mut all) = (0i64, 0i64, 0i64);
    for f in &w.war.countries[ci].formations {
        if mil.types[f.unit as usize].domain != Domain::Land || f.called_up || f.colonial {
            continue;
        }
        let n = bf_sim::war::men(mil, f);
        all += n;
        match mil.spec(f.unit, f.generation as usize).mobility {
            Mobility::Wheeled => wheels += n,
            Mobility::Tracked => tracks += n,
            _ => {}
        }
    }
    (wheels, tracks, all)
}

/// The composition of the forces: in January the historical rule converts infantry toward its
/// target, at most a class a year; the men come from the infantry (the army does not grow)
/// and show in conversion until the year's class has moved.
#[test]
fn the_infantry_converts_a_class_a_year() {
    let d = data();
    let mil = &d.war.as_ref().unwrap().military;
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    let gbr = index(s.world(), "GBR") as usize;
    s.sim.run_until(Date::new(1925, 1, 10));
    let w = s.world();
    let ordered: Fixed = w.war.composition.of(gbr as u16).map(|x| x.ordered).sum();
    let (_, _, all) = land_shares(w, mil, gbr);
    assert!(ordered.is_positive(), "Britain converts in 1925");
    // At most 20 per mille of the land men.
    assert!(
        ordered * 1000 <= Fixed::from_int(all) * 20 / 1000 + Fixed::ONE,
        "{ordered:?} of {all}"
    );
    s.sim.run_until(Date::new(1925, 6, 1));
    let w = s.world();
    let (wheels, tracks, all2) = land_shares(w, mil, gbr);
    assert!(wheels + tracks > 0);
    // The army changed equipment, it did not grow from the conversion (the size in peace moves
    // it only in January).
    assert!((all2 - all).abs() * 100 <= all, "{all} -> {all2}");
}

/// The government's target in place of the rule; `None` returns to the rule.
#[test]
fn the_government_fixes_the_composition() {
    let d = data();
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::SetComposition {
        tag: "GBR".into(),
        composition: Some([900, 400]),
    });
    s.sim.run_until(Date::new(1925, 1, 3));
    let gbr = index(s.world(), "GBR");
    // Clamped: together at most 1,000.
    assert_eq!(s.world().war.composition.fixed_of(gbr), Some([900, 100]));
    s.submit(GameCommand::SetComposition {
        tag: "GBR".into(),
        composition: None,
    });
    s.sim.run_until(Date::new(1925, 1, 4));
    assert_eq!(s.world().war.composition.fixed_of(gbr), None);
}

/// The check of the composition against 1939 and 1944 (`docs/war.pt-BR.md`, "Composição das
/// forças"): the share of land men on wheels and on tracks, the conversions waiting, and the
/// price and the households' share of automobiles, with the rule and without it. Ignored: two
/// runs of 19 years; run in a bench slot and read the table it prints.
#[test]
#[ignore]
fn composition_check_1939_and_1944() {
    let base = data();
    let mut off = {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut d = GameData::load(&root).unwrap_or_else(|e| panic!("{e}"));
        d.enable_crisis();
        d.switches.war = true;
        no_overrun(&mut d);
        d
    };
    off.war
        .as_mut()
        .unwrap()
        .peace
        .as_mut()
        .unwrap()
        .composition = None;
    let mil = &base.war.as_ref().unwrap().military;
    let auto = base.catalogue.good("automobiles").unwrap() as usize;
    let armored = base.catalogue.good("armored_vehicles").unwrap() as usize;
    let vehicles = vec![auto as u16, armored as u16];
    for (label, d) in [("rule", base), ("no rule", &off)] {
        let mut s = Session::new(
            d.new_world(),
            1925,
            Date::new(1925, 1, 1),
            2,
            Some(d.rules()),
        );
        for year in [1939, 1944] {
            s.sim.run_until(Date::new(year, 6, 1));
            let w = s.world();
            for tag in [
                "GER", "FRA", "SOV", "USA", "GBR", "CHN", "BRA", "TUR", "PER",
            ] {
                let Some(ci) = w.countries.iter().position(|(_, c)| c.tag == tag) else {
                    continue;
                };
                let c = &w.war.countries[ci];
                // By type of formation (what the target counts) and by the equipment that
                // arrived (what the generation counts).
                let (wt, tt, at) = land_shares(w, mil, ci);
                let (we, te, ae) = bf_sim::war::composition::equipped(mil, &vehicles, c);
                let pc = |x: Fixed| (x * 1000 / ae.max(Fixed::ONE)).to_f64_lossy() / 10.0;
                let waiting: Fixed = w
                    .war
                    .composition
                    .of(ci as u16)
                    .map(|x| x.ordered - x.delivered)
                    .sum();
                // What holds the gap: the equipment the formations lack (the military budget
                // cut the replacement to its room), or a market that does not deliver (a buy
                // ratio under one).
                let lack: Fixed = c
                    .formations
                    .iter()
                    .map(|f| {
                        let spec = mil.spec(f.unit, f.generation as usize);
                        let need: Vec<(u16, Fixed)> = spec
                            .equipment
                            .iter()
                            .map(|(g, q)| (*g, *q * f.elements))
                            .collect();
                        (mil.value_lots(&need) - mil.value_lots(&f.equipment)).max(Fixed::ZERO)
                    })
                    .sum();
                let m = &w.econ.markets[ci];
                // The military budget's room over the country's GDP, a year.
                let gdp = if m.gdp_last_year.is_positive() {
                    m.gdp_last_year
                } else {
                    m.gdp_running
                };
                let room = bf_sim::econ::public::military_room(m, &base.catalogue);
                let room_gdp = if gdp.is_positive() {
                    (room * 52 * 1000 / gdp).to_f64_lossy() / 10.0
                } else {
                    0.0
                };
                println!(
                    "{label} {year} {tag}: military room {room_gdp:.2}% of GDP | armored supply {:?} demand {:?} | by type wheels {:.1}% tracks {:.1}% | equipped wheels {:.1}% tracks {:.1}% | of {at} men | fill {:?} | waiting {waiting:?} | lacking {lack:?} lots | bought automobiles {:?} armored {:?} | automobiles price {:?}",
                    m.supply[armored],
                    m.demand[armored],
                    wt as f64 * 100.0 / at.max(1) as f64,
                    tt as f64 * 100.0 / at.max(1) as f64,
                    pc(we),
                    pc(te),
                    bf_sim::war::composition::land_fill(mil, c),
                    m.buy_ratio[auto],
                    m.buy_ratio[armored],
                    m.price[auto],
                );
            }
        }
    }
}

/// The composition shown counts each formation by the vehicles it holds: a formation converted
/// without its lorries moves on foot, whatever it was ordered to be or the rifles it kept (the
/// defect the first checks found: a poor country "motorized" as fast as the powers).
#[test]
fn a_converted_formation_counts_by_the_equipment_it_holds() {
    use bf_sim::war::Formation;
    let mil = &data().war.as_ref().unwrap().military;
    let mech = mil.unit("mechanized").unwrap();
    let full: Vec<(u16, Fixed)> = mil
        .spec(mech, 0)
        .equipment
        .iter()
        .map(|(g, q)| (*g, *q * Fixed::from_int(10)))
        .collect();
    let f = |equipment: Vec<(u16, Fixed)>| Formation {
        unit: mech,
        generation: 0,
        elements: Fixed::from_int(10),
        colonial: false,
        called_up: false,
        equipment,
        training: Fixed::ONE,
        raised: false,
    };
    let empty = bf_sim::war::CountryWar {
        formations: vec![f(Vec::new())],
        ..Default::default()
    };
    let half = bf_sim::war::CountryWar {
        formations: vec![f(full.iter().map(|(g, q)| (*g, *q / 2)).collect())],
        ..Default::default()
    };
    let cat = &data().catalogue;
    let vehicles = vec![
        cat.good("automobiles").unwrap(),
        cat.good("armored_vehicles").unwrap(),
    ];
    let (w0, _, a0) = bf_sim::war::composition::equipped(mil, &vehicles, &empty);
    let (w1, _, _) = bf_sim::war::composition::equipped(mil, &vehicles, &half);
    // The rifles and guns the infantry brought do not make it move: only the lorries count.
    let rifles_only = bf_sim::war::CountryWar {
        formations: vec![f(full
            .iter()
            .filter(|(g, _)| !vehicles.contains(g))
            .copied()
            .collect())],
        ..Default::default()
    };
    let (w2, _, _) = bf_sim::war::composition::equipped(mil, &vehicles, &rifles_only);
    assert_eq!(w2, Fixed::ZERO);
    assert_eq!(a0, Fixed::from_int(10));
    assert_eq!(w0, Fixed::ZERO);
    assert_eq!(w1, Fixed::from_int(5));
}

/// A conversion ends when less than ten men are left: the rounding of the classes does not
/// keep it open and "stalled" for years (the second defect of the first check).
#[test]
fn conversions_end_and_do_not_linger() {
    let d = data();
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.sim.run_until(Date::new(1926, 12, 20));
    for x in &s.world().war.composition.conversions {
        assert!(
            x.ordered - x.delivered >= Fixed::from_ratio(1, 100),
            "{x:?}"
        );
        assert!(x.stalled < 52, "{x:?}");
    }
}

/// Without room in the military budget the infantry does not motorize: the conversion waits,
/// stalled, and nothing moves on wheels (the country poor in its military budget, made so by
/// the budget's lever D3 at zero for arms).
#[test]
fn without_room_the_infantry_does_not_motorize() {
    let d = data();
    let mil = &d.war.as_ref().unwrap().military;
    let cat = &d.catalogue;
    let vehicles = vec![
        cat.good("automobiles").unwrap(),
        cat.good("armored_vehicles").unwrap(),
    ];
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::SetStatePurchases {
        tag: "GBR".into(),
        goods: None,
        military: Some(0),
    });
    s.sim.run_until(Date::new(1926, 6, 1));
    let w = s.world();
    let gbr = index(w, "GBR");
    let (wheels, tracks, _) =
        bf_sim::war::composition::equipped(mil, &vehicles, &w.war.countries[gbr as usize]);
    assert_eq!(wheels + tracks, Fixed::ZERO);
    assert!(
        w.war.composition.of(gbr).count() > 0,
        "the rule asked for conversions"
    );
    assert!(w.war.composition.of(gbr).all(|x| x.stalled > 0));
}

/// No bucket of the composition passes its target by more than a year's step (20 per mille):
/// a conversion asked for wheels lays down a type that moves on wheels, and the modernization
/// does not move a type to another class past that class's target (the defect of the first
/// review: the mechanized infantry of the second generation counted on tracks, so the wheels
/// never filled and the tracks went to three times their target).
fn no_bucket_passes_its_target(until: i32) {
    let d = data();
    let mil = &d.war.as_ref().unwrap().military;
    let rule = d
        .war
        .as_ref()
        .unwrap()
        .peace
        .as_ref()
        .unwrap()
        .composition
        .clone()
        .unwrap();
    let from = mil.unit(&rule.from_unit).unwrap();
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    for year in 1926..=until {
        s.sim.run_until(Date::new(year, 6, 1));
        let w = s.world();
        for tag in ["USA", "GER"] {
            let ci = index(w, tag) as usize;
            let g = bf_sim::war::system::newest_generation(mil, w, ci, from);
            let Some((tw, tt)) = bf_sim::war::composition::target(&rule, None, g) else {
                continue;
            };
            let (wh, tr, all) = land_shares(w, mil, ci);
            if all == 0 {
                continue;
            }
            let step = 20;
            assert!(
                wh * 1000 <= (i64::from(tw) + step) * all,
                "{tag} {year}: wheels {wh} of {all} over {tw} per mille"
            );
            assert!(
                tr * 1000 <= (i64::from(tt) + step) * all,
                "{tag} {year}: tracks {tr} of {all} over {tt} per mille"
            );
        }
    }
}

#[test]
fn no_bucket_passes_its_target_to_1946() {
    no_bucket_passes_its_target(1946);
}

#[test]
#[ignore = "35 years; run in a bench slot"]
fn no_bucket_passes_its_target_to_1960() {
    no_bucket_passes_its_target(1960);
}

/// The command culture (decision G7, draft): the armies with a tradition on record start at it,
/// the others read their people's schooling and show no tradition; once the doctrine's research
/// is made, the schools teach it and the officers turn over a cohort at a time, slowly.
#[test]
fn the_command_culture_moves_a_cohort_at_a_time() {
    use bf_sim::war::army::army_reading;
    let d = data();
    let mut w = d.new_world();
    let ger = index(&w, "GER") as usize;
    let tree = d.tree.as_ref().unwrap();
    let t = tree.tech("armored_warfare").unwrap();
    w.research.stage[ger][t] = bf_sim::research::Stage::Industrial;
    let mut s = Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()));
    s.sim.run_until(Date::new(1925, 2, 10));
    let mil = &d.war.as_ref().unwrap().military;
    let today = s.clock().date.to_days();
    let read = |s: &Session, tag: &str| {
        army_reading(
            s.world(),
            mil,
            d.politics.as_deref(),
            d.tree.as_deref(),
            &vehicles_of(d),
            index(s.world(), tag) as usize,
            today,
        )
    };
    let (g0, f0, p0) = (read(&s, "GER"), read(&s, "FRA"), read(&s, "POL"));
    assert!(g0.tradition && f0.tradition && !p0.tradition);
    assert!(g0.inputs.officer_education > f0.inputs.officer_education);
    // Poland reads the schooling of its people, not a zero, and the reading says why.
    assert!(p0.inputs.officer_education.is_positive());
    assert_eq!(p0.holds[0], Some(bf_sim::war::army::Hold::NoTradition));
    // France's schools wait for the research.
    assert!(matches!(
        f0.holds[0],
        Some(bf_sim::war::army::Hold::SchoolWithoutDoctrine(_))
    ));
    assert_eq!(g0.holds[0], None);
    // "No motorized formation" holds exactly when the motorization, by the vehicles held, is
    // zero.
    for r in [&g0, &f0, &p0] {
        assert_eq!(
            r.holds[3] == Some(bf_sim::war::army::Hold::NoMotorized),
            !r.inputs.motorization.is_positive()
        );
    }
    s.sim.run_until(Date::new(1927, 2, 10));
    let today = s.clock().date.to_days();
    let read = |s: &Session, tag: &str| {
        army_reading(
            s.world(),
            mil,
            d.politics.as_deref(),
            d.tree.as_deref(),
            &vehicles_of(d),
            index(s.world(), tag) as usize,
            today,
        )
    };
    let (g1, f1) = (read(&s, "GER"), read(&s, "FRA"));
    // Germany's schools teach the doctrine: up, by at most two classes in two years.
    assert!(g1.inputs.officer_education > g0.inputs.officer_education);
    let gain = g1.inputs.officer_education - g0.inputs.officer_education;
    assert!(gain <= Fixed::from_ratio(2 * 300, 25 * 1000), "{gain:?}");
    // France without the research keeps its methodical school.
    assert_eq!(f1.inputs.officer_education, f0.inputs.officer_education);
}

/// A third-generation army concentrates on the focus segment and breaks through there; the
/// same army in the second generation spreads evenly and does not.
#[test]
fn a_third_generation_army_concentrates_and_breaks_through() {
    use bf_sim::war::doctrine::Generation;
    let run = |generation: Generation| {
        let mut s = at_war();
        let hun = index(s.world(), "HUN");
        let today = s.clock().date.to_days();
        let f = &mut s.sim.world_mut().war.fighting;
        f.doctrine.retain(|x| x.country != hun);
        let at = f.doctrine.partition_point(|x| x.country < hun);
        f.doctrine.insert(
            at,
            bf_sim::war::fight::ArmyDoctrine {
                country: hun,
                generation,
                experience_weeks: Fixed::ZERO,
                as_of: today,
                intent: Fixed::ZERO,
                tradition: false,
                reform_until: 0,
            },
        );
        // Before the next month's reading, which would move the generation by the readiness.
        s.sim.run_until(Date::new(1925, 3, 31));
        let w = s.world();
        let men: Vec<u64> = w
            .war
            .fighting
            .last_week
            .iter()
            .filter(|g| g.a == hun || g.b == hun)
            .map(|g| g.outcome.terms[usize::from(g.b == hun)].number.raw() as u64)
            .collect();
        men
    };
    let even = run(Generation::Second);
    let focus = run(Generation::Third);
    let spread =
        |v: &[u64]| v.iter().max().copied().unwrap_or(0) - v.iter().min().copied().unwrap_or(0);
    assert!(spread(&focus) > spread(&even), "{even:?} {focus:?}");
}

/// The check of step 4 against 1939–41 (`docs/war.pt-BR.md`, "Geração do exército"): the
/// readiness of Germany, France, the Soviet Union and Poland (no tradition on record), term by
/// term, out of the game from 1925 with the war switched on and no war fought. Ignored: 16
/// years; run in a bench slot and read the table it prints.
#[test]
#[ignore]
fn generation_check_1939_to_1941() {
    use bf_sim::war::army::army_reading;
    let d = data();
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    let mil = &d.war.as_ref().unwrap().military;
    let t = d.tree.as_ref().unwrap().tech("armored_warfare").unwrap();
    for (date, tags) in [
        (Date::new(1939, 9, 1), vec!["GER", "POL", "FRA", "SOV"]),
        (Date::new(1940, 5, 10), vec!["GER", "FRA"]),
        (Date::new(1941, 6, 22), vec!["GER", "SOV"]),
    ] {
        s.sim.run_until(date);
        let w = s.world();
        for tag in tags {
            let ci = index(w, tag) as usize;
            let r = army_reading(
                w,
                mil,
                d.politics.as_deref(),
                d.tree.as_deref(),
                &vehicles_of(d),
                ci,
                date.to_days(),
            );
            let i = &r.inputs;
            let x = &r.readiness;
            println!(
                "{date:?} {tag}: tradition {} | holds {:?} | officers {:?} ({}) training {:?} ({}) radio {:?} ({}) motor {:?} ({}) experience {:?} ({}) control {:?} (-{}) | total {} -> {:?} | armored_warfare {:?}",
                r.tradition,
                r.holds,
                i.officer_education,
                x.officer_education,
                i.training,
                x.training,
                i.radio,
                x.radio,
                i.motorization,
                x.motorization,
                i.experience,
                x.experience,
                i.central_control,
                x.central_control,
                x.total,
                r.generation,
                w.research.stage[ci][t],
            );
        }
    }
}

fn vehicles_of(d: &GameData) -> Vec<u16> {
    d.war
        .as_ref()
        .and_then(|w| w.peace.as_ref()?.composition.as_ref())
        .map(|r| bf_sim::war::composition::vehicle_goods(r, &d.catalogue))
        .unwrap_or_default()
}

/// A country born in play (here Nigeria, separated from Britain) gets its entry in the forces:
/// without it, it had no forces, no military budget and no war support.
#[test]
fn a_country_born_in_play_gets_its_forces_entry() {
    use bf_sim::borders::{Operation, Terms};
    let d = data();
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    let before = s.world().countries.len();
    s.submit(GameCommand::Borders {
        op: Operation::Secede {
            from: "GBR".into(),
            states: [
                "NGA-BENUE-NIGER",
                "NGA-BORNU-ADAMAWA",
                "NGA-EASTERN",
                "NGA-KANO-SOKOTO",
                "NGA-WESTERN",
            ]
            .iter()
            .map(|x| (*x).to_owned())
            .collect(),
            tag: "NGA".into(),
            overlord: None,
            signatories: Vec::new(),
            terms: Terms::default(),
        },
    });
    s.sim.run_until(Date::new(1925, 2, 1));
    let w = s.world();
    assert_eq!(w.countries.len(), before + 1, "Nigeria was born");
    assert_eq!(w.war.countries.len(), w.countries.len());
    let nga = index(w, "NGA") as usize;
    assert!(w.war.countries[nga].formations.is_empty());
}

/// At war the ammunition of combat can take the whole military ceiling: an order the player puts
/// in then waits, and every week it waits counts (the screen says why), even before its
/// generation is laid down. The Soviet Union, played, declares on Poland and orders infantry.
#[test]
fn an_order_that_waits_at_war_counts_its_weeks() {
    let d = data();
    let mut s = Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    );
    s.submit(GameCommand::ChoosePlayer { tag: "SOV".into() });
    s.sim.run_until(Date::new(1925, 3, 2));
    s.submit(GameCommand::Demand {
        tag: "SOV".into(),
        target: "POL".into(),
        demand: Proposal {
            side_a: vec!["SOV".into()],
            side_b: vec!["POL".into()],
            clauses: vec![Clause {
                kind: ClauseKind::Union,
                giver: Side::Junior,
                receiver: Side::Senior,
                until: None,
                note: None,
            }],
            term_years: None,
            notice_years: 0,
        },
        weeks: None,
    });
    s.sim.run_until(Date::new(1925, 3, 20));
    let id = s.world().war.conflicts.crises[0].id;
    s.submit(GameCommand::Declare {
        tag: "SOV".into(),
        crisis: id,
        war: true,
    });
    s.sim.run_until(Date::new(1925, 4, 1));
    s.submit(GameCommand::OrderForces {
        tag: "SOV".into(),
        unit: "infantry".into(),
        elements: 30,
        colonial: false,
    });
    s.sim.run_until(Date::new(1925, 6, 1));
    let w = s.world();
    let sov = index(w, "SOV") as usize;
    let o = &w.war.countries[sov].queue[0];
    assert!(
        o.delivered == Fixed::ZERO,
        "the combat needs take the room: {o:?}"
    );
    assert!(o.stalled >= 6, "every week it waits counts: {o:?}");
    // The orders screen reads the same: at war the needs are the combat's, and nothing is left.
    let mil = &d.war.as_ref().unwrap().military;
    let peace = d.war.as_ref().unwrap().peace.clone().unwrap();
    let v = bf_sim::war::orders_view(w, &d.catalogue, mil, &peace, sov, false).unwrap();
    assert!(
        v.spare <= Fixed::ZERO,
        "room {:?}, needs {:?}",
        v.room,
        v.needs
    );
}
