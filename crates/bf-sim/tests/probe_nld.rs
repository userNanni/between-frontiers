//! STUDY PROBE (not to merge): the Dutch metropole in the weeks around Indonesia's secession.
//! `BF_RULES=<profile> PROBE_SAVE=<path> cargo test --release -p bf-sim --test probe_nld -- --ignored --nocapture`

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::Session;
use laplace_schelling::{Date, Fixed};

#[test]
#[ignore]
fn probe_nld() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = GameData::load(&root).unwrap();
    let path = std::env::var("PROBE_SAVE").unwrap();
    let mut s = if let Ok(bytes) = std::fs::read(&path) {
        Session::load(&bytes, 4, Some(d.rules())).unwrap()
    } else {
        let mut s = Session::new(
            d.new_world(),
            1925,
            Date::new(1925, 1, 1),
            4,
            Some(d.rules()),
        );
        s.sim.run_until(Date::new(1994, 11, 1));
        std::fs::write(&path, s.save("probe", "").unwrap()).unwrap();
        s
    };
    let f = |x: Fixed| x.to_f64_lossy();
    let cat = &d.catalogue;
    let mut before: Option<Vec<(f64, f64, f64)>> = None;
    let mut day = s.sim.clock().date;
    while day < Date::new(1995, 4, 1) {
        day = Date::from_days(day.to_days() + 7);
        s.sim.run_until(day);
        let w = s.world();
        let Some(nld) = w.countries.iter().position(|(_, c)| c.tag == "NLD") else {
            continue;
        };
        let m = &w.econ.markets[nld];
        let (mut inc, mut emp, mut size, mut util, mut lv) = (0.0, 0i64, 0i64, 0.0, 0i64);
        let mut col = 0i64;
        for r in &w.econ.regions {
            if usize::from(r.market) != nld {
                continue;
            }
            if r.colony {
                col += r.population();
                continue;
            }
            inc += r.pops.iter().map(|p| f(p.income)).sum::<f64>();
            emp += r.pops.iter().map(|p| p.employed).sum::<i64>();
            size += r.pops.iter().map(|p| p.size).sum::<i64>();
            for p in &r.plants {
                util += f(p.utilization) * p.levels as f64;
                lv += p.levels;
            }
        }
        println!(
            "{} metro income {:.3e} employed {} of {} plant util {:.3} colony pop in market {}",
            day,
            inc,
            emp,
            size,
            util / lv.max(1) as f64,
            col
        );
        let goods: Vec<(f64, f64, f64)> = (0..cat.goods.len())
            .map(|g| (f(m.price[g]), f(m.supply[g]), f(m.demand[g])))
            .collect();
        if day == Date::new(1995, 1, 31) && before.is_some() {
            let b = before.take().unwrap();
            let mut rows: Vec<(f64, usize)> = (0..goods.len())
                .map(|g| ((goods[g].0 * goods[g].1 - b[g].0 * b[g].1), g))
                .collect();
            rows.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
            println!(
                "  goods with the largest fall of supply value (price × supply), before → after:"
            );
            for (dv, g) in rows.iter().take(15) {
                let (p0, s0, d0) = b[*g];
                let (p1, s1, d1) = goods[*g];
                println!(
                    "  {:<22} value {:+.3e}  price {:.1}→{:.1}  supply {:.3e}→{:.3e}  demand {:.3e}→{:.3e} sell {:.2}",
                    cat.goods[*g].key,
                    dv,
                    p0,
                    p1,
                    s0,
                    s1,
                    d0,
                    d1,
                    f(m.sell_ratio[*g])
                );
            }
        }
        if day == Date::new(1994, 12, 27) {
            before = Some(goods);
        }
    }
}
