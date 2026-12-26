//! Government tab: the budget. Revenue by tax class, spending by item, the balance and the
//! treasury on the left; tax rates and the budget levers on the right, with the way to the public
//! works (Works tab) and the migration law (Laws tab). Every figure carries the sum behind it in
//! its tooltip.

use bf_i18n::{Arg, I18n};
use bf_sim::econ::public::{MAX_TAX, PUBLIC_PAY, RESERVE_WEEKS, historical_rates};
use bf_sim::econ::state::TAX_CLASSES;
use bf_sim::game::GameCommand;
use bf_ui_kit::theme::sans_medium;
use bf_ui_kit::tokens::{size, space};
use bf_ui_kit::{dossier, figure, ink, on_paper};
use egui::Ui;

use super::gov_ui::{
    Account, STEP_VALUE_W, StepTips, control_row, step_to, stepper_typed, typed_pct,
};
use super::government::TabContext;
use crate::government::GovernmentView;
use crate::keys::{self, Tip};
use crate::text::money;

/// Weeks in the year the weekly accounts are multiplied by.
pub const WEEKS: f64 = 52.0;
/// Step of a tax rate, in thousandths (one point).
const TAX_STEP: i32 = 10;

pub fn pct(i18n: &I18n, percent: f64, digits: usize) -> String {
    i18n.tr_args(
        "gov-pct",
        &[("value", Arg::String(i18n.decimal(percent, digits)))],
    )
}

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

fn fx(x: laplace_schelling::Fixed) -> f64 {
    x.to_f64_lossy()
}

/// Money with the minus sign ahead of the currency: "−US$ 1,6 bilhão".
pub fn signed_money(i18n: &I18n, value: f64) -> String {
    if value < 0.0 {
        format!("−{}", money(i18n, -value))
    } else {
        money(i18n, value)
    }
}

/// "US$ 9,3 bilhões · 12,7 % do PIB"; the amount alone without a GDP.
pub fn with_gdp(i18n: &I18n, amount: String, yearly: f64, gdp: f64) -> String {
    if gdp > 0.0 {
        i18n.tr_args(
            "gov-amount-gdp",
            &[
                ("amount", arg(amount)),
                ("gdp", arg(pct(i18n, yearly / gdp * 100.0, 1))),
            ],
        )
    } else {
        amount
    }
}

/// The purchases: what the state buys, and the rule that sets how much, term by term.
fn goods_tip(i18n: &I18n, v: &GovernmentView) -> String {
    let r = &v.goods_rule;
    let y = |x: f64| money(i18n, x * WEEKS);
    let planned = r.revenue + r.deficit_room - r.committed;
    i18n.tr_args(
        "gov-tip-goods",
        &[
            ("revenue", arg(y(r.revenue))),
            ("room", arg(y(r.deficit_room))),
            ("committed", arg(y(r.committed))),
            ("planned", arg(signed_money(i18n, planned * WEEKS))),
            ("floor", arg(y(r.floor))),
            ("kept", arg(pct(i18n, r.austerity * 100.0, 0))),
            ("total", arg(y(r.total))),
        ],
    )
}

/// Share of the GDP of a yearly amount, as text ("—" without a GDP).
pub fn of_gdp(i18n: &I18n, yearly: f64, gdp: f64) -> String {
    if gdp > 0.0 {
        pct(i18n, yearly / gdp * 100.0, 1)
    } else {
        "—".into()
    }
}

/// What the screen's shares of GDP are taken over, in a country with colonies: the bar shows the
/// metropole's GDP alone, and the treasury answers for both.
pub fn gdp_base(cx: &TabContext<'_>, gdp: f64) -> Option<String> {
    let colonies = cx
        .world
        .and_then(|w| w.countries.iter().find(|c| c.tag() == cx.tag))
        .is_some_and(crate::world::Country::has_colonies);
    (colonies && gdp > 0.0).then(|| {
        cx.i18n.tr_args(
            "gov-gdp-with-colonies",
            &[("gdp", arg(money(cx.i18n, gdp)))],
        )
    })
}

/// The four figures the tab is about, above what scrolls: revenue, spending, the balance and the
/// cash, each with the sum behind it on hover.
pub fn head(ui: &mut Ui, cx: &mut TabContext<'_>) {
    let i18n = cx.i18n;
    let Some(v) = cx.view else {
        return;
    };
    let b = &v.budget;
    let gdp = v.gdp_last_year;
    let revenue = v.received();
    let spending = v.paid_out();
    let balance = v.balance();
    let year = |x: f64| arg(money(i18n, x * WEEKS));
    let share = |x: f64| arg(of_gdp(i18n, x * WEEKS, gdp));
    let sign = |x: f64, good| if x < 0.0 { ink(ui).danger } else { good };
    let figures = [
        (
            "gov-revenue-total",
            money(i18n, revenue * WEEKS),
            Some(revenue),
            ink(ui).text,
            i18n.tr_args(
                "gov-tip-revenue",
                &[
                    ("week", arg(money(i18n, revenue))),
                    ("year", year(revenue)),
                    ("gdp", share(revenue)),
                    ("avg", year(fx(b.revenue_avg))),
                ],
            ),
        ),
        (
            "gov-spending-total",
            money(i18n, spending * WEEKS),
            Some(spending),
            ink(ui).text,
            i18n.tr_args("gov-tip-spending", &[("gdp", share(spending))]),
        ),
        (
            "gov-balance",
            signed_money(i18n, balance * WEEKS),
            Some(balance),
            sign(balance, ink(ui).positive),
            i18n.tr_args(
                if balance < 0.0 {
                    "gov-tip-deficit"
                } else {
                    "gov-tip-surplus"
                },
                &[
                    ("revenue", year(revenue)),
                    ("spending", year(spending)),
                    ("balance", year(balance.abs())),
                    ("gdp", share(balance.abs())),
                    ("bank", year(fx(b.issued))),
                ],
            ),
        ),
        (
            "gov-treasury",
            signed_money(i18n, v.treasury),
            None,
            sign(v.treasury, ink(ui).text),
            i18n.tr_args(
                "gov-tip-treasury",
                &[
                    ("cash", arg(signed_money(i18n, v.treasury))),
                    ("reserve", arg(money(i18n, v.reserve()))),
                    ("weeks", arg(RESERVE_WEEKS.to_string())),
                    ("avg", arg(money(i18n, fx(b.revenue_avg)))),
                ],
            ),
        ),
    ];
    ui.spacing_mut().item_spacing.y = space::XS;
    bf_ui_kit::small(ui, &i18n.tr("gov-budget-basis"));
    if let Some(base) = gdp_base(cx, gdp) {
        bf_ui_kit::small(ui, &base);
    }
    bf_ui_kit::gap(ui, space::XS);
    let band = ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = space::LG;
        bf_ui_kit::columns(ui, figures.len(), |cols| {
            for (ui, (label, value, of, tone, tip)) in cols.iter_mut().zip(figures) {
                let block = ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = space::XXS;
                    bf_ui_kit::small(ui, &i18n.tr(label));
                    ui.label(
                        egui::RichText::new(value)
                            .font(figure(ui, sans_medium(size::BODY)))
                            .color(tone),
                    );
                    if let Some(x) = of.filter(|_| gdp > 0.0) {
                        let part = pct(i18n, x * WEEKS / gdp * 100.0, 1);
                        bf_ui_kit::small(ui, &i18n.tr_args("gov-of-gdp", &[("gdp", arg(part))]));
                    }
                });
                block.response.on_hover_text(bf_ui_kit::tooltip_text(&tip));
            }
        });
    });
    if on_paper(ui) {
        // The totals of the account, between the lines that close one.
        let rect = band.response.rect.expand2(egui::vec2(0.0, space::XXS));
        dossier::total_lines(ui, rect);
        bf_ui_kit::gap(ui, space::SM);
    } else {
        bf_ui_kit::divider(ui);
    }
}

pub fn show(ui: &mut Ui, cx: &mut TabContext<'_>) {
    let Some(v) = cx.view else {
        bf_ui_kit::muted(ui, &cx.i18n.tr(super::government::waiting_key(cx.snap)));
        return;
    };
    ui.spacing_mut().item_spacing.x = space::XXL;
    bf_ui_kit::columns(ui, 2, |cols| {
        for c in cols.iter_mut() {
            c.spacing_mut().item_spacing = egui::vec2(space::SM, space::XS);
        }
        accounts(&mut cols[0], cx.i18n, v);
        other_pages(&mut cols[0], cx, v);
        controls(&mut cols[1], cx, v);
    });
}

fn accounts(ui: &mut Ui, i18n: &I18n, v: &GovernmentView) {
    let b = &v.budget;
    let gdp = v.gdp_last_year;
    let revenue = v.received();
    let tax = v.tax_by_class();

    bf_ui_kit::heading(ui, &i18n.tr("gov-revenue"));
    // The income tax and, set in under it, the part each class pays: they add up to it.
    let [income, indirect, firms, customs] = v.revenue_sources();
    let tip = i18n.tr("gov-tip-income-tax");
    let value = money(i18n, income * WEEKS);
    Account::new(&i18n.tr("gov-income-tax"), &value, &tip)
        .share(if revenue > 0.0 { income / revenue } else { 0.0 })
        .show(ui);
    for c in 0..TAX_CLASSES {
        let rate = fx(b.tax_rates[c]) * 100.0;
        let tip = i18n.tr_args(
            "gov-tip-class-tax",
            &[
                ("people", arg(i18n.compact(v.class_people[c] as f64))),
                ("income", arg(money(i18n, v.class_income[c] * WEEKS))),
                ("rate", arg(pct(i18n, rate, 1))),
                ("tax", arg(money(i18n, tax[c] * WEEKS))),
                ("members", arg(i18n.tr(&format!("gov-class-{c}-members")))),
            ],
        );
        let value = money(i18n, tax[c] * WEEKS);
        let label = i18n.tr(&format!("gov-class-{c}"));
        Account::new(&label, &value, &tip)
            .share(if revenue > 0.0 { tax[c] / revenue } else { 0.0 })
            .part()
            .show(ui);
    }
    // The other sources, each with its cause; a source that gave nothing is not listed.
    let effects = &v.laws.effects[0];
    if indirect > 0.0 {
        let caps: Vec<String> = (0..TAX_CLASSES)
            .map(|c| {
                i18n.tr_args(
                    "gov-cap-class",
                    &[
                        ("class", arg(i18n.tr(&format!("gov-class-{c}")))),
                        ("cap", arg(pct(i18n, fx(effects.tax_caps[c]) * 100.0, 0))),
                    ],
                )
            })
            .collect();
        let tip = i18n.tr_args(
            "gov-tip-indirect",
            &[
                ("caps", arg(caps.join(", "))),
                (
                    "ceiling",
                    arg(pct(
                        i18n,
                        fx(bf_sim::econ::public::INDIRECT_CEILING) * 100.0,
                        0,
                    )),
                ),
                ("rate", arg(pct(i18n, fx(b.indirect_rate) * 100.0, 1))),
                ("week", arg(money(i18n, indirect))),
            ],
        );
        let value = money(i18n, indirect * WEEKS);
        Account::new(&i18n.tr("gov-indirect-tax"), &value, &tip)
            .share(indirect / revenue.max(1e-9))
            .show(ui);
    }
    if firms > 0.0 {
        let tip = i18n.tr_args(
            "gov-tip-state-firms",
            &[
                (
                    "ownership",
                    arg(pct(i18n, fx(effects.state_ownership) * 100.0, 0)),
                ),
                (
                    "paid",
                    arg(pct(i18n, fx(effects.state_profit_to_treasury) * 100.0, 0)),
                ),
                ("week", arg(money(i18n, firms))),
            ],
        );
        let value = money(i18n, firms * WEEKS);
        Account::new(&i18n.tr("gov-state-firms"), &value, &tip)
            .share(firms / revenue.max(1e-9))
            .show(ui);
    }
    if customs > 0.0 {
        let tip = i18n.tr_args(
            "gov-tip-customs",
            &[
                ("week", arg(money(i18n, customs))),
                ("year", arg(money(i18n, customs * WEEKS))),
                ("gdp", arg(of_gdp(i18n, customs * WEEKS, gdp))),
            ],
        );
        let value = money(i18n, customs * WEEKS);
        Account::new(&i18n.tr("gov-customs"), &value, &tip)
            .share(customs / revenue.max(1e-9))
            .show(ui);
    }
    let [from, to] = v.between_governments;
    between_governments(ui, i18n, v, "gov-from-governments", from, revenue);
    bf_ui_kit::gap(ui, space::MD);

    bf_ui_kit::heading(ui, &i18n.tr("gov-spending"));
    let spending = v.spending();
    let total = v.paid_out();
    let wage_pct = pct(i18n, fx(PUBLIC_PAY) * 100.0, 0);
    let debt = fx(v.money.total_debt());
    let interest_cost = if debt > 0.0 {
        pct(i18n, v.debt_interest() * WEEKS / debt * 100.0, 1)
    } else {
        "—".into()
    };
    let tips = [
        i18n.tr_args(
            "gov-tip-payroll",
            &[
                ("workers", arg(i18n.compact(v.gov_workers as f64))),
                ("pay", arg(wage_pct.clone())),
            ],
        ),
        goods_tip(i18n, v),
        i18n.tr("gov-tip-services"),
        i18n.tr("gov-tip-works"),
        i18n.tr_args(
            "gov-tip-interest",
            &[
                ("debt", arg(money(i18n, debt))),
                ("cost", arg(interest_cost)),
            ],
        ),
    ];
    for (k, (amount, tip)) in spending.iter().zip(&tips).enumerate() {
        let value = money(i18n, amount * WEEKS);
        let tip = format!(
            "{tip}\n{}",
            i18n.tr_args(
                "gov-tip-yearly",
                &[
                    ("week", arg(money(i18n, *amount))),
                    ("year", arg(value.clone())),
                    ("gdp", arg(of_gdp(i18n, amount * WEEKS, gdp))),
                ],
            )
        );
        Account::new(&i18n.tr(&format!("gov-spend-{k}")), &value, &tip)
            .share(if total > 0.0 { amount / total } else { 0.0 })
            .bar(if k == 4 {
                ink(ui).danger
            } else {
                ink(ui).accent
            })
            .show(ui);
        // Research: the treasury's part is inside public services; the firms pay the rest out of
        // their fund. The law sets the treasury's share; the weight of "Research" among the public
        // works sets how much research the state wants.
        let [state, firms] = v.research;
        if k == 2 && state + firms > 0.0 {
            let value = money(i18n, state * WEEKS);
            let tip = i18n.tr_args(
                "gov-tip-research",
                &[
                    ("state", arg(money(i18n, state * WEEKS))),
                    ("firms", arg(money(i18n, firms * WEEKS))),
                    ("share", arg(pct(i18n, v.research_state_share * 100.0, 0))),
                    ("gdp", arg(of_gdp(i18n, (state + firms) * WEEKS, gdp))),
                ],
            );
            Account::new(&i18n.tr("gov-spend-research"), &value, &tip)
                .share(if total > 0.0 { state / total } else { 0.0 })
                .part()
                .bar(ink(ui).accent)
                .show(ui);
        }
    }
    between_governments(ui, i18n, v, "gov-to-governments", to, total);
    bf_ui_kit::gap(ui, space::MD);
    let value = money(i18n, fx(b.issued) * WEEKS);
    let tip = i18n.tr("gov-tip-issued");
    Account::new(&i18n.tr("gov-issued"), &value, &tip).show(ui);
}

/// The week's service of the debts between governments, one side of it; nothing without any.
fn between_governments(
    ui: &mut Ui,
    i18n: &I18n,
    v: &GovernmentView,
    key: &str,
    week: f64,
    total: f64,
) {
    if week <= 0.0 {
        return;
    }
    let value = money(i18n, week * WEEKS);
    let tip = format!(
        "{}\n{}",
        i18n.tr(&format!("{key}-tip")),
        i18n.tr_args(
            "gov-tip-yearly",
            &[
                ("week", arg(money(i18n, week))),
                ("year", arg(value.clone())),
                ("gdp", arg(of_gdp(i18n, week * WEEKS, v.gdp_last_year))),
            ],
        )
    );
    Account::new(&i18n.tr(key), &value, &tip)
        .share(week / total.max(1e-9))
        .show(ui);
}

/// Thousandths a rate shows as (the command's unit).
fn milli(x: laplace_schelling::Fixed) -> u16 {
    (x.to_f64_lossy() * 1000.0).round().clamp(0.0, 1000.0) as u16
}

fn controls(ui: &mut Ui, cx: &mut TabContext<'_>, v: &GovernmentView) {
    let i18n = cx.i18n;
    let b = &v.budget;
    let year = v.date.year;
    let rule: Vec<f64> = historical_rates(year)
        .iter()
        .map(|r| (fx(*r) * fx(b.adjust)).min(fx(MAX_TAX)))
        .collect();

    super::treasury_folder::show(ui, cx);
    // Taxes.
    bf_ui_kit::heading(ui, &i18n.tr("gov-taxes"));
    let (auto, rates): (bool, [u16; TAX_CLASSES]) = match cx.drafts.tax {
        Some(Some(r)) => (false, r),
        Some(None) => (
            true,
            std::array::from_fn(|c| (rule[c] * 1000.0).round() as u16),
        ),
        None => (b.tax_auto, std::array::from_fn(|c| milli(b.tax_rates[c]))),
    };
    let mut mode = auto;
    let options = [
        (true, i18n.tr("gov-tax-rule")),
        (false, i18n.tr("gov-tax-fixed")),
    ];
    let tips = [
        Tip::Item('T', "gov.tax.rule".into(), "rule"),
        Tip::Item('T', "gov.tax.fixed".into(), "fixed"),
    ];
    if keys::segmented(ui, &mut mode, &options, &tips) {
        let rates = (!mode).then_some(rates);
        cx.commands.push(GameCommand::SetTaxRates {
            tag: cx.tag.to_owned(),
            rates,
        });
        cx.drafts.touch(cx.snap.tick);
        cx.drafts.tax = Some(rates);
    }
    let adjust = fx(b.adjust);
    for c in 0..TAX_CLASSES {
        let base = fx(historical_rates(year)[c]) * 100.0;
        let tip = i18n.tr_args(
            "gov-tip-tax-rule",
            &[
                ("year", arg(year.to_string())),
                ("base", arg(pct(i18n, base, 1))),
                ("adjust", arg(i18n.decimal(adjust, 2))),
                ("rule", arg(pct(i18n, rule[c] * 100.0, 1))),
                ("max", arg(pct(i18n, fx(MAX_TAX) * 100.0, 0))),
            ],
        );
        let now = rates[c];
        let max = milli(MAX_TAX);
        let step = control_row(ui, &i18n.tr(&format!("gov-class-{c}")), |ui| {
            stepper_typed(
                ui,
                &pct(i18n, f64::from(now) / 10.0, 1),
                STEP_VALUE_W,
                &tip,
                now > 0,
                now < max,
                StepTips {
                    family: 'T',
                    id: &format!("gov.tax.{c}"),
                    row: c,
                },
                typed_pct(i18n, f64::from(now) / 10.0, 0.0, f64::from(max) / 10.0, 1),
            )
        });
        if let Some(to) = step_to(step, now.into(), TAX_STEP, 10.0, 0, max.into()) {
            let mut new = rates;
            new[c] = to as u16;
            cx.commands.push(GameCommand::SetTaxRates {
                tag: cx.tag.to_owned(),
                rates: Some(new),
            });
            cx.drafts.touch(cx.snap.tick);
            cx.drafts.tax = Some(Some(new));
        }
    }
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "gov-tax-adjust",
            &[("adjust", arg(i18n.decimal(adjust, 2)))],
        ),
    );
    pending_note(ui, cx);
    bf_ui_kit::gap(ui, space::MD);

    // The budget levers: payroll, pay, treasury, deficit.
    if let Some(l) = v.levers {
        super::levers::show(ui, cx, &l, v.purchases.as_ref(), v.admin.as_ref());
    }
    // MD4, paid propaganda, below the purchases.
    if let Some(p) = &v.propaganda {
        super::propaganda::show(ui, cx, p);
    }
    // EG1, the war economy, below the propaganda.
    if let Some(w) = &v.war_economy {
        super::war_economy::show(ui, cx, w);
    }
    if v.levers.is_some() || v.propaganda.is_some() || v.war_economy.is_some() {
        bf_ui_kit::gap(ui, space::MD);
    }

    campaign(ui, cx, v);
}

/// Under the accounts, for the levers' column is the longer: who decides in each folder, and what
/// moves money from other tabs, where it stands and the way there. The works go in one of the two.
fn other_pages(ui: &mut Ui, cx: &mut TabContext<'_>, v: &GovernmentView) {
    let i18n = cx.i18n;
    bf_ui_kit::gap(ui, space::MD);
    let works_listed = super::folders_overview::show(ui, cx, v);
    bf_ui_kit::caption(ui, &i18n.tr("gov-elsewhere"));
    if !works_listed {
        let public = v.works.iter().filter(|w| w.public).count();
        let queue = i18n.tr_args("gov-elsewhere-works", &[("n", Arg::Num(public as f64))]);
        let open = i18n.tr("gov-elsewhere-works-open");
        if elsewhere(ui, &queue, &open, 'I', "gov.link.works") {
            *cx.goto = Some(super::government::Tab::Works);
        }
    }
    let law = cx.drafts.migration.unwrap_or(v.laws.migration);
    let line = i18n.tr_args(
        "gov-elsewhere-migration",
        &[("law", arg(i18n.tr(super::migration_law::key(law))))],
    );
    let open = i18n.tr("gov-elsewhere-migration-open");
    if elsewhere(ui, &line, &open, 'Y', "gov.link.migration") {
        super::laws::open_group(ui.ctx(), cx, super::migration_law::GROUP);
        *cx.goto = Some(super::government::Tab::Laws);
    }
}

/// A line about what is set on another tab, and the link that goes there; true when pressed.
pub(super) fn elsewhere(
    ui: &mut Ui,
    line: &str,
    open: &str,
    letter: char,
    id: &'static str,
) -> bool {
    let b = control_row(ui, line, |ui| bf_ui_kit::link(ui, open));
    b.clicked() || keys::single(ui, id, letter, b.rect)
}

/// The adult literacy campaign, a budget programme: what it would cost and teach, or how it
/// goes; starting and stopping it take a confirmation step.
fn campaign(ui: &mut Ui, cx: &mut TabContext<'_>, v: &GovernmentView) {
    let Some(c) = v.campaign else { return };
    let i18n = cx.i18n;
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::heading(ui, &i18n.tr("gov-campaign"));
    let gdp = v.gdp_last_year;
    let running = c.years_left > 0;
    if running {
        bf_ui_kit::body(
            ui,
            &i18n.tr_args(
                "gov-campaign-running",
                &[
                    ("years", arg(c.years_left.to_string())),
                    ("taught", arg(i18n.compact(c.taught_last_year as f64))),
                    (
                        "cost",
                        arg(with_gdp(
                            i18n,
                            money(i18n, c.cost_last_month * 12.0),
                            c.cost_last_month * 12.0,
                            gdp,
                        )),
                    ),
                ],
            ),
        );
    } else {
        bf_ui_kit::body(
            ui,
            &i18n.tr_args(
                "gov-campaign-offer",
                &[
                    ("illiterate", arg(i18n.compact(c.illiterate as f64))),
                    ("enrolled", arg(i18n.compact(c.enrolled_per_year as f64))),
                    ("readers", arg(i18n.compact(c.readers_per_year as f64))),
                    (
                        "cost",
                        arg(with_gdp(
                            i18n,
                            money(i18n, c.cost_per_year),
                            c.cost_per_year,
                            gdp,
                        )),
                    ),
                ],
            ),
        );
    }
    bf_ui_kit::small(ui, &i18n.tr("gov-campaign-note"));
    let (ask, key) = if running {
        ("gov-campaign-stop", "gov.campaign.stop")
    } else {
        ("gov-campaign-start", "gov.campaign.start")
    };
    if !cx.drafts.campaign_confirm {
        let b = ui.button(i18n.tr(ask));
        let typed = keys::item(
            ui,
            'L',
            key.into(),
            if running { "stop" } else { "start" },
            b.rect,
        );
        if b.clicked() || typed {
            cx.drafts.campaign_confirm = true;
        }
        return;
    }
    // Confirmation step.
    bf_ui_kit::body(
        ui,
        &i18n.tr_args(
            if running {
                "gov-campaign-confirm-stop"
            } else {
                "gov-campaign-confirm-start"
            },
            &[("cost", arg(money(i18n, c.cost_per_year)))],
        ),
    );
    ui.horizontal(|ui| {
        let yes = ui.button(i18n.tr("gov-campaign-yes"));
        let yes_typed = keys::item(ui, 'L', "gov.campaign.yes".into(), "yes", yes.rect);
        let no = ui.button(i18n.tr("gov-campaign-no"));
        let no_typed = keys::item(ui, 'L', "gov.campaign.no".into(), "no", no.rect);
        if yes.clicked() || yes_typed {
            cx.commands.push(GameCommand::LiteracyCampaign {
                tag: cx.tag.to_owned(),
                on: !running,
            });
            cx.drafts.campaign_confirm = false;
        }
        if no.clicked() || no_typed {
            cx.drafts.campaign_confirm = false;
        }
    });
}

/// Says that changes made while paused apply when the game runs.
pub fn pending_note(ui: &mut Ui, cx: &TabContext<'_>) {
    let d = &cx.drafts;
    let pending = d.tax.is_some()
        || d.priority.is_some()
        || d.migration.is_some()
        || d.rate.is_some()
        || d.bank.is_some()
        || d.issuance.is_some()
        || d.posture.is_some()
        || d.controls.is_some()
        || d.levers.is_some();
    if pending && cx.snap.paused {
        bf_ui_kit::small(ui, &cx.i18n.tr("gov-pending"));
    }
}
