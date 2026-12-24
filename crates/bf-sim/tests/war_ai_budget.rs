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
        folders: false,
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
    // `peace_budget_pace` leaves the war's budget as it is.
    let mut paced = budget(&d);
    let mut peace = (*paced.peace).clone();
    peace.budget_pace = true;
    paced.peace = std::sync::Arc::new(peace);
    let at_war = budget(&d).plans_at_war(w);
    assert!(at_war.len() >= 2);
    assert_eq!(at_war, paced.plans_at_war(w));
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

/// The peace budget's plans, one a quarter for `quarters` quarters, of a country whose state
/// spends about `goods` per mille of GDP on goods and `start` (per mille of GDP) on the military.
/// Gives the budget over GDP, per mille, before the first plan and after each, and the last plan.
fn quarters(
    d: &GameData,
    w: &GameWorld,
    ci: usize,
    (goods, start): (i64, f64),
    threat: u32,
    quarters: usize,
) -> (Vec<f64>, Plan) {
    let (b, mut w) = (budget(d), w.clone());
    let m = &mut w.econ.markets[ci];
    let week = m.gdp_last_year / 52;
    m.budget.payroll = Fixed::ZERO;
    m.budget.services = Fixed::ZERO;
    m.budget.works = Fixed::ZERO;
    m.budget.interest = Fixed::ZERO;
    m.budget.revenue_avg = week.mul_ratio(goods, 1000);
    m.treasury = m.budget.revenue_avg * 20;
    m.levers.purchases = None;
    let base = bf_sim::econ::public::goods_budget(m).to_f64_lossy();
    m.levers.military = Some((start * week.to_f64_lossy() / base).round() as u16);
    let of = |w: &GameWorld| {
        let m = &w.econ.markets[ci];
        bf_sim::econ::public::military_room(m, &d.catalogue).to_f64_lossy() * 1000.0
            / week.to_f64_lossy()
    };
    let mut path = vec![of(&w)];
    let mut last = None;
    for _ in 0..quarters {
        let p = bf_sim::war::budget::plan(
            &b.setup.rule,
            &b.mil,
            &b.peace,
            &b.cat,
            &w,
            ci,
            threat,
            b.combat,
        )
        .expect("a plan");
        w.econ.markets[ci].levers = p.levers;
        w.rearmament.set(ci as u16, p.fund);
        path.push(of(&w));
        last = Some(p);
    }
    (path, last.unwrap())
}

/// `peace_budget_pace`: a year of peace under full threat raises the budget by `peace_step`
/// (half a point of GDP), with a small and a large goods budget; off, it never rises. A gap
/// smaller than that closes and stays closed.
#[test]
fn the_peace_budget_keeps_the_pace_of_its_rule() {
    let on = GameData::load_with(&root(), "ai_budget,peace_budget_pace")
        .unwrap_or_else(|e| panic!("{e}"));
    let off = data(true);
    let mut s = session(&on);
    s.sim.run_until(Date::new(1925, 2, 1));
    let w = s.world();
    let rule = on.rules().war.unwrap().1.ai_budget.clone().unwrap();
    let year = f64::from(rule.peace_step);
    for tag in ["JAP", "FRA", "USA", "SOV", "BUL"] {
        let ci = index(w, tag);
        for goods in [30, 300] {
            // The lever's own grain, in per mille of GDP: a thousandth of the goods budget.
            let grain = (goods as f64 + 40.0) / 1000.0;
            let (up, p) = quarters(&on, w, ci, (goods, 10.0), rule.threat_full, 4);
            println!("{tag} {goods}: up {up:.2?}");
            assert!(p.pace && !p.at_war, "{tag}: still on its way {p:?}");
            let rose = up[4] - up[0];
            assert!(
                (rose - year).abs() <= 2.0 * grain + 0.05,
                "{tag} {goods}: {rose:.3} per mille in a year, the rule says {year}"
            );
            let (stuck, _) = quarters(&off, w, ci, (goods, 10.0), rule.threat_full, 4);
            assert!(
                stuck[4] <= stuck[0] + 1e-9,
                "{tag} {goods}: off {stuck:.3?}"
            );

            // Down: from three thousandths of GDP above the target, no threat.
            let (_, p) = quarters(&on, w, ci, (goods, 10.0), 0, 1);
            let floor = p.floor.to_f64_lossy() * 1000.0;
            let (down, p) = quarters(&on, w, ci, (goods, floor + 3.0), 0, 8);
            println!("{tag} {goods}: down to {floor:.2} {down:.2?}");
            for q in down.windows(2) {
                assert!(
                    q[1] <= q[0] + 1e-9,
                    "{tag} {goods}: it turns back {down:.3?}"
                );
            }
            assert!(!p.pace, "{tag} {goods}: at the target {p:?}");
            assert!(
                (down[8] - floor).abs() <= grain + 1.0 && down[8] == down[4],
                "{tag} {goods}: {down:.3?} against {floor:.3}"
            );
        }
    }
}

/// `peace_budget_pace` in the running game, whose peace plans come once a quarter: over twelve
/// months the budget rises by `peace_step` toward a target far above, and closes the gap to one
/// far below at `cut_share` a month. Off, the same year gives no rise and a third of the descent.
#[test]
fn a_year_of_the_game_moves_the_peace_budget_by_the_rule() {
    let on = GameData::load_with(&root(), "ai_budget,peace_budget_pace")
        .unwrap_or_else(|e| panic!("{e}"));
    let off = data(true);
    // The first year by the rule as it is; then every threatened country's target jumps to the
    // peace ceiling, or everyone's falls to the upkeep. Four plans: January to October.
    let year = |d: &GameData, cap: u32| -> Vec<(String, f64, f64, f64)> {
        let mut s = session(d);
        s.sim.run_until(Date::new(1925, 12, 31));
        let from = s.world().clone();
        let mut rules = d.rules();
        let mut setup = (**rules.ai_budget.as_ref().unwrap()).clone();
        setup.rule.peace_cap = cap;
        setup.rule.threat_full = 1;
        rules.ai_budget = Some(std::sync::Arc::new(setup));
        let before = from.clone();
        let mut s = Session::new(from, 1925, Date::new(1926, 1, 1), 2, Some(rules));
        s.sim.run_until(Date::new(1926, 10, 5));
        let (w, ps) = (s.world(), plans(d, s.world(), 1926));
        ["GBR", "FRA", "USA", "JAP", "SOV", "ITA", "POL"]
            .iter()
            .map(|t| {
                let ci = index(w, t);
                let floor = ps.iter().find(|p| usize::from(p.country) == ci).unwrap();
                let of = |w: &GameWorld| military(d, w, Some(ci)) * 1000.0;
                (
                    (*t).to_string(),
                    of(&before),
                    of(w),
                    floor.floor.to_f64_lossy() * 1000.0,
                )
            })
            .collect()
    };
    let rule = on.rules().war.unwrap().1.ai_budget.clone().unwrap();
    let kept = (1.0 - f64::from(rule.cut_share) / 1000.0).powi(12);
    let (up, up_off) = (year(&on, 100), year(&off, 100));
    for (a, b) in up.iter().zip(&up_off) {
        println!("up, per mille of GDP: on {a:.2?}, off {b:.2?}");
    }
    let (down, down_off) = (year(&on, 0), year(&off, 0));
    for (a, b) in down.iter().zip(&down_off) {
        println!("down, per mille of GDP: on {a:.2?}, off {b:.2?}");
    }
    let mean =
        |v: &[(String, f64, f64, f64)]| v.iter().map(|x| x.2 - x.1).sum::<f64>() / v.len() as f64;
    let step = f64::from(rule.peace_step);
    assert!(
        (mean(&up) - step).abs() < 0.25 * step,
        "{} against {step}",
        mean(&up)
    );
    assert!(mean(&up_off) < 0.25 * step, "off {}", mean(&up_off));
    let left = |v: &[(String, f64, f64, f64)]| {
        v.iter().map(|x| x.2 - x.3).sum::<f64>() / v.iter().map(|x| x.1 - x.3).sum::<f64>()
    };
    println!(
        "of the gap a year ago, left {:.2} on, {:.2} off; the rule {kept:.2}",
        left(&down),
        left(&down_off)
    );
    assert!((left(&down) - kept).abs() < 0.12);
    assert!(left(&down_off) > left(&down) + 0.2);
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

fn gap_data() -> GameData {
    GameData::load_with(&root(), "ai_budget,peace_budget_pace,peace_budget_gap")
        .unwrap_or_else(|e| panic!("{e}"))
}

/// GV4: far from its target the budget closes a third of the gap in a year, and near it the pace
/// is the half point of before.
#[test]
fn far_from_its_target_the_budget_closes_a_third_of_the_gap_a_year() {
    let on = gap_data();
    let mut s = session(&on);
    s.sim.run_until(Date::new(1925, 2, 1));
    let w = s.world();
    let rule = on.rules().war.unwrap().1.ai_budget.clone().unwrap();
    for tag in ["JAP", "FRA", "USA"] {
        let ci = index(w, tag);
        let (up, p) = quarters(&on, w, ci, (300, 10.0), rule.threat_full, 4);
        let target = p.target.to_f64_lossy() * 1000.0;
        let share = (up[4] - up[0]) / (target - up[0]);
        println!(
            "{tag}: {up:.2?} toward {target:.1}, {share:.3} of the gap, {:?}",
            p.fund
        );
        assert!((share - 0.33).abs() < 0.02, "{tag}: {share:.3} of the gap");
        // What passes the half point a year is new money, all of it debt before January.
        let extra = f64::from(p.fund.extra) / 1000.0;
        let over = up[4] - up[0] - f64::from(rule.peace_step);
        assert!(
            (extra - over).abs() < 1.5,
            "{tag}: {extra:.2} against {over:.2}"
        );
        assert_eq!(p.fund.tax, 0, "{tag}: no January yet");
        let cap = p.levers.deficit_cap.expect("the debt raises the cap");
        assert!(cap > 50 && cap <= rule.war_deficit, "{tag}: cap {cap}");

        // A point and a half from the target a third is the half point a year.
        let near = |d: &GameData| quarters(d, w, ci, (300, target - 6.0), rule.threat_full, 1);
        let (path, p) = near(&on);
        assert!(
            path[1] >= path[0] && path[1] - path[0] < 1.6,
            "{tag}: {path:?}"
        );
        assert_eq!(p.fund, Default::default(), "{tag}: nothing to pay");
    }
}

/// GV4: over its target the budget falls as it does without the gap, and what falls comes off what
/// taxes and debt pay. (The gap's step once stood still there and charged the fall to the fund,
/// quarter after quarter.)
#[test]
fn over_its_target_the_budget_falls_and_the_fund_with_it() {
    let on = gap_data();
    let pace = GameData::load_with(&root(), "ai_budget,peace_budget_pace")
        .unwrap_or_else(|e| panic!("{e}"));
    let mut s = session(&on);
    s.sim.run_until(Date::new(1925, 2, 1));
    let mut w = s.world().clone();
    for tag in ["JAP", "FRA", "GBR"] {
        let ci = index(&w, tag);
        // Calm, from 6 % of GDP, with 3 % paid by taxes and debt.
        let fund = bf_sim::war::rearm::Fund {
            extra: 30_000,
            tax: 100_000,
        };
        w.rearmament.set(ci as u16, fund);
        let (down, p) = quarters(&on, &w, ci, (300, 60.0), 0, 4);
        let (plain, _) = quarters(&pace, &w, ci, (300, 60.0), 0, 4);
        println!("{tag}: {down:.2?}, at the pace {plain:.2?}, {:?}", p.fund);
        assert!(down.windows(2).all(|x| x[1] < x[0]), "{tag}: {down:.2?}");
        assert!((down[4] - plain[4]).abs() < 0.2, "{tag}: {plain:.2?}");
        let fell = down[0] - down[4];
        let off = 30.0 - f64::from(p.fund.extra) / 1000.0;
        assert!(
            (off - fell.min(30.0)).abs() < 1.5,
            "{tag}: {off:.2} against {fell:.2}"
        );
    }
}

/// GV4: taxes and debt never pay more than the whole military budget: a fund larger than it (the
/// goods budget shrank between two plans, or a save of before the fix) comes back to it.
#[test]
fn the_fund_never_passes_the_budget() {
    let on = gap_data();
    let mut s = session(&on);
    s.sim.run_until(Date::new(1925, 2, 1));
    let mut w = s.world().clone();
    let rule = on.rules().war.unwrap().1.ai_budget.clone().unwrap();
    for tag in ["JAP", "FRA", "GBR"] {
        let ci = index(&w, tag);
        for threat in [0, rule.threat_full] {
            let fund = bf_sim::war::rearm::Fund {
                extra: 200_000,
                tax: 100_000,
            };
            w.rearmament.set(ci as u16, fund);
            let (path, p) = quarters(&on, &w, ci, (300, 20.0), threat, 1);
            println!("{tag}, threat {threat}: {path:.2?}, {:?}", p.fund);
            assert!(
                f64::from(p.fund.extra) / 1000.0 <= path[1] + 0.2,
                "{tag}: {path:.2?} {:?}",
                p.fund
            );
        }
    }
}

/// GV4: without a threat the deficit cap has nowhere to rise, and with the lenders gone neither
/// has it: the budget goes at the pace of before.
#[test]
fn without_tax_or_credit_the_pace_is_the_half_point() {
    let on = gap_data();
    let mut s = session(&on);
    s.sim.run_until(Date::new(1925, 2, 1));
    let mut w = s.world().clone();
    let rule = on.rules().war.unwrap().1.ai_budget.clone().unwrap();
    let ci = index(&w, "JAP");
    w.econ.markets[ci].money.bond_rate = laplace_schelling::Fixed::from_int(200);
    let (up, p) = quarters(&on, &w, ci, (300, 10.0), rule.threat_full, 4);
    println!("no credit: {up:.2?} {:?}", p.fund);
    assert_eq!(p.fund, Default::default());
    assert_eq!(p.levers.deficit_cap, None);
    assert!(
        (up[4] - up[0] - f64::from(rule.peace_step)).abs() < 0.8,
        "{up:.2?}"
    );
}

/// GV4: January puts the surcharge on the taxes, never past the ceiling of the rule's correction,
/// and takes it away when there is nothing left to pay.
#[test]
fn january_moves_the_debt_to_the_taxes() {
    use bf_sim::econ::public::{ADJUST_CEILING, yearly_taxes};
    use bf_sim::war::rearm::{Fund, january};
    let on = gap_data();
    let mut s = session(&on);
    s.sim.run_until(Date::new(1925, 6, 1));
    let w = s.world();
    for tag in ["JAP", "GBR", "GER"] {
        let mut m = w.econ.markets[index(w, tag)].clone();
        yearly_taxes(&mut m, 1926, false, false);
        let plain = m.budget.clone();
        let fund = Fund {
            extra: 5_000,
            tax: 0,
        };
        let got = january(&mut m, 1926, fund);
        println!(
            "{tag}: {:?} to {:?}, consumption {:?} to {:?}, {got:?}",
            plain.tax_rates, m.budget.tax_rates, plain.indirect_rate, m.budget.indirect_rate
        );
        assert_eq!(got.extra, fund.extra);
        assert!(got.tax > 0, "{tag}: the taxes pay");
        let up = |b: &bf_sim::econ::state::Budget| {
            b.tax_rates.iter().map(|r| r.raw()).sum::<i64>() + 3 * b.indirect_rate.raw()
        };
        assert!(up(&m.budget) > up(&plain), "{tag}");
        // A fund no tax can pay stops at the ceiling.
        let mut m2 = m.clone();
        yearly_taxes(&mut m2, 1926, false, false);
        let all = january(
            &mut m2,
            1926,
            Fund {
                extra: 900_000,
                tax: 0,
            },
        );
        assert!(
            all.tax
                < 1_000_000 - (1_000_000 * plain.adjust.raw() / ADJUST_CEILING.raw()) as u32
                    + 50_000,
            "{tag}: {all:?}"
        );
        // Nothing to pay: the rates are the rule's.
        yearly_taxes(&mut m, 1926, false, false);
        let rule = m.budget.clone();
        assert_eq!(january(&mut m, 1926, Fund::default()), Fund::default());
        assert_eq!(m.budget, rule, "{tag}");
    }
}

/// GV4 in the running game: a threatened country's taxes take over the debt in January, and the
/// country a player takes over goes back to the rule's rates.
#[test]
fn a_rearmament_is_paid_by_debt_and_then_by_taxes() {
    let d = gap_data();
    let mut rules = d.rules();
    let mut setup = (**rules.ai_budget.as_ref().unwrap()).clone();
    setup.rule.threat_full = 1;
    rules.ai_budget = Some(std::sync::Arc::new(setup));
    let mut s = session(&d);
    s.sim.run_until(Date::new(1925, 12, 31));
    let from = s.world().clone();
    let mut s = Session::new(from, 1925, Date::new(1926, 1, 1), 2, Some(rules));
    s.sim.run_until(Date::new(1926, 12, 1));
    let before = s.world().rearmament.clone();
    println!("1926: {before:?}");
    assert!(!before.is_empty(), "someone rearms on new money");
    s.sim.run_until(Date::new(1927, 2, 1));
    let after = &s.world().rearmament;
    let taxed = after.countries.iter().filter(|(_, f)| f.tax > 0).count();
    println!("1927: {after:?}");
    assert!(taxed > 0, "January taxes for it");
}
