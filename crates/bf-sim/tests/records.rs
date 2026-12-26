//! What the world keeps only to be shown (`GameWorld::records`; docs/saves.pt-BR.md, "Registros
//! para a tela"), in the rules of the RD1 profile: every monthly part is written, a save keeps
//! it, and neither the hash nor the game sees it.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use bf_sim::save_format::{decode_world, encode_world};
use laplace_schelling::hash::hash_of;
use laplace_schelling::{Date, Fixed};

#[test]
fn they_fill_by_the_month_and_nothing_reads_them() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let rd1 = GameData::profile(&root.join("data"), "rd1").unwrap_or_else(|e| panic!("{e}"));
    // And capital across borders, which the profile leaves out.
    let rules = format!("{rd1},foreign_flow,capital_by_gap,capital_local_payout,history_agendas");
    let d = GameData::load_with(&root, &rules).unwrap_or_else(|e| panic!("{e}"));
    let session = |w: GameWorld, from: Date| Session::new(w, 1925, from, 2, Some(d.rules()));
    let mut s = session(d.new_world(), Date::new(1925, 1, 1));
    let until = Date::new(1925, 4, 10);
    s.sim.run_until(until);
    let w = s.world();
    let r = &w.records;
    let (markets, regions) = (w.econ.markets.len(), w.econ.regions.len());

    // The armies of January, the levels of each month and what each market's fear came from.
    let [army] = &r.armies[..] else {
        panic!("one January: {}", r.armies.len());
    };
    assert_eq!(army.year, 1925);
    let usa = w.country_by_tag("USA").unwrap().index();
    assert!(army.men[usa] > 100_000, "{}", army.men[usa]);
    let months: Vec<_> = r.levels.iter().map(|l| (l.year, l.month)).collect();
    assert_eq!(months, [1, 2, 3, 4].map(|m| (1925, m)));
    let now = &w.confidence.markets[usa];
    let last = r.levels.last().unwrap().levels[usa];
    assert_eq!(last.map(i32::from), [now.investor, now.bank, now.household]);
    assert_eq!(r.contagion.len(), markets);
    assert!(r.contagion.iter().flatten().all(|&(_, taken)| taken < 0));

    // The agendas of 1925 already held at the first reading.
    let active = d
        .rules()
        .recorded_agendas
        .expect("history_agendas")
        .active(w);
    println!("{} agendas, {:?}", active.len(), r.agendas);
    assert!(r.read_agendas);

    // The people the empty places called, and the money that left.
    assert_eq!(r.by_vacancy.len(), regions);
    assert!(r.by_vacancy.iter().all(|&n| n >= 0));
    assert_eq!((r.outflows.len(), r.rooms.len()), (markets, markets));
    let sum = |f: fn(&bf_sim::records::Outflow) -> Fixed| {
        r.outflows.iter().map(f).fold(Fixed::ZERO, |a, b| a + b)
    };
    let used = r.rooms.iter().fold(Fixed::ZERO, |a, x| a + x.used);
    assert_eq!(sum(|o| o.sent) + sum(|o| o.from_kept), used);
    println!(
        "offered {}, sent {}, called {}",
        sum(|o| o.offered),
        sum(|o| o.sent),
        r.by_vacancy.iter().sum::<i64>()
    );
    for o in &r.outflows {
        assert!(o.sent <= o.offered, "{o:?}");
        assert_eq!(o.sites > 0, o.best_return > Fixed::ZERO, "{o:?}");
    }
    for x in &r.rooms {
        assert!(x.used <= x.ceiling, "{x:?}");
    }

    // A save keeps them, and the world runs the same without them.
    let bytes = encode_world(w, None).unwrap();
    let kept = decode_world(&bytes).unwrap();
    assert_eq!(kept.records, *r);
    let mut bare = kept.clone();
    bare.records = Default::default();
    assert_eq!(hash_of(&bare), hash_of(&kept));
    let end = Date::new(1925, 6, 10);
    let run = |w: GameWorld| {
        let mut s = session(w, until);
        s.sim.run_until(end);
        s.state_hash()
    };
    let (a, b) = (run(kept), run(bare));
    assert_eq!(a, b);
}
