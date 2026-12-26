//! OF1, the trades of 1925 (switches `bank_output_by_census`, `shop_staff_by_census`,
//! `farm_productivity_seed`, `jobs_beyond_town_room` and `farm_gap_closes`, all off;
//! docs/trades-1925.pt-BR.md, "As chaves da OF1").

use std::path::PathBuf;
use std::sync::Arc;

use bf_sim::data::GameData;
use bf_sim::econ::prof;
use bf_sim::econ::yearly::Yearly;
use bf_sim::game::GameWorld;
use bf_sim::save_format::{WORLD_MAGIC, WORLD_VERSION, decode_world, encode_world};
use laplace_schelling::schedule::{System, TickCtx};
use laplace_schelling::{Date, Fixed};

const SEED: &str = "farm_productivity_seed,jobs_beyond_town_room";

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn yearly(d: &GameData, farm_gap: bool) -> Yearly {
    Yearly {
        by_level: false,
        tractor: false,
        bank_borders: None,
        family_hours: false,
        real_loss: false,
        if_sold: false,
        cat: Arc::clone(&d.catalogue),
        tree: None,
        wage_floor: false,
        foreign_contract: false,
        media: None,
        fixed_methods: false,
        loop_fix: false,
        fear_keeps: false,
        dividend: None,
        own_input: false,
        gradual: false,
        scarcity: false,
        input_loss: false,
        last_plant_upkeep: false,
        farm_gap,
        taxes_climb_back: false,
        taxes_come_down: false,
        hand_farms: false,
    }
}

/// Weekly output of `good` and the clerks and labourers of a level of `building.method`.
fn level(d: &GameData, building: &str, method: &str, good: &str) -> (Fixed, i64, i64, i64) {
    let cat = &d.catalogue;
    let b = cat.buildings.iter().find(|b| b.key == building).unwrap();
    let m = b.methods.iter().find(|m| m.key == method).unwrap();
    let g = cat.good(good).unwrap();
    let staff = |p: usize| {
        let of = m.jobs.iter().filter(|(q, _)| usize::from(*q) == p);
        of.map(|(_, n)| *n).sum()
    };
    let out = m.outputs.iter().find(|(x, _)| *x == g).unwrap().1;
    (out, staff(prof::CLERK), staff(prof::LABORER), m.workers)
}

/// Each switch changes its own methods and nothing else in the catalogue.
#[test]
fn the_catalogue_changes_only_under_its_switch() {
    let (off, banks, shops) = (
        data(""),
        data("bank_output_by_census"),
        data("shop_staff_by_census"),
    );
    for method in ["ledger_banking", "computerized_banking"] {
        let (a, b) = (
            level(&off, "bank", method, "finance"),
            level(&banks, "bank", method, "finance"),
        );
        let ratio = (b.0 / a.0).to_f64_lossy();
        assert!((ratio - 6.0).abs() < 1e-3, "{method}: {ratio}");
        assert_eq!((a.1, a.2, a.3), (b.1, b.2, b.3), "the staff stays");
        assert_eq!(a, level(&shops, "bank", method, "finance"));
    }
    for (method, clerks) in [("shops", 700), ("department_stores", 650)] {
        let (a, b) = (
            level(&off, "trade_center", method, "services"),
            level(&shops, "trade_center", method, "services"),
        );
        assert_eq!(a.1, clerks);
        assert_eq!(b.1, clerks / 2);
        assert_eq!((a.0, a.3), (b.0, b.3), "the output and the staff in all");
        assert_eq!(a, level(&banks, "trade_center", method, "services"));
    }
}

/// Without the seed no farm has a productivity of its own, no plant is changing method, no law
/// waits for the years, nobody is counted as laid off and no share has a price or mood and no rounding, ended claim, tension, rearmament, land's pay, training, rivalry or custom is kept, so the save's last
/// fields are empty: a save of version 82, 83, 84, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108 or 109, which lacks some of them, opens as the same world.
#[test]
fn saves_of_82_to_109_open_in_110() {
    let w = data("").new_world();
    assert!(w.farms.is_empty() && w.switching.is_empty() && w.livelihood.is_empty());
    assert!(w.farm_pay.is_empty());
    assert!(w.farm_land.is_empty() && w.monuments.is_empty() && w.tractors.is_empty());
    assert!(
        w.shares.is_empty()
            && w.mood.is_empty()
            && w.remainders.is_empty()
            && w.claim_memory.is_empty()
            && w.agenda_tension.is_empty()
            && w.rearmament.is_empty()
            && w.training.is_empty()
            && w.rivalry.is_empty()
            && w.family_custom.is_empty()
    );
    let mut b = encode_world(&w, None).unwrap();
    let at = WORLD_MAGIC.len();
    assert_eq!(b[at..at + 4], WORLD_VERSION.to_le_bytes());
    // Before the records, whose thirteen parts are empty.
    assert!(w.records.is_empty());
    for _ in 0..13 {
        assert_eq!(b.pop(), Some(0), "the empty records");
    }
    b[at..at + 4].copy_from_slice(&109u32.to_le_bytes());
    assert_eq!(decode_world(&b).unwrap(), w);
    // Before the levels of mobilization.
    assert!(w.mobilization.is_empty());
    assert_eq!(b.pop(), Some(0), "the empty levels of mobilization");
    b[at..at + 4].copy_from_slice(&108u32.to_le_bytes());
    assert_eq!(decode_world(&b).unwrap(), w);
    // Before the treasury folder, whose levers are variants at the end.
    b[at..at + 4].copy_from_slice(&107u32.to_le_bytes());
    assert_eq!(decode_world(&b).unwrap(), w);
    // Before the productivity of industry and of services.
    assert!(w.sectors.is_empty());
    assert_eq!(b.pop(), Some(0), "the empty sectors");
    b[at..at + 4].copy_from_slice(&106u32.to_le_bytes());
    assert_eq!(decode_world(&b).unwrap(), w);
    // Before the defence, research and works folders, whose levers, motives and act are variants
    // at the end.
    for old in [105u32, 104, 103] {
        b[at..at + 4].copy_from_slice(&old.to_le_bytes());
        assert_eq!(decode_world(&b).unwrap(), w);
    }
    // Before the life of 1925.
    assert!(w.life_start.is_empty());
    assert_eq!(b.pop(), Some(0), "the empty life of 1925");
    for old in [102u32, 101] {
        b[at..at + 4].copy_from_slice(&old.to_le_bytes());
        assert_eq!(decode_world(&b).unwrap(), w);
    }
    // Before the folders of the government, whose five parts are empty.
    assert!(w.delegation.is_empty());
    for _ in 0..5 {
        assert_eq!(b.pop(), Some(0), "the empty folders");
    }
    b[at..at + 4].copy_from_slice(&100u32.to_le_bytes());
    assert_eq!(decode_world(&b).unwrap(), w);
    for old in [
        99u32, 98, 97, 96, 95, 94, 93, 92, 91, 90, 89, 88, 87, 86, 84, 83, 82,
    ] {
        assert_eq!(b.pop(), Some(0), "the empty field after {old}");
        b[at..at + 4].copy_from_slice(&old.to_le_bytes());
        assert_eq!(decode_world(&b).unwrap(), w);
    }
}

fn copies_agree(w: &GameWorld) {
    let own: Vec<Fixed> = w.econ.regions.iter().map(|r| r.farm_tfp).collect();
    assert_eq!(w.farms.own, own);
}

/// The seed holds back the farms of Italy, and the regions get their copies back from the save.
#[test]
fn the_seed_survives_a_save() {
    let w = data(SEED).new_world();
    copies_agree(&w);
    let ita = w.country_by_tag("ITA").unwrap().index();
    let mut own = w
        .econ
        .regions
        .iter()
        .filter(|r| r.market as usize == ita && !r.colony);
    let gap = own.next().unwrap().farm_tfp;
    assert!(gap > Fixed::ZERO && gap < Fixed::ONE, "{gap:?}");
    assert_eq!(decode_world(&encode_world(&w, None).unwrap()).unwrap(), w);
}

/// The jobs of the United States stop being cut by the roof of its states.
#[test]
fn the_roof_only_spreads_the_jobs() {
    let jobs = |rules: &str| -> i64 {
        let w = data(rules).new_world();
        let usa = w.country_by_tag("USA").unwrap().index();
        let own = w.econ.regions.iter().filter(|r| r.market as usize == usa);
        own.flat_map(|r| &r.pops).map(|p| p.employed).sum()
    };
    let (off, on) = (jobs(""), jobs("jobs_beyond_town_room"));
    assert!(on > off, "{on} against {off}");
}

/// The gap of 1925 stays without `farm_gap_closes`. With it, it only narrows, by at most a
/// twentieth a year and only where some farm works with machines or fertilizer; a farm ahead of
/// the rest of its economy stays where it was.
#[test]
fn the_gap_closes_with_modern_farms() {
    let d = data(SEED);
    let january = |farm_gap: bool| {
        let mut w = d.new_world();
        let y = yearly(&d, farm_gap);
        let ctx = TickCtx {
            date: Date::new(1926, 1, 1),
            tick: 365,
            seed: 7,
            stream: 0,
        };
        let c = y.compute(&ctx, &w);
        y.apply(&ctx, c, &mut w);
        copies_agree(&w);
        w
    };
    let start = d.new_world().farms.own;
    assert_eq!(january(false).farms.own, start);
    let w = january(true);
    let cat = &d.catalogue;
    let bought = [
        cat.good("machinery").unwrap(),
        cat.good("fertilizer").unwrap(),
    ];
    let (mut moved, mut still) = (0, 0);
    for ((r, was), now) in w.econ.regions.iter().zip(&start).zip(&w.farms.own) {
        let modern = r.plants.iter().any(|p| {
            let b = &cat.buildings[usize::from(p.kind)];
            let inputs = &b.methods[usize::from(p.method)].inputs;
            b.farm.is_some() && p.levels > 0 && inputs.iter().any(|(g, _)| bought.contains(g))
        });
        if *was < Fixed::ONE && modern {
            let step = (*now - *was).to_f64_lossy();
            let gap = (Fixed::ONE - *was).to_f64_lossy();
            assert!(step >= 0.0 && step <= gap * 0.05 + 1e-6, "{step} of {gap}");
            moved += usize::from(step > 0.0);
        } else {
            assert_eq!(now, was);
            still += 1;
        }
    }
    assert!(moved > 0 && still > 0, "{moved} moved, {still} stayed");
}
