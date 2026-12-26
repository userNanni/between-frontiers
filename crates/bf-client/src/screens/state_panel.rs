//! The state panel: a state clicked on the map, with its country above it (a click on the
//! country, or Esc, goes up to the country panel). Its people, jobs, income and GDP share,
//! schooling and towns; the buildings it has with their levels and workers; the works under way
//! there; and the deposits known. Read only, from the monthly figures of every state.

use bf_i18n::{Arg, I18n};
use bf_ui_kit::tokens::{color, size, space};
use bf_ui_kit::{Button, ButtonSize};
use egui::{RichText, Ui};

use crate::flags::Flags;
use crate::keys;
use crate::state_view::StateFigures;
use crate::text::{country_name, money};
use crate::world::World;

/// How many building kinds the panel lists before "and n more".
const PLANTS_SHOWN: usize = 8;

#[derive(Default)]
pub struct Response {
    /// The player closes the state's levels of a plant here (region, kind, levels), the
    /// second step confirmed (`CloseStateLevels`, owner's decision E2).
    pub close_state: Option<(u32, u16, u16)>,
}

fn pct(i18n: &I18n, x: f64) -> String {
    crate::text::share_text(i18n, x, 0)
}

/// Whose state this is and its name. It stays above what scrolls, so the figures below always say
/// where they are from. True when the player goes up to the country.
pub fn head(ui: &mut Ui, i18n: &I18n, world: &World, flags: &Flags, state: usize) -> bool {
    let mut up = false;
    let Some(st) = world.states.get(state) else {
        return up;
    };
    ui.spacing_mut().item_spacing.y = space::SM;
    // The country above: a click goes up.
    if let Some(c) = st.owner.and_then(|o| world.countries.get(o)) {
        ui.horizontal(|ui| {
            crate::flags::flag(ui, flags, c, 18.0);
            let label = i18n.tr_args(
                "state-panel-country",
                &[("country", Arg::String(country_name(i18n, c.tag())))],
            );
            let b = bf_ui_kit::link(ui, &label);
            let tip = keys::tip(ui.ctx(), &i18n.tr("state-panel-up"), keys::id::BACK);
            let b = b.on_hover_text(tip);
            up = b.clicked() || keys::single(ui, "state.country", 'P', b.rect);
        });
    }
    bf_ui_kit::title(ui, &crate::text::state_name(i18n, &st.def));
    up
}

/// The state's figures and buildings, under its [`head`].
pub fn show(
    ui: &mut Ui,
    i18n: &I18n,
    world: &World,
    state: usize,
    figures: Option<&StateFigures>,
    year: i32,
    mine: bool,
) -> Response {
    let mut out = Response::default();
    ui.spacing_mut().item_spacing.y = space::MD;
    let Some(f) = figures.filter(|f| f.known) else {
        bf_ui_kit::muted(ui, &i18n.tr("state-panel-none"));
        return out;
    };
    if f.colony {
        bf_ui_kit::badge(ui, &i18n.tr("state-panel-colony"), bf_ui_kit::Tone::Neutral);
    }
    bf_ui_kit::divider(ui);

    let half = (ui.available_width() - space::LG) / 2.0;
    egui::Grid::new("state-stats")
        .num_columns(2)
        .min_col_width(half)
        .max_col_width(half)
        .spacing([space::LG, space::LG])
        .show(ui, |ui| {
            bf_ui_kit::stat_block(
                ui,
                &i18n.tr("stat-population"),
                &i18n.compact(f.population as f64),
                None,
            );
            let gdp = f.gdp.map_or_else(|| "—".into(), |g| money(i18n, g));
            bf_ui_kit::stat_block(
                ui,
                &i18n.tr("state-panel-gdp"),
                &gdp,
                Some(&i18n.tr("state-panel-gdp-note")),
            );
            ui.end_row();
            let income = f
                .income_per_head()
                .map_or_else(|| "—".into(), |x| crate::text::money_exact(i18n, x));
            let own_food = f.own_food_per_head().map(|x| {
                i18n.tr_args(
                    "state-panel-income-own-food",
                    &[("food", Arg::String(crate::text::money_exact(i18n, x)))],
                )
            });
            bf_ui_kit::stat_block(
                ui,
                &i18n.tr("state-panel-income"),
                &income,
                own_food.as_deref(),
            );
            let employed = i18n.tr_args(
                "state-panel-employed-share",
                &[(
                    "share",
                    Arg::String(
                        f.employed_share()
                            .map_or_else(|| "—".into(), |x| pct(i18n, x)),
                    ),
                )],
            );
            bf_ui_kit::stat_block(
                ui,
                &i18n.tr("state-panel-employed"),
                &i18n.compact(f.employed as f64),
                Some(&employed),
            );
            ui.end_row();
            bf_ui_kit::stat_block(
                ui,
                &i18n.tr("state-panel-subsistence"),
                &i18n.compact(f.subsistence as f64),
                Some(&i18n.tr("state-panel-subsistence-note")),
            );
            let jobless = f
                .unemployment()
                .map_or_else(|| "—".into(), |x| pct(i18n, x));
            bf_ui_kit::stat_block(
                ui,
                &i18n.tr("state-panel-unemployment"),
                &jobless,
                Some(&i18n.tr_args(
                    "state-panel-unemployment-note",
                    &[("n", Arg::String(i18n.compact(f.jobless as f64)))],
                )),
            );
            ui.end_row();
            bf_ui_kit::stat_block(ui, &i18n.tr("bar-literacy"), &pct(i18n, f.literacy), None);
            bf_ui_kit::stat_block(ui, &i18n.tr("state-panel-urban"), &pct(i18n, f.urban), None);
            ui.end_row();
        });
    bf_ui_kit::divider(ui);

    // GT1: what a hand earns on the land, which picks the farms' methods, and in the towns.
    if let Some(pay) = f.hand_pay {
        let [land, town] =
            pay.map(|x| x.map_or_else(|| "—".into(), |x| crate::text::money_exact(i18n, x)));
        bf_ui_kit::caption(
            ui,
            &i18n.tr_args(
                "state-panel-hand-pay",
                &[("land", Arg::String(land)), ("town", Arg::String(town))],
            ),
        );
        bf_ui_kit::divider(ui);
    }

    // EW1: the hands the plants here lack.
    if let Some(s) = &f.scarcity {
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = space::XS;
            scarcity(ui, i18n, s);
        });
        bf_ui_kit::divider(ui);
    }

    // The hands the army took from here.
    if let Some(c) = &f.uniform {
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = space::XS;
            uniform(ui, i18n, c);
        });
        bf_ui_kit::divider(ui);
    }

    // Buildings.
    bf_ui_kit::caption(
        ui,
        &i18n.tr_args(
            "state-panel-buildings",
            &[
                ("levels", Arg::String(i18n.int(f.levels()))),
                ("output", Arg::String(money(i18n, f.output))),
                ("state", Arg::String(i18n.int(f.state_levels()))),
            ],
        ),
    );
    if let Some(m) = f.switch_month {
        let month = i18n.tr(&format!("month-{m}"));
        bf_ui_kit::small(
            ui,
            &i18n.tr_args("state-panel-switch-month", &[("month", Arg::String(month))]),
        );
    }
    if f.plants.is_empty() {
        bf_ui_kit::muted(ui, &i18n.tr("state-panel-no-buildings"));
    }
    // Search the state's buildings by name: with a text, every match shows.
    let id = ui.make_persistent_id(("state-panel-search", state));
    let mut search: String = ui.data_mut(|d| d.get_temp::<String>(id).unwrap_or_default());
    if f.plants.len() > PLANTS_SHOWN {
        let field = ui.add(
            egui::TextEdit::singleline(&mut search)
                .hint_text(i18n.tr("state-panel-search"))
                .desired_width(ui.available_width()),
        );
        if keys::single(ui, "state.search", 'F', field.rect) {
            field.request_focus();
        }
        ui.data_mut(|d| d.insert_temp(id, search.clone()));
    }
    let needle = crate::text::folded(search.trim());
    let name_of = |p: &crate::state_view::StatePlant| i18n.tr(&format!("building-{}", p.key));
    let matches: Vec<&crate::state_view::StatePlant> = f
        .plants
        .iter()
        .filter(|p| needle.is_empty() || crate::text::folded(&name_of(p)).contains(&needle))
        .collect();
    let limit = if needle.is_empty() {
        PLANTS_SHOWN
    } else {
        usize::MAX
    };
    if !needle.is_empty() && matches.is_empty() {
        bf_ui_kit::muted(ui, &i18n.tr("state-panel-search-none"));
    }
    ui.spacing_mut().item_spacing.y = space::XS;
    // A kind per two lines: the panel is narrow and names run long.
    for p in matches.iter().take(limit) {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label(
                RichText::new({
                    let name = i18n.tr(&format!("building-{}", p.key));
                    if p.state_firm {
                        i18n.tr_args(
                            "economy-state-firm-name",
                            &[("building", Arg::String(name))],
                        )
                    } else {
                        name
                    }
                })
                .font(bf_ui_kit::theme::sans(size::SMALL))
                .color(color::TEXT),
            );
            ui.label(
                RichText::new(i18n.tr_args(
                    "state-panel-plant",
                    &[
                        ("levels", Arg::String(i18n.int(p.levels))),
                        ("workers", Arg::String(i18n.compact_short(p.workers))),
                    ],
                ))
                .font(bf_ui_kit::theme::sans(size::SMALL))
                .color(color::TEXT_MUTED),
            );
            // The state's levels of a common plant (E0): how many, and closing them (E2), in
            // two steps.
            if p.owned > 0 {
                ui.label(
                    RichText::new(
                        i18n.tr_args("state-panel-owned", &[("levels", Arg::Num(p.owned as f64))]),
                    )
                    .font(bf_ui_kit::theme::sans(size::SMALL))
                    .color(color::ACCENT),
                );
                if mine {
                    close_state(ui, i18n, p, &mut out);
                }
            }
        });
    }
    if needle.is_empty() && f.plants.len() > PLANTS_SHOWN {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "state-panel-more",
                &[(
                    "n",
                    Arg::String((f.plants.len() - PLANTS_SHOWN).to_string()),
                )],
            ),
        );
    }
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "state-panel-works",
            &[
                ("public", Arg::String(f.works[0].to_string())),
                ("private", Arg::String(f.works[1].to_string())),
            ],
        ),
    );
    ui.spacing_mut().item_spacing.y = space::MD;
    bf_ui_kit::divider(ui);

    // N8 and N11: the fallout of a nuclear strike here, and the deaths it committed.
    if f.fallout > 0 || f.committed > 0 {
        fallout(ui, i18n, f);
        bf_ui_kit::divider(ui);
    }

    // FN7: the resistance against the occupier here.
    if let Some(r) = &f.resistance {
        resistance(ui, i18n, r);
        bf_ui_kit::divider(ui);
    }

    // Deposits known by now.
    bf_ui_kit::caption(ui, &i18n.tr("state-panel-deposits"));
    let mut known: Vec<&bf_sim::resources::Deposit> = world
        .deposits
        .get(state)
        .map(|d| d.iter().filter(|d| d.discovered <= year).collect())
        .unwrap_or_default();
    known.sort_by(|a, b| b.size.cmp(&a.size).then(a.resource.cmp(&b.resource)));
    if known.is_empty() {
        bf_ui_kit::muted(ui, &i18n.tr("state-panel-no-deposits"));
    } else {
        let line: Vec<String> = known
            .iter()
            .map(|d| {
                i18n.tr_args(
                    "state-panel-deposit",
                    &[
                        (
                            "resource",
                            Arg::String(i18n.tr(&format!("resource-{}", d.resource))),
                        ),
                        ("size", Arg::String(d.size.to_string())),
                    ],
                )
            })
            .collect();
        bf_ui_kit::small(ui, &line.join(" · "));
    }
    out
}

/// The fallout here: the productivity lost (N8) and the deaths by cancer it committed, that come
/// over the years (N11), with the country's late dead so far.
fn fallout(ui: &mut Ui, i18n: &I18n, f: &StateFigures) {
    bf_ui_kit::caption(ui, &i18n.tr("state-panel-fallout"));
    if f.fallout > 0 {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "state-panel-fallout-loss",
                &[(
                    "share",
                    Arg::String(crate::text::pct_text(
                        i18n,
                        i18n.decimal(f64::from(f.fallout) / 10.0, 1),
                    )),
                )],
            ),
        );
    }
    if f.committed > 0 || f.late_dead > 0 {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "state-panel-fallout-late",
                &[
                    ("committed", Arg::String(i18n.int(f.committed as i64))),
                    ("dead", Arg::String(i18n.int(f.late_dead as i64))),
                ],
            ),
        );
        bf_ui_kit::small(ui, &i18n.tr("war-late-basis"));
    }
}

/// FN7: the resistance here: its occupier, the people who back it, its armed fighters and the
/// last week's ambush.
fn resistance(ui: &mut Ui, i18n: &I18n, r: &crate::state_view::StateResistance) {
    bf_ui_kit::caption(
        ui,
        &i18n.tr_args(
            "state-panel-resistance",
            &[("by", Arg::String(country_name(i18n, &r.by)))],
        ),
    );
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("state-panel-resistance-support"),
        &crate::text::pct_text(i18n, i18n.decimal(f64::from(r.support) / 10.0, 1)),
    );
    bf_ui_kit::stat_row(
        ui,
        &i18n.tr("state-panel-resistance-armed"),
        &i18n.int(r.armed as i64),
    );
    if r.ambushed > 0 || r.lost > 0 {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "state-panel-resistance-week",
                &[
                    ("occupier", Arg::String(i18n.int(r.ambushed as i64))),
                    ("fighters", Arg::String(i18n.int(r.lost as i64))),
                ],
            ),
        );
    }
    bf_ui_kit::small(ui, &i18n.tr("state-panel-resistance-note"));
}

/// Trades the panel lists by name; the rest go in one row.
const UNIFORM_SHOWN: usize = 4;

/// The men of the state in uniform by the trade they left (`call_up_from_all`), and the share of
/// each trade they are.
fn uniform(ui: &mut Ui, i18n: &I18n, c: &crate::forces_view::CameFrom) {
    bf_ui_kit::caption(ui, &i18n.tr("state-panel-uniform"));
    trades_in_uniform(ui, i18n, &c.trades, c.unrecorded);
    if !c.trades.is_empty() {
        bf_ui_kit::small(ui, &i18n.tr("state-panel-uniform-note"));
    }
}

/// The rows of men in uniform by trade: the largest by name with their share, the rest in one,
/// and those with no recorded trade.
pub(super) fn trades_in_uniform(
    ui: &mut Ui,
    i18n: &I18n,
    trades: &[(usize, i64, f64)],
    unrecorded: i64,
) {
    let (named, rest) = trades.split_at(trades.len().min(UNIFORM_SHOWN));
    for &(i, men, share) in named {
        let key = bf_sim::economy::PROFESSIONS.get(i).copied().unwrap_or("?");
        let share = crate::text::share_text(i18n, share, 1);
        bf_ui_kit::stat_row(
            ui,
            &i18n.tr(&format!("profession-{key}")),
            &format!("{} ({share})", i18n.int(men)),
        );
    }
    let others: i64 = rest.iter().map(|t| t.1).sum();
    for (key, men) in [
        ("state-panel-uniform-others", others),
        ("forces-came-from-unrecorded", unrecorded),
    ] {
        if men > 0 {
            bf_ui_kit::stat_row(ui, &i18n.tr(key), &i18n.int(men));
        }
    }
}

/// EW1: the empty places here, by profession, with the wage they raise (`wage_by_scarcity`) and
/// the migrants they pull (`migration_to_vacancy`).
fn scarcity(ui: &mut Ui, i18n: &I18n, s: &crate::state_view::StateScarcity) {
    let tenth = |x: f64| crate::text::pct_text(i18n, i18n.decimal(x * 100.0, 1));
    let times = |x: f64| format!("× {}", i18n.decimal(x, 2));
    let range = |(low, high): (f64, f64)| {
        if high - low < 0.005 {
            pct(i18n, high)
        } else {
            format!("{}–{}", i18n.decimal(low * 100.0, 0), pct(i18n, high))
        }
    };
    bf_ui_kit::caption(ui, &i18n.tr("state-panel-scarcity"));
    let short = (s.places - s.filled).max(0);
    let share = if s.places > 0 {
        short as f64 / s.places as f64
    } else {
        0.0
    };
    bf_ui_kit::stat_row(ui, &i18n.tr("state-panel-scarcity-manual"), &tenth(share));
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "state-panel-scarcity-manual-note",
            &[
                ("empty", Arg::String(i18n.compact(short as f64))),
                ("places", Arg::String(i18n.compact(s.places as f64))),
            ],
        ),
    );
    if let Some(w) = &s.wage {
        bf_ui_kit::stat_row(
            ui,
            &i18n.tr("state-panel-scarcity-factor"),
            &times(w.factor),
        );
        let (plain, paid) = (range(w.plain), range(w.paid));
        let line = if plain == paid {
            paid
        } else {
            format!("{plain} → {paid}")
        };
        bf_ui_kit::stat_row(ui, &i18n.tr("state-panel-scarcity-wage"), &line);
        bf_ui_kit::small(ui, &i18n.tr("state-panel-scarcity-wage-note"));
        bf_ui_kit::stat_row(
            ui,
            &i18n.tr("state-panel-scarcity-relative"),
            &times(w.relative),
        );
        bf_ui_kit::small(ui, &i18n.tr("state-panel-scarcity-relative-note"));
    }
    if let Some(x) = s.pull {
        bf_ui_kit::stat_row(ui, &i18n.tr("state-panel-scarcity-pull"), &times(x));
        bf_ui_kit::small(ui, &i18n.tr("state-panel-scarcity-pull-note"));
    }
    let name = |prof: usize| {
        let key = bf_sim::economy::PROFESSIONS
            .get(prof)
            .copied()
            .unwrap_or("?");
        i18n.tr(&format!("profession-{key}"))
    };
    if s.empty.is_empty() {
        bf_ui_kit::muted(ui, &i18n.tr("state-panel-scarcity-none"));
        return;
    }
    bf_ui_kit::caption(ui, &i18n.tr("state-panel-scarcity-by-prof"));
    for e in &s.empty {
        bf_ui_kit::stat_row(ui, &name(e.prof), &tenth(e.share));
    }
    if s.wage.is_some() && s.empty.iter().any(|e| e.closed) {
        let limit = bf_sim::econ::scarcity::POACH_MAX_VACANCY.to_f64_lossy();
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "state-panel-scarcity-closed",
                &[("limit", Arg::String(pct(i18n, limit)))],
            ),
        );
    }
}

/// "Close the state's levels…", then the sentence of what changes and the confirmation.
fn close_state(ui: &mut Ui, i18n: &I18n, p: &crate::state_view::StatePlant, out: &mut Response) {
    let id = ui.make_persistent_id(("state-close", p.region, p.kind));
    let mut asking: bool = ui.data_mut(|d| d.get_temp(id).unwrap_or(false));
    let name = i18n.tr(&format!("building-{}", p.key));
    if !asking {
        let b = Button::ghost(&i18n.tr("state-panel-close"))
            .size(ButtonSize::Small)
            .show(ui);
        if b.clicked() || keys::single(ui, &format!("state.close.{}", p.key), 'K', b.rect) {
            asking = true;
        }
    } else {
        bf_ui_kit::small(
            ui,
            &i18n.tr_args(
                "state-panel-close-what",
                &[
                    ("levels", Arg::Num(p.owned as f64)),
                    ("building", Arg::String(name)),
                ],
            ),
        );
        ui.horizontal(|ui| {
            let yes = Button::primary(&i18n.tr("state-panel-close-yes"))
                .size(ButtonSize::Small)
                .show(ui);
            if yes.clicked() || keys::single(ui, "state.close.yes", 'Y', yes.rect) {
                out.close_state = Some((p.region, p.kind, p.owned.min(i64::from(u16::MAX)) as u16));
                asking = false;
            }
            let no = Button::ghost(&i18n.tr("state-panel-close-no"))
                .size(ButtonSize::Small)
                .show(ui);
            if no.clicked() || keys::single(ui, "state.close.no", 'N', no.rect) {
                asking = false;
            }
        });
    }
    ui.data_mut(|d| d.insert_temp(id, asking));
}
