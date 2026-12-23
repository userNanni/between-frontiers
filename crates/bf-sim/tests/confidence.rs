//! C3 (switch `confidence`): the rule tests of `docs/confidence.pt-BR.md` ("Desempenho e
//! determinismo"): high fragility and a small loss panic; deposit insurance and a lender of last
//! resort stop the run; two markets linked by debt infect in the right order. The thread counts
//! are the bench's (`--check-determinism`).

use std::path::PathBuf;

use bf_sim::data::GameData;
use bf_sim::econ::confidence::{
    ConfidenceRule, Effects, Inputs, Links, MarketConfidence, Options, effects, open_to_works,
    step, step_with,
};
use laplace_schelling::Fixed;

fn rule() -> ConfidenceRule {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/economy/confidence.ron");
    ron::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// A calm market: confidence `c` everywhere, the profit's trend at 1000 and unemployment's at 5 %.
fn calm(c: i32) -> MarketConfidence {
    MarketConfidence {
        investor: c,
        bank: c,
        household: c,
        trend_profit: Some(Fixed::from_int(1000)),
        trend_idle: Some(Fixed::from_raw(50)),
        last_crisis: 1921,
        ..Default::default()
    }
}

/// This month: profit `profit` against the trend of 1000, fragility per mille.
fn month(profit: i64, fragility: i32) -> Inputs {
    Inputs {
        profit: Fixed::from_int(profit),
        idle: Fixed::from_raw(50),
        stock: Fixed::from_int(1000),
        fragility,
        gdp: Fixed::from_int(10_000),
        shares: Default::default(),
    }
}

fn no_links(n: usize) -> Links {
    Links {
        creditors_of: vec![Vec::new(); n],
    }
}

#[test]
fn off_nothing_moves_and_on_loads() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let off = GameData::load_with(&root, "").unwrap();
    assert!(off.rules().confidence.is_none());
    assert!(off.new_world().confidence.is_empty());
    let on = GameData::load_with(&root, "confidence").unwrap();
    assert!(on.rules().confidence.is_some());
    assert_eq!(
        effects(&rule(), &MarketConfidence::default()),
        Effects::NEUTRAL
    );
}

/// The same loss of 10 % against the trend: without fragility the investors lose λ × 100;
/// with 60 % of the levels not paying their interest the threshold falls to 80 and the market
/// panics to −λ × fragility.
#[test]
fn high_fragility_and_a_small_loss_panic() {
    let r = rule();
    let prev = [calm(300), calm(300)];
    let next = step(
        &r,
        &prev,
        &[month(900, 0), month(900, 600)],
        &no_links(2),
        1929,
    );
    assert_eq!(next[0].investor, 300 - 225);
    assert_eq!(next[1].investor, -1000);
    assert_eq!(
        next[1].last_crisis, 1929,
        "a fall of more than 400 is a crisis"
    );
    assert_eq!(next[0].last_crisis, 1921);
    // Fear raises the hurdle by 8 points at −1000; the calm one keeps its euphoria's discount.
    assert_eq!(next[1].effects.hurdle, Fixed::from_raw(80));
    assert!(next[0].effects.hurdle < Fixed::ZERO);
}

/// Households below −600 run on the banks: the banks stop lending, the households buy no bonds
/// and deposits vanish. With deposit insurance, or a lender of last resort, there is no run;
/// and the run that ends leaves the central bank a lender.
#[test]
fn insurance_and_a_lender_stop_the_run() {
    let r = rule();
    let scared = || MarketConfidence {
        household: -700,
        ..calm(-700)
    };
    let insured = MarketConfidence {
        insured: true,
        ..scared()
    };
    let lender = MarketConfidence {
        lender: true,
        ..scared()
    };
    let prev = [scared(), insured, lender];
    let x = [month(1000, 0); 3];
    let next = step(&r, &prev, &x, &no_links(3), 1930);
    assert!(next[0].run);
    assert!(!next[1].run && !next[2].run);
    let e = next[0].effects;
    assert_eq!((e.lending, e.home_absorb), (Fixed::ZERO, Fixed::ZERO));
    assert!(e.deposit_loss > Fixed::ZERO);
    assert_eq!(next[1].effects.deposit_loss, Fixed::ZERO);
    // Months without a loss: the banks, then the households climb back; above −300 the run
    // ends with the lesson.
    let mut s = next;
    let mut months = 0;
    while s[0].run {
        s = step(&r, &s, &x, &no_links(3), 1931);
        months += 1;
        assert!(months < 120, "the run never ended");
    }
    assert!(s[0].lender && s[0].household > r.run_ends);
}

/// Market 0 panics; market 1 owes it, market 2 owes nobody. A month later the debtor has lost
/// more than the market linked only by the world's mean, and the creditor's own panic came first.
#[test]
fn debt_infects_in_the_right_order() {
    infects_in_the_right_order(false);
}

/// `contagion_pull`: the pull toward the lower level infects in the same order.
#[test]
fn the_pull_infects_in_the_right_order() {
    infects_in_the_right_order(true);
}

/// A whole world in panic, linked by debt, and ten years without a loss. The contagion that
/// adds the others' level every month (−50 from the mean alone against the calm's +17) holds
/// everyone at −1000; the pull toward the lower level pulls only by what one climbed ahead of the others,
/// and the calm brings them back, slower than alone (the one that climbs first is pulled back a
/// little) (`docs/confidence.pt-BR.md`, "O contágio que prende em −1000").
#[test]
fn a_world_in_panic_recovers_only_with_the_pull() {
    let r = rule();
    let links = Links {
        creditors_of: vec![Vec::new(), vec![(0, 1000)], vec![(0, 500), (1, 500)]],
    };
    let x = [month(1000, 0); 3];
    for pull in [false, true] {
        let mut s = vec![calm(-1000), calm(-1000), calm(-1000)];
        for _ in 0..120 {
            s = step_with(
                &r,
                &s,
                &x,
                &links,
                1960,
                Options {
                    pull,
                    ..Default::default()
                },
            );
        }
        for c in &s {
            if pull {
                assert!(
                    c.investor > -100,
                    "the calm brings them back: {}",
                    c.investor
                );
            } else {
                assert_eq!(c.investor, -1000, "the trap of the added level");
            }
        }
    }
}

fn infects_in_the_right_order(pull: bool) {
    let r = rule();
    let step = |r: &ConfidenceRule, p: &[MarketConfidence], x: &[Inputs], l: &Links, y: i32| {
        step_with(
            r,
            p,
            x,
            l,
            y,
            Options {
                pull,
                ..Default::default()
            },
        )
    };
    let links = Links {
        creditors_of: vec![Vec::new(), vec![(0, 1000)], Vec::new()],
    };
    let mut prev = [calm(200), calm(200), calm(200)];
    let x = [month(500, 400), month(1000, 0), month(1000, 0)];
    let first = step(&r, &prev, &x, &links, 1929);
    assert!(first[0].investor < 0);
    assert!(
        first[1].investor > 0 && first[2].investor > 0,
        "contagion takes a month"
    );
    prev = [first[0].clone(), first[1].clone(), first[2].clone()];
    let calm_x = [month(1000, 0); 3];
    let second = step(&r, &prev, &calm_x, &links, 1929);
    assert!(second[1].contagion < second[2].contagion);
    assert!(second[1].investor < second[2].investor);
    assert!(second[2].contagion < 0, "the narrative reaches everyone");
}

/// The first month of the game runs before any week: its profit is zero, and the trend must not
/// start there, or every later profit reads as a gain for years.
#[test]
fn the_profit_trend_starts_at_the_first_month_with_a_profit() {
    let rule = rule();
    let fresh = MarketConfidence {
        last_crisis: 1921,
        ..Default::default()
    };
    let first = step(&rule, &[fresh], &[month(0, 0)], &no_links(1), 1925);
    assert_eq!(first[0].trend_profit, None);
    let second = step(&rule, &first, &[month(1000, 0)], &no_links(1), 1925);
    assert_eq!(second[0].trend_profit, Some(Fixed::from_int(1000)));
    assert_eq!(
        second[0].loss[0], 0,
        "the first profit is no gain against itself"
    );
    // A tenth less profit the month after is a loss.
    let third = step(&rule, &second, &[month(900, 0)], &no_links(1), 1925);
    assert!(third[0].loss[0] > 0, "{:?}", third[0].loss);
}

/// `confidence_deadband`: a loss inside the band is the cycle's noise, and the calm goes on; a
/// loss past it takes only the excess, so the fall starts small at the band's edge. Off, the
/// same small loss takes λ times itself.
#[test]
fn the_dead_band_lets_small_losses_pass() {
    let r = rule();
    let band = Options {
        deadband: true,
        ..Default::default()
    };
    let prev = [calm(300)];
    // Profit 4 % below the trend: a loss of 40, inside the band of 50.
    let small = [month(960, 0)];
    let off = step(&r, &prev, &small, &no_links(1), 1960);
    let on = step_with(&r, &prev, &small, &no_links(1), 1960, band);
    assert_eq!(off[0].investor, 300 - 40 * 2250 / 1000);
    assert!(on[0].investor >= 300, "inside the band the calm goes on");
    // Profit 8 % below: only the 30 past the band count.
    let past = [month(920, 0)];
    let on = step_with(&r, &prev, &past, &no_links(1), 1960, band);
    assert_eq!(on[0].investor, 300 - 30 * 2250 / 1000);
}

/// `fear_keeps_money`: the fund opens its money to new works in proportion to what is left of
/// the investors' confidence below zero, never more than it has, and what it owes stays owed.
#[test]
fn fear_holds_back_the_fund() {
    let r = rule();
    let free = Fixed::from_int(1000);
    for (investor, open) in [(1000, 1000), (0, 1000), (-250, 750), (-1000, 0)] {
        let e = effects(
            &r,
            &MarketConfidence {
                investor,
                ..Default::default()
            },
        );
        assert_eq!(open_to_works(Some(&e), free), Fixed::from_int(open));
        assert_eq!(open_to_works(Some(&e), -free), -free);
    }
    assert_eq!(open_to_works(None, free), free);
}
