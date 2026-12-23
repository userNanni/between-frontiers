//! What the roundings leave out, kept for the next turn (switches `carry_tfp_rest` and
//! `carry_vital_rest`, off; docs/rounding.pt-BR.md).

use std::path::PathBuf;
use std::sync::Arc;

use bf_sim::data::GameData;
use bf_sim::econ::yearly::Yearly;
use bf_sim::game::{GameWorld, Session};
use bf_sim::save_format::{WORLD_MAGIC, decode_world, encode_world};
use laplace_schelling::hash::hash_of;
use laplace_schelling::schedule::{System, TickCtx};
use laplace_schelling::{Date, Fixed};

const BOTH: &str = "carry_tfp_rest,carry_vital_rest";

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn session(d: &GameData) -> Session {
    Session::new(
        d.new_world(),
        1925,
        Date::new(1925, 1, 1),
        2,
        Some(d.rules()),
    )
}

fn yearly(d: &GameData, tfp_rest: bool) -> Yearly {
    Yearly {
        by_level: false,
        family_hours: false,
        real_loss: false,
        tfp_rest,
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
        // The methods stay as they are: only the productivity is under test.
        gradual: true,
        scarcity: false,
        input_loss: false,
        last_plant_upkeep: false,
        farm_gap: false,
    }
}

fn january(y: &Yearly, w: &mut GameWorld, year: i32) {
    let ctx = TickCtx {
        date: Date::new(year, 1, 1),
        tick: 1,
        seed: 7,
        stream: 0,
    };
    let c = y.compute(&ctx, w);
    y.apply(&ctx, c, w);
}

fn float(x: Fixed) -> f64 {
    x.raw() as f64 / 1000.0
}

/// The yearly rule in floating point, on the world's literacy of the moment.
fn exact(w: &GameWorld, x: &[f64]) -> Vec<f64> {
    let regions = &w.econ.regions;
    let leader = x.iter().copied().fold(0.0, f64::max);
    let start = regions
        .iter()
        .map(|r| float(r.tfp_start))
        .fold(0.0, f64::max);
    regions
        .iter()
        .zip(x)
        .map(|(r, &x)| {
            let l = float(r.literacy);
            let own = if w.research.is_empty() {
                0.004 + l * 0.014
            } else {
                0.0
            };
            let standing = (float(r.tfp_start) / start).min(1.0);
            let reach = standing + (1.0 - standing) * 0.5 * l * l;
            let gap = ((leader * reach - x) / x.max(0.001)).clamp(0.0, 2.0);
            x * (1.0 + own + gap * (0.005 + l * 0.020))
        })
        .collect()
}

/// Fifty Januaries end within 0.0005 of the exact account in every region. Without the switch
/// the rounding strays from it, and years whose step is below 0.0005 leave no trace.
#[test]
fn fifty_years_meet_the_exact_account() {
    let d = data("");
    let start = d.new_world();
    for research in [true, false] {
        let mut w = start.clone();
        if !research {
            w.research = Default::default();
        }
        let (mut on, mut off) = (w.clone(), w);
        let (keep, drop) = (yearly(&d, true), yearly(&d, false));
        let mut x: Vec<f64> = on.econ.regions.iter().map(|r| float(r.tfp)).collect();
        let mut small_steps = 0;
        for year in 1926..1976 {
            let next = exact(&on, &x);
            let before: Vec<Fixed> = on.econ.regions.iter().map(|r| r.tfp).collect();
            january(&keep, &mut on, year);
            january(&drop, &mut off, year);
            for (i, r) in on.econ.regions.iter().enumerate() {
                let far = (float(r.tfp) - next[i]).abs();
                assert!(far < 0.000_501, "{year} region {i}: {far}");
                // A step of less than half a thousandth that shows up in the year it is due.
                let step = next[i] - x[i];
                if step > 0.0 && step < 0.0005 && r.tfp > before[i] {
                    small_steps += 1;
                }
            }
            x = next;
        }
        let worst = |w: &GameWorld| {
            let of = w.econ.regions.iter().zip(&x);
            of.map(|(r, x)| (float(r.tfp) - x).abs())
                .fold(0.0, f64::max)
        };
        println!(
            "research {research}: small steps {small_steps}, worst on {} off {}",
            worst(&on),
            worst(&off)
        );
        // Without research every region grows 0.4 % a year or more: no step is that small.
        assert_eq!(small_steps > 0, research);
        assert!(worst(&off) > 0.02);
        assert_eq!(on.remainders.tfp.len(), on.econ.regions.len());
        assert!(off.remainders.is_empty());
    }
}

/// Off, nothing is kept; on, each switch fills its own list, and stopping to save in the middle
/// of the year changes nothing.
#[test]
fn a_save_keeps_the_remainders() {
    let (middle, end) = (Date::new(1926, 3, 20), Date::new(1927, 2, 1));
    let d = data("");
    let mut s = session(&d);
    s.sim.run_until(Date::new(1926, 1, 20));
    assert!(s.world().remainders.is_empty());

    let d = data(BOTH);
    let mut s = session(&d);
    s.sim.run_until(middle);
    let w = s.world().clone();
    let n = w.econ.regions.len();
    assert_eq!((w.remainders.tfp.len(), w.remainders.vital.len()), (n, n));
    assert!(w.remainders.tfp.iter().any(|x| *x != 0));
    assert!(
        w.remainders
            .tfp
            .iter()
            .all(|x| (-500_000..=500_000).contains(x))
    );
    let back = decode_world(&encode_world(&w, None).unwrap()).unwrap();
    assert_eq!(back.remainders, w.remainders);
    let mut other = w.clone();
    other.remainders.vital[0].deaths[3] ^= 1;
    assert_ne!(hash_of(&other), hash_of(&w));

    let bytes = s.save("test", "remainders").unwrap();
    let mut again = Session::load(&bytes, 2, Some(d.rules())).unwrap();
    s.sim.run_until(end);
    again.sim.run_until(end);
    assert_eq!(again.state_hash(), s.state_hash());
}

/// A version 89 save has no remainders: they start from zero.
#[test]
fn a_save_of_89_opens() {
    let w = data("").new_world();
    let mut b = encode_world(&w, None).unwrap();
    assert_eq!([b.pop(), b.pop()], [Some(0); 2]);
    let at = WORLD_MAGIC.len();
    b[at..at + 4].copy_from_slice(&89u32.to_le_bytes());
    let old = decode_world(&b).unwrap();
    assert_eq!(old, w);
    assert!(old.remainders.is_empty());
}
