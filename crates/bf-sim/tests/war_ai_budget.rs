//! The AI's military budget by the threat (switch `ai_budget`, the owner's IA5): a country
//! without a player fixes its military goods as a share of GDP, its forces' upkeep plus a part
//! that grows with the threat in peace and with the war's support at war, through the levers the
//! player has (D3, and D5 at war). The money comes from the rules already there.

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::prof;
use bf_sim::game::{GameCommand, GameWorld, Session};
use bf_sim::treaty::{Clause, ClauseKind, Proposal, Side};
use bf_sim::war::budget::{AiBudget, Plan};
use laplace_schelling::{Date, Fixed};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn data(on: bool) -> GameData {
    let rules = if on { "ai_budget" } else { "" };
    GameData::load_with(&root(), rules).unwrap_or_else(|e| panic!("{e}"))
}

/// With the war on land, the overrun and collapse rules off so the war goes on a year.
fn data_at_war(on: bool) -> GameData {
    let mut d = data(on);
    d.enable_crisis();
    d.switches.war = true;
    if let Some(c) = d.war.as_mut().and_then(|w| w.conduct.as_mut()) {
        c.support.overrun = 2000;
        c.support.capital_overrun = 2000;
        c.support.collapse = 0;
        c.support.peace = 0;
    }
    d
}

fn index(w: &GameWorld, tag: &str) -> usize {
    w.countries.iter().position(|(_, c)| c.tag == tag).unwrap()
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

/// The military room over GDP a year, of one market or of the world.
fn military(d: &GameData, w: &GameWorld, ci: Option<usize>) -> f64 {
    let (mut room, mut gdp) = (0.0, 0.0);
    for (i, m) in w.econ.markets.iter().enumerate() {
        if ci.is_some_and(|c| c != i) {
            continue;
        }
        room += bf_sim::econ::public::military_room(m, &d.catalogue).to_f64_lossy() * 52.0;
        gdp += m.gdp_last_year.to_f64_lossy();
    }
    room / gdp.max(1.0)
}

/// The military goods the forces bought this week (orders met at their prices).
fn bought(w: &GameWorld, ci: usize) -> f64 {
    let m = &w.econ.markets[ci];
    w.war.orders(ci).map_or(0.0, |o| {
        o.iter()
            .map(|(g, q)| (*q * m.buy_ratio[*g as usize] * m.price[*g as usize]).to_f64_lossy())
            .sum()
    })
}

fn budget(d: &GameData) -> AiBudget {
    let r = d.rules();
    let (mil, peace) = r.war.clone().unwrap();
    AiBudget {
        setup: r.ai_budget.clone().expect("ai_budget on"),
        mil,
        peace,
        cat: r.catalogue.clone(),
        communities: r.communities.clone(),
        combat: r.fight.is_some(),
    }
}

fn plans(d: &GameData, w: &GameWorld, year: i32) -> Vec<Plan> {
    budget(d).plans(w, year)
}

#[test]
fn off_there_is_no_budget_system() {
    let d = data(false);
    assert!(d.rules().ai_budget.is_none());
    let d = data(true);
    assert!(
        d.rules().ai_budget.is_some(),
        "the switch loads the relations it reads"
    );
}

/// In peace the AI spends its forces' upkeep plus a part of the threat, and no more than the
/// peace ceiling: the world's military goods fall from the basket's share to near the floors.
#[test]
fn in_peace_the_budget_is_the_floor_and_the_threat() {
    let (off, on) = (data(false), data(true));
    let mut s_off = session(&off);
    let mut s_on = session(&on);
    s_off.sim.run_until(Date::new(1925, 2, 1));
    s_on.sim.run_until(Date::new(1925, 2, 1));
    let w = s_on.world();
    let ps = plans(&on, w, 1925);
    assert!(ps.len() > 40, "{} plans", ps.len());
    let rule = on.rules().war.unwrap().1.ai_budget.clone().unwrap();
    let cap = Fixed::from_ratio(i64::from(rule.peace_cap), 1000);
    for p in &ps {
        assert!(!p.at_war);
        assert!(p.target >= p.floor && p.target <= p.floor + cap, "{p:?}");
        let l = w.levers.of(usize::from(p.country));
        assert!(l.military.is_some(), "{p:?}");
        assert_eq!(l.deficit_cap, None, "no deficit cap in peace: {p:?}");
    }
    // The levers carry the plan of the month before: what the room gives is what was fixed.
    let fixed: Vec<&Plan> = ps.iter().filter(|p| !p.credit).collect();
    for p in ps.iter().filter(|p| p.credit).take(8) {
        let m = &w.econ.markets[usize::from(p.country)];
        println!(
            "credit: {} step {:.3} reach {:.3} austerity {:.3} levers {:?}",
            w.countries
                .iter()
                .nth(usize::from(p.country))
                .unwrap()
                .1
                .tag,
            p.step.to_f64_lossy(),
            p.reach.to_f64_lossy(),
            bf_sim::econ::public::austerity(m).to_f64_lossy(),
            p.levers
        );
    }
    assert!(
        fixed.len() > 30,
        "{} of {} without credit",
        fixed.len(),
        ps.len()
    );
    let (a, b) = (military(&off, s_off.world(), None), military(&on, w, None));
    println!(
        "February 1925, the world's military goods over GDP: {:.2} % off, {:.2} % on",
        a * 100.0,
        b * 100.0
    );
    assert!(
        b < a,
        "the budget by threat spends less than the basket's share"
    );
}

/// The Soviet Union demands Poland whole and declares, played; then the player goes to Sweden and
/// both belligerents are the AI's. In a year of war the military budget rises by the war's pace,
/// the deficit cap rises, and the money comes from debt and the central bank by their rules.
#[test]
fn a_year_of_war_is_paid_by_the_rules_of_the_debt() {
    let d = data_at_war(true);
    let mut s = session(&d);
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
    s.sim.run_until(Date::new(1925, 3, 27));
    s.submit(GameCommand::SwitchCountry { tag: "SWE".into() });
    s.sim.run_until(Date::new(1925, 3, 31));
    let w = s.world();
    let (sov, pol) = (index(w, "SOV"), index(w, "POL"));
    assert!(bf_sim::war::budget::at_war(w, sov) && bf_sim::war::budget::at_war(w, pol));
    let snap = |w: &GameWorld, ci: usize| {
        let m = &w.econ.markets[ci];
        let gdp = m.gdp_last_year.to_f64_lossy();
        let mo = &m.money;
        (
            military(&d, w, Some(ci)),
            mo.total_debt().to_f64_lossy() / gdp,
            mo.debt_bank.to_f64_lossy() / gdp,
            (mo.debt_home + mo.debt_abroad + mo.debt_fx).to_f64_lossy() / gdp,
            mo.inflation.to_f64_lossy(),
            m.treasury.to_f64_lossy() / gdp,
            mo.monetized.to_f64_lossy(),
            bought(w, ci) / (gdp / 52.0),
            m.budget.goods.to_f64_lossy() / (gdp / 52.0),
            m.budget.revenue_avg.to_f64_lossy() / (gdp / 52.0),
            w.war.orders(ci).map_or(0.0, |o| {
                o.iter()
                    .map(|(g, q)| (*q * m.price[*g as usize]).to_f64_lossy())
                    .sum::<f64>()
            }) / (gdp / 52.0),
        )
    };
    let before = [snap(w, sov), snap(w, pol)];
    let mut months = Vec::new();
    for month in 0..12 {
        let y = 1925 + (4 + month) / 12;
        let mo = (4 + month) % 12;
        s.sim.run_until(Date::new(y, mo as u8 + 1, 5));
        months.push(military(&d, s.world(), Some(sov)));
    }
    let w = s.world();
    let after = [snap(w, sov), snap(w, pol)];
    for (k, tag) in ["SOV", "POL"].iter().enumerate() {
        let (b, a) = (before[k], after[k]);
        println!(
            "{tag}: military goods {:.1} % → {:.1} % of GDP; debt {:.1} % → {:.1} % (central bank {:.1} → {:.1}, others {:.1} → {:.1}); treasury {:.1} → {:.1} %; inflation {:.1} → {:.1} %; monetized {:.2} → {:.2} points",
            b.0 * 100.0,
            a.0 * 100.0,
            b.1 * 100.0,
            a.1 * 100.0,
            b.2 * 100.0,
            a.2 * 100.0,
            b.3 * 100.0,
            a.3 * 100.0,
            b.5 * 100.0,
            a.5 * 100.0,
            b.4,
            a.4,
            b.6,
            a.6,
        );
        println!(
            "  ordered military {:.1} → {:.1} %, bought {:.1} → {:.1} %, goods spent {:.1} → {:.1} %, revenue {:.1} → {:.1} % of GDP",
            b.10 * 100.0,
            a.10 * 100.0,
            b.7 * 100.0,
            a.7 * 100.0,
            b.8 * 100.0,
            a.8 * 100.0,
            b.9 * 100.0,
            a.9 * 100.0
        );
    }
    let rule = d.rules().war.unwrap().1.ai_budget.clone().unwrap();
    let l = w.levers.of(sov);
    assert_eq!(
        l.deficit_cap,
        Some(rule.war_deficit),
        "the war raises the deficit cap"
    );
    // The war's pace: up by at most `war_step` a month (and a margin for the GDP's own change).
    let step = f64::from(rule.war_step) / 1000.0;
    for pair in months.windows(2) {
        assert!(pair[1] - pair[0] <= step * 1.25 + 0.002, "{months:?}");
    }
    assert!(
        after[0].0 > before[0].0 + 0.03,
        "the Soviet budget rises: {months:?}"
    );
    // What the forces buy rises with it, short of the budget: the market makes too few military
    // goods (the buy ratio), and what is not bought stays in the treasury. What is bought is paid
    // by the rules there were: Poland's in debt, part of it sold to the central bank.
    for k in 0..2 {
        assert!(after[k].7 > before[k].7, "{k}: the forces buy more");
        assert!(
            after[k].7 <= after[k].10 + 1e-9,
            "{k}: no more than the orders"
        );
    }
    assert!(after[1].1 > before[1].1, "Poland pays in debt");
    assert!(
        after[1].2 > before[1].2,
        "and the central bank takes part of it"
    );
    // Built with `--features saturation-count`: no arithmetic of the budget, the levers or the
    // debt hits the bounds of `Fixed` in the year of war.
    #[cfg(feature = "saturation-count")]
    {
        let all = laplace_schelling::fixed::saturation::report();
        println!("saturations: {all:#?}");
        let ours: Vec<_> = all
            .into_iter()
            .filter(|(f, ..)| {
                f.contains("budget")
                    || f.contains("levers")
                    || f.contains("money")
                    || f.contains("public")
            })
            .collect();
        assert!(ours.is_empty(), "saturated: {ours:#?}");
    }
}

/// The 1925 floor of the ten largest economies (the forces' upkeep, plus the soldiers' pay for
/// the comparison) against the Correlates of War's military spending of 1925 (`milex`, NMC v6.0,
/// `NMC-60-abridged.csv` in `BF_COW_DIR`: the COW's terms forbid redistribution, so the file stays
/// outside the repository), over the game's GDP and as shares of the ten's total. Run:
/// `BF_COW_DIR=… bf-cargo test --release -p bf-sim --test war_ai_budget -- --ignored floor --nocapture`.
#[test]
#[ignore]
fn the_floor_of_1925_against_the_cow() {
    let d = data(true);
    let w = d.new_world();
    let Some(dir) = std::env::var_os("BF_COW_DIR") else {
        println!("BF_COW_DIR unset: the comparison needs the Correlates of War's NMC v6.0 file");
        return;
    };
    let nmc = std::fs::read_to_string(std::path::Path::new(&dir).join("NMC-60-abridged.csv"))
        .expect("NMC-60-abridged.csv in BF_COW_DIR");
    // The 1925 rows, as stateabb,ccode,year,milex,milper.
    let head: Vec<&str> = nmc.lines().next().unwrap_or("").split(',').collect();
    let col = |name: &str| {
        head.iter()
            .position(|h| h.trim_matches('"') == name)
            .unwrap()
    };
    let (ab, yr, mx, mp) = (col("stateabb"), col("year"), col("milex"), col("milper"));
    let csv: String = std::iter::once("stateabb,ccode,year,milex,milper".to_owned())
        .chain(nmc.lines().skip(1).filter_map(|l| {
            let f: Vec<&str> = l.split(',').map(|x| x.trim_matches('"')).collect();
            (f.get(yr) == Some(&"1925")).then(|| format!("{},0,1925,{},{}", f[ab], f[mx], f[mp]))
        }))
        .collect::<Vec<_>>()
        .join("\n");
    fn cow(tag: &str) -> &str {
        match tag {
            "GBR" => "UKG",
            "FRA" => "FRN",
            "GER" => "GMY",
            "JAP" => "JPN",
            "SOV" => "RUS",
            "NLD" => "NTH",
            t => t,
        }
    }
    let milex = |tag: &str| -> Option<f64> {
        let tag = cow(tag);
        csv.lines()
            .skip(1)
            .map(|l| l.split(',').collect::<Vec<_>>())
            .find(|f| f[0] == tag)
            .and_then(|f| f[3].parse::<f64>().ok())
            .map(|v| v * 1000.0)
    };
    let mut by_gdp: Vec<usize> = (0..w.econ.markets.len()).collect();
    by_gdp.sort_by_key(|&i| std::cmp::Reverse(w.econ.markets[i].gdp_last_year));
    let ps = plans(&d, &w, 1925);
    let mut rows = Vec::new();
    for &ci in by_gdp.iter().take(10) {
        let tag = &w.countries.iter().nth(ci).unwrap().1.tag;
        let m = &w.econ.markets[ci];
        let gdp = m.gdp_last_year.to_f64_lossy();
        let p = ps.iter().find(|p| usize::from(p.country) == ci).unwrap();
        // The soldiers' part of the payroll, by the weighted heads of the three public trades.
        let (mut sol, mut all) = (0.0, 0.0);
        for r in w.econ.regions.iter().filter(|r| r.market as usize == ci) {
            for pi in [prof::CIVIL_SERVANT, prof::CLERGY, prof::SOLDIER] {
                let x = bf_sim::econ::WAGE_WEIGHT[pi].to_f64_lossy() * r.pops[pi].size as f64;
                all += x;
                if pi == prof::SOLDIER {
                    sol += x;
                }
            }
        }
        let pay = m.budget.payroll.to_f64_lossy() * 52.0 * sol / all.max(1.0) / gdp;
        rows.push((
            tag.clone(),
            gdp,
            p.floor.to_f64_lossy(),
            pay,
            p.target.to_f64_lossy(),
            milex(tag),
            p.threat,
        ));
    }
    let game_total: f64 = rows.iter().map(|r| (r.2 + r.3) * r.1).sum();
    let cow_total: f64 = rows.iter().filter_map(|r| r.5).sum();
    // Unit free: each country's spending over GDP relative to the United States', in the game
    // (floor and pay; target and pay) and in the COW over the game's GDP (one deflator for all).
    let us = rows.iter().find(|r| r.0 == "USA").unwrap().clone();
    let us_floor = us.2 + us.3;
    let us_target = us.4 + us.3;
    let us_cow = us.5.unwrap() / us.1;
    println!(
        "tag  GDP(bn)  floor  pay  target  threat | over the USA: floor+pay target+pay COW | share of ten: floor+pay COW"
    );
    for r in &rows {
        println!(
            "{}  {:7.1}  {:4.1} %  {:4.1} %  {:4.1} %  {:5} | {:4.1}  {:4.1}  {} | {:4.1} %  {}",
            r.0,
            r.1 / 1e9,
            r.2 * 100.0,
            r.3 * 100.0,
            r.4 * 100.0,
            r.6,
            (r.2 + r.3) / us_floor,
            (r.4 + r.3) / us_target,
            r.5.map_or(" — ".into(), |m| format!("{:4.1}", m / r.1 / us_cow)),
            (r.2 + r.3) * r.1 / game_total * 100.0,
            r.5.map_or(" — ".into(), |m| format!(
                "{:4.1} %",
                m / cow_total * 100.0
            )),
        );
    }
}

/// The cost of the month's plans (the relations' measures for every country): run alone,
/// `bf-cargo test --release -p bf-sim --test war_ai_budget -- --ignored cost --nocapture`.
#[test]
#[ignore]
fn the_cost_of_a_month() {
    let d = data(true);
    let mut s = session(&d);
    s.sim.run_until(Date::new(1926, 2, 1));
    let w = s.world();
    let b = budget(&d);
    let t = std::time::Instant::now();
    let n = 20;
    for _ in 0..n {
        std::hint::black_box(b.plans(w, 1926));
    }
    println!(
        "{:.1} ms a month",
        t.elapsed().as_secs_f64() * 1000.0 / f64::from(n)
    );
}

/// Where the money freed from military purchases goes in the United States (the open point of
/// `docs/ai.pt-BR.md`, "O que substitui a demanda militar do Estado"): every week from 1925 to
/// 1975, off and on, the goods budget the rule plans, the goods the state paid, the cash beyond
/// twice the reserve (of which the rule spends a tenth a week) and the debt. Read in the slot:
/// `bf-bench-slot bf-cargo test --release -p bf-sim --test war_ai_budget -- --ignored where_the_money --nocapture`.
#[test]
#[ignore]
fn where_the_money_goes() {
    // Both worlds loaded first: the data are read from the checkout at the start only.
    let both = [(false, data(false)), (true, data(true))];
    for (on, d) in both {
        let mut s = session(&d);
        let usa = index(s.world(), "USA");
        // (planned, paid, excess cash at the end, debt at the end, gdp-weeks) by five years.
        let mut rows: Vec<(i32, f64, f64, f64, f64, f64, f64)> = Vec::new();
        let (mut planned, mut paid, mut gdp) = (0.0, 0.0, 0.0);
        let mut year0 = 1925;
        while s.clock().date.year < 1976 {
            s.sim.step();
            let date = s.clock().date;
            let m = &s.world().econ.markets[usa];
            if date.weekday() == laplace_schelling::Weekday::Tuesday {
                planned += bf_sim::econ::public::goods_budget(m).to_f64_lossy();
                paid += m.budget.goods.to_f64_lossy();
                gdp += m.gdp_last_year.to_f64_lossy() / 52.0;
            }
            if date.year >= year0 + 5 && date.month == 1 && date.day == 1 {
                let reserve = m.budget.revenue_avg.to_f64_lossy() * 13.0;
                let excess = (m.treasury.to_f64_lossy() - 2.0 * reserve).max(0.0);
                let g = m.gdp_last_year.to_f64_lossy();
                rows.push((
                    year0,
                    planned / gdp * 100.0,
                    paid / gdp * 100.0,
                    excess / g * 100.0,
                    m.money.total_debt().to_f64_lossy() / g * 100.0,
                    m.treasury.to_f64_lossy() / g * 100.0,
                    bf_sim::econ::public::austerity(m).to_f64_lossy(),
                ));
                planned = 0.0;
                paid = 0.0;
                gdp = 0.0;
                year0 += 5;
            }
        }
        println!("== ai_budget {on}: USA, % of GDP (five-year means for the goods)");
        println!(
            "from  planned  paid  unspent | at the end: cash beyond 2 reserves  cash  debt  austerity"
        );
        for r in rows {
            println!(
                "{}  {:5.1}  {:5.1}  {:5.1} | {:5.1}  {:5.1}  {:5.1}  {:.2}",
                r.0,
                r.1,
                r.2,
                r.1 - r.2,
                r.3,
                r.5,
                r.4,
                r.6
            );
        }
    }
}
