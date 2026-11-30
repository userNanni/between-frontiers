//! The armies of 1925 that `forces.ron` leaves out, from the COW's `milper` (switch
//! `forces_1925_minor`, off; `data/local/forces_minor.ron`, written on the machine from
//! `BF_COW_DIR` by `tools/war/forces_minor_1925.py` and never committed: the Correlates of War's
//! terms forbid redistribution). Without the file these tests say so and pass.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::game::GameWorld;

fn data(rules: &str) -> GameData {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    GameData::load_with(&root, rules).unwrap_or_else(|e| panic!("{e}"))
}

fn local(name: &str) -> Option<String> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/local")
        .join(name);
    let text = std::fs::read_to_string(&p).ok();
    if text.is_none() {
        println!(
            "{} missing: run tools/war/{}",
            p.display(),
            name.replace(".ron", "_1925.py")
        );
    }
    text
}

/// The men of each army of the local file: (tag, men), from its rows.
fn file_men(text: &str) -> Vec<(String, i64)> {
    let mut out: Vec<(String, i64)> = Vec::new();
    for line in text.lines() {
        if let Some(t) = line.trim().strip_prefix("(tag: \"") {
            out.push((t[..3].to_owned(), 0));
        } else if let (Some(last), Some(i)) = (out.last_mut(), line.find("count: ")) {
            let n: String = line[i + 7..]
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            last.1 += n.parse::<i64>().unwrap_or(0);
        }
    }
    out
}

fn men(d: &GameData, w: &GameWorld, tag: &str) -> i64 {
    let mil = d.rules().war.unwrap().0;
    let i = w.countries.iter().position(|(_, c)| c.tag == tag).unwrap();
    w.war.countries[i]
        .formations
        .iter()
        .map(|f| bf_sim::war::state::men(&mil, f))
        .sum()
}

/// Off, the armies of the local file have no men; on, each has the men of its rows, and the
/// countries forces.ron has keep theirs. Panama (no army after 1904) and the countries the COW
/// does not count in 1925 stay out.
#[test]
fn the_armies_left_out_come_from_the_file() {
    let Some(text) = local("forces_minor.ron") else {
        return;
    };
    let (off, on) = (data(""), data("forces_1925_minor"));
    let (w0, w1) = (off.new_world(), on.new_world());
    let rows = file_men(&text);
    assert!(rows.len() > 10, "{rows:?}");
    for (tag, n) in &rows {
        assert_eq!(men(&off, &w0, tag), 0, "{tag} off");
        assert_eq!(men(&on, &w1, tag), *n, "{tag} on");
    }
    for tag in ["FRA", "CHL", "GER"] {
        assert_eq!(men(&off, &w0, tag), men(&on, &w1, tag), "{tag}");
    }
    for tag in ["PAN", "TIB", "EGY"] {
        assert_eq!(men(&on, &w1, tag), 0, "{tag}");
    }
}

/// With the quality of 1925 too, their equipment is the COW's expenditure per man.
#[test]
fn their_quality_is_read_with_the_switch() {
    if local("forces_minor.ron").is_none() || local("forces_quality.ron").is_none() {
        return;
    }
    let d = data("forces_1925_minor,forces_1925_quality");
    let w = d.new_world();
    let i = w
        .countries
        .iter()
        .position(|(_, c)| c.tag == "NIC")
        .unwrap();
    let mil = d.rules().war.unwrap().0;
    let f = &w.war.countries[i].formations[0];
    let spec = mil.spec(f.unit, f.generation as usize);
    let have: laplace_schelling::Fixed = f.equipment.iter().map(|e| e.1).sum();
    let full: laplace_schelling::Fixed = spec.equipment.iter().map(|e| e.1 * f.elements).sum();
    // Nicaragua: at the floor of the rule (200 per mille).
    assert!(have < full.mul_ratio(300, 1000), "{have:?} of {full:?}");
}

/// Ethiopia from 1925 to 1960, without and with its army (the diagnostic of 2026-11-28): each
/// year the investment pool, the bond rate, the debt, the treasury, the military goods room, the
/// private and public works in the queue, and the industry's levels. Run in the slot:
/// `bf-cargo test --release -p bf-sim --test forces_1925_minor -- --ignored ethiopia --nocapture`.
#[test]
#[ignore]
fn ethiopia_year_by_year() {
    use bf_sim::game::Session;
    use laplace_schelling::Date;
    // Both worlds loaded first: the data are read from the checkout at the start only.
    let both = [(false, data("")), (true, data("forces_1925_minor"))];
    let mut lines: Vec<Vec<String>> = Vec::new();
    for (on, d) in both {
        let mut s = Session::new(
            d.new_world(),
            1925,
            Date::new(1925, 1, 1),
            2,
            Some(d.rules()),
        );
        let eth = s
            .world()
            .countries
            .iter()
            .position(|(_, c)| c.tag == "ETH")
            .unwrap();
        let cat = d.catalogue.clone();
        let mut out = Vec::new();
        for y in 1926..=1960 {
            s.sim.run_until(Date::new(y, 1, 8));
            let w = s.world();
            let m = &w.econ.markets[eth];
            let g = m.gdp_last_year.to_f64_lossy().max(1.0);
            let room =
                bf_sim::econ::public::military_room(m, &cat).to_f64_lossy() * 52.0 / g * 100.0;
            let (mut private, mut public) = (0usize, 0usize);
            for p in &m.queue {
                if p.public {
                    public += 1;
                } else {
                    private += 1;
                }
            }
            let industry: i64 = w
                .econ
                .regions
                .iter()
                .filter(|r| r.market as usize == eth)
                .flat_map(|r| r.plants.iter())
                .filter(|p| cat.buildings[p.kind as usize].group != "agriculture")
                .map(|p| p.levels)
                .sum();
            out.push(format!(
                "{y} {}: pool {:.1}% bond {:.1} debt {:.1}% treasury {:.1}% milroom {:.1}% queue priv {private} pub {public} non-farm levels {industry}",
                if on { "on " } else { "off" },
                m.pool.to_f64_lossy() / g * 100.0,
                m.money.bond_rate.to_f64_lossy(),
                m.money.total_debt().to_f64_lossy() / g * 100.0,
                m.treasury.to_f64_lossy() / g * 100.0,
                room,
            ));
        }
        lines.push(out);
    }
    for (a, b) in lines[0].iter().zip(&lines[1]) {
        println!("{a}\n{b}");
    }
}

/// The test of the suspicion (2026-11-28): Ethiopia without forces, with its 5,000 men, and with
/// them and its military ceiling at zero (the D3 lever). Each year: the military goods ordered,
/// bought and imported (share of GDP), the pool, the private works and the non-farm levels.
#[test]
#[ignore]
fn ethiopia_military_leak() {
    use bf_sim::game::Session;
    use laplace_schelling::Date;
    let runs = [
        ("no forces", data(""), false),
        ("5,000 men", data("forces_1925_minor"), false),
        ("5,000, ceiling 0", data("forces_1925_minor"), true),
    ];
    for (label, d, zero) in runs {
        let mut s = Session::new(
            d.new_world(),
            1925,
            Date::new(1925, 1, 1),
            2,
            Some(d.rules()),
        );
        let eth = s
            .world()
            .countries
            .iter()
            .position(|(_, c)| c.tag == "ETH")
            .unwrap();
        if zero {
            let w = s.sim.world_mut();
            w.levers
                .set(&mut w.econ.markets, eth, |l| l.military = Some(0));
        }
        let cat = d.catalogue.clone();
        println!("== {label}");
        for y in [1935, 1944, 1948, 1952, 1955, 1960] {
            s.sim.run_until(Date::new(y, 1, 8));
            let w = s.world();
            let m = &w.econ.markets[eth];
            let gw = (m.gdp_last_year.to_f64_lossy() / 52.0).max(1.0);
            let (mut ordered, mut bought, mut imported) = (0.0, 0.0, 0.0);
            if let Some(orders) = w.war.orders(eth) {
                for (g, q) in orders {
                    let gi = *g as usize;
                    let p = m.price[gi].to_f64_lossy();
                    let q = q.to_f64_lossy();
                    let b = q * m.buy_ratio[gi].to_f64_lossy();
                    ordered += q * p;
                    bought += b * p;
                    let demand = m.demand[gi].to_f64_lossy().max(1e-9);
                    let imp = m.net_import[gi].to_f64_lossy().max(0.0) / demand;
                    imported += b * p * imp.min(1.0);
                }
            }
            let private = m.queue.iter().filter(|p| !p.public).count();
            let levels: i64 = w
                .econ
                .regions
                .iter()
                .filter(|r| r.market as usize == eth)
                .flat_map(|r| r.plants.iter())
                .filter(|p| cat.buildings[p.kind as usize].group != "agriculture")
                .map(|p| p.levels)
                .sum();
            println!(
                "{y}: military ordered {:.2}% bought {:.2}% imported {:.2}% of GDP; pool {:.1}% bond {:.1}; private works {private}; non-farm levels {levels}",
                ordered / gw * 100.0,
                bought / gw * 100.0,
                imported / gw * 100.0,
                m.pool.to_f64_lossy() / gw / 52.0 * 100.0,
                m.money.bond_rate.to_f64_lossy(),
            );
        }
    }
}
