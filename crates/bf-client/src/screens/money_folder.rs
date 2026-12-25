//! The money folder of the government (`Switches::folder_delegation`, docs/delegation.pt-BR.md):
//! the strip that opens the money tab, with who holds its levers, and the head every lever there
//! shows: its value, whose it is, why it stands where it does, and the button that takes it from
//! the folder or hands it back. A lever taken starts from the value it has.

use bf_i18n::{Arg, I18n};
use bf_sim::delegation::Lever;
use bf_sim::econ::gold::{Posture, Regime};
use bf_sim::econ::money::{CentralBank, MAX_RATE, TARGET};
use bf_sim::game::GameCommand;
use bf_ui_kit::tokens::space;
use bf_ui_kit::{Button, ButtonSize, Tone};
use egui::Ui;

use super::budget::pct;
use super::gov_ui::{Account, StepTips, control_row};
use super::government::TabContext;
use super::money::RATE_STEP;
use crate::government::GovernmentView;
use crate::keys::{self, Tip};

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

fn fx(x: laplace_schelling::Fixed) -> f64 {
    x.to_f64_lossy()
}

/// A rate in percent as the commands carry it, in tenths of a point.
fn tenths(percent: f64) -> u16 {
    (percent * 10.0).round().max(0.0) as u16
}

/// Who decides a lever.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holder {
    Player,
    Folder,
    /// By law: the central bank.
    Bank,
}

/// What the head of a lever was asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Take,
    GiveBack,
}

/// The key tips of a lever: the letter of its controls, and its stable name.
fn letter(lever: Lever) -> (char, &'static str) {
    match lever {
        Lever::CentralBank => ('A', "bank"),
        Lever::PolicyRate => ('V', "rate"),
        Lever::Issuance => ('I', "issue"),
        Lever::GoldPosture => ('O', "posture"),
        Lever::CapitalControls => ('K', "controls"),
        Lever::GoodsTariffs => ('B', "goods"),
        Lever::PartnerTariffs => ('O', "partners"),
        Lever::MilitaryShare => ('M', "military"),
        Lever::ArmsOrders => ('H', "arms"),
        Lever::ServiceMonths => ('V', "service"),
        Lever::ResearchFocus => ('R', "focus"),
        Lever::WorksWeights => ('R', "weights"),
        Lever::WorksOrder => ('R', "order"),
        Lever::Payroll => ('F', "payroll"),
        Lever::PublicPay => ('F', "pay"),
        Lever::Treasury => ('F', "reserve"),
        Lever::DeficitCap => ('F', "cap"),
        Lever::Purchases => ('F', "purchases"),
        Lever::Propaganda => ('F', "propaganda"),
    }
}

/// The name of the folder that holds `lever`.
fn folder_of(lever: Lever) -> &'static str {
    match lever {
        Lever::GoodsTariffs | Lever::PartnerTariffs => "folder-trade",
        Lever::MilitaryShare | Lever::ArmsOrders | Lever::ServiceMonths => "folder-defence",
        Lever::ResearchFocus => "folder-research",
        Lever::WorksWeights | Lever::WorksOrder => "folder-works",
        Lever::Payroll
        | Lever::PublicPay
        | Lever::Treasury
        | Lever::DeficitCap
        | Lever::Purchases
        | Lever::Propaganda => "folder-treasury",
        Lever::CentralBank
        | Lever::PolicyRate
        | Lever::Issuance
        | Lever::GoldPosture
        | Lever::CapitalControls => "folder-money",
    }
}

/// The head of a lever: name and value; whose it is and the button that changes that; why.
pub fn head(
    ui: &mut Ui,
    i18n: &I18n,
    lever: Lever,
    (name, value, tip): (&str, &str, &str),
    holder: Holder,
    why: &str,
) -> Option<Act> {
    Account::new(name, value, tip).strong().show(ui);
    let mut act = None;
    ui.horizontal(|ui| {
        let (seal, tone) = match holder {
            Holder::Player => ("folder-seal-yours", Tone::Accent),
            Holder::Folder => (folder_of(lever), Tone::Neutral),
            Holder::Bank => ("folder-seal-bank", Tone::Neutral),
        };
        bf_ui_kit::badge(ui, &i18n.tr(seal), tone);
        let (label, key, asked) = match holder {
            Holder::Player => ("folder-give-back", "back", Act::GiveBack),
            Holder::Folder => ("folder-take", "take", Act::Take),
            Holder::Bank => return,
        };
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let button = Button::secondary(&i18n.tr(label))
                .size(ButtonSize::Small)
                .show(ui);
            let (family, id) = letter(lever);
            // What the button is for, to who hears the page instead of seeing it.
            let said = format!("{}: {name}", i18n.tr(label));
            button
                .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, said.as_str()));
            if button.clicked()
                || keys::item(ui, family, format!("gov.{id}.{key}"), key, button.rect)
            {
                act = Some(asked);
            }
        });
    });
    bf_ui_kit::small(ui, why);
    act
}

/// The levers as the player left them this tick.
struct Now {
    bank: CentralBank,
    subordinate: bool,
    /// The rate the government chose, in tenths of a point.
    rate: Option<u16>,
}

fn now(cx: &TabContext<'_>, v: &GovernmentView) -> Now {
    let bank = cx.drafts.bank.unwrap_or(v.money.bank);
    let subordinate = bf_sim::econ::money::Money {
        bank,
        ..v.money.clone()
    }
    .subordinate(v.date.year);
    Now {
        bank,
        subordinate,
        rate: cx
            .drafts
            .rate
            .unwrap_or_else(|| v.money.rate_command.map(|r| tenths(fx(r)))),
    }
}

/// Who holds `lever`; `None` where the country has no such lever now.
fn holder(cx: &TabContext<'_>, v: &GovernmentView, lever: Lever) -> Option<Holder> {
    let n = now(cx, v);
    let own = match lever {
        Lever::CentralBank => n.bank.fixed(),
        Lever::PolicyRate if !n.subordinate => return Some(Holder::Bank),
        Lever::PolicyRate => n.rate.is_some(),
        Lever::Issuance => {
            let fixed = v.issuance.as_ref()?.fixed.is_some();
            cx.drafts.issuance.map_or(fixed, |s| s.is_some())
        }
        Lever::GoldPosture => {
            let g = v.gold.as_ref().filter(|g| g.regime == Regime::Gold)?;
            cx.drafts.posture.unwrap_or(g.posture) != Posture::Rule
        }
        Lever::CapitalControls => {
            let c = v.gold.as_ref()?.capital.as_ref()?;
            cx.drafts.controls.unwrap_or(c.chosen).is_some()
        }
        _ => return None,
    };
    Some(if own { Holder::Player } else { Holder::Folder })
}

/// New bonds split as the public debt is today: home, abroad in the own currency, abroad in
/// dollars, in steps of 5 %. All at home while nobody abroad lends.
pub fn todays_split(v: &GovernmentView) -> [u16; 3] {
    let m = &v.money;
    let home = fx(m.debt_home + m.debt_bank).max(0.0);
    let (local, dollar) = (fx(m.debt_abroad).max(0.0), fx(m.debt_fx_local()).max(0.0));
    let total = home + local + dollar;
    if total <= 0.0 || m.excluded_until > v.date.year {
        return [1000, 0, 0];
    }
    let step = |x: f64| ((x / total * 20.0).round() as u16) * 50;
    let local = step(local);
    let dollar = step(dollar).min(1000 - local);
    [1000 - local - dollar, local, dollar]
}

/// Takes `lever` from the folder at the value it has.
pub fn take(cx: &mut TabContext<'_>, v: &GovernmentView, lever: Lever) {
    let tag = cx.tag.to_owned();
    let subordinate = now(cx, v).subordinate;
    cx.drafts.touch(cx.snap.tick);
    let command = match lever {
        Lever::CentralBank => {
            let bank = if subordinate {
                CentralBank::Subordinate
            } else {
                CentralBank::Autonomous
            };
            cx.drafts.bank = Some(bank);
            GameCommand::SetCentralBank { tag, bank }
        }
        Lever::PolicyRate => {
            let rate = Some(tenths(fx(v.money.policy_rate)));
            cx.drafts.rate = Some(rate);
            GameCommand::SetPolicyRate { tag, rate }
        }
        Lever::Issuance => {
            let shares = Some(todays_split(v));
            cx.drafts.issuance = Some(shares);
            GameCommand::SetIssuance { tag, shares }
        }
        // The folder leaves gold; a government that takes the lever starts by holding on.
        Lever::GoldPosture => {
            let posture = Posture::Defend;
            cx.drafts.posture = Some(posture);
            GameCommand::SetGoldPosture { tag, posture }
        }
        Lever::CapitalControls => {
            let on = v
                .gold
                .as_ref()
                .and_then(|g| g.capital.as_ref())
                .is_some_and(|c| c.controls);
            cx.drafts.controls = Some(Some(on));
            GameCommand::SetCapitalControls { tag, on }
        }
        // The other tabs' (`trade_folder`, `defence_folder`).
        _ => return,
    };
    cx.commands.push(command);
}

/// Hands `lever` back to the folder.
pub fn give_back(cx: &mut TabContext<'_>, lever: Lever) {
    cx.drafts.touch(cx.snap.tick);
    match lever {
        Lever::CentralBank => cx.drafts.bank = Some(CentralBank::Historical),
        Lever::PolicyRate => cx.drafts.rate = Some(None),
        Lever::Issuance => cx.drafts.issuance = Some(None),
        Lever::GoldPosture => cx.drafts.posture = Some(Posture::Rule),
        Lever::CapitalControls => {
            cx.drafts.controls = Some(None);
            cx.drafts.controls_confirm = false;
        }
        // The other tabs' (`trade_folder`, `defence_folder`).
        _ => return,
    }
    cx.commands.push(GameCommand::ReturnLever {
        tag: cx.tag.to_owned(),
        lever,
    });
}

/// Whether `command` turns the capital controls on or off. Taking the lever at the value it has,
/// or handing it back where the folder would leave it, moves nothing.
pub fn moves_controls(command: &GameCommand, view: Option<&GovernmentView>) -> bool {
    let gold = view.and_then(|v| v.gold.as_ref());
    let now = gold.and_then(|g| g.capital.as_ref()).map(|c| c.controls);
    match command {
        GameCommand::SetCapitalControls { on, .. } => now != Some(*on),
        GameCommand::ReturnLever {
            lever: Lever::CapitalControls,
            ..
        } => now != gold.map(|g| g.regime == Regime::Control),
        _ => false,
    }
}

/// Does what the head of `lever` was asked.
pub fn act(cx: &mut TabContext<'_>, v: &GovernmentView, lever: Lever, asked: Option<Act>) {
    match asked {
        Some(Act::Take) => take(cx, v, lever),
        Some(Act::GiveBack) => give_back(cx, lever),
        None => {}
    }
}

/// How many of the folder's levers are the player's, and how many its own.
pub fn count(cx: &TabContext<'_>, v: &GovernmentView) -> (usize, usize) {
    let of = |who: Holder| {
        let held = |l: &Lever| holder(cx, v, *l) == Some(who);
        Lever::MONEY.iter().filter(|l| held(l)).count()
    };
    (of(Holder::Player), of(Holder::Folder))
}

/// The strip that opens the tab: the folder, how many of its levers are the player's, and the
/// buttons that take or hand back all of them.
pub fn strip(ui: &mut Ui, cx: &mut TabContext<'_>, v: &GovernmentView) {
    let i18n = cx.i18n;
    let of = |cx: &TabContext<'_>, who: Holder| -> Vec<Lever> {
        Lever::MONEY
            .into_iter()
            .filter(|l| holder(cx, v, *l) == Some(who))
            .collect()
    };
    let (own, delegated) = (of(cx, Holder::Player), of(cx, Holder::Folder));
    match strip_of(ui, i18n, "folder-money", own.len(), delegated.len()) {
        Some(Act::GiveBack) => own.iter().for_each(|l| give_back(cx, *l)),
        Some(Act::Take) => delegated.iter().for_each(|l| take(cx, v, *l)),
        None => {}
    }
    // The rate is on the tab and out of the count above.
    if holder(cx, v, Lever::PolicyRate) == Some(Holder::Bank) {
        bf_ui_kit::small(ui, &i18n.tr("folder-count-bank"));
    }
}

/// The strip of the folder named `name`, with `own` levers the player's and `delegated` its own;
/// what was asked of all of them.
pub fn strip_of(ui: &mut Ui, i18n: &I18n, name: &str, own: usize, delegated: usize) -> Option<Act> {
    let mut asked = None;
    bf_ui_kit::heading(ui, &i18n.tr(name));
    let line = if own == 0 {
        i18n.tr("folder-all-delegated")
    } else if delegated == 0 {
        i18n.tr("folder-all-yours")
    } else {
        i18n.tr_args(
            "folder-yours-count",
            &[
                ("n", Arg::Num(own as f64)),
                ("total", Arg::Num((own + delegated) as f64)),
            ],
        )
    };
    let back = (own > 0).then(|| i18n.tr("folder-give-back-all"));
    let take = (delegated > 0).then(|| i18n.tr("folder-take-all"));
    let font = bf_ui_kit::theme::sans_medium(bf_ui_kit::tokens::size::BODY);
    let color = bf_ui_kit::ink(ui).text;
    let wide = |s: &str| {
        let text = ui
            .painter()
            .layout_no_wrap(s.to_owned(), font.clone(), color);
        text.size().x + 2.0 * space::MD
    };
    // In a narrow column the line does not fit beside the buttons: it goes above them.
    let buttons: f32 = [&back, &take].into_iter().flatten().map(|b| wide(b)).sum();
    let beside = wide(&line) + buttons <= ui.available_width();
    let text = egui::RichText::new(&*line).font(font.clone()).color(color);
    if !beside {
        ui.add(egui::Label::new(text.clone()).wrap());
    }
    ui.horizontal(|ui| {
        if beside {
            ui.label(text);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some(label) = &back {
                let b = Button::secondary(label).size(ButtonSize::Small).show(ui);
                if b.clicked() || keys::item(ui, 'Z', "gov.folder.back".into(), "back", b.rect) {
                    asked = Some(Act::GiveBack);
                }
            }
            if let Some(label) = &take {
                let b = Button::secondary(label).size(ButtonSize::Small).show(ui);
                if b.clicked() || keys::item(ui, 'Z', "gov.folder.take".into(), "take", b.rect) {
                    asked = Some(Act::Take);
                }
            }
        });
    });
    // Nothing is left with the folder once every lever is the player's.
    let directive = if delegated == 0 {
        "folder-directive-all-yours"
    } else {
        "folder-directive"
    };
    bf_ui_kit::small(ui, &i18n.tr(directive));
    asked
}

/// Who the central bank answers to, and its rate.
pub fn bank(ui: &mut Ui, cx: &mut TabContext<'_>, v: &GovernmentView) {
    let i18n = cx.i18n;
    let m = &v.money;
    let p = |x: f64, d: usize| pct(i18n, x, d);

    bf_ui_kit::heading(ui, &i18n.tr("gov-bank-controls"));
    let n = now(cx, v);
    let who = holder(cx, v, Lever::CentralBank).unwrap_or(Holder::Folder);
    let why = match (who, m.autonomous_since) {
        // The rule by cause says which door holds the bank.
        (Holder::Folder, _) if matches!(m.bank, CentralBank::ByCause(_)) => {
            super::money::regime_tip(i18n, m)
        }
        (Holder::Folder, 0) if n.subordinate => i18n.tr("folder-bank-why-subordinate"),
        (Holder::Folder, since) if since > 0 => {
            i18n.tr_args("folder-bank-why-since", &[("year", arg(since.to_string()))])
        }
        (Holder::Folder, _) => i18n.tr("folder-bank-why-autonomous"),
        _ if n.subordinate => i18n.tr("folder-bank-means-subordinate"),
        _ => i18n.tr("folder-bank-means-autonomous"),
    };
    let value = i18n.tr(if n.subordinate {
        "gov-regime-subordinate"
    } else {
        "gov-regime-autonomous"
    });
    let name = i18n.tr("folder-bank");
    let tip = i18n.tr("folder-bank-tip");
    let asked = head(
        ui,
        i18n,
        Lever::CentralBank,
        (&name, &value, &tip),
        who,
        &why,
    );
    if who == Holder::Player {
        let mut bank = n.bank;
        let options = [
            (CentralBank::Subordinate, i18n.tr("gov-bank-subordinate")),
            (CentralBank::Autonomous, i18n.tr("gov-bank-autonomous")),
        ];
        let tips = [
            Tip::Item('A', "gov.bank.subordinate".into(), "subordinate"),
            Tip::Item('A', "gov.bank.autonomous".into(), "autonomous"),
        ];
        if keys::segmented(ui, &mut bank, &options, &tips) {
            cx.commands.push(GameCommand::SetCentralBank {
                tag: cx.tag.to_owned(),
                bank,
            });
            cx.drafts.touch(cx.snap.tick);
            cx.drafts.bank = Some(bank);
        }
    }
    act(cx, v, Lever::CentralBank, asked);
    bf_ui_kit::gap(ui, space::MD);

    // The rate: the government's only while the bank answers to it.
    let who = holder(cx, v, Lever::PolicyRate).unwrap_or(Holder::Folder);
    let now_rate = fx(m.policy_rate);
    let kept = now(cx, v).rate;
    let shown = match kept {
        Some(r) if who == Holder::Player => r,
        _ => tenths(now_rate),
    };
    let mut why = match who {
        Holder::Bank => i18n.tr("folder-rate-why-bank"),
        Holder::Player => i18n.tr("folder-rate-means"),
        Holder::Folder => i18n.tr_args(
            "folder-rate-why",
            &[
                ("inflation", arg(p(fx(m.inflation), 1))),
                ("target", arg(p(fx(TARGET), 0))),
            ],
        ),
    };
    if who != Holder::Player
        && let Some(g) = v.gold.as_ref().filter(|g| g.defense > 0.0)
    {
        why.push(' ');
        why.push_str(&i18n.tr_args(
            "folder-rate-why-gold",
            &[("points", arg(super::gold::points_text(i18n, g.defense)))],
        ));
    }
    if let Some(r) = kept.filter(|_| who == Holder::Bank) {
        why.push(' ');
        why.push_str(&i18n.tr_args(
            "folder-rate-kept",
            &[("rate", arg(p(f64::from(r) / 10.0, 1)))],
        ));
    }
    let name = i18n.tr("gov-policy-rate");
    let value = p(f64::from(shown) / 10.0, 1);
    let tip = super::money::rate_tip(i18n, v);
    let asked = head(
        ui,
        i18n,
        Lever::PolicyRate,
        (&name, &value, &tip),
        who,
        &why,
    );
    if who == Holder::Player {
        let max = tenths(fx(MAX_RATE));
        let tip = i18n.tr("folder-rate-step");
        let step = control_row(ui, &i18n.tr("folder-rate-set"), |ui| {
            super::gov_ui::stepper_typed(
                ui,
                &value,
                super::gov_ui::STEP_VALUE_W,
                &tip,
                shown > 0,
                shown < max,
                StepTips {
                    family: 'V',
                    id: "gov.rate",
                    row: 0,
                },
                super::gov_ui::typed_pct(
                    i18n,
                    f64::from(shown) / 10.0,
                    0.0,
                    f64::from(max) / 10.0,
                    1,
                ),
            )
        });
        if let Some(new) =
            super::gov_ui::step_to(step, shown.into(), RATE_STEP, 10.0, 0, max.into())
        {
            let rate = Some(new as u16);
            cx.commands.push(GameCommand::SetPolicyRate {
                tag: cx.tag.to_owned(),
                rate,
            });
            cx.drafts.touch(cx.snap.tick);
            cx.drafts.rate = Some(rate);
        }
    }
    act(cx, v, Lever::PolicyRate, asked);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seal_names_the_folder_that_holds_the_lever() {
        let pages: [(&[Lever], &str); 6] = [
            (&Lever::MONEY, "folder-money"),
            (&Lever::TRADE, "folder-trade"),
            (&Lever::DEFENCE, "folder-defence"),
            (&Lever::RESEARCH, "folder-research"),
            (&Lever::WORKS, "folder-works"),
            (&Lever::TREASURY, "folder-treasury"),
        ];
        for (levers, folder) in pages {
            for lever in levers {
                assert_eq!(folder_of(*lever), folder, "{lever:?}");
            }
        }
    }
}
