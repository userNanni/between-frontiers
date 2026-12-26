//! TC1 and TC1a (switch `caps_bind_conversions`, off; docs/war.pt-BR.md, "O teto na conversão"):
//! the yearly conversions and the modernization stop at a treaty's cap by type the government did
//! not confirm passing, and infantry on lorries is not armour.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::research::Stage;
use bf_sim::treaty::ArmsCategory;
use bf_sim::war::ai_orders::category_at;
use bf_sim::war::arms::CapRoom;
use bf_sim::war::composition::Conversion;
use laplace_schelling::{Date, Fixed};

/// With `equip_abroad`, as in the `rd1` profile: Germany makes no armoured vehicles in 1925 and
/// lays tanks down only because it can buy them.
fn data(on: bool) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let rules = if on {
        "war,arms_by_type,arms_secret,equip_abroad,caps_bind_conversions"
    } else {
        "war,arms_by_type,arms_secret,equip_abroad"
    };
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
}

fn session(d: &GameData, w: GameWorld) -> Session {
    Session::new(w, 1925, Date::new(1925, 1, 1), 2, Some(d.rules()))
}

/// The conversions under way of `tag`: (type, elements ordered).
fn conversions(w: &GameWorld, tag: &str) -> Vec<(String, Fixed)> {
    w.war
        .composition
        .of(index(w, tag) as u16)
        .map(|x| (x.unit.clone(), x.ordered))
        .collect()
}

/// Elements of `unit` in service in `tag`, in `generation`.
fn serving(d: &GameData, w: &GameWorld, tag: &str, unit: &str, generation: u8) -> Fixed {
    let ty = d.rules().war.unwrap().0.unit(unit).unwrap();
    w.war.countries[index(w, tag)]
        .formations
        .iter()
        .filter(|f| f.unit == ty && f.generation == generation)
        .map(|f| f.elements)
        .sum()
}

fn breaches_by_germany(w: &GameWorld) -> usize {
    w.treaties.breaches.iter().filter(|b| b.by == "GER").count()
}

/// Nobody decides anything: off, Germany lays tanks down in January and its lorries break
/// Versailles by April; on, it converts to lorries alone and breaks nothing.
#[test]
fn germany_does_not_break_versailles_by_converting() {
    for on in [false, true] {
        let d = data(on);
        let mut s = session(&d, d.new_world());
        s.sim.run_until(Date::new(1925, 1, 15));
        let list = conversions(s.world(), "GER");
        assert!(
            list.iter().any(|(u, _)| u == "mechanized"),
            "{on}: {list:?}"
        );
        assert_eq!(list.iter().any(|(u, _)| u == "armor"), !on, "{list:?}");
        s.sim.run_until(Date::new(1925, 4, 10));
        let w = s.world();
        assert!(serving(&d, w, "GER", "mechanized", 0).is_positive(), "{on}");
        assert_eq!(breaches_by_germany(w) == 0, on, "switch {on}");
    }
}

/// A country without a cap converts the same with the switch on.
#[test]
fn a_country_without_a_cap_converts_the_same() {
    let run = |on: bool| {
        let d = data(on);
        let mut s = session(&d, d.new_world());
        s.sim.run_until(Date::new(1925, 1, 15));
        conversions(s.world(), "FRA")
    };
    let off = run(false);
    assert!(off.iter().any(|(u, _)| u == "armor"), "{off:?}");
    assert_eq!(off, run(true));
}

/// The played Germany that confirmed passing the cap converts to tanks: in the open the first
/// battalion breaks the clause; in secret it leaves evidence.
#[test]
fn a_confirmed_breach_lets_the_conversion_go_on() {
    let d = data(true);
    let gi = index(&d.new_world(), "GER") as u16;
    let run = |order: Option<GameCommand>| {
        let mut s = session(&d, d.new_world());
        s.submit(GameCommand::ChoosePlayer { tag: "GER".into() });
        if let Some(o) = order {
            s.submit(o);
        }
        s.sim.run_until(Date::new(1926, 6, 5));
        let w = s.world();
        (
            serving(&d, w, "GER", "armor", 0),
            breaches_by_germany(w),
            w.arms.evidence_of(gi, ArmsCategory::Armor).1,
        )
    };
    let (tag, category) = (String::from("GER"), ArmsCategory::Armor);
    let honoured = run(None);
    assert_eq!(honoured, (Fixed::ZERO, 0, 0));
    let open = run(Some(GameCommand::AllowArmsBreach {
        tag: tag.clone(),
        category,
    }));
    assert!(open.0 >= Fixed::ONE && open.1 > 0, "{open:?}");
    let secret = run(Some(GameCommand::ConcealArmsBreach { tag, category }));
    assert!(secret.0 >= Fixed::ONE, "{secret:?}");
    // Hidden, or already found by the commission.
    assert!(secret.2 > 0 || secret.1 > 0, "{secret:?}");
    assert!(secret.1 < open.1, "{secret:?} against {open:?}");
}

/// TC1a: with the switch on, only the generations with armoured vehicles are armour.
#[test]
fn lorries_are_not_armour() {
    for on in [false, true] {
        let mil = data(on).rules().war.unwrap().0;
        let mech = mil.unit("mechanized").unwrap();
        let armor = mil.unit("armor").unwrap();
        let armour = Some(ArmsCategory::Armor);
        assert_eq!(category_at(&mil, mech, Some(0)), armour.filter(|_| !on));
        assert_eq!(category_at(&mil, mech, Some(1)), armour);
        assert_eq!(category_at(&mil, armor, Some(0)), armour);
    }
}

/// A conversion under way when a cap comes into force stops at what it delivered; one to a type
/// without a cap goes on.
#[test]
fn a_cap_stops_the_conversion_under_way() {
    let d = data(true);
    let w = d.new_world();
    let r = d.rules();
    let (mil, arms) = (r.war.unwrap().0, r.arms.unwrap());
    let gi = index(&w, "GER");
    let x = |unit: &str| Conversion {
        country: gi as u16,
        unit: unit.into(),
        from: "infantry".into(),
        generation: Some(0),
        ordered: Fixed::from_int(5),
        delivered: Fixed::from_int(2),
        stalled: 0,
    };
    let mut list = vec![x("armor"), x("mechanized")];
    let mut room = CapRoom::of(&arms, &mil, &w, gi, "GER", &w.war.countries[gi]);
    room.cut_conversions(&mil, &mut list);
    assert_eq!(list[0].ordered, Fixed::from_int(2));
    assert_eq!(list[1].ordered, Fixed::from_int(5));
}

/// The modernization stops at the cap too: Germany's infantry on lorries does not become armoured
/// by itself when the technology arrives, unless the government confirmed the breach.
#[test]
fn the_modernization_stops_at_the_cap() {
    let d = data(true);
    let mil = d.rules().war.unwrap().0;
    let mech = mil.unit("mechanized").unwrap();
    let run = |allow: bool| {
        let mut w = d.new_world();
        let gi = index(&w, "GER");
        let mut f = w.war.countries[gi].formations[0].clone();
        f.unit = mech;
        f.generation = 0;
        f.elements = Fixed::from_int(2);
        f.equipment = mil
            .spec(mech, 0)
            .equipment
            .iter()
            .map(|(g, q)| (*g, *q * 2))
            .collect();
        w.war.countries[gi].formations.push(f);
        for &t in &mil.spec(mech, 1).requires {
            w.research.stage[gi][t as usize] = Stage::Industrial;
        }
        let mut s = session(&d, w);
        s.submit(GameCommand::ChoosePlayer { tag: "GER".into() });
        if allow {
            s.submit(GameCommand::AllowArmsBreach {
                tag: "GER".into(),
                category: ArmsCategory::Armor,
            });
        }
        s.sim.run_until(Date::new(1925, 6, 1));
        serving(&d, s.world(), "GER", "mechanized", 1)
    };
    assert_eq!(run(false), Fixed::ZERO);
    assert!(run(true).is_positive());
}
