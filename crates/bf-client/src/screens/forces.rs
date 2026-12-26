//! Government tab: the armed forces. What is under arms by unit type, with its equipment and
//! training, the reserve and what it costs each week; the orders of new forces, and disbanding
//! some of a type, with what goes back to the depot shown before the confirming click.
//! Mobilizing is a decision of the journal's agendas, with a confirmation step; with the levels of
//! mobilization (`mobilization_levels`) it is here, and the agendas lead to it.

use bf_i18n::{Arg, I18n};
use bf_sim::game::GameCommand;
use bf_sim::war::Domain;
use bf_ui_kit::tokens::space;
use bf_ui_kit::{Button, ButtonSize, ink};
use egui::Ui;

use super::budget::{WEEKS, of_gdp, pct};
use super::government::TabContext;
use crate::forces_view::ForcesView;
use crate::keys;
use crate::text::{country_name, money};

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

fn domain_key(d: Domain) -> &'static str {
    match d {
        Domain::Land => "forces-domain-land",
        Domain::Sea => "forces-domain-sea",
        Domain::Air => "forces-domain-air",
        Domain::Strategic => "forces-domain-strategic",
    }
}

pub fn show(ui: &mut Ui, cx: &mut TabContext<'_>) {
    let i18n = cx.i18n;
    let Some(f) = cx.snap.forces.as_deref() else {
        bf_ui_kit::muted(ui, &i18n.tr("forces-none"));
        return;
    };
    ui.spacing_mut().item_spacing.y = space::XS;
    super::defence_folder::show(ui, cx);
    bf_ui_kit::small(ui, &reading(i18n, f));
    bf_ui_kit::gap(ui, space::SM);
    *cx.open_routes |= summary(
        ui,
        i18n,
        cx.catalogue,
        f,
        cx.view.map_or(0.0, |v| v.gdp_last_year),
    );
    levels(ui, cx, f);
    if let Some(sv) = &f.service {
        reserve(ui, i18n, sv);
    }
    if let Some(rows) = &f.depot_cap {
        depot(ui, i18n, cx.catalogue, rows, f.depot_unspent);
    }
    if let Some(c) = &f.came_from {
        came_from(ui, i18n, c);
    }
    if let Some(a) = &f.army {
        bf_ui_kit::gap(ui, space::MD);
        army(ui, i18n, a);
        if let Some(s) = &a.school {
            school(ui, i18n, s, cx.tag, cx.orders, cx.commands);
        }
    }
    bf_ui_kit::gap(ui, space::MD);
    // IA10: the standard of 1925, above the table its cells refer to.
    if let Some(sd) = &f.standard {
        standard(ui, i18n, sd);
    }
    table(ui, i18n, f, cx.orders);
    disband(ui, cx);
    bf_ui_kit::gap(ui, space::MD);
    orders(ui, cx);
    bf_ui_kit::gap(ui, space::MD);
    composition(ui, cx);
    bf_ui_kit::gap(ui, space::MD);
    programme(ui, cx);
    umbrella(ui, i18n, f);
    bf_ui_kit::gap(ui, space::MD);
    bf_ui_kit::small(
        ui,
        &i18n.tr(if f.levels.is_some() {
            "forces-decision-hint-levels"
        } else {
            "forces-decision-hint"
        }),
    );
}

/// N-IA: the ally whose tested arsenal shelters the country, and what the AI reads of it.
fn umbrella(ui: &mut Ui, i18n: &I18n, f: &crate::forces_view::ForcesView) {
    let Some((who, ai)) = &f.umbrella else {
        return;
    };
    bf_ui_kit::gap(ui, space::MD);
    bf_ui_kit::heading(ui, &i18n.tr("forces-umbrella-title"));
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "forces-umbrella",
            &[
                ("country", Arg::String(crate::text::country_name(i18n, who))),
                (
                    "country_article",
                    Arg::String(crate::text::country_article(i18n, who)),
                ),
            ],
        ),
    );
    if *ai {
        bf_ui_kit::small(ui, &i18n.tr("forces-umbrella-ai"));
    }
}

/// What a warhead order holds, in a sentence.
fn held(i18n: &I18n, o: &crate::forces_view::WarheadOrder) -> String {
    i18n.tr_args(
        "programme-order-held",
        &[
            ("cores", arg(i18n.decimal(o.cores, 1))),
            ("assemblies", arg(i18n.decimal(o.assemblies, 1))),
        ],
    )
}

/// The warheads a step of the cap moves.
const CAP_STEP: u32 = 10;

/// FN5 (switch `warhead_cap`): the player's warhead cap as a lever, none or a number, in steps
/// of ten (`GameCommand::WarheadCap`). What the player set wins over the view until the tick
/// applies it.
fn warhead_cap(ui: &mut Ui, cx: &mut TabContext<'_>, p: &crate::forces_view::ProgrammeView) {
    let i18n = cx.i18n;
    let id = ui.make_persistent_id("forces.programme.cap.draft");
    let mut draft: Option<Option<u32>> = ui.data_mut(|d| d.get_temp(id));
    if draft == Some(p.cap) {
        draft = None;
    }
    let now = draft.unwrap_or(p.cap);
    let mut set: Option<Option<u32>> = None;
    bf_ui_kit::gap(ui, space::XS);
    let mut capped = now.is_some();
    let (changed, rects) = bf_ui_kit::lever_header(
        ui,
        &i18n.tr("programme-cap"),
        &mut capped,
        &i18n.tr("programme-cap-none"),
        &i18n.tr("programme-cap-set"),
    );
    let mut typed = false;
    for (r, (key, on)) in rects.into_iter().zip([("none", false), ("set", true)]) {
        if keys::item(ui, 'U', format!("forces.programme.cap.{key}"), key, r) && capped != on {
            capped = on;
            typed = true;
        }
    }
    if changed || typed {
        // A new cap starts at the warheads held, rounded up to a step.
        let held = (p.warheads.max(0.0).ceil() as u32).div_ceil(CAP_STEP) * CAP_STEP;
        set = Some(capped.then_some(held));
    }
    if let Some(cap) = now.filter(|_| capped) {
        let int = |x: u32| i18n.int(i64::from(x));
        const MAX: u32 = 100_000;
        let d = super::gov_ui::control_row(ui, &i18n.tr("programme-cap-value"), |ui| {
            super::gov_ui::stepper_typed(
                ui,
                &int(cap),
                super::gov_ui::step_width(ui, &[int(MAX)]),
                &i18n.tr("programme-cap-step-tip"),
                cap > 0,
                cap < MAX,
                super::gov_ui::StepTips {
                    family: 'U',
                    id: "forces.programme.cap",
                    // The share's stepper is the first row (U + 1, 2).
                    row: 1,
                },
                super::gov_ui::typed_int(i18n, i64::from(cap), 0, i64::from(MAX)),
            )
        });
        let next = match d {
            super::gov_ui::StepOut::Step(d) if d < 0 => Some(cap.saturating_sub(CAP_STEP)),
            super::gov_ui::StepOut::Step(_) => Some((cap + CAP_STEP).min(MAX)),
            super::gov_ui::StepOut::Set(v) => Some((v.max(0.0) as u32).min(MAX)),
            super::gov_ui::StepOut::None => None,
        };
        if let Some(n) = next {
            set = Some(Some(n));
        }
    }
    bf_ui_kit::lever_rule_line(
        ui,
        &match now.filter(|_| capped) {
            Some(cap) if p.warheads >= f64::from(cap) => i18n.tr("programme-cap-reached"),
            Some(_) => i18n.tr("programme-cap-line"),
            None => i18n.tr("programme-cap-line-none"),
        },
        None,
    );
    if let Some(cap) = set {
        draft = Some(cap);
        cx.commands.push(GameCommand::WarheadCap {
            tag: cx.tag.to_owned(),
            cap,
        });
    }
    ui.data_mut(|d| match draft {
        Some(x) => {
            d.insert_temp(id, x);
        }
        None => d.remove::<Option<u32>>(id),
    });
}

fn show_programme_id() -> egui::Id {
    egui::Id::unique("forces.programme.show")
}

/// The next time the tab shows, it opens on the nuclear programme: where the Agendas' entry leads.
pub fn show_programme(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(show_programme_id(), ()));
}

/// The nuclear programme (N1): its share of GDP a year (a stepper of one per mille, or start and
/// end), what it costs and spent, the chain step by step with the months left at the month's
/// credit, and the stock: warheads, plants and the fissile material (`GameCommand::
/// NuclearProgramme`).
fn programme(ui: &mut Ui, cx: &mut TabContext<'_>) {
    use bf_sim::research::Stage;
    let i18n = cx.i18n;
    let Some(p) = cx.snap.forces.as_deref().and_then(|f| f.programme.as_ref()) else {
        return;
    };
    let title = bf_ui_kit::heading(ui, &i18n.tr("programme-title"));
    if ui
        .data_mut(|d| d.remove_temp::<()>(show_programme_id()))
        .is_some()
    {
        // Below the edge where the page fades.
        let mut top = title.rect;
        top.min.y -= space::XXL;
        let still = egui::style::ScrollAnimation::none();
        ui.scroll_to_rect_animation(top, Some(egui::Align::Min), still);
    }
    bf_ui_kit::small(ui, &i18n.tr("programme-basis"));
    let tag = cx.tag.to_owned();
    let pm = |x: u16| crate::text::pct_read(i18n, f64::from(x) / 10.0);
    if p.share == 0 {
        // An ended programme's order waits in the queue with what it holds.
        if let Some(o) = &p.order {
            bf_ui_kit::stat_row(
                ui,
                &i18n.tr("programme-order"),
                &i18n.tr("programme-order-stopped"),
            );
            bf_ui_kit::small(ui, &held(i18n, o));
        }
        let b = Button::secondary(&i18n.tr("programme-start"))
            .size(ButtonSize::Small)
            .show(ui);
        if b.clicked() || keys::item(ui, 'U', "forces.programme.start".into(), "s", b.rect) {
            cx.commands.push(GameCommand::NuclearProgramme {
                tag,
                share: Some(1),
            });
        }
        return;
    }
    let d = super::gov_ui::control_row(ui, &i18n.tr("programme-share"), |ui| {
        super::gov_ui::stepper_typed(
            ui,
            &pm(p.share),
            super::gov_ui::STEP_VALUE_W,
            &i18n.tr("programme-step-tip"),
            p.share > 1,
            p.share < p.max_share,
            super::gov_ui::StepTips {
                family: 'U',
                id: "forces.programme.share",
                row: 0,
            },
            super::gov_ui::typed_pct(
                i18n,
                f64::from(p.share) / 10.0,
                0.1,
                f64::from(p.max_share) / 10.0,
                1,
            ),
        )
    });
    if let Some(share) =
        super::gov_ui::step_to(d, i32::from(p.share), 1, 10.0, 1, i32::from(p.max_share))
    {
        let share = share as u16;
        cx.commands.push(GameCommand::NuclearProgramme {
            tag: tag.clone(),
            share: Some(share),
        });
    }
    bf_ui_kit::stat_row(ui, &i18n.tr("programme-cost"), &money(i18n, p.money_year));
    bf_ui_kit::stat_row(ui, &i18n.tr("programme-spent"), &money(i18n, p.spent));
    for (key, stage, progress) in &p.steps {
        let st = match stage {
            Stage::Unknown => "programme-stage-unknown",
            Stage::Science => "programme-stage-science",
            Stage::Prototype => "programme-stage-prototype",
            Stage::Industrial => "programme-stage-industrial",
            Stage::Diffused => "programme-stage-diffused",
        };
        bf_ui_kit::stat_row(
            ui,
            &i18n.tr(&format!("tech-{key}")),
            &i18n.tr_args(st, &[("progress", arg(pct(i18n, progress * 100.0, 0)))]),
        );
    }
    let months = match p.months_left {
        Some(mo) => i18n.tr_args("programme-months", &[("months", arg(i18n.decimal(mo, 0)))]),
        None => i18n.tr("programme-months-none"),
    };
    bf_ui_kit::small(ui, &months);
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("programme-warheads"),
        &i18n.tr_args(
            "programme-warheads-value",
            &[
                ("n", arg(i18n.decimal(p.warheads, 0))),
                ("ordered", arg(i18n.decimal(p.ordered, 0))),
            ],
        ),
    );
    if p.cap_rule {
        warhead_cap(ui, cx, p);
    }
    // What holds the warheads back, and the open order with what it holds.
    if let Some(l) = p.limit {
        use bf_sim::war::programme::ProgrammeLimit;
        let key = match l {
            ProgrammeLimit::Money => "programme-limit-money",
            ProgrammeLimit::CorePlants => "programme-limit-cores",
            ProgrammeLimit::AssemblyPlants => "programme-limit-assembly",
        };
        ui.scope(|ui| bf_ui_kit::stat_row(ui, &i18n.tr("programme-limit"), &i18n.tr(key)))
            .response
            .on_hover_text(i18n.tr("programme-limit-tip"));
    }
    if let Some(o) = &p.order {
        bf_ui_kit::stat_row(
            ui,
            &i18n.tr("programme-order"),
            &i18n.tr_args(
                "programme-order-open",
                &[("n", arg(i18n.decimal(o.to_make, 0)))],
            ),
        );
        bf_ui_kit::small(ui, &held(i18n, o));
    }
    // The core plants by method: levels and the cores a year.
    if p.core_plants.is_empty() {
        bf_ui_kit::stat_row(
            ui,
            &i18n.tr("programme-core-plants"),
            &i18n.tr("programme-none"),
        );
    }
    for c in &p.core_plants {
        bf_ui_kit::stat_row(
            ui,
            &i18n.tr(&format!("method-{}", c.method)),
            &i18n.tr_args(
                "programme-core-plant-value",
                &[
                    ("levels", bf_i18n::Arg::Num(c.levels as f64)),
                    ("cores", arg(i18n.decimal(c.cores_year, 1))),
                ],
            ),
        );
    }
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("programme-fissile"),
        &i18n.tr_args(
            "programme-fissile-value",
            &[
                ("price", arg(money(i18n, p.fissile_price))),
                ("delivered", arg(pct(i18n, p.fissile_delivered * 100.0, 0))),
            ],
        ),
    );
    // The assembly of the warhead: its plants, the assemblies on the market, and the cores that
    // wait for one.
    if let Some(a) = &p.assembly {
        if a.plants.is_empty() {
            bf_ui_kit::stat_row(
                ui,
                &i18n.tr("programme-assembly-plants"),
                &i18n.tr("programme-none"),
            );
        }
        for c in &a.plants {
            bf_ui_kit::stat_row(
                ui,
                &i18n.tr(&format!("method-{}", c.method)),
                &i18n.tr_args(
                    "programme-assembly-plant-value",
                    &[
                        ("levels", bf_i18n::Arg::Num(c.levels as f64)),
                        ("made", arg(i18n.decimal(c.cores_year, 1))),
                    ],
                ),
            );
        }
        bf_ui_kit::stat_row(
            ui,
            &i18n.tr("programme-assembly"),
            &i18n.tr_args(
                "programme-fissile-value",
                &[
                    ("price", arg(money(i18n, a.price))),
                    ("delivered", arg(pct(i18n, a.delivered * 100.0, 0))),
                ],
            ),
        );
        ui.scope(|ui| {
            bf_ui_kit::stat_row(
                ui,
                &i18n.tr("programme-cores-waiting"),
                &i18n.decimal(a.cores_waiting, 1),
            );
        })
        .response
        .on_hover_text(i18n.tr("programme-cores-waiting-tip"));
    }
    // Where the ore comes from: the country's mines, the market's stock, the market.
    if let Some(o) = &p.ore {
        bf_ui_kit::stat_row(
            ui,
            &i18n.tr("programme-ore"),
            &i18n.tr_args(
                "programme-ore-value",
                &[
                    ("mined", arg(i18n.compact(o.mined_year))),
                    ("used", arg(i18n.compact(o.used_year))),
                ],
            ),
        );
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "programme-ore-market",
                &[
                    ("stock", arg(i18n.compact(o.stock))),
                    ("price", arg(money(i18n, o.price))),
                    ("delivered", arg(pct(i18n, o.delivered * 100.0, 0))),
                ],
            ),
        );
    }
    // N3: the test makes the arsenal known to all; it needs a warhead. The test and the end
    // are rare decisions: a second click that says what changes, and a restore point before
    // (written where the commands are sent, `screens/game.rs`). The Agendas lead here.
    let st = &mut *cx.orders;
    if p.tested {
        bf_ui_kit::small(ui, &i18n.tr("programme-tested"));
    } else if p.test_asked {
        bf_ui_kit::small(ui, &i18n.tr("programme-test-asked"));
    } else if p.warheads >= 1.0 && st.programme_confirm != Some(false) {
        if st.programme_confirm == Some(true) {
            match confirm_step(
                ui,
                i18n,
                "journal-programme-test-explain",
                "journal-programme-test-confirm",
                "forces.programme.test",
            ) {
                Some(true) => {
                    cx.commands
                        .push(GameCommand::NuclearTest { tag: tag.clone() });
                    st.programme_confirm = None;
                }
                Some(false) => st.programme_confirm = None,
                None => {}
            }
        } else {
            let t = Button::secondary(&i18n.tr("journal-programme-test"))
                .size(ButtonSize::Small)
                .show(ui);
            if t.clicked() || keys::item(ui, 'U', "forces.programme.test".into(), "t", t.rect) {
                st.programme_confirm = Some(true);
            }
            bf_ui_kit::small(ui, &i18n.tr("programme-test-note"));
        }
    }
    if st.programme_confirm == Some(false) {
        match confirm_step(
            ui,
            i18n,
            "journal-programme-end-explain",
            "journal-programme-end-confirm",
            "forces.programme.end",
        ) {
            Some(true) => {
                cx.commands
                    .push(GameCommand::NuclearProgramme { tag, share: None });
                st.programme_confirm = None;
            }
            Some(false) => st.programme_confirm = None,
            None => {}
        }
    } else if st.programme_confirm.is_none() {
        let end = Button::ghost(&i18n.tr("journal-programme-end"))
            .size(ButtonSize::Small)
            .show(ui);
        if end.clicked() || keys::item(ui, 'U', "forces.programme.end".into(), "e", end.rect) {
            st.programme_confirm = Some(false);
        }
    }
    bf_ui_kit::small(ui, &i18n.tr("programme-note"));
}

/// The second step of a rare decision: what changes, in red, then the confirming button (Y)
/// and the way back (N) side by side. `Some(true)` confirmed, `Some(false)` kept.
fn confirm_step(ui: &mut Ui, i18n: &I18n, explain: &str, sure: &str, id: &str) -> Option<bool> {
    ui.add(
        egui::Label::new(
            egui::RichText::new(i18n.tr(explain))
                .font(bf_ui_kit::theme::sans(bf_ui_kit::tokens::size::SMALL))
                .color(ink(ui).danger),
        )
        .wrap(),
    );
    ui.horizontal(|ui| {
        let yes = Button::danger(&i18n.tr(sure))
            .size(ButtonSize::Small)
            .show(ui);
        if yes.clicked() || keys::single(ui, &format!("{id}.yes"), 'Y', yes.rect) {
            return Some(true);
        }
        let no = Button::ghost(&i18n.tr("forces-keep"))
            .size(ButtonSize::Small)
            .show(ui);
        (no.clicked() || keys::single(ui, &format!("{id}.no"), 'N', no.rect)).then_some(false)
    })
    .inner
}

/// The composition of the land forces: on wheels and on tracks now, the target (the historical
/// rule's or the government's), the infantry in conversion, and the choice between the rule
/// and a target the government fixes (`GameCommand::SetComposition`).
/// Per-mille steps of the composition's targets: one percentage point.
const COMPOSITION_STEP: i32 = 10;

/// The composition of the forces, as the budget's levers: today's shares, the target by the
/// historical rule or fixed by the government (two steppers, wheels and tracks, each sent as it
/// changes), and the conversions under way with what holds a stalled one, in words.
fn composition(ui: &mut Ui, cx: &mut TabContext<'_>) {
    use crate::forces_view::Stall;
    let i18n = cx.i18n;
    let Some(cv) = cx
        .snap
        .forces
        .as_deref()
        .and_then(|f| f.composition.as_ref())
    else {
        return;
    };
    let p = |x: f64| crate::text::pct_read(i18n, x * 100.0);
    let pm = |x: u32| pct(i18n, f64::from(x) / 10.0, 0);
    bf_ui_kit::heading(ui, &i18n.tr("composition-title"));
    bf_ui_kit::small(ui, &i18n.tr("composition-basis"));
    bf_ui_kit::stat_row(ui, &i18n.tr("composition-wheels-now"), &p(cv.wheels));
    bf_ui_kit::stat_row(ui, &i18n.tr("composition-tracks-now"), &p(cv.tracks));
    let Some((rule_w, rule_t)) = cv.rule_target else {
        bf_ui_kit::small(ui, &i18n.tr("composition-target-none"));
        return;
    };
    // What the player set wins over the view until the tick applies it.
    let st = &mut *cx.orders;
    if st.composition.is_some() && st.composition == cv.fixed {
        st.composition = None;
    }
    let shown = st.composition.or(cv.fixed);
    let mut fixed = shown.is_some();
    bf_ui_kit::gap(ui, space::SM);
    let (changed, rects) = bf_ui_kit::lever_header(
        ui,
        &i18n.tr("composition-target"),
        &mut fixed,
        &i18n.tr("lever-rule"),
        &i18n.tr("lever-fixed"),
    );
    let mut typed = false;
    for (r, (key, on)) in rects.into_iter().zip([("rule", false), ("fixed", true)]) {
        if keys::item(ui, 'K', format!("forces.composition.{key}"), key, r) && fixed != on {
            fixed = on;
            typed = true;
        }
    }
    let tag = cx.tag.to_owned();
    let mut send: Option<Option<[u16; 2]>> = None;
    if changed || typed {
        send = Some(fixed.then_some([rule_w as u16, rule_t as u16]));
    }
    bf_ui_kit::lever_rule_line(
        ui,
        &i18n.tr_args(
            "composition-rule-line",
            &[("wheels", arg(pm(rule_w))), ("tracks", arg(pm(rule_t)))],
        ),
        fixed.then(|| i18n.tr("composition-fixed-note")).as_deref(),
    );
    if fixed && let Some([w, t]) = send.flatten().or(shown) {
        let mut now = [w, t];
        for (k, key) in ["composition-wheels", "composition-tracks"]
            .into_iter()
            .enumerate()
        {
            let other = now[1 - k];
            let room = 1000u16.saturating_sub(other);
            let d = super::gov_ui::control_row(ui, &i18n.tr(key), |ui| {
                super::gov_ui::stepper_typed(
                    ui,
                    &pm(u32::from(now[k])),
                    super::gov_ui::STEP_VALUE_W,
                    &i18n.tr("composition-step-tip"),
                    now[k] > 0,
                    now[k] < room,
                    super::gov_ui::StepTips {
                        family: 'K',
                        id: &format!("forces.composition.{k}"),
                        row: k,
                    },
                    super::gov_ui::typed_pct(
                        i18n,
                        f64::from(now[k]) / 10.0,
                        0.0,
                        f64::from(room) / 10.0,
                        0,
                    ),
                )
            });
            if let Some(to) = super::gov_ui::step_to(
                d,
                i32::from(now[k]),
                COMPOSITION_STEP,
                10.0,
                0,
                i32::from(room),
            ) {
                now[k] = to as u16;
                send = Some(Some(now));
            }
        }
    }
    if let Some(c) = send {
        st.composition = c;
        cx.commands.push(GameCommand::SetComposition {
            tag,
            composition: c,
        });
    }
    if !cv.wheels_type {
        bf_ui_kit::small(ui, &i18n.tr("composition-no-wheels"));
    }
    if !cv.tracks_type {
        bf_ui_kit::small(ui, &i18n.tr("composition-no-tracks"));
    }
    for x in &cv.converting {
        bf_ui_kit::stat_row(
            ui,
            &i18n.tr_args(
                "composition-converting",
                &[("unit", arg(unit_name(i18n, &x.unit)))],
            ),
            &i18n.tr_args(
                "composition-converting-done",
                &[
                    ("done", arg(i18n.decimal(x.delivered, 1))),
                    ("of", arg(i18n.decimal(x.ordered, 1))),
                ],
            ),
        );
        if let Some(why) = x.why {
            let key = match why {
                Stall::NoMaker => "composition-stall-maker",
                Stall::NoRoom => "composition-stall-room",
                Stall::NoInfantry => "composition-stall-infantry",
                Stall::Prices => "composition-stall-prices",
            };
            ui.add(
                egui::Label::new(
                    egui::RichText::new(i18n.tr_args(
                        key,
                        &[
                            ("weeks", arg(i18n.int(i64::from(x.stalled)))),
                            ("count", Arg::Num(f64::from(x.stalled))),
                        ],
                    ))
                    .font(bf_ui_kit::theme::sans(bf_ui_kit::tokens::size::SMALL))
                    .color(ink(ui).accent),
                )
                .wrap(),
            );
        }
    }
}

/// When the numbers below were read, and how often: by the month, or by the week in a
/// mobilization or at war with the rules that move them ([`crate::forces_view::week_read`]).
fn reading(i18n: &I18n, f: &ForcesView) -> String {
    match f.week {
        // The Tuesday the week starts on.
        Some(w) => {
            let day = laplace_schelling::calendar::Date::from_days(w * 7 - 2);
            let day = crate::text::date_long(i18n, day);
            i18n.tr_args("forces-reading-week", &[("date", arg(day))])
        }
        None => i18n.tr_args(
            "forces-reading-month",
            &[
                ("month", arg(i18n.tr(&format!("month-{}", f.month.1)))),
                ("year", arg(f.month.0.to_string())),
            ],
        ),
    }
}

/// The figures of the forces. True when the link to the fronts is pressed.
fn summary(
    ui: &mut Ui,
    i18n: &I18n,
    cat: &bf_sim::econ::Catalogue,
    f: &ForcesView,
    gdp: f64,
) -> bool {
    bf_ui_kit::heading(ui, &i18n.tr("forces-summary"));
    let n = |x: i64| i18n.int(x);
    let lines = [
        ("forces-men", n(f.men)),
        ("forces-reserve", n(f.reserve)),
        (
            "forces-share",
            if f.peace_share > 0.0 {
                crate::text::pct_read(i18n, f.peace_share * 100.0)
            } else {
                "—".into()
            },
        ),
        (
            "forces-goods",
            i18n.tr_args(
                "forces-goods-value",
                &[
                    ("week", arg(money(i18n, f.weekly_goods))),
                    ("gdp", arg(of_gdp(i18n, f.weekly_goods * WEEKS, gdp))),
                ],
            ),
        ),
        ("forces-depot", money(i18n, f.depot)),
    ];
    for (key, value) in lines {
        bf_ui_kit::stat_row(ui, &i18n.tr(key), &value);
        // The parts of the total, when it has more than one: the lines below on the army in
        // peace are of the first alone.
        if key == "forces-men" && f.men_by.len() > 1 {
            let part = |(p, x): &(crate::forces_view::MenOf, i64)| {
                format!("{} {}", i18n.tr(p.key()), n(*x))
            };
            let parts: Vec<String> = f.men_by.iter().map(part).collect();
            bf_ui_kit::small(ui, &parts.join(" · "));
        }
    }
    let state = if f.mobilized {
        i18n.tr_args(
            "forces-mobilizing",
            &[
                ("reported", arg(n(f.called_up))),
                ("home", arg(n(f.reserve))),
            ],
        )
    } else {
        i18n.tr(if f.at_war {
            "forces-war-unmobilized"
        } else {
            "forces-peace"
        })
    };
    bf_ui_kit::small(ui, &state);
    if let Some((equipped, reserve)) = f.kit {
        kit(ui, i18n, equipped, reserve);
        if !f.kit_short.is_empty() {
            let good = |x: &bf_sim::war::system::KitShort| {
                let men = i18n.int(i64::try_from(x.men).unwrap_or(i64::MAX));
                let week = i18n.int(x.week.abs());
                let sign = match x.week {
                    0 => "",
                    1.. => "+",
                    _ => "−",
                };
                i18n.tr_args(
                    "forces-kit-good",
                    &[
                        ("good", arg(good_name(i18n, cat, x.good))),
                        ("men", arg(men)),
                        ("week", arg(format!("{sign}{week}"))),
                    ],
                )
            };
            let goods: Vec<String> = f.kit_short.iter().map(good).collect();
            let goods = [("goods", arg(goods.join(" · ")))];
            bf_ui_kit::small(ui, &i18n.tr_args("forces-kit-goods", &goods));
        }
    }
    if let Some(b) = f.by_class.as_ref().filter(|_| !f.mobilized) {
        by_class(ui, i18n, b);
    }
    if let Some(b) = f.budget.as_ref().filter(|_| !f.mobilized) {
        budget(ui, i18n, b, f.by_class.as_ref().map(|c| c.next), gdp);
    }
    if let Some(p) = &f.pay {
        conscript_pay(ui, i18n, p);
    }
    if let Some(r) = f.room.as_ref().filter(|_| f.mobilized || f.called_up > 0) {
        call_up_room(ui, i18n, r, f.mobilized, f.reserve);
    }
    f.ammunition
        .as_ref()
        .is_some_and(|a| ammunition(ui, i18n, a))
}

/// A level of mobilization picked and not yet in force: `sent` once confirmed, until the
/// simulation's next step applies it.
#[derive(Clone, Copy, PartialEq)]
struct LevelDraft {
    level: u8,
    sent: bool,
}

/// The levels of mobilization (`mobilization_levels`, `GameCommand::SetMobilization`): what each
/// calls up and costs, the choice, and before the confirmation what else it changes. The restore
/// point is written where the commands are sent (`screens/game.rs`).
fn levels(ui: &mut Ui, cx: &mut TabContext<'_>, f: &ForcesView) {
    let Some(l) = &f.levels else { return };
    let i18n = cx.i18n;
    let name = |level: usize| i18n.tr(&format!("levels-name-{level}"));
    // The ceiling holds only the share of the purchases the defence folder moves, and the deficit
    // of a war only the treasury folder's.
    let folder = cx
        .view
        .filter(|v| v.folders)
        .and_then(|v| v.folder.as_ref());
    let capped = folder.is_some_and(|x| x.military_moves && !x.military_taken);
    let deficit = folder.is_some_and(|x| x.war_cap.is_some() && !x.cap_taken);
    bf_ui_kit::gap(ui, space::MD);
    bf_ui_kit::heading(ui, &i18n.tr("levels-title"));
    egui::Grid::new("forces-levels")
        .num_columns(if capped { 5 } else { 4 })
        .spacing(egui::vec2(space::LG, space::XS))
        .striped(true)
        .show(ui, |ui| {
            let cap = capped.then_some("levels-col-cap");
            let heads = [
                "levels-col-level",
                "levels-col-men",
                "levels-col-power",
                "levels-col-cost",
            ];
            for key in heads.into_iter().chain(cap) {
                ui.strong(i18n.tr(key));
            }
            ui.end_row();
            for (k, s) in l.steps.iter().enumerate() {
                let label = name(k);
                if k == usize::from(l.level()) {
                    ui.strong(i18n.tr_args("levels-now", &[("level", arg(label))]));
                } else {
                    ui.label(label);
                }
                number(ui, i18n.int(s.men));
                let power = s.power.map(|p| crate::text::pct_read(i18n, p.round()));
                number(ui, power.unwrap_or_else(|| "—".into()));
                let cost = s.cost_year.map(|c| money(i18n, c));
                number(ui, cost.unwrap_or_else(|| "—".into()));
                if capped {
                    let text = match s.war_cap {
                        Some(m) => {
                            let share = crate::text::pct_read(i18n, f64::from(m) / 10.0);
                            i18n.tr_args("levels-cap", &[("share", arg(share))])
                        }
                        None => i18n.tr("levels-cap-peace"),
                    };
                    ui.label(text);
                }
                ui.end_row();
            }
        });
    bf_ui_kit::small(ui, &i18n.tr("levels-note"));
    if l.steps.iter().any(|s| s.power.is_some()) {
        bf_ui_kit::small(ui, &i18n.tr("levels-note-power"));
    }
    if l.capped {
        bf_ui_kit::small(ui, &i18n.tr("levels-capped"));
    }
    if l.steps.iter().all(|s| s.men == 0) {
        bf_ui_kit::small(ui, &i18n.tr("levels-no-reserve"));
    }

    let id = egui::Id::unique(("forces.levels.draft", cx.tag));
    let now = l.level();
    let mut draft: Option<LevelDraft> = ui.data_mut(|d| d.get_temp(id));
    draft = draft.filter(|d| d.level != now);
    let mut value = draft.map_or(now, |d| d.level);
    let options: Vec<(u8, String)> = (0..l.steps.len()).map(|k| (k as u8, name(k))).collect();
    bf_ui_kit::gap(ui, space::XS);
    let (mut changed, rects) = bf_ui_kit::segmented_rects(ui, &mut value, &options);
    for ((level, _), rect) in options.iter().zip(rects) {
        let key = level.to_string();
        if keys::item(ui, 'L', format!("forces.level.{key}"), &key, rect) && value != *level {
            value = *level;
            changed = true;
        }
    }
    if changed {
        draft = (value != now).then_some(LevelDraft {
            level: value,
            sent: false,
        });
    }
    // Who goes home: before the confirmation, and while the level in force still has them.
    let down = match draft {
        Some(d) => l.steps[usize::from(d.level)].returns,
        None => l.returning,
    };
    if down {
        let text = match l.back_in {
            Some(n) => i18n.tr_args("levels-down-parts", &[("parts", Arg::Num(f64::from(n)))]),
            None => i18n.tr("levels-down"),
        };
        bf_ui_kit::small(ui, &text);
    } else {
        // In the first week of a mobilization the level is still to come.
        let level = draft.map(|d| d.level).or(l.now);
        if level.is_some_and(|k| l.steps[usize::from(k)].slack) {
            bf_ui_kit::small(ui, &i18n.tr("levels-slack"));
        }
    }
    if let Some(d) = draft {
        if d.level >= l.suspends_from && now < l.suspends_from {
            bf_ui_kit::small(ui, &i18n.tr("levels-suspends"));
        }
        if l.colonial && d.level > now {
            bf_ui_kit::small(ui, &i18n.tr("levels-colonial"));
        }
        if l.at_war && d.level == 0 && deficit {
            bf_ui_kit::small(ui, &i18n.tr("levels-no-deficit"));
        }
        if d.sent {
            accent(ui, &i18n.tr("levels-sent"));
        } else {
            ui.horizontal(|ui| {
                let ask = i18n.tr_args(
                    "levels-confirm",
                    &[("level", arg(name(usize::from(d.level))))],
                );
                let yes = Button::primary(&ask).size(ButtonSize::Small).show(ui);
                if yes.clicked() || keys::single(ui, "forces.level.yes", 'Y', yes.rect) {
                    cx.commands.push(GameCommand::SetMobilization {
                        tag: cx.tag.to_owned(),
                        level: d.level,
                    });
                    draft = Some(LevelDraft { sent: true, ..d });
                }
                let no = Button::ghost(&i18n.tr("journal-decision-cancel"))
                    .size(ButtonSize::Small)
                    .show(ui);
                if no.clicked() || keys::single(ui, "forces.level.no", 'N', no.rect) {
                    draft = None;
                }
            });
        }
    }
    ui.data_mut(|m| match draft {
        Some(d) => {
            m.insert_temp(id, d);
        }
        None => m.remove::<LevelDraft>(id),
    });
}

/// OB1b (`conscript_payroll`): what the conscript and the reservist called up earn, beside the
/// soldier's wage; nothing for an army of volunteers.
fn conscript_pay(ui: &mut Ui, i18n: &I18n, p: &bf_sim::war::conscript::ConscriptReading) {
    if p.conscripts + p.called <= 0 {
        return;
    }
    let share = |mille: u32| arg(crate::text::pct_read(i18n, f64::from(mille) / 10.0));
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::caption(ui, &i18n.tr("forces-pay"));
    if p.conscripts > 0 {
        let value = i18n.tr_args(
            "forces-pay-value",
            &[
                ("share", share(p.pay_mille)),
                ("men", arg(i18n.int(p.conscripts))),
            ],
        );
        bf_ui_kit::stat_row(ui, &i18n.tr("forces-pay-conscript"), &value);
    }
    if p.called > 0 {
        let value = i18n.tr_args(
            "forces-pay-value",
            &[
                ("share", share(p.pay_mille + p.family_mille)),
                ("men", arg(i18n.int(p.called))),
            ],
        );
        bf_ui_kit::stat_row(ui, &i18n.tr("forces-pay-called"), &value);
        let family = i18n.tr_args(
            "forces-pay-family",
            &[
                ("pay", share(p.pay_mille)),
                ("family", share(p.family_mille)),
            ],
        );
        bf_ui_kit::small(ui, &family);
    }
    bf_ui_kit::small(ui, &i18n.tr("forces-pay-note"));
}

/// CV1 (`essential_men`): the men in uniform against the ceiling of the call-up, those who stay
/// at work, and why the mobilization stopped with men still in the reserve.
fn call_up_room(
    ui: &mut Ui,
    i18n: &I18n,
    r: &bf_sim::war::CallUpRoom,
    mobilized: bool,
    reserve: i64,
) {
    let n = |x: u64| arg(i18n.int(i64::try_from(x).unwrap_or(i64::MAX)));
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::caption(ui, &i18n.tr("forces-room"));
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("forces-room-uniform"),
        &i18n.tr_args(
            "forces-room-value",
            &[("uniform", n(r.uniform)), ("top", n(r.top))],
        ),
    );
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "forces-room-work",
            &[("work", n(r.at_work())), ("of_age", n(r.of_age))],
        ),
    );
    if mobilized && reserve > 0 && r.full() {
        let text = i18n.tr_args("forces-room-full", &[("reserve", arg(i18n.int(reserve)))]);
        accent(ui, &text);
    }
}

/// MU1 (`depot_ammunition`): what the market delivers of the front's ammunition, how long the
/// depot makes up the rest at this pace, and the rationing under a week of combat. True when the
/// link to the fronts, whose routes carry it, is pressed.
fn ammunition(ui: &mut Ui, i18n: &I18n, a: &crate::forces_view::AmmunitionLine) -> bool {
    // Short of the whole order it never reads 100 %.
    let share = |x: f64| {
        let digits = usize::from((0.995..1.0).contains(&x));
        crate::text::share_text(i18n, if x < 1.0 { x.min(0.999) } else { x }, digits)
    };
    let weeks = |x: f64| i18n.tr_args("forces-ammo-weeks", &[("weeks", arg(i18n.decimal(x, 1)))]);
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::caption(ui, &i18n.tr("forces-ammo"));
    if a.rationed {
        let key = if a.weeks_alone > 0.0 {
            "forces-ammo-rationed"
        } else {
            "forces-ammo-empty"
        };
        warn(ui, &i18n.tr_args(key, &[("share", arg(share(a.share)))]));
    } else {
        bf_ui_kit::stat_row(ui, &i18n.tr("forces-ammo-available"), &share(a.share));
    }
    bf_ui_kit::stat_row(ui, &i18n.tr("forces-ammo-market"), &share(a.delivered));
    match a.weeks_left {
        Some(w) => bf_ui_kit::stat_row(ui, &i18n.tr("forces-ammo-left"), &weeks(w)),
        None => bf_ui_kit::stat_row(ui, &i18n.tr("forces-ammo-alone"), &weeks(a.weeks_alone)),
    }
    bf_ui_kit::small(ui, &i18n.tr("forces-ammo-note"));
    let b = bf_ui_kit::link(ui, &i18n.tr("forces-ammo-fronts"));
    b.clicked() || keys::single(ui, "forces.ammo.fronts", 'F', b.rect)
}

/// A line that asks for attention without being a danger.
fn accent(ui: &mut Ui, text: &str) {
    ui.add(
        egui::Label::new(
            egui::RichText::new(text)
                .font(bf_ui_kit::theme::sans(bf_ui_kit::tokens::size::SMALL))
                .color(ink(ui).accent),
        )
        .wrap(),
    );
}

/// D2 (`depot_cap`): each good of the depot against the ceiling its purchases stop at.
fn depot(
    ui: &mut Ui,
    i18n: &I18n,
    cat: &bf_sim::econ::Catalogue,
    rows: &[crate::forces_view::DepotRow],
    unspent: Option<(f64, f64)>,
) {
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::caption(ui, &i18n.tr("forces-depot-cap"));
    for r in rows {
        let value = if r.weeks {
            i18n.tr_args(
                "forces-depot-cap-weeks",
                &[
                    ("held", arg(i18n.decimal(r.held, 1))),
                    ("top", arg(i18n.decimal(r.top, 0))),
                ],
            )
        } else if r.top > 0.0 {
            i18n.tr_args(
                "forces-depot-cap-value",
                &[
                    ("held", arg(money(i18n, r.held))),
                    ("top", arg(money(i18n, r.top))),
                ],
            )
        } else {
            i18n.tr_args(
                "forces-depot-cap-unused",
                &[("held", arg(money(i18n, r.held)))],
            )
        };
        let value = format!("{value}{}", depot_week(i18n, r));
        bf_ui_kit::stat_row(ui, &good_name(i18n, cat, r.good), &value);
    }
    if let Some((left, unspent)) = unspent {
        let value = i18n.tr_args(
            "forces-depot-unspent-value",
            &[
                ("unspent", arg(money(i18n, unspent))),
                ("left", arg(money(i18n, left))),
            ],
        );
        bf_ui_kit::stat_row(ui, &i18n.tr("forces-depot-unspent"), &value);
    }
    bf_ui_kit::small(ui, &i18n.tr("forces-depot-cap-note"));
    bf_ui_kit::small(ui, &i18n.tr("forces-depot-week-note"));
    if rows.iter().any(|r| r.held > r.top) {
        bf_ui_kit::small(ui, &i18n.tr("forces-depot-cap-over"));
    }
}

/// What a good of the depot gains or loses in a week, and the weeks to the ceiling at that pace.
/// A full depot only says so. Empty when the figure would read zero.
fn depot_week(i18n: &I18n, r: &crate::forces_view::DepotRow) -> String {
    if r.full() {
        return format!(" {}", i18n.tr("forces-depot-week-full"));
    }
    let amount = |x: f64| {
        if r.weeks {
            i18n.decimal(x, 1)
        } else {
            money(i18n, x)
        }
    };
    let week = amount(r.week.abs());
    if week == amount(0.0) {
        return String::new();
    }
    let sign = if r.week > 0.0 { "+" } else { "−" };
    let mut args = vec![("week", arg(format!("{sign}{week}")))];
    let key = if let Some(n) = r.to_top() {
        args.push(("weeks", Arg::Num(n)));
        "forces-depot-week-top"
    } else {
        "forces-depot-week"
    };
    format!(" {}", i18n.tr_args(key, &args))
}

/// The men in uniform by the trade they left (`call_up_from_all`).
fn came_from(ui: &mut Ui, i18n: &I18n, c: &crate::forces_view::CameFrom) {
    let mut rows: Vec<(String, i64, Option<f64>)> = c
        .trades
        .iter()
        .map(|&(i, n, share)| {
            let key = bf_sim::economy::PROFESSIONS.get(i).copied().unwrap_or("?");
            (i18n.tr(&format!("profession-{key}")), n, Some(share))
        })
        .collect();
    rows.push((i18n.tr("forces-came-from-unrecorded"), c.unrecorded, None));
    rows.push((i18n.tr("forces-came-from-colonies"), c.colonies, None));
    rows.retain(|r| r.1 > 0);
    if rows.is_empty() {
        return;
    }
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::caption(ui, &i18n.tr("forces-came-from"));
    // The Summary above may be of this week; these numbers stand still between settlements.
    let settled = match c.settled {
        Some(d) => i18n.tr_args(
            "forces-came-from-settled",
            &[("date", arg(crate::text::date_long(i18n, d)))],
        ),
        None => i18n.tr("forces-came-from-unsettled"),
    };
    bf_ui_kit::small(ui, &settled);
    for (name, n, share) in rows {
        let men = i18n.int(n);
        let value = match share {
            Some(s) => format!("{men} ({})", crate::text::share_text(i18n, s, 1)),
            None => men,
        };
        bf_ui_kit::stat_row(ui, &name, &value);
    }
    if !c.trades.is_empty() {
        bf_ui_kit::small(ui, &i18n.tr("forces-came-from-note"));
    }
    if c.unrecorded > 0 {
        bf_ui_kit::small(ui, &i18n.tr("forces-came-from-unrecorded-note"));
    }
    if c.colonies_by_trade() {
        bf_ui_kit::gap(ui, space::SM);
        bf_ui_kit::caption(ui, &i18n.tr("forces-came-from-colonies-by-trade"));
        super::state_panel::trades_in_uniform(ui, i18n, &c.colony_trades, c.colony_unrecorded);
        bf_ui_kit::small(ui, &i18n.tr("forces-came-from-colonies-note"));
    }
}

/// OB1 B (`call_up_by_kit`): the reserve reports only as far as the depot equips it.
fn kit(ui: &mut Ui, i18n: &I18n, equipped: Option<u64>, reserve: u64) {
    let n = |x: u64| arg(i18n.int(i64::try_from(x).unwrap_or(i64::MAX)));
    let text = match equipped {
        Some(e) if e < reserve => i18n.tr_args(
            "forces-kit-short",
            &[("equipped", n(e)), ("reserve", n(reserve))],
        ),
        Some(e) => i18n.tr_args(
            "forces-kit-enough",
            &[("equipped", n(e)), ("reserve", n(reserve))],
        ),
        None => i18n.tr("forces-kit-none-needed"),
    };
    bf_ui_kit::small(ui, &text);
}

/// OB1 A (`peace_army_budget`): the men the budget pays and, when the army is over it, the cut a
/// January makes. `by_class`: the size next January gives with 1a, whose lines already show the
/// army. `gdp`: last year's, of which the ceiling is a share.
fn budget(
    ui: &mut Ui,
    i18n: &I18n,
    b: &crate::forces_view::BudgetLine,
    by_class: Option<i64>,
    gdp: f64,
) {
    let row = |ui: &mut Ui, key: &str, value: &str| {
        bf_ui_kit::stat_row(ui, &i18n.tr(key), value);
    };
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::caption(ui, &i18n.tr("forces-budget"));
    let share = crate::text::pct_read(i18n, f64::from(b.mille) / 10.0);
    let pays = i18n.tr_args(
        "forces-budget-pays-value",
        &[("afford", arg(i18n.int(b.afford))), ("share", arg(share))],
    );
    row(ui, "forces-budget-pays", &pays);
    if by_class.is_none() {
        row(ui, "forces-by-class-here", &i18n.int(b.here));
    }
    let cost = crate::text::money(i18n, b.per_man_year);
    row(ui, "forces-budget-cost", &cost);
    let army = b.here as f64 * b.per_man_year;
    let army = i18n.tr_args(
        "forces-budget-army-value",
        &[
            ("cost", arg(money(i18n, army))),
            ("share", arg(of_gdp(i18n, army, gdp))),
        ],
    );
    row(ui, "forces-budget-army", &army);
    if b.here <= b.afford {
        return;
    }
    row(ui, "forces-budget-step", &i18n.int(b.step));
    let over = i18n.tr_args(
        "forces-budget-over",
        &[("next", arg(i18n.int(by_class.unwrap_or(b.floor()))))],
    );
    warn(ui, &over);
    bf_ui_kit::small(ui, &i18n.tr("forces-budget-note"));
}

/// 1a (`peace_army_by_class`): the army in peace grows or shrinks toward the class the law
/// takes, at most a class a January; with 3b, the room the class that leaves gives.
fn by_class(ui: &mut Ui, i18n: &I18n, b: &crate::forces_view::ByClassLine) {
    let n = |x: i64| arg(i18n.int(x));
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::caption(ui, &i18n.tr("forces-by-class"));
    let months = i18n.tr_args(
        "forces-by-class-months-value",
        &[("months", Arg::Num(f64::from(b.months)))],
    );
    for (key, value) in [
        ("forces-by-class-here", i18n.int(b.here)),
        ("forces-by-class-target", i18n.int(b.target)),
        ("forces-by-class-age", i18n.int(b.class)),
        ("forces-by-class-months", months),
    ] {
        bf_ui_kit::stat_row(ui, &i18n.tr(key), &value);
    }
    let change = arg(if b.next >= b.here {
        format!("+{}", i18n.int(b.next - b.here))
    } else {
        format!("−{}", i18n.int(b.here - b.next))
    });
    // At the law's size, or held there by the class that leaves, next January has no number to
    // show: a sentence says why.
    let moves = b.held_by_budget || (b.target != b.here && b.next != b.here);
    if moves {
        let next = i18n.tr_args(
            "forces-by-class-next-value",
            &[("next", n(b.next)), ("change", change)],
        );
        bf_ui_kit::stat_row(ui, &i18n.tr("forces-by-class-next"), &next);
    }
    if let Some(later) = b.later.filter(|_| moves) {
        let januaries = Arg::Num(crate::forces_view::JANUARIES as f64);
        let label = i18n.tr_args("forces-by-class-later", &[("januaries", januaries)]);
        bf_ui_kit::stat_row(ui, &label, &i18n.int(later));
        // Today's size stands at the January before the next one.
        let sizes = std::iter::once(b.here).chain(b.ahead.iter().copied());
        let points: Vec<(i32, f64)> = (b.next_year - 1..).zip(sizes.map(|x| x as f64)).collect();
        let note = i18n.tr_args(
            "forces-by-class-chart",
            &[("januaries", Arg::Num(b.ahead.len() as f64))],
        );
        let floor = b.here as f64 * 0.05;
        super::year_chart::Series::toward(points, b.target as f64, vec![note], floor, |v| {
            i18n.compact(v)
        })
        .show(ui);
    }
    if let Some(room) = b.room {
        bf_ui_kit::stat_row(ui, &i18n.tr("forces-by-class-room"), &i18n.int(room));
    }
    if b.held_by_budget {
        // OB1 A holds it under what the class gives.
        bf_ui_kit::small(ui, &i18n.tr("forces-by-class-budget"));
    } else if b.target == b.here {
        bf_ui_kit::small(ui, &i18n.tr("forces-by-class-there"));
    } else if b.next == b.here {
        bf_ui_kit::small(ui, &i18n.tr("forces-by-class-stuck"));
    }
    if b.room.is_some() {
        bf_ui_kit::small(ui, &i18n.tr("forces-by-class-refill"));
    }
}

/// The reserve by cohort (switch `reserve_cohorts`): the total, the length of service and the
/// years in the reserve, what could be put under arms, and each year's class with its men and
/// training, youngest first.
fn reserve(ui: &mut Ui, i18n: &I18n, s: &crate::forces_view::ServiceView) {
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::heading(ui, &i18n.tr("reserve-title"));
    let service = if s.law_months == 0 {
        i18n.tr("reserve-no-conscription")
    } else if s.serving_months > s.law_months {
        i18n.tr_args(
            "reserve-service-shortening",
            &[
                ("law", Arg::Num(f64::from(s.law_months))),
                ("now", Arg::Num(f64::from(s.serving_months))),
                ("years", Arg::Num(f64::from(s.reserve_years))),
            ],
        )
    } else if s.serving_months != s.law_months {
        i18n.tr_args(
            "reserve-service-moving",
            &[
                ("law", Arg::Num(f64::from(s.law_months))),
                ("now", Arg::Num(f64::from(s.serving_months))),
                ("years", Arg::Num(f64::from(s.reserve_years))),
            ],
        )
    } else {
        i18n.tr_args(
            "reserve-service",
            &[
                ("months", Arg::Num(f64::from(s.law_months))),
                ("years", Arg::Num(f64::from(s.reserve_years))),
            ],
        )
    };
    let reserve = s.reserve as i64;
    bf_ui_kit::small(ui, &service);
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::caption(ui, &i18n.tr("reserve-mobilizable"));
    for (key, value) in [
        ("reserve-in-service", s.mobilizable - reserve),
        ("reserve-trained", reserve),
        ("reserve-total", s.mobilizable),
    ] {
        bf_ui_kit::stat_row(ui, &i18n.tr(key), &i18n.int(value));
    }
    bf_ui_kit::small(ui, &i18n.tr("reserve-mobilizable-note"));
    if s.cohorts.is_empty() {
        return;
    }
    egui::ScrollArea::vertical()
        .id_salt("reserve-cohorts")
        .max_height(180.0)
        .show(ui, |ui| {
            egui::Grid::new("reserve-cohorts-grid")
                .num_columns(3)
                .spacing(egui::vec2(space::LG, space::XS))
                .striped(true)
                .show(ui, |ui| {
                    for key in [
                        "reserve-col-year",
                        "reserve-col-men",
                        "reserve-col-training",
                    ] {
                        ui.label(
                            egui::RichText::new(i18n.tr(key))
                                .font(bf_ui_kit::theme::sans(bf_ui_kit::tokens::size::SMALL))
                                .color(ink(ui).text_muted),
                        );
                    }
                    ui.end_row();
                    for (year, men, training) in &s.cohorts {
                        number(ui, year.to_string());
                        number(ui, i18n.int(*men as i64));
                        number(ui, pct(i18n, training * 100.0, 0));
                        ui.end_row();
                    }
                });
        });
    bf_ui_kit::small(ui, &i18n.tr("reserve-youngest-first"));
}

/// A number of a table.
fn number(ui: &mut Ui, text: String) {
    let font = bf_ui_kit::figure(ui, egui::TextStyle::Body.resolve(ui.style()));
    ui.label(egui::RichText::new(text).font(font));
}

fn table(ui: &mut Ui, i18n: &I18n, f: &ForcesView, st: &mut OrdersUi) {
    bf_ui_kit::heading(ui, &i18n.tr("forces-units"));
    egui::Grid::new("forces-units")
        .num_columns(8)
        .striped(true)
        .show(ui, |ui| {
            for key in [
                "forces-col-unit",
                "forces-col-domain",
                "forces-col-generation",
                "forces-col-size",
                "forces-col-men",
                "forces-col-equipment",
                "forces-col-training",
            ] {
                let head = ui.strong(i18n.tr(key));
                if key == "forces-col-equipment" || key == "forces-col-training" {
                    head.on_hover_text(bf_ui_kit::tooltip_text(&i18n.tr("forces-basis")));
                }
            }
            ui.label("");
            ui.end_row();
            for (i, r) in f.rows.iter().enumerate() {
                let mut name = i18n.tr(&format!("unit-{}", r.unit));
                if r.called_up {
                    name = i18n.tr_args("forces-called-up", &[("unit", arg(name))]);
                }
                ui.label(name);
                ui.label(i18n.tr(domain_key(r.domain)));
                number(ui, i18n.int(i64::from(r.generation)));
                number(ui, i18n.decimal(r.elements, 1));
                number(ui, i18n.int(r.men));
                match r.standard {
                    // IA10: held to the 1925 share of the full equipment.
                    Some(s) => {
                        ui.label(i18n.tr_args(
                            "forces-equipment-standard",
                            &[
                                ("held", arg(pct(i18n, r.equipment * 100.0, 0))),
                                ("standard", arg(pct(i18n, s * 100.0, 0))),
                            ],
                        ))
                        .on_hover_text(i18n.tr("forces-standard-tip"));
                    }
                    None => {
                        number(ui, pct(i18n, r.equipment * 100.0, 0));
                    }
                }
                number(ui, pct(i18n, r.training * 100.0, 0));
                if f.disbandable(i) > 0 {
                    let open = st.disband.as_ref().is_some_and(|d| d.row == i);
                    let label = i18n.tr("forces-disband");
                    let b = if open {
                        Button::secondary(&label)
                    } else {
                        Button::ghost(&label)
                    }
                    .size(ButtonSize::Small)
                    .show(ui);
                    let id = format!("forces.disband.{}.{}", r.unit, r.generation);
                    if b.clicked() || keys::item(ui, 'D', id, &(i + 1).to_string(), b.rect) {
                        st.disband = (!open).then(|| DisbandUi {
                            row: i,
                            unit: r.unit.clone(),
                            generation: r.generation,
                            count: 1,
                        });
                    }
                } else {
                    ui.label("");
                }
                ui.end_row();
            }
        });
}

/// The order being made in the forces tab, and the step to confirm a large one or a cancellation.
#[derive(Clone, Debug, Default)]
pub struct OrdersUi {
    /// Unit key picked.
    pub unit: Option<String>,
    /// Elements to order (0 reads as 1).
    pub count: u32,
    pub colonial: bool,
    /// A large order waits for its second click.
    pub confirming: bool,
    /// The queue index whose cancellation waits for its second click.
    pub cancel: Option<u32>,
    /// The type whose disband is being weighed.
    pub disband: Option<DisbandUi>,
    /// The nuclear programme's rare decision waiting for its second click: `true` the test,
    /// `false` the end.
    pub programme_confirm: Option<bool>,
    /// The forces as they stood when a disband was sent: the step waits for the simulation to
    /// carry it out before taking another (the formations' indices move).
    pub disband_sent: Option<crate::forces_view::Stock>,
    /// The composition being set: wheels and tracks per mille, while "fixed by the government"
    /// is being edited.
    pub composition: Option<[u16; 2]>,
    /// FN6: the school's share being set, per mille (`Some(None)`: back to the rule), until the
    /// simulation applies it.
    pub school: Option<Option<u16>>,
    /// The second step of passing a treaty cap by type (AL3) is open.
    pub breach_confirm: bool,
    /// The second step of passing it in secret (AL5) is open.
    pub secret_confirm: bool,
    /// AL10: the host just chosen (`None`: at home), until the view shows it.
    pub abroad_sent: Option<Option<String>>,
}

/// The disband step of one row of the forces' table.
#[derive(Clone, Debug, PartialEq)]
pub struct DisbandUi {
    pub row: usize,
    /// The row's type and generation, to find it again when the table is read anew.
    pub unit: String,
    pub generation: u8,
    /// Elements to disband.
    pub count: u32,
}

/// The disband step, below the table: how many elements, what goes to the depot and where the
/// men go, then the confirming click. Sends one `DisbandForces` per formation touched.
fn disband(ui: &mut Ui, cx: &mut TabContext<'_>) {
    let i18n = cx.i18n;
    let Some(f) = cx.snap.forces.as_deref() else {
        return;
    };
    let st = &mut *cx.orders;
    if st.disband_sent.is_some_and(|s| s != f.stock) {
        st.disband_sent = None;
    }
    let Some(mut d) = st.disband.clone() else {
        return;
    };
    // The table read anew may have moved the row, or the type may be gone.
    match f
        .rows
        .iter()
        .position(|r| r.unit == d.unit && r.generation == d.generation && !r.called_up)
    {
        Some(row) => d.row = row,
        None => {
            st.disband = None;
            return;
        }
    }
    let max = f.disbandable(d.row);
    if max == 0 {
        st.disband = None;
        return;
    }
    d.count = d.count.clamp(1, max);
    let Some(plan) = f.disband(d.row, d.count) else {
        st.disband = None;
        return;
    };
    let r = &f.rows[d.row];
    let name = unit_name(i18n, &r.unit);
    let waiting = st.disband_sent.is_some();
    let (mut close, mut sent) = (false, false);
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::card_frame().show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = space::XS;
        bf_ui_kit::heading(
            ui,
            &i18n.tr_args("forces-disband-title", &[("unit", arg(name.clone()))]),
        );
        ui.horizontal(|ui| {
            ui.label(i18n.tr("forces-disband-count"));
            let step = super::gov_ui::stepper_typed(
                ui,
                &d.count.to_string(),
                super::gov_ui::STEP_VALUE_W,
                &i18n.tr("forces-disband-count-tip"),
                d.count > 1,
                d.count < max,
                super::gov_ui::StepTips {
                    family: 'Q',
                    id: "forces.disband.count",
                    row: 1,
                },
                super::gov_ui::typed_int(i18n, d.count.into(), 1, max.into()),
            );
            if let Some(to) = super::gov_ui::step_to(step, d.count as i32, 1, 1.0, 1, max as i32) {
                d.count = to as u32;
            }
            ui.label(amount(i18n, r.domain, plan.elements, men_each(f, d.row)));
        });
        // Where the men go.
        if plan.to_reserve > 0 {
            bf_ui_kit::stat_row(
                ui,
                &i18n.tr("forces-disband-reserve"),
                &i18n.int(plan.to_reserve),
            );
        }
        if plan.home > 0 {
            bf_ui_kit::stat_row(ui, &i18n.tr("forces-disband-home"), &i18n.int(plan.home));
        }
        bf_ui_kit::stat_row(
            ui,
            &i18n.tr("forces-disband-depot"),
            &money(i18n, plan.value),
        );
        if plan.goods.is_empty() {
            bf_ui_kit::small(ui, &i18n.tr("forces-disband-no-goods"));
        } else {
            let shown: Vec<String> = plan
                .goods
                .iter()
                .take(GOODS_SHOWN)
                .map(|(g, _, v)| {
                    i18n.tr_args(
                        "forces-disband-good",
                        &[
                            ("good", arg(good_name(i18n, cx.catalogue, *g))),
                            ("value", arg(money(i18n, *v))),
                        ],
                    )
                })
                .collect();
            let mut line = shown.join(" · ");
            if plan.goods.len() > GOODS_SHOWN {
                line = i18n.tr_args(
                    "forces-disband-goods-more",
                    &[
                        ("goods", arg(line)),
                        ("n", arg(i18n.int((plan.goods.len() - GOODS_SHOWN) as i64))),
                        ("count", Arg::Num((plan.goods.len() - GOODS_SHOWN) as f64)),
                    ],
                );
            }
            ui.add(egui::Label::new(line).wrap());
        }
        let note = match r.domain {
            // 3b: a January refills only with the share of the class the law takes.
            Domain::Land if plan.home > 0 && f.refill => "forces-disband-note-peace-refill",
            Domain::Land if plan.home > 0 => "forces-disband-note-peace",
            Domain::Land => "forces-disband-note-raised",
            _ => "forces-disband-note-service",
        };
        bf_ui_kit::small(ui, &i18n.tr(note));
        if waiting {
            bf_ui_kit::small(ui, &i18n.tr("forces-disband-waiting"));
        }
        ui.horizontal(|ui| {
            let yes = Button::danger(&i18n.tr("forces-disband-yes"))
                .size(ButtonSize::Medium)
                .enabled(!waiting)
                .show(ui);
            if (yes.clicked() || keys::single(ui, "forces.disband.yes", 'Y', yes.rect)) && !waiting
            {
                for (formation, elements) in &plan.commands {
                    cx.commands.push(GameCommand::DisbandForces {
                        tag: cx.tag.to_owned(),
                        formation: *formation,
                        elements: *elements,
                    });
                }
                sent = true;
            }
            let no = Button::ghost(&i18n.tr("forces-disband-no"))
                .size(ButtonSize::Medium)
                .show(ui);
            if no.clicked() || keys::single(ui, "forces.disband.no", 'N', no.rect) {
                close = true;
            }
        });
    });
    if sent {
        st.disband_sent = Some(f.stock);
    }
    st.disband = (!close && !sent).then_some(d);
}

/// Goods named in the disband step; the rest are counted.
const GOODS_SHOWN: usize = 4;

fn good_name(i18n: &I18n, cat: &bf_sim::econ::Catalogue, g: u16) -> String {
    cat.goods
        .get(g as usize)
        .map_or_else(String::new, |x| i18n.tr(&format!("good-{}", x.key)))
}

/// Men in one element of the row's formations.
fn men_each(f: &ForcesView, row: usize) -> u32 {
    f.formations
        .iter()
        .find(|x| x.row == row)
        .map_or(0, |x| x.men_each)
}

/// Most elements one order takes.
const MAX_COUNT: u32 = 200;

/// The queue of orders and the order to make, below the table.
pub fn orders(ui: &mut Ui, cx: &mut TabContext<'_>) {
    let i18n = cx.i18n;
    let Some(view) = cx.snap.forces.as_deref().and_then(|f| f.orders.as_ref()) else {
        return;
    };
    bf_ui_kit::heading(ui, &i18n.tr("orders-title"));
    bf_ui_kit::small(ui, &i18n.tr("orders-rule"));
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "orders-room",
            &[("room", arg(money(i18n, view.spare_week.max(0.0))))],
        ),
    );
    if !super::defence_folder::orders(ui, cx, view.threat.as_ref())
        && let Some(t) = &view.threat
    {
        threat(ui, i18n, t, cx.tag, cx.commands);
    }
    queue(ui, i18n, view, cx.orders, cx.tag, cx.commands);
    bf_ui_kit::gap(ui, space::MD);
    new_order(ui, i18n, view, cx.orders, cx.tag, cx.commands);
}

/// IU2: the orders by the threat, a lever of the government (off at first): what it orders this
/// January at the threat ratio, and the button that turns it on or off.
fn threat(
    ui: &mut Ui,
    i18n: &I18n,
    t: &crate::orders_view::ThreatOrders,
    tag: &str,
    commands: &mut Vec<GameCommand>,
) {
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("orders-threat"),
        &i18n.tr(if t.on {
            "orders-threat-on"
        } else {
            "orders-threat-off"
        }),
    );
    bf_ui_kit::small(ui, &threat_detail(i18n, t, t.on));
    if t.mobilized {
        bf_ui_kit::small(ui, &i18n.tr("orders-threat-mobilized"));
    }
    let b = Button::ghost(&i18n.tr(if t.on {
        "orders-threat-stop"
    } else {
        "orders-threat-start"
    }))
    .size(ButtonSize::Small)
    .show(ui);
    if b.clicked() || keys::single(ui, "orders.threat", 'H', b.rect) {
        commands.push(GameCommand::SetThreatOrders {
            tag: tag.to_owned(),
            on: !t.on,
        });
    }
    bf_ui_kit::gap(ui, space::SM);
}

/// What is ordered in January at the threat ratio, or (`on` false) would be.
pub(super) fn threat_detail(i18n: &I18n, t: &crate::orders_view::ThreatOrders, on: bool) -> String {
    let pm = |x: u32| crate::text::pct_read(i18n, f64::from(x) / 10.0);
    i18n.tr_args(
        if on {
            "orders-threat-detail-on"
        } else {
            "orders-threat-detail-off"
        },
        &[
            ("share", arg(pm(t.share.share))),
            ("room", arg(pct(i18n, t.share.room * 100.0, 2))),
            ("cap", arg(pm(t.cap))),
            ("ratio", arg(pm(t.share.ratio))),
            ("full", arg(pm(t.full))),
        ],
    )
}

pub(super) fn unit_name(i18n: &I18n, unit: &str) -> String {
    i18n.tr(&format!("unit-{unit}"))
}

/// What `elements` of a type are, in men, ships or aircraft.
pub(super) fn amount(i18n: &I18n, domain: Domain, elements: f64, men_each: u32) -> String {
    let n = |x: f64| i18n.int(x.round() as i64);
    match domain {
        Domain::Land => i18n.tr_args(
            "orders-amount-men",
            &[("men", arg(n(elements * f64::from(men_each))))],
        ),
        Domain::Sea => i18n.tr_args(
            "orders-amount-ships",
            &[("n", arg(n(elements))), ("count", Arg::Num(elements))],
        ),
        Domain::Air => i18n.tr_args(
            "orders-amount-aircraft",
            &[("n", arg(n(elements))), ("count", Arg::Num(elements))],
        ),
        Domain::Strategic => i18n.tr_args(
            "orders-amount-weapons",
            &[("n", arg(n(elements))), ("count", Arg::Num(elements))],
        ),
    }
}

fn queue(
    ui: &mut Ui,
    i18n: &I18n,
    view: &crate::orders_view::OrdersView,
    st: &mut OrdersUi,
    tag: &str,
    commands: &mut Vec<GameCommand>,
) {
    use crate::orders_view::Progress;
    if view.rows.is_empty() {
        bf_ui_kit::muted(ui, &i18n.tr("orders-none"));
        return;
    }
    let width = ui.available_width();
    for r in &view.rows {
        ui.horizontal_wrapped(|ui| {
            ui.set_max_width(width);
            let mut name = unit_name(i18n, &r.unit);
            if let Some(g) = r.generation {
                name = i18n.tr_args(
                    "orders-generation",
                    &[("unit", arg(name)), ("generation", arg(g.to_string()))],
                );
            }
            if r.colonial {
                name = i18n.tr_args("orders-colonial-unit", &[("unit", arg(name))]);
            }
            ui.strong(name);
            ui.label(i18n.tr_args(
                "orders-delivered",
                &[
                    ("done", arg(i18n.decimal(r.delivered, 0))),
                    ("ordered", arg(i18n.decimal(r.ordered, 0))),
                ],
            ));
        });
        let (share, line) = match r.progress {
            Progress::Raising { reported } => (
                reported,
                i18n.tr_args(
                    "orders-raising",
                    &[("share", arg(pct(i18n, reported * 100.0, 0)))],
                ),
            ),
            Progress::Building { built } => (
                built,
                i18n.tr_args(
                    "orders-building",
                    &[("share", arg(pct(i18n, built * 100.0, 0)))],
                ),
            ),
        };
        super::journal::bar(ui, share as f32, ink(ui).accent, width.min(360.0));
        let mut parts = vec![line];
        if let (Some(w), Some((year, month))) = (r.weeks, r.expected) {
            parts.push(i18n.tr_args(
                "orders-weeks",
                &[
                    ("weeks", arg(w.to_string())),
                    ("month", arg(i18n.tr(&format!("month-{month}")))),
                    ("year", arg(year.to_string())),
                ],
            ));
        } else if r.weeks.is_some() && view.spare_week <= 0.0 && !r.no_maker {
            // No room in the ceiling: no date can be promised.
            parts.push(i18n.tr("orders-no-forecast"));
        }
        if !r.abroad.is_empty() {
            // Where the equipment comes from, when the country does not make it.
            let names: Vec<String> = r
                .abroad
                .iter()
                .take(3)
                .map(|t| crate::text::country_name(i18n, t))
                .collect();
            let more = r.abroad.len().saturating_sub(3);
            parts.push(i18n.tr_args(
                "orders-abroad",
                &[
                    ("makers", arg(names.join(", "))),
                    ("more", Arg::Num(more as f64)),
                ],
            ));
        }
        bf_ui_kit::small(ui, &parts.join(" · "));
        if r.no_maker {
            warn(ui, &i18n.tr("orders-no-maker"));
        }
        if r.waiting_weeks > 0 {
            warn(
                ui,
                &i18n.tr_args(
                    if view.at_war {
                        "orders-waiting-war"
                    } else {
                        "orders-waiting"
                    },
                    &[
                        ("weeks", arg(r.waiting_weeks.to_string())),
                        ("count", Arg::Num(f64::from(r.waiting_weeks))),
                    ],
                ),
            );
        }
        ui.horizontal(|ui| {
            let id = format!("orders.cancel.{}", r.index);
            if st.cancel == Some(r.index) {
                bf_ui_kit::small(ui, &i18n.tr("orders-cancel-explain"));
                let yes = Button::danger(&i18n.tr("orders-cancel-yes"))
                    .size(ButtonSize::Small)
                    .show(ui);
                if yes.clicked() || keys::single(ui, "orders.cancel.yes", 'Y', yes.rect) {
                    commands.push(GameCommand::CancelOrder {
                        tag: tag.to_owned(),
                        index: r.index,
                    });
                    st.cancel = None;
                }
                let no = Button::ghost(&i18n.tr("orders-keep"))
                    .size(ButtonSize::Small)
                    .show(ui);
                if no.clicked() || keys::single(ui, "orders.cancel.no", 'N', no.rect) {
                    st.cancel = None;
                }
            } else {
                let b = Button::ghost(&i18n.tr("orders-cancel"))
                    .size(ButtonSize::Small)
                    .show(ui);
                if b.clicked() || keys::item(ui, 'C', id, &(r.index + 1).to_string(), b.rect) {
                    st.cancel = Some(r.index);
                }
            }
        });
        bf_ui_kit::gap(ui, space::XS);
    }
}

fn warn(ui: &mut Ui, text: &str) {
    ui.add(
        egui::Label::new(
            egui::RichText::new(text)
                .font(bf_ui_kit::theme::sans(bf_ui_kit::tokens::size::SMALL))
                .color(ink(ui).danger),
        )
        .wrap(),
    );
}

fn new_order(
    ui: &mut Ui,
    i18n: &I18n,
    view: &crate::orders_view::OrdersView,
    st: &mut OrdersUi,
    tag: &str,
    commands: &mut Vec<GameCommand>,
) {
    bf_ui_kit::heading(ui, &i18n.tr("orders-new"));
    if view.orderable.is_empty() {
        bf_ui_kit::muted(ui, &i18n.tr("orders-nothing"));
        return;
    }
    // The type, grouped by domain.
    let mut k = 0usize;
    for domain in [Domain::Land, Domain::Sea, Domain::Air, Domain::Strategic] {
        let of: Vec<&crate::orders_view::Orderable> = view
            .orderable
            .iter()
            .filter(|o| o.domain == domain)
            .collect();
        if of.is_empty() {
            continue;
        }
        bf_ui_kit::caption(ui, &i18n.tr(domain_key(domain)));
        // Each type keeps the number of its shortcut; those nobody sells come last, together.
        let first = k + 1;
        k += of.len();
        let (none, made): (Vec<_>, Vec<_>) = (first..).zip(of).partition(|(_, o)| o.no_maker);
        for (list, unmade) in [(made, false), (none, true)] {
            if list.is_empty() {
                continue;
            }
            ui.horizontal_wrapped(|ui| {
                if unmade {
                    bf_ui_kit::small(ui, &i18n.tr("orders-no-maker-short"));
                }
                for (k, o) in list {
                    let label = unit_name(i18n, &o.unit);
                    let b = if st.unit.as_deref() == Some(o.unit.as_str()) {
                        Button::primary(&label)
                    } else if unmade {
                        Button::ghost(&label)
                    } else {
                        Button::secondary(&label)
                    }
                    .size(ButtonSize::Small)
                    .show(ui);
                    let id = format!("orders.unit.{}", o.unit);
                    if b.clicked() || keys::item(ui, 'U', id, &k.to_string(), b.rect) {
                        st.unit = Some(o.unit.clone());
                        st.confirming = false;
                    }
                }
            });
        }
    }
    let Some(o) = st
        .unit
        .as_deref()
        .and_then(|u| view.orderable.iter().find(|o| o.unit == u))
    else {
        bf_ui_kit::small(ui, &i18n.tr("orders-pick"));
        return;
    };
    if o.no_maker {
        // Said before the click, not after: the order would be refused.
        warn(ui, &i18n.tr("orders-no-maker"));
        return;
    }
    let count = st.count.max(1);
    bf_ui_kit::gap(ui, space::SM);
    ui.horizontal(|ui| {
        ui.label(i18n.tr("orders-count"));
        let d = super::gov_ui::stepper_typed(
            ui,
            &count.to_string(),
            super::gov_ui::STEP_VALUE_W,
            &i18n.tr("orders-count-tip"),
            count > 1,
            count < MAX_COUNT,
            super::gov_ui::StepTips {
                family: 'Q',
                id: "orders.count",
                row: 0,
            },
            super::gov_ui::typed_int(i18n, count.into(), 1, MAX_COUNT.into()),
        );
        if let Some(to) = super::gov_ui::step_to(d, count as i32, 1, 1.0, 1, MAX_COUNT as i32) {
            st.count = to as u32;
            st.confirming = false;
        }
        ui.label(amount(i18n, o.domain, f64::from(count), o.men));
    });
    if view.colonies {
        ui.horizontal(|ui| {
            if bf_ui_kit::toggle(ui, &mut st.colonial).changed() {
                st.confirming = false;
            }
            ui.label(i18n.tr("orders-colonial"));
        });
    }
    // What it costs: to build, and every year after.
    let build = o.build_cost * f64::from(count);
    let yearly = o.yearly_cost() * f64::from(count);
    bf_ui_kit::stat_row(ui, &i18n.tr("orders-cost-build"), &money(i18n, build));
    let share = if view.military_year > 0.0 {
        i18n.tr_args(
            "orders-cost-yearly-share",
            &[
                ("money", arg(money(i18n, yearly))),
                (
                    "share",
                    arg(crate::text::pct_read(
                        i18n,
                        yearly / view.military_year * 100.0,
                    )),
                ),
            ],
        )
    } else {
        money(i18n, yearly)
    };
    bf_ui_kit::stat_row(ui, &i18n.tr("orders-cost-yearly"), &share);
    let lead = match o.training_weeks {
        Some(t) => i18n.tr_args(
            "orders-lead-land",
            &[
                ("weeks", arg(o.weeks.to_string())),
                ("training", arg(t.to_string())),
            ],
        ),
        None => i18n.tr_args("orders-lead-build", &[("weeks", arg(o.weeks.to_string()))]),
    };
    bf_ui_kit::stat_row(ui, &i18n.tr("orders-lead"), &lead);
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "orders-yearly-parts",
            &[
                ("pay", arg(money(i18n, o.pay_year * f64::from(count)))),
                ("upkeep", arg(money(i18n, o.upkeep_year * f64::from(count)))),
            ],
        ),
    );
    // AL1–AL3: a treaty cap by type on it.
    if let Some(cap) = o.cap {
        arms_cap(ui, i18n, &cap, count, st, tag, commands);
        // AL10: where the secret breach is made.
        if let (true, Some(s), Some(a)) = (cap.allowed, cap.secret, view.abroad.as_ref()) {
            where_lines(ui, i18n, &s, a, st, tag, commands);
        }
    }
    let large = crate::orders_view::is_large(o, count, view.military_year);
    let order = GameCommand::OrderForces {
        tag: tag.to_owned(),
        unit: o.unit.clone(),
        elements: count,
        colonial: view.colonies && st.colonial,
    };
    if st.confirming && large {
        warn(
            ui,
            &i18n.tr_args(
                "orders-confirm",
                &[
                    (
                        "amount",
                        arg(amount(i18n, o.domain, f64::from(count), o.men)),
                    ),
                    ("unit", arg(unit_name(i18n, &o.unit))),
                    ("build", arg(money(i18n, build))),
                    ("yearly", arg(share.clone())),
                ],
            ),
        );
        ui.horizontal(|ui| {
            let yes = Button::primary(&i18n.tr("orders-confirm-yes"))
                .size(ButtonSize::Medium)
                .show(ui);
            if yes.clicked() || keys::single(ui, "orders.yes", 'Y', yes.rect) {
                commands.push(order.clone());
                st.confirming = false;
            }
            let no = Button::ghost(&i18n.tr("orders-confirm-no"))
                .size(ButtonSize::Medium)
                .show(ui);
            if no.clicked() || keys::single(ui, "orders.no", 'N', no.rect) {
                st.confirming = false;
            }
        });
        return;
    }
    let b = Button::primary(&i18n.tr("orders-place"))
        .size(ButtonSize::Medium)
        .show(ui);
    if b.clicked() || keys::single(ui, "orders.place", 'O', b.rect) {
        if large {
            st.confirming = true;
        } else {
            commands.push(order);
        }
    }
}

/// The generation and how far the readiness is from the next step, in one line.
pub fn generation_line(i18n: &I18n, a: &crate::army_view::ArmyView) -> String {
    let n = |x: u32| i18n.int(i64::from(x));
    if a.generation >= 3 {
        i18n.tr_args(
            "army-third",
            &[("total", arg(n(a.total))), ("down", arg(n(a.down)))],
        )
    } else {
        i18n.tr_args(
            "army-second",
            &[
                ("total", arg(n(a.total))),
                ("up", arg(n(a.up))),
                ("short", arg(n(a.short_of_up()))),
            ],
        )
    }
}

/// The army's generation (`docs/war.pt-BR.md`, "Geração do exército"): the readiness on a bar
/// with the two thresholds, then each term with its points, what holds it back, and what the
/// country does in peace to move it.
fn army(ui: &mut Ui, i18n: &I18n, a: &crate::army_view::ArmyView) {
    use crate::army_view::HoldView;
    bf_ui_kit::heading(ui, &i18n.tr("army-heading"));
    bf_ui_kit::small(ui, &i18n.tr("army-basis"));
    ui.add(
        egui::Label::new(
            egui::RichText::new(generation_line(i18n, a))
                .font(bf_ui_kit::theme::sans_medium(bf_ui_kit::tokens::size::BODY)),
        )
        .wrap(),
    );
    // The readiness out of 1,000, a light tick where it falls back, a gold one where it moves up.
    let width = ui.available_width().min(420.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 8.0), egui::Sense::hover());
    let share = a.total.min(1000) as f32 / 1000.0;
    super::gov_ui::share_bar(ui, rect, share, ink(ui).accent, true);
    let p = ui.painter();
    for (t, c) in [(a.down, ink(ui).text_muted), (a.up, ink(ui).accent_hover)] {
        let x = rect.left() + rect.width() * (t.min(1000) as f32 / 1000.0);
        p.vline(x, rect.expand(3.0).y_range(), egui::Stroke::new(1.5, c));
    }
    bf_ui_kit::gap(ui, space::XS);
    for t in &a.terms {
        let taken = t.key == "central_control";
        if taken && t.points == 0 && t.hold.is_none() {
            continue;
        }
        let value = i18n.tr_args(
            if taken {
                "army-points-taken"
            } else {
                "army-points"
            },
            &[
                ("points", arg(i18n.int(i64::from(t.points)))),
                ("most", arg(i18n.int(i64::from(t.most)))),
            ],
        );
        bf_ui_kit::stat_row(ui, &i18n.tr(&format!("army-term-{}", t.key)), &value);
        let (text, tint) = match &t.hold {
            Some(h) => {
                let args: Vec<(&str, Arg<'_>)> = match h {
                    HoldView::SchoolWithoutDoctrine(stage) => {
                        vec![("stage", arg(i18n.tr(&format!("tech-stage-{stage}"))))]
                    }
                    HoldView::RegimeChange { years_left } => vec![
                        ("years", arg(years_left.to_string())),
                        ("count", Arg::Num(f64::from(*years_left))),
                    ],
                    _ => Vec::new(),
                };
                (i18n.tr_args(h.key(), &args), ink(ui).accent)
            }
            None => (i18n.tr(&format!("army-do-{}", t.key)), ink(ui).text_muted),
        };
        ui.add(
            egui::Label::new(
                egui::RichText::new(text)
                    .font(bf_ui_kit::theme::sans(bf_ui_kit::tokens::size::SMALL))
                    .color(tint),
            )
            .wrap(),
        );
    }
}

/// FN6: a step of the school's share, per mille.
const SCHOOL_STEP: u16 = 10;

/// FN6: the staff school as a line of the military budget: the rule (a class of a career's
/// share of the corps a year, at no cost) or the government's share, in steps of 1 %, with
/// what it costs a week and how fast the class comes out.
fn school(
    ui: &mut Ui,
    i18n: &I18n,
    s: &crate::army_view::SchoolView,
    tag: &str,
    st: &mut OrdersUi,
    commands: &mut Vec<GameCommand>,
) {
    // What the player set wins over the view until the tick applies it.
    if st.school == Some(s.fixed) {
        st.school = None;
    }
    let wanted = st.school.unwrap_or(s.fixed);
    let pc = |x: u16| pct(i18n, f64::from(x) / 10.0, 0);
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::heading(ui, &i18n.tr("school-title"));
    let mut fixed = wanted.is_some();
    let (changed, rects) = bf_ui_kit::lever_header(
        ui,
        &i18n.tr("school-lever"),
        &mut fixed,
        &i18n.tr("lever-rule"),
        &i18n.tr("lever-fixed"),
    );
    let mut typed = false;
    for (rect, (key, on)) in rects.into_iter().zip([("rule", false), ("fixed", true)]) {
        if keys::item(ui, 'O', format!("forces.school.{key}"), key, rect) && fixed != on {
            fixed = on;
            typed = true;
        }
    }
    if changed || typed {
        let share = fixed.then_some(wanted.unwrap_or(s.reference));
        st.school = Some(share);
        commands.push(GameCommand::SetOfficerSchool {
            tag: tag.to_owned(),
            share,
        });
    }
    bf_ui_kit::lever_rule_line(
        ui,
        &i18n.tr_args(
            "school-rule-line",
            &[("years", arg(s.career_years.to_string()))],
        ),
        fixed.then(|| i18n.tr("school-fixed-note")).as_deref(),
    );
    if fixed {
        let now = wanted.unwrap_or(s.reference);
        let d = super::gov_ui::control_row(ui, &i18n.tr("school-share"), |ui| {
            super::gov_ui::stepper_typed(
                ui,
                &pc(now),
                super::gov_ui::step_width(ui, &[pc(1000)]),
                &i18n.tr("school-step-tip"),
                now > 0,
                now < 1000,
                super::gov_ui::StepTips {
                    family: 'O',
                    id: "forces.school.share",
                    row: 0,
                },
                super::gov_ui::typed_int(i18n, i64::from(now / 10), 0, 100),
            )
        });
        let share = match d {
            super::gov_ui::StepOut::Step(d) if d < 0 => Some(now.saturating_sub(SCHOOL_STEP)),
            super::gov_ui::StepOut::Step(_) => Some((now + SCHOOL_STEP).min(1000)),
            super::gov_ui::StepOut::Set(x) => Some(((x.max(0.0) * 10.0) as u16).min(1000)),
            super::gov_ui::StepOut::None => None,
        };
        if let Some(share) = share {
            st.school = Some(Some(share));
            commands.push(GameCommand::SetOfficerSchool {
                tag: tag.to_owned(),
                share: Some(share),
            });
        }
        let speed = s.speed(now);
        let cost = s.room_week * f64::from(now) / 1000.0;
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                if now == 0 {
                    "school-none"
                } else {
                    "school-pace"
                },
                &[
                    ("cost", arg(crate::text::money(i18n, cost))),
                    ("speed", arg(i18n.decimal(speed, 1))),
                    ("max", arg(i18n.int(i64::from(s.max_speed)))),
                    (
                        "at",
                        arg(pc((u32::from(s.reference) * s.max_speed).min(1000) as u16)),
                    ),
                ],
            ),
        );
    }
    bf_ui_kit::small(ui, &i18n.tr("school-note"));
}

/// The treaty's unit of a category by type, as a count ("50 tanks").
pub fn arms_units(i18n: &I18n, cat: bf_sim::treaty::ArmsCategory, n: i64) -> String {
    i18n.tr_args(
        &format!("arms-units-{}", arms_key(cat)),
        &[("n", arg(i18n.int(n))), ("count", Arg::Num(n as f64))],
    )
}

fn arms_key(cat: bf_sim::treaty::ArmsCategory) -> &'static str {
    use bf_sim::treaty::ArmsCategory as A;
    match cat {
        A::Armor => "armor",
        A::Aircraft => "aircraft",
        A::Submarines => "submarines",
        A::Artillery => "artillery",
        A::Army => "army",
        A::CapitalShips => "capital_ships",
        A::Carriers => "carriers",
    }
}

/// A treaty cap by type on the type being ordered (AL1–AL3): the cap and what the country has,
/// in the treaty's unit; an order past it is cut to it, unless the player confirms, in two
/// steps, that the country goes past it (`AllowArmsBreach`, a restore point first).
fn arms_cap(
    ui: &mut Ui,
    i18n: &I18n,
    cap: &crate::orders_view::ArmsCap,
    count: u32,
    st: &mut OrdersUi,
    tag: &str,
    commands: &mut Vec<GameCommand>,
) {
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "orders-arms-cap",
            &[
                ("cap", arg(arms_units(i18n, cap.category, cap.cap))),
                (
                    "held",
                    arg(arms_units(i18n, cap.category, cap.held + cap.ordered)),
                ),
            ],
        ),
    );
    if cap.allowed {
        match &cap.secret {
            Some(s) => secret_lines(ui, i18n, s),
            None => {
                bf_ui_kit::small(ui, &i18n.tr("orders-arms-allowed"));
            }
        }
        return;
    }
    let kept = cap.kept(count);
    if kept >= count {
        return;
    }
    warn(
        ui,
        &i18n.tr_args(
            "orders-arms-cut",
            &[
                ("kept", arg(kept.to_string())),
                ("count", Arg::Num(f64::from(kept))),
            ],
        ),
    );
    if st.breach_confirm {
        match confirm_step(
            ui,
            i18n,
            "orders-arms-breach-explain",
            "orders-arms-breach-yes",
            "orders.arms.breach",
        ) {
            Some(true) => {
                commands.push(GameCommand::AllowArmsBreach {
                    tag: tag.to_owned(),
                    category: cap.category,
                });
                st.breach_confirm = false;
            }
            Some(false) => st.breach_confirm = false,
            None => {}
        }
    } else if st.secret_confirm {
        // AL5: in secret, no public breach until the evidence is found.
        match confirm_step(
            ui,
            i18n,
            "orders-arms-secret-explain",
            "orders-arms-secret-yes",
            "orders.arms.secret",
        ) {
            Some(true) => {
                commands.push(GameCommand::ConcealArmsBreach {
                    tag: tag.to_owned(),
                    category: cap.category,
                });
                st.secret_confirm = false;
            }
            Some(false) => st.secret_confirm = false,
            None => {}
        }
    } else {
        ui.horizontal_wrapped(|ui| {
            let b = Button::ghost(&i18n.tr("orders-arms-breach"))
                .size(ButtonSize::Small)
                .show(ui);
            if b.clicked() || keys::single(ui, "orders.arms.breach", 'P', b.rect) {
                st.breach_confirm = true;
            }
            if cap.secret_offered {
                let s = Button::ghost(&i18n.tr("orders-arms-secret"))
                    .size(ButtonSize::Small)
                    .show(ui);
                if s.clicked() || keys::single(ui, "orders.arms.secret", 'S', s.rect) {
                    st.secret_confirm = true;
                }
            }
        });
    }
}

/// A cap passed in secret (AL5, AL8, AL9): the evidence, the months hidden, the chance of being
/// found this month (higher while a control commission works), and whether the others suspect.
fn secret_lines(ui: &mut Ui, i18n: &I18n, s: &crate::orders_view::Secret) {
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "orders-arms-secret-state",
            &[
                ("evidence", arg(pct(i18n, s.evidence * 100.0, 0))),
                ("months", arg(s.months.to_string())),
                ("count", Arg::Num(f64::from(s.months))),
            ],
        ),
    );
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            if s.inspected {
                "orders-arms-secret-chance-inspected"
            } else if s.blind {
                "orders-arms-secret-chance-blind"
            } else {
                "orders-arms-secret-chance"
            },
            &[("chance", arg(crate::text::pct_read(i18n, s.chance * 100.0)))],
        ),
    );
    if s.suspected_by > 0 {
        warn(
            ui,
            &i18n.tr_args(
                "orders-arms-secret-suspected",
                &[("count", Arg::Num(s.suspected_by as f64))],
            ),
        );
    }
}

/// AL10: where the secret breaches are made, at home or on the territory of a partner that gives
/// the country a military cooperation clause in force, with the evidence a month in each place;
/// `GameCommand::ArmsAbroad`. The choice is the country's, for all its secret breaches.
fn where_lines(
    ui: &mut Ui,
    i18n: &I18n,
    s: &crate::orders_view::Secret,
    a: &crate::orders_view::Abroad,
    st: &mut OrdersUi,
    tag: &str,
    commands: &mut Vec<GameCommand>,
) {
    // What the player chose wins over the view until the simulation carries it out.
    if st.abroad_sent.as_ref() == Some(&a.host) {
        st.abroad_sent = None;
    }
    let now = st.abroad_sent.clone().unwrap_or_else(|| a.host.clone());
    bf_ui_kit::caption(ui, &i18n.tr("orders-arms-where"));
    let month = |x: f64| crate::text::pct_read(i18n, x * 100.0);
    let mut choice: Option<Option<String>> = None;
    let home = ui.radio(
        now.is_none(),
        i18n.tr_args(
            "orders-arms-where-home",
            &[("evidence", arg(month(s.home_month)))],
        ),
    );
    if home.clicked() || keys::item(ui, 'W', "orders.arms.where.home".into(), "0", home.rect) {
        choice = Some(None);
    }
    for (i, (h, party)) in a.hosts.iter().enumerate() {
        let e = if *party { s.home_month } else { s.abroad_month };
        let r = ui.radio(
            now.as_deref() == Some(h.as_str()),
            i18n.tr_args(
                if *party {
                    "orders-arms-where-host-party"
                } else {
                    "orders-arms-where-host"
                },
                &[
                    ("country", arg(country_name(i18n, h))),
                    ("article", arg(crate::text::country_article(i18n, h))),
                    ("named", arg(crate::text::with_article(i18n, h))),
                    ("evidence", arg(month(e))),
                ],
            ),
        );
        if r.clicked()
            || keys::item(
                ui,
                'W',
                format!("orders.arms.where.{h}"),
                &(i + 1).to_string(),
                r.rect,
            )
        {
            choice = Some(Some(h.clone()));
        }
    }
    // A host whose clause lapsed: the breach still sits there, growing as at home.
    if let Some(h) = &a.host
        && !a.host_cooperates
    {
        warn(
            ui,
            &i18n.tr_args(
                "orders-arms-where-lapsed",
                &[
                    ("country", arg(country_name(i18n, h))),
                    ("article", arg(crate::text::country_article(i18n, h))),
                    ("named", arg(crate::text::with_article(i18n, h))),
                ],
            ),
        );
    }
    if a.hosts.is_empty() {
        bf_ui_kit::small(ui, &i18n.tr("orders-arms-where-none"));
    } else {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                if a.commission_blind {
                    "orders-arms-where-note-blind"
                } else {
                    "orders-arms-where-note"
                },
                &[("share", arg(pct(i18n, f64::from(a.per_mille) / 10.0, 0)))],
            ),
        );
    }
    if let Some(c) = choice
        && c != now
    {
        commands.push(GameCommand::ArmsAbroad {
            tag: tag.to_owned(),
            host: c.clone(),
        });
        st.abroad_sent = Some(c);
    }
}

/// IA10, the standard of 1925: the army makes good only the share of land equipment it had in
/// 1925 until it modernizes, by a newer generation of a type or the doctrine at the industrial
/// stage; what the budget buys beyond it goes to the depot.
pub fn standard(ui: &mut Ui, i18n: &I18n, s: &crate::forces_view::StandardLine) {
    let doctrine = s.doctrine_key.as_ref().map_or_else(
        || i18n.tr("forces-standard-doctrine"),
        |k| i18n.tr(&format!("tech-{k}")),
    );
    if s.modern {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args("forces-standard-over", &[("doctrine", arg(doctrine))]),
        );
        return;
    }
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "forces-standard",
            &[
                ("share", arg(pct(i18n, s.share * 100.0, 0))),
                ("doctrine", arg(doctrine)),
            ],
        ),
    );
}
