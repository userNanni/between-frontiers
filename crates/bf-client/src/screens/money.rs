//! Government tab: money and debt. Prices, exchange rate and the central bank on the left with
//! its controls; the public debt by holder, the interest it costs and the defaults on the right.

use bf_i18n::{Arg, I18n};
use bf_sim::econ::bank::Door;
use bf_sim::econ::money::{CentralBank, MAX_RATE, Money, NEUTRAL_REAL, TARGET};
use bf_sim::game::GameCommand;
use bf_ui_kit::ink;
use bf_ui_kit::tokens::space;
use egui::Ui;

use super::budget::{WEEKS, of_gdp, pct, pending_note};
use super::gov_ui::{Account, StepTips, control_row};
use super::government::TabContext;
use crate::confidence_view::ConfidenceView;
use crate::foreign_capital_view::ForeignCapitalView;
use crate::government::GovernmentView;
use crate::keys::{self, Tip};
use crate::private_debt_view::PrivateDebtView;
use crate::text::money;

/// Step of the policy rate, in thousandths a year (half a point).
pub const RATE_STEP: i32 = 5;

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

fn fx(x: laplace_schelling::Fixed) -> f64 {
    x.to_f64_lossy()
}

pub fn show(ui: &mut Ui, cx: &mut TabContext<'_>) {
    let Some(v) = cx.view else {
        bf_ui_kit::muted(ui, &cx.i18n.tr(super::government::waiting_key(cx.snap)));
        return;
    };
    ui.spacing_mut().item_spacing.y = space::XS;
    if v.folders {
        super::money_folder::strip(ui, cx, v);
        bf_ui_kit::gap(ui, space::SM);
    }
    bf_ui_kit::small(ui, &cx.i18n.tr("gov-money-basis"));
    bf_ui_kit::gap(ui, space::SM);
    ui.spacing_mut().item_spacing.x = space::XXL;
    bf_ui_kit::columns(ui, 2, |cols| {
        for c in cols.iter_mut() {
            c.spacing_mut().item_spacing = egui::vec2(space::SM, space::XS);
        }
        // With the folders on the levers open both columns: what each stands at, whose it is, why
        // and its control come before the readings.
        if v.folders {
            levers(&mut cols[0], cx, v);
            bf_ui_kit::gap(&mut cols[0], space::MD);
            if let Some(g) = &v.gold {
                super::gold::show(&mut cols[1], cx, g);
                bf_ui_kit::gap(&mut cols[1], space::MD);
            }
        }
        bank(&mut cols[0], cx, v);
        debt(&mut cols[1], cx.i18n, v);
        // Exchange and reserves, with the gold standard on.
        if let Some(g) = v.gold.as_ref().filter(|_| !v.folders) {
            bf_ui_kit::gap(&mut cols[1], space::MD);
            super::gold::show(&mut cols[1], cx, g);
        }
    });
    // The confidence, at the full width: under the bank it made one column twice the other.
    if let Some(c) = &v.confidence {
        bf_ui_kit::gap(ui, space::MD);
        confidence(ui, cx.i18n, c);
    }
    // The mood of the share market, at the full width: its charts need it.
    if let Some(m) = &v.mood {
        bf_ui_kit::gap(ui, space::MD);
        super::mood_chart::show(ui, cx.i18n, m);
    }
}

/// How the central bank's rate came out: the government's, or the terms of the bank's rule.
pub fn rate_tip(i18n: &I18n, v: &GovernmentView) -> String {
    let m = &v.money;
    let p = |x: f64, d: usize| pct(i18n, x, d);
    match v.rate_fixed() {
        Some(r) => i18n.tr_args("gov-tip-rate-fixed", &[("rate", arg(p(fx(r), 2)))]),
        None => {
            let (rate, inflation) = (fx(m.policy_rate), fx(m.inflation));
            let neutral = fx(NEUTRAL_REAL) + inflation;
            let gap_term = 0.5 * (inflation - fx(TARGET));
            // The rule's third term (half the utilization gap) is what is left.
            let rest = rate - neutral - gap_term;
            i18n.tr_args(
                "gov-tip-rate-taylor",
                &[
                    ("real", arg(p(fx(NEUTRAL_REAL), 0))),
                    ("inflation", arg(p(inflation, 2))),
                    ("neutral", arg(p(neutral, 2))),
                    ("target", arg(p(fx(TARGET), 0))),
                    ("infl_term", arg(p(gap_term, 2))),
                    ("gap_term", arg(p(rest, 2))),
                    ("rate", arg(p(rate, 2))),
                ],
            )
        }
    }
}

/// Why the bank answers to whom it does: the government's choice or the rule in force.
pub fn regime_tip(i18n: &I18n, m: &Money) -> String {
    match m.bank {
        CentralBank::Historical if m.autonomous_since > 0 => i18n.tr_args(
            "gov-tip-regime-historical-since",
            &[("year", arg(m.autonomous_since.to_string()))],
        ),
        CentralBank::Historical => i18n.tr("gov-tip-regime-historical"),
        CentralBank::Autonomous => i18n.tr("gov-tip-regime-autonomous"),
        CentralBank::Subordinate => i18n.tr("gov-tip-regime-subordinate"),
        CentralBank::ByCause(cause) => {
            let since = &[("year", arg(m.autonomous_since.to_string()))];
            match cause.door {
                Door::Closed => i18n.tr("gov-tip-regime-cause-closed"),
                Door::Gold => i18n.tr_args("gov-tip-regime-cause-gold", since),
                Door::Inflation => i18n.tr_args("gov-tip-regime-cause-inflation", since),
                Door::Region => i18n.tr_args("gov-tip-regime-cause-region", since),
            }
        }
    }
}

/// The rate and who the bank answers to, read only: the levers are elsewhere on the tab.
fn rate_and_regime(ui: &mut Ui, i18n: &I18n, v: &GovernmentView) {
    let m = &v.money;
    let value = pct(i18n, fx(m.policy_rate), 2);
    Account::new(&i18n.tr("gov-policy-rate"), &value, &rate_tip(i18n, v))
        .strong()
        .show(ui);
    let regime = if v.subordinate {
        "gov-regime-subordinate"
    } else {
        "gov-regime-autonomous"
    };
    let tip = regime_tip(i18n, m);
    let value = i18n.tr(regime);
    Account::new(&i18n.tr("gov-regime"), &value, &tip).show(ui);
}

/// The levers of the left column, with the folders on: who the bank answers to, its rate, and
/// where the new bonds are sold.
fn levers(ui: &mut Ui, cx: &mut TabContext<'_>, v: &GovernmentView) {
    super::money_folder::bank(ui, cx, v);
    pending_note(ui, cx);
    if let Some(issue) = v.issuance {
        bf_ui_kit::gap(ui, space::MD);
        super::issuance::show(ui, cx, &issue);
    }
}

fn bank(ui: &mut Ui, cx: &mut TabContext<'_>, v: &GovernmentView) {
    let i18n = cx.i18n;
    let m = &v.money;
    let p = |x: f64, d: usize| pct(i18n, x, d);

    bf_ui_kit::heading(ui, &i18n.tr("gov-prices"));
    let inflation = fx(m.inflation);
    let tip = i18n.tr_args(
        if v.subordinate {
            "gov-tip-inflation-subordinate"
        } else {
            "gov-tip-inflation-autonomous"
        },
        &[
            ("now", arg(p(inflation, 1))),
            ("last", arg(p(fx(m.inflation_last_year), 1))),
            ("expected", arg(p(fx(m.expected), 1))),
            ("target", arg(p(fx(TARGET), 0))),
            ("monetized", arg(p(fx(m.monetized), 1))),
        ],
    );
    let value = p(inflation, 1);
    Account::new(&i18n.tr("gov-inflation"), &value, &tip)
        .tone(if inflation > 10.0 {
            ink(ui).danger
        } else {
            ink(ui).text
        })
        .show(ui);
    let tip = i18n.tr_args(
        "gov-tip-price-level",
        &[
            ("jan", arg(i18n.decimal(fx(m.price_level_jan), 1))),
            ("reforms", arg(m.redenominations.to_string())),
        ],
    );
    let value = i18n.decimal(fx(m.price_level), 1);
    Account::new(&i18n.tr("gov-price-level"), &value, &tip).show(ui);
    let tip = i18n.tr_args(
        "gov-tip-exchange",
        &[
            ("rate", arg(i18n.decimal(fx(m.exchange_rate), 1))),
            ("parity", arg(i18n.decimal(fx(m.parity), 1))),
            ("real", arg(i18n.decimal(fx(m.real_exchange()), 1))),
        ],
    );
    let value = i18n.decimal(fx(m.exchange_rate), 1);
    Account::new(&i18n.tr("gov-exchange"), &value, &tip).show(ui);
    external(ui, i18n, v);
    if let Some(f) = &v.foreign_capital {
        foreign_capital(ui, i18n, f);
    }
    bf_ui_kit::gap(ui, space::MD);

    bf_ui_kit::heading(ui, &i18n.tr("gov-central-bank"));
    let rate = fx(m.policy_rate);
    // The heads of the levers already say the rate and who the bank answers to.
    if !v.folders {
        rate_and_regime(ui, i18n, v);
    }
    let gdp = v.gdp_last_year;
    let value = money(i18n, fx(m.credit));
    let tip = i18n.tr_args(
        "gov-tip-credit",
        &[("gdp", arg(of_gdp(i18n, fx(m.credit), gdp)))],
    );
    Account::new(&i18n.tr("gov-credit"), &value, &tip).show(ui);
    let value = i18n.tr_args(
        "gov-pct-gdp-year",
        &[("value", arg(i18n.decimal(fx(m.monetized), 1)))],
    );
    let tip = i18n.tr("gov-tip-monetized");
    Account::new(&i18n.tr("gov-monetized"), &value, &tip)
        .tone(if fx(m.monetized) > 0.5 {
            ink(ui).danger
        } else {
            ink(ui).text
        })
        .show(ui);
    bf_ui_kit::gap(ui, space::MD);

    // Controls: who the bank answers to, and its rate ([`levers`] with the folders on).
    if v.folders {
        return;
    }
    bf_ui_kit::heading(ui, &i18n.tr("gov-bank-controls"));
    // "By cause" takes the place of the historical rule: the same button, with its own name.
    let by_cause = matches!(m.bank, CentralBank::ByCause(_));
    let ruled = if by_cause {
        CentralBank::Historical
    } else {
        m.bank
    };
    let mut bank = cx.drafts.bank.unwrap_or(ruled);
    let rule = if by_cause {
        "gov-bank-by-cause"
    } else {
        "gov-bank-historical"
    };
    let options = [
        (CentralBank::Historical, i18n.tr(rule)),
        (CentralBank::Autonomous, i18n.tr("gov-bank-autonomous")),
        (CentralBank::Subordinate, i18n.tr("gov-bank-subordinate")),
    ];
    let tips = [
        Tip::Item('A', "gov.bank.historical".into(), "historical"),
        Tip::Item('A', "gov.bank.autonomous".into(), "autonomous"),
        Tip::Item('A', "gov.bank.subordinate".into(), "subordinate"),
    ];
    if keys::segmented(ui, &mut bank, &options, &tips) {
        cx.commands.push(GameCommand::SetCentralBank {
            tag: cx.tag.to_owned(),
            bank,
        });
        cx.drafts.touch(cx.snap.tick);
        cx.drafts.bank = Some(bank);
    }
    bf_ui_kit::gap(ui, space::XS);
    let current: Option<u16> = match cx.drafts.rate {
        Some(r) => r,
        None => m.rate_command.map(|r| (fx(r) * 10.0).round() as u16),
    };
    let mut fixed = current.is_some();
    let options = [
        (false, i18n.tr("gov-rate-rule")),
        (true, i18n.tr("gov-rate-fixed")),
    ];
    let shown = current.unwrap_or_else(|| (rate * 10.0).round() as u16);
    let tips = [
        Tip::Item('V', "gov.rate.rule".into(), "rule"),
        Tip::Item('V', "gov.rate.fixed".into(), "fixed"),
    ];
    if keys::segmented(ui, &mut fixed, &options, &tips) {
        let rate = fixed.then_some(shown);
        cx.commands.push(GameCommand::SetPolicyRate {
            tag: cx.tag.to_owned(),
            rate,
        });
        cx.drafts.touch(cx.snap.tick);
        cx.drafts.rate = Some(rate);
    }
    let max = (fx(MAX_RATE) * 10.0).round() as u16;
    let tip = i18n.tr("gov-tip-rate-step");
    let step = control_row(ui, &i18n.tr("gov-policy-rate"), |ui| {
        super::gov_ui::stepper_typed(
            ui,
            &p(f64::from(shown) / 10.0, 1),
            super::gov_ui::STEP_VALUE_W,
            &tip,
            shown > 0,
            shown < max,
            StepTips {
                family: 'V',
                id: "gov.rate",
                row: 0,
            },
            super::gov_ui::typed_pct(i18n, f64::from(shown) / 10.0, 0.0, f64::from(max) / 10.0, 1),
        )
    });
    if let Some(new) = super::gov_ui::step_to(step, shown.into(), RATE_STEP, 10.0, 0, max.into()) {
        let new = new as u16;
        cx.commands.push(GameCommand::SetPolicyRate {
            tag: cx.tag.to_owned(),
            rate: Some(new),
        });
        cx.drafts.touch(cx.snap.tick);
        cx.drafts.rate = Some(Some(new));
    }
    pending_note(ui, cx);
    if let Some(issue) = v.issuance {
        bf_ui_kit::gap(ui, space::MD);
        super::issuance::show(ui, cx, &issue);
    }
}

fn debt(ui: &mut Ui, i18n: &I18n, v: &GovernmentView) {
    let m = &v.money;
    let b = &v.budget;
    let gdp = v.gdp_last_year;
    let p = |x: f64, d: usize| pct(i18n, x, d);

    bf_ui_kit::heading(ui, &i18n.tr("gov-debt"));
    let total = fx(m.total_debt());
    let holders = [
        (fx(m.debt_home), "gov-debt-home", "gov-tip-debt-home"),
        (fx(m.debt_bank), "gov-debt-bank", "gov-tip-debt-bank"),
        (fx(m.debt_abroad), "gov-debt-abroad", "gov-tip-debt-abroad"),
        (fx(m.debt_fx_local()), "gov-debt-fx", "gov-tip-debt-fx"),
    ];
    for (amount, label, tip) in holders {
        let tip = i18n.tr_args(
            tip,
            &[
                ("amount", arg(money(i18n, amount))),
                ("gdp", arg(of_gdp(i18n, amount, gdp))),
                (
                    "share",
                    arg(p(
                        if total > 0.0 {
                            amount / total * 100.0
                        } else {
                            0.0
                        },
                        0,
                    )),
                ),
                ("fx", arg(money(i18n, fx(m.debt_fx)))),
                ("real", arg(i18n.decimal(fx(m.real_exchange()), 1))),
            ],
        );
        let value = money(i18n, amount);
        Account::new(&i18n.tr(label), &value, &tip)
            .share(if total > 0.0 { amount / total } else { 0.0 })
            .show(ui);
    }
    let tip = i18n.tr_args(
        "gov-tip-debt-total",
        &[
            ("gdp", arg(of_gdp(i18n, total, gdp))),
            ("gdp_value", arg(money(i18n, gdp))),
        ],
    );
    let value = i18n.tr_args(
        "gov-debt-total-value",
        &[
            ("amount", arg(money(i18n, total))),
            ("gdp", arg(of_gdp(i18n, total, gdp))),
        ],
    );
    Account::new(&i18n.tr("gov-debt-total"), &value, &tip)
        .total()
        .show(ui);
    bf_ui_kit::gap(ui, space::MD);

    bf_ui_kit::heading(ui, &i18n.tr("gov-interest"));
    let interest = fx(b.interest) * WEEKS;
    let revenue = fx(b.revenue) * WEEKS;
    let tip = i18n.tr_args(
        "gov-tip-interest-paid",
        &[
            ("week", arg(money(i18n, fx(b.interest)))),
            (
                "revenue",
                arg(if revenue > 0.0 {
                    p(interest / revenue * 100.0, 1)
                } else {
                    "—".into()
                }),
            ),
            ("gdp", arg(of_gdp(i18n, interest, gdp))),
        ],
    );
    let value = money(i18n, interest);
    Account::new(&i18n.tr("gov-interest-paid"), &value, &tip).show(ui);
    let rows = [
        ("gov-bond-rate", fx(m.bond_rate), "gov-tip-bond-rate"),
        ("gov-fx-rate", fx(m.fx_rate), "gov-tip-fx-rate"),
        ("gov-cost-local", fx(m.cost_local), "gov-tip-cost"),
        ("gov-cost-fx", fx(m.cost_fx), "gov-tip-cost"),
    ];
    for (label, rate, tip) in rows {
        let value = p(rate, 2);
        Account::new(&i18n.tr(label), &value, &i18n.tr(tip)).show(ui);
    }
    bf_ui_kit::gap(ui, space::MD);

    bf_ui_kit::heading(ui, &i18n.tr("gov-defaults"));
    let year = v.date.year;
    let tip = i18n.tr_args(
        "gov-tip-defaults",
        &[("history", arg(i18n.decimal(fx(m.default_history), 2)))],
    );
    let value = i18n.int(i64::from(m.defaults));
    Account::new(&i18n.tr("gov-defaults-count"), &value, &tip)
        .tone(if m.defaults > 0 {
            ink(ui).danger
        } else {
            ink(ui).text
        })
        .show(ui);
    let (value, tip) = if m.excluded_until > year {
        (
            i18n.tr_args(
                "gov-excluded-until",
                &[("year", arg(m.excluded_until.to_string()))],
            ),
            i18n.tr("gov-tip-excluded"),
        )
    } else {
        (i18n.tr("gov-credit-open"), i18n.tr("gov-tip-credit-open"))
    };
    Account::new(&i18n.tr("gov-foreign-credit"), &value, &tip).show(ui);
    let value = money(i18n, fx(m.foreign_assets));
    Account::new(
        &i18n.tr("gov-foreign-assets"),
        &value,
        &i18n.tr("gov-tip-foreign-assets"),
    )
    .show(ui);
    if let Some(d) = &v.private_debt {
        bf_ui_kit::gap(ui, space::MD);
        private_debt(ui, i18n, d, gdp);
    }
}

/// C2: what the investment fund owes the savers, and its last week of service.
fn private_debt(ui: &mut Ui, i18n: &I18n, d: &PrivateDebtView, gdp: f64) {
    let p = |x: f64, d: usize| pct(i18n, x, d);
    bf_ui_kit::heading(ui, &i18n.tr("gov-private-debt"));
    let tip = i18n.tr_args(
        "gov-tip-private-debt-stock",
        &[("gdp_value", arg(money(i18n, gdp)))],
    );
    let value = i18n.tr_args(
        "gov-debt-total-value",
        &[
            ("amount", arg(money(i18n, d.stock))),
            ("gdp", arg(of_gdp(i18n, d.stock, gdp))),
        ],
    );
    Account::new(&i18n.tr("gov-private-debt-stock"), &value, &tip)
        .strong()
        .show(ui);
    let tip = i18n.tr_args(
        "gov-tip-private-debt-rate",
        &[
            ("premium", arg(p(d.premium, 1))),
            ("weeks", arg(i18n.int(d.term_weeks))),
        ],
    );
    let value = p(d.rate, 2);
    Account::new(&i18n.tr("gov-private-debt-rate"), &value, &tip).show(ui);
    let rows = [
        (
            d.interest,
            "gov-private-debt-interest",
            "gov-tip-private-debt-interest",
        ),
        (
            d.principal,
            "gov-private-debt-principal",
            "gov-tip-private-debt-principal",
        ),
        (
            d.arrears,
            "gov-private-debt-arrears",
            "gov-tip-private-debt-arrears",
        ),
    ];
    for (amount, label, tip) in rows {
        let (value, label_text, tip) = (money(i18n, amount), i18n.tr(label), i18n.tr(tip));
        let late = label == "gov-private-debt-arrears" && amount > 0.0;
        Account::new(&label_text, &value, &tip)
            .tone(if late { ink(ui).danger } else { ink(ui).text })
            .show(ui);
    }
}

/// The balance of payments of the last full year (`econ::payments::view`): the current account
/// and the financial account, each in dollars and as a share of that year's GDP, with its lines
/// on hover.
fn external(ui: &mut Ui, i18n: &I18n, v: &GovernmentView) {
    let pv = &v.payments;
    bf_ui_kit::gap(ui, space::SM);
    if pv.year == 0 {
        bf_ui_kit::caption(ui, &i18n.tr("gov-external"));
        bf_ui_kit::small(ui, &i18n.tr("gov-external-none"));
        return;
    }
    bf_ui_kit::caption(
        ui,
        &i18n.tr_args("gov-external-year", &[("year", arg(pv.year.to_string()))]),
    );
    let gdp = fx(pv.gdp);
    let value = |x: f64| {
        let amount = super::budget::signed_money(i18n, x);
        if gdp > 0.0 {
            i18n.tr_args(
                "gov-external-value",
                &[
                    ("amount", arg(amount)),
                    ("share", arg(of_gdp(i18n, x, gdp))),
                ],
            )
        } else {
            amount
        }
    };
    let line = |key: &str, x: laplace_schelling::Fixed| {
        i18n.tr_args(
            "gov-external-line",
            &[
                ("line", arg(i18n.tr(key))),
                // A sum never breaks across lines.
                (
                    "amount",
                    arg(super::budget::signed_money(i18n, fx(x)).replace(' ', "\u{a0}")),
                ),
            ],
        )
    };
    let tone = |x: f64| {
        if x < 0.0 {
            ink(ui).danger
        } else {
            ink(ui).text
        }
    };
    let current = fx(pv.current_account);
    let tip = [
        i18n.tr("gov-tip-current") + "\n",
        line("gov-external-goods", pv.goods),
        line("gov-external-services", pv.services),
        line("gov-external-interest", pv.interest + pv.ledger_interest),
        line("gov-external-remittances", pv.remittances),
        line("gov-external-transfers", pv.transfers),
    ]
    .join("\n");
    Account::new(&i18n.tr("gov-current-account"), &value(current), &tip)
        .tone(tone(current))
        .show(ui);
    let financial = fx(pv.financial_account);
    let mut lines = vec![
        i18n.tr("gov-tip-financial") + "\n",
        line("gov-external-bonds", pv.bonds),
        line("gov-external-principal", pv.principal + pv.ledger_principal),
        line("gov-external-fdi", pv.direct_investment),
    ];
    if fx(pv.not_settled).abs() >= 0.5 {
        lines.push(line("gov-external-not-settled", pv.not_settled));
    }
    Account::new(
        &i18n.tr("gov-financial-account"),
        &value(financial),
        &lines.join("\n"),
    )
    .show(ui);
}

/// A confidence's word: panic, fear, calm, confidence or euphoria.
pub(super) fn mood(level: i32) -> &'static str {
    match level {
        ..=-500 => "conf-mood-panic",
        -499..=-1 => "conf-mood-fear",
        0..=199 => "conf-mood-calm",
        200..=599 => "conf-mood-confident",
        _ => "conf-mood-euphoria",
    }
}

/// C3: the three confidences, the month's terms and the effects in force; C1: the month's
/// reading they come from. Read only: the deposit insurance is a state here (C3a is open).
/// Two columns of account rows, each filled by its own function.
fn pair(ui: &mut Ui, left: impl FnOnce(&mut Ui), right: impl FnOnce(&mut Ui)) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = space::XXL;
        bf_ui_kit::columns(ui, 2, |cols| {
            for c in cols.iter_mut() {
                c.spacing_mut().item_spacing = egui::vec2(space::SM, space::XS);
            }
            left(&mut cols[0]);
            right(&mut cols[1]);
        });
    });
}

/// The confidence of the country's market: what each group feels and what shields it beside the
/// effects in force, then the month's reading behind them.
fn confidence(ui: &mut Ui, i18n: &I18n, c: &ConfidenceView) {
    let signed = |x: i32| {
        if x > 0 {
            format!("+{}", i18n.int(i64::from(x)))
        } else {
            i18n.int(i64::from(x))
        }
    };
    bf_ui_kit::heading(ui, &i18n.tr("conf-heading"));
    if c.run {
        let loss = pct(i18n, c.deposit_loss * 100.0, 2);
        let (label, value, tip) = (
            i18n.tr("conf-run"),
            i18n.tr("conf-run-on"),
            i18n.tr_args("conf-tip-run", &[("loss", arg(loss))]),
        );
        Account::new(&label, &value, &tip)
            .tone(ink(ui).danger)
            .strong()
            .show(ui);
    }
    pair(
        ui,
        |ui| confidence_levels(ui, i18n, c, &signed),
        |ui| confidence_effects(ui, i18n, c),
    );
    confidence_reading(ui, i18n, c);
}

fn confidence_levels(ui: &mut Ui, i18n: &I18n, c: &ConfidenceView, signed: &dyn Fn(i32) -> String) {
    let p = |x: f64, d: usize| pct(i18n, x, d);
    let rows = [
        (
            "conf-investors",
            "conf-tip-investors",
            c.levels[0],
            c.loss[0],
        ),
        ("conf-banks", "conf-tip-banks", c.levels[1], c.loss[1]),
        (
            "conf-households",
            "conf-tip-households",
            c.levels[2],
            c.loss[2],
        ),
    ];
    for (label, tip, level, loss) in rows {
        let value = i18n.tr_args(
            "conf-level-value",
            &[
                ("level", arg(signed(level))),
                ("mood", arg(i18n.tr(mood(level)))),
            ],
        );
        let tip = i18n.tr_args(tip, &[("loss", arg(signed(loss)))]);
        let label = i18n.tr(label);
        Account::new(&label, &value, &tip)
            .share((f64::from(level) + 1000.0) / 2000.0)
            .tone(if level < 0 {
                ink(ui).danger
            } else {
                ink(ui).text
            })
            .show(ui);
    }
    // With the dead band: what of the month's losses the confidence counted.
    if let (Some(band), Some(n)) = (c.deadband, c.counted()) {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "conf-deadband",
                &[
                    ("band", arg(p(f64::from(band) / 10.0, 1))),
                    ("investors", arg(signed(n[0]))),
                    ("banks", arg(signed(n[1]))),
                    ("households", arg(signed(n[2]))),
                ],
            ),
        );
    }
    let value = p(f64::from(c.fragility) / 10.0, 1);
    let (label, tip) = (i18n.tr("conf-fragility"), i18n.tr("conf-tip-fragility"));
    Account::new(&label, &value, &tip).show(ui);
    let value = signed(c.contagion);
    let (label, tip) = (
        i18n.tr("conf-contagion"),
        i18n.tr(if c.pull {
            "conf-tip-contagion-pull"
        } else {
            "conf-tip-contagion"
        }),
    );
    Account::new(&label, &value, &tip).show(ui);
    let value = c.last_crisis.to_string();
    let (label, tip) = (i18n.tr("conf-last-crisis"), i18n.tr("conf-tip-last-crisis"));
    Account::new(&label, &value, &tip).show(ui);
    let yes_no = |b: bool| i18n.tr(if b { "conf-yes" } else { "conf-no" });
    let value = yes_no(c.insured);
    let (label, tip) = (i18n.tr("conf-insured"), i18n.tr("conf-tip-insured"));
    Account::new(&label, &value, &tip).show(ui);
    let value = yes_no(c.lender);
    let (label, tip) = (i18n.tr("conf-lender"), i18n.tr("conf-tip-lender"));
    Account::new(&label, &value, &tip).show(ui);
}

fn confidence_effects(ui: &mut Ui, i18n: &I18n, c: &ConfidenceView) {
    let p = |x: f64, d: usize| pct(i18n, x, d);
    bf_ui_kit::small(ui, &i18n.tr("conf-effects"));
    let times = |x: f64| i18n.tr_args("conf-times", &[("x", arg(i18n.decimal(x, 2)))]);
    let effects = [
        ("conf-hurdle", "conf-tip-hurdle", p(c.hurdle * 100.0, 2)),
        ("conf-lending", "conf-tip-lending", times(c.lending)),
        (
            "conf-home-absorb",
            "conf-tip-home-absorb",
            times(c.home_absorb),
        ),
        (
            "conf-foreign-absorb",
            "conf-tip-foreign-absorb",
            times(c.foreign_absorb),
        ),
        (
            "conf-precaution",
            "conf-tip-precaution",
            p(c.precaution * 100.0, 1),
        ),
    ];
    for (label, tip, value) in effects {
        let (label, tip) = (i18n.tr(label), i18n.tr(tip));
        Account::new(&label, &value, &tip).show(ui);
    }
}

fn confidence_reading(ui: &mut Ui, i18n: &I18n, c: &ConfidenceView) {
    let Some(r) = &c.reading else {
        return;
    };
    let p = |x: f64, d: usize| pct(i18n, x, d);
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "conf-reading",
            &[
                ("month", arg(format!("{:02}", r.month))),
                ("year", arg(r.year.to_string())),
            ],
        ),
    );
    let trend = |t: Option<f64>, money_: bool| match t {
        Some(t) if money_ => money(i18n, t),
        Some(t) => p(t * 100.0, 1),
        None => "—".into(),
    };
    let profit = i18n.tr_args(
        "conf-tip-profit",
        &[
            ("trend", arg(trend(c.trend_profit, true))),
            ("losing", arg(i18n.int(r.losing_levels))),
        ],
    );
    let idle = i18n.tr_args(
        "conf-tip-unemployment",
        &[("trend", arg(trend(c.trend_idle, false)))],
    );
    let rows = [
        ("conf-profit", profit, money(i18n, r.profit)),
        ("conf-unemployment", idle, p(r.unemployment * 100.0, 1)),
        (
            "conf-utilization",
            i18n.tr("conf-tip-utilization"),
            p(r.utilization * 100.0, 0),
        ),
        (
            "conf-credit",
            i18n.tr("conf-tip-credit"),
            money(i18n, r.credit),
        ),
        ("conf-pool", i18n.tr("conf-tip-pool"), money(i18n, r.pool)),
        (
            "conf-rates",
            i18n.tr("conf-tip-rates"),
            format!("{} · {}", p(r.bond_rate, 2), p(r.policy_rate, 2)),
        ),
        (
            "conf-price-level",
            i18n.tr("conf-tip-price-level"),
            i18n.decimal(r.price_level, 1),
        ),
        (
            "conf-reserves",
            i18n.tr("conf-tip-reserves"),
            money(i18n, r.reserves),
        ),
    ];
    let show = |ui: &mut Ui, rows: &[(&str, String, String)]| {
        for (label, tip, value) in rows {
            Account::new(&i18n.tr(label), value, tip).show(ui);
        }
    };
    let (left, right) = rows.split_at(rows.len() / 2);
    pair(ui, |ui| show(ui, left), |ui| show(ui, right));
}

/// Capital across borders (`foreign_flow`) and its brake (`capital_brake`), under the external
/// accounts: the plants foreign funds own here and this country's own abroad, then the last
/// year's direct investment against the yearly ceiling the brake sets. The month's use of the
/// ceiling is not kept in the state, so the bar reads the last full year.
fn foreign_capital(ui: &mut Ui, i18n: &I18n, f: &ForeignCapitalView) {
    let p = |x: f64, d: usize| pct(i18n, x, d);
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::caption(ui, &i18n.tr("gov-foreign-capital"));
    let share = if f.all_levels > 0 {
        f.here_levels as f64 / f.all_levels as f64
    } else {
        0.0
    };
    let value = i18n.tr_args(
        "gov-foreign-here-value",
        &[
            ("levels", arg(i18n.int(f.here_levels))),
            ("share", arg(p(share * 100.0, 1))),
        ],
    );
    let top = f.top_owner.as_ref().map_or_else(
        || i18n.tr("gov-foreign-top-none"),
        |(tag, levels)| {
            i18n.tr_args(
                "gov-foreign-top",
                &[
                    ("country", arg(crate::text::country_name(i18n, tag))),
                    ("levels", arg(i18n.int(*levels))),
                ],
            )
        },
    );
    let tip = i18n.tr_args(
        "gov-tip-foreign-here",
        &[
            ("owners", arg(i18n.int(f.here_owners as i64))),
            ("top", arg(top)),
            ("building", arg(i18n.int(f.building_here as i64))),
            ("retained", arg(money(i18n, f.retained_here))),
        ],
    );
    let label = i18n.tr("gov-foreign-here");
    Account::new(&label, &value, &tip).share(share).show(ui);
    let value = i18n.tr_args(
        "gov-foreign-abroad-value",
        &[
            ("levels", arg(i18n.int(f.abroad_levels))),
            ("hosts", arg(i18n.int(f.abroad_hosts as i64))),
        ],
    );
    let tip = i18n.tr_args(
        "gov-tip-foreign-abroad",
        &[("retained", arg(money(i18n, f.retained_abroad)))],
    );
    let label = i18n.tr("gov-foreign-abroad");
    Account::new(&label, &value, &tip).show(ui);
    let state = |on: bool| {
        i18n.tr(if on {
            "gold-controls-on"
        } else {
            "gold-controls-off"
        })
    };
    // The yearly ceiling a host takes, and how much of it the last full year used.
    let ceiling = f.gdp * f.max_inflow;
    let used = if ceiling > 0.0 {
        f.fdi_in / ceiling
    } else {
        0.0
    };
    let value = if f.year > 0 && ceiling > 0.0 {
        i18n.tr_args(
            "gov-foreign-brake-value",
            &[
                ("state", arg(state(f.brake))),
                ("used", arg(p(used * 100.0, 0))),
            ],
        )
    } else {
        state(f.brake)
    };
    // With `capital_by_gap` the cap on what leaves is the gap's, not the brake's.
    let tip_key = if f.gap_cap.is_some() {
        "gov-tip-foreign-brake-gap"
    } else {
        "gov-tip-foreign-brake"
    };
    let tip = i18n.tr_args(
        tip_key,
        &[
            ("abroad", arg(p(f.abroad_cap * 100.0, 0))),
            ("inflow", arg(p(f.max_inflow * 100.0, 0))),
            ("ceiling", arg(money(i18n, ceiling))),
            ("year", arg(f.year.to_string())),
            ("in", arg(money(i18n, f.fdi_in))),
            ("out", arg(money(i18n, f.fdi_out))),
        ],
    );
    let label = i18n.tr("gov-foreign-brake");
    let mut row = Account::new(&label, &value, &tip);
    if f.year > 0 && ceiling > 0.0 {
        row = row.share(used);
    }
    row.show(ui);
    if let Some(cap) = f.gap_cap {
        let value = i18n.tr_args(
            "gov-foreign-by-gap-value",
            &[("cap", arg(p(cap * 100.0, 0)))],
        );
        let tip = i18n.tr_args("gov-tip-foreign-by-gap", &[("cap", arg(p(cap * 100.0, 0)))]);
        let label = i18n.tr("gov-foreign-by-gap");
        Account::new(&label, &value, &tip).show(ui);
    }
    if let Some((premium, slope)) = f.share_risk {
        let value = i18n.tr_args(
            "gov-foreign-share-risk-value",
            &[("premium", arg(p(premium * 100.0, 1)))],
        );
        let tip = i18n.tr_args(
            "gov-tip-foreign-share-risk",
            &[("slope", arg(p(slope * 100.0, 0)))],
        );
        let label = i18n.tr("gov-foreign-share-risk");
        Account::new(&label, &value, &tip).show(ui);
    }
    let value = state(f.local_payout);
    let (label, tip) = (
        i18n.tr("gov-foreign-local-payout"),
        i18n.tr("gov-tip-foreign-local-payout"),
    );
    Account::new(&label, &value, &tip).show(ui);
}
