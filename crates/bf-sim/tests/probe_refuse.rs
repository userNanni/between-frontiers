//! STUDY PROBE (not to merge): the metropole's account at each demand of independence, and the
//! colony's full value (FN20b terms) beside the tribute the account counts.
//! `BF_RULES=<profile> cargo test --release -p bf-sim --test probe_refuse -- --ignored --nocapture`

use std::path::PathBuf;

use bf_sim::borders::independence::{account, colony_terms, material, stances};
use bf_sim::data::GameData;
use bf_sim::game::Session;
use laplace_schelling::{Date, Fixed};

#[test]
#[ignore]
fn probe_refuse() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let d = GameData::load(&root).unwrap();
    let rules = d.rules();
    let setup = rules.independence.clone().expect("independence on");
    let mut s = Session::new(d.new_world(), 1925, Date::new(1925, 1, 1), 4, Some(rules));
    let f = |x: Fixed| x.to_f64_lossy();
    let mark = setup.rules.demand;
    let mut seen = std::collections::BTreeSet::new();
    for year in 1926..=1990 {
        // The day before the yearly answer (2 January).
        s.sim.run_until(Date::new(year, 1, 1));
        let w = s.world();
        let stance = stances(&setup.rules, w);
        for u in &w.independence.units {
            if u.mobilized < mark || !seen.insert(u.key.clone()) {
                continue;
            }
            let o = usize::from(u.owner);
            let m = material(&setup, w, o, &stance, year);
            let (acc, _) = account(&setup, w, u, &stance, m);
            let gdp = {
                let mk = &w.econ.markets[o];
                if mk.gdp_last_year > Fixed::ZERO {
                    mk.gdp_last_year
                } else {
                    mk.gdp_running
                }
            };
            let t = colony_terms(&setup.cat, w, o, &u.regions, 300, None);
            let full = (t.tribute + t.trade + t.capital + t.settlers) / gdp;
            println!(
                "{year} {} of {}: mobilized {} | value (tribute) {:.4} | full value {:.4} (trade {:.4} capital {:.4} settlers {:.4}) | cost {:.4} = legitimacy {:.4} + international {:.4} + material {:.4} | {}",
                u.key,
                w.countries
                    .iter()
                    .nth(o)
                    .map_or("?", |(_, c)| c.tag.as_str()),
                u.mobilized,
                f(acc.value),
                f(full),
                f(t.trade / gdp),
                f(t.capital / gdp),
                f(t.settlers / gdp),
                f(acc.cost()),
                f(acc.legitimacy),
                f(acc.international),
                f(acc.material),
                if acc.cost() <= acc.value {
                    "refuse"
                } else if acc.cost() <= full {
                    "refuse with the full value"
                } else {
                    "concede either way"
                }
            );
        }
    }
}
