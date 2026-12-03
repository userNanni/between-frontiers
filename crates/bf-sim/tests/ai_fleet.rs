//! FN14, the AI's fleet (switch `ai_fleet`, off; docs/war.pt-BR.md, "A frota da IA"): a navy
//! without a player escorts at its own gateway when its own trade is cut, and, weaker on the
//! surface than its strongest enemy, sends its submarines to raid that enemy's trade at the
//! enemy's gateway.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use bf_sim::war::calc::ShipGroup;
use bf_sim::war::sea::{FleetMission, ai_parts};
use laplace_schelling::{Date, Fixed};

fn data(on: bool) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut d = GameData::load_with(&root, if on { "ai_fleet" } else { "" })
        .unwrap_or_else(|e| panic!("{e}"));
    d.enable_crisis();
    d.switches.war = true;
    d
}

fn index(w: &GameWorld, tag: &str) -> u16 {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap() as u16
}

fn ship(submerged: bool) -> ShipGroup {
    ShipGroup {
        count: 10,
        tonnage: Fixed::from_int(1000),
        gun: Fixed::ONE,
        torpedo: Fixed::ONE,
        asw: Fixed::ZERO,
        anti_air: Fixed::ZERO,
        air: Fixed::ZERO,
        aircraft: 0,
        submerged,
    }
}

/// The rule by parts: weaker with submarines, they raid at the enemy's gateway; its trade cut,
/// the surface escorts at its own; neither, the natural rule for all.
#[test]
fn the_parts_of_the_ai_navy() {
    let d = data(true);
    let mut w = d.new_world();
    let (ita, gbr) = (index(&w, "ITA"), index(&w, "GBR"));
    let n = vec![(0, ship(false)), (1, ship(true))];
    let mut gate = |c: u16| Some(if c == ita { 7 } else { 9 });
    // Not weaker, trade open: the natural rule for every ship.
    let p = ai_parts(&w, ita, &n, None, &mut gate);
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].1, FleetMission::Natural);
    assert_eq!(p[0].0.len(), 2);
    // Weaker: the submarines raid Britain at its gateway, the surface stays natural.
    let p = ai_parts(&w, ita, &n, Some((gbr, 9)), &mut gate);
    assert_eq!(
        p[0].1,
        FleetMission::AttackTrade {
            zone: 9,
            enemy: gbr
        }
    );
    assert!(p[0].0.iter().all(|(_, g)| g.submerged));
    assert_eq!(p[1].1, FleetMission::Natural);
    // Its trade cut: the surface escorts at its own gateway.
    w.war.sea.cut = vec![(ita.min(gbr), ita.max(gbr))];
    let p = ai_parts(&w, ita, &n, Some((gbr, 9)), &mut gate);
    assert_eq!(p[1].1, FleetMission::Escort { zone: 7 });
    // No raid (without submarines, or no zone cuts): the surface escorts.
    let p = ai_parts(&w, ita, &n[..1], None, &mut gate);
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].1, FleetMission::Escort { zone: 7 });
}

/// Britain, played, at war with Italy: with the switch, Italy (weaker on the surface) raids
/// Britain's trade with its submarines and Britain's pairs are cut by Italy; off, Italy stays home.
#[test]
fn the_weaker_ai_raids_the_trade() {
    let run = |on: bool| -> (bool, usize) {
        let d = data(on);
        let mut s = Session::new(
            d.new_world(),
            1925,
            Date::new(1925, 1, 1),
            2,
            Some(d.rules()),
        );
        s.submit(GameCommand::ChoosePlayer { tag: "GBR".into() });
        s.sim.run_until(Date::new(1925, 3, 2));
        s.submit(GameCommand::Demand {
            tag: "GBR".into(),
            target: "ITA".into(),
            demand: Proposal {
                side_a: vec!["GBR".into()],
                side_b: vec!["ITA".into()],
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
            tag: "GBR".into(),
            crisis: id,
            war: true,
        });
        s.sim.run_until(Date::new(1925, 5, 4));
        let w = s.world();
        let (ita, gbr) = (index(w, "ITA"), index(w, "GBR"));
        println!("on {on}: fleets {:?}", w.war.sea.fleets);
        let raids = w.war.sea.blockades.contains(&(ita, gbr));
        let cut = w
            .war
            .sea
            .cut
            .iter()
            .filter(|(a, b)| *a == gbr || *b == gbr)
            .count();
        (raids, cut)
    };
    let (off, on) = (run(false), run(true));
    println!("Italy raids Britain, Britain's pairs cut: off {off:?}, on {on:?}");
    assert!(!off.0);
    assert!(on.0, "Italy's submarines raid");
    assert!(on.1 > off.1, "Britain's trade cut");
}
