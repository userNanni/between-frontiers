//! The acts the folders of the government propose in the Agendas (DL1,
//! docs/delegation.pt-BR.md): a rare act is never the folder's alone. The page says what it is,
//! why the folder asks and what it changes; the player signs it, with a restore point before as
//! for the same act decided alone, or refuses it, and the folder asks again only after the
//! reason has passed.

use bf_i18n::{Arg, I18n};
use bf_sim::delegation::{Motive, RareAct};
use bf_sim::econ::gold::GoldChoice;
use bf_ui_kit::tokens::space;
use bf_ui_kit::{Button, ButtonSize};
use egui::Ui;

use super::budget::pct;
use super::journal::Response;
use crate::folder_view::OfferLine;
use crate::gold_view::GoldView;
use crate::keys;
use crate::tariff_view::TariffView;
use crate::text::{country_name, month_year};

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

fn with_country(i18n: &I18n, key: &str, tag: Option<&str>) -> String {
    let name = tag.map_or_else(String::new, |t| country_name(i18n, t));
    i18n.tr_args(key, &[("country", arg(name))])
}

/// The name of the law `o` asks for, or with "-desc" what it says.
fn law(i18n: &I18n, o: &OfferLine, part: &str) -> String {
    o.law
        .as_deref()
        .map_or_else(String::new, |l| i18n.tr(&format!("law-{l}{part}")))
}

/// The act in a few words: "Embargo à Alemanha".
pub fn title(i18n: &I18n, o: &OfferLine) -> String {
    let key = match o.act {
        RareAct::Embargo { .. } => "folder-offer-embargo",
        RareAct::LiftEmbargo { .. } => "folder-offer-lift",
        RareAct::Devalue => "folder-offer-devalue",
        RareAct::NuclearProgramme { .. } => "folder-offer-programme",
        RareAct::ConscriptionLaw { .. } => {
            return i18n.tr_args("folder-offer-law", &[("law", arg(law(i18n, o, "")))]);
        }
    };
    with_country(i18n, key, o.target.as_deref())
}

/// Why, in a sentence. `country`: the partner it is about, if any.
pub fn motive(i18n: &I18n, m: Motive, country: Option<&str>) -> String {
    let name = arg(country.map_or_else(String::new, |t| country_name(i18n, t)));
    let share = |x: u16| pct(i18n, f64::from(x) / 10.0, 0);
    let (key, value) = match m {
        Motive::Hostility(h) => ("folder-motive-hostility", Some(i18n.int(i64::from(h)))),
        Motive::Calmer(h) => ("folder-motive-calmer", Some(i18n.int(i64::from(h)))),
        Motive::Dependence(s) => ("folder-motive-dependence", Some(share(s))),
        Motive::NoSubstitute => ("folder-motive-no-substitute", None),
        Motive::War => ("folder-motive-war", None),
        Motive::Crisis => ("folder-motive-crisis", None),
        Motive::Peace => ("folder-motive-peace", None),
        Motive::Threat(t) => ("folder-motive-threat", Some(share(t))),
        Motive::WarSupport(s) => ("folder-motive-support", Some(share(s))),
        Motive::NoForces => ("folder-motive-no-forces", None),
        Motive::Spare(s) => ("folder-motive-spare", Some(share(s))),
        Motive::RivalBomb => ("folder-motive-rival-bomb", None),
        Motive::PowersWar => ("folder-motive-powers-war", None),
        Motive::Drive(d) => ("folder-motive-drive", Some(share(d))),
        Motive::WarTime => ("folder-motive-war-time", None),
        Motive::ServiceLaw => ("folder-motive-service-law", None),
        Motive::NothingInTime => ("folder-motive-nothing-in-time", None),
        Motive::Cover {
            weeks,
            unemployment,
        } => {
            return i18n.tr_args(
                "folder-motive-cover",
                &[
                    ("weeks", Arg::Num(f64::from(weeks))),
                    (
                        "points",
                        arg(super::gold::points_text(
                            i18n,
                            f64::from(unemployment) / 10.0,
                        )),
                    ),
                ],
            );
        }
    };
    let mut args = vec![("country", name)];
    if let Some(v) = value {
        args.push(("value", arg(v)));
    }
    i18n.tr_args(key, &args)
}

/// What signing changes.
fn means(
    i18n: &I18n,
    o: &OfferLine,
    trade: Option<&TariffView>,
    gold: Option<&GoldView>,
) -> String {
    let tag = o.target.as_deref();
    match o.act {
        RareAct::Embargo { .. } => {
            let mut s = with_country(i18n, "embargo-explain", tag);
            if let (Some(t), Some(tag)) = (trade, tag) {
                s.push(' ');
                s.push_str(&super::embargo::cut_line(i18n, t, tag));
            }
            s
        }
        RareAct::LiftEmbargo { .. } => with_country(i18n, "embargo-lift-explain", tag),
        RareAct::NuclearProgramme { share } => i18n.tr_args(
            "folder-offer-programme-means",
            &[("share", arg(pct(i18n, f64::from(share) / 10.0, 1)))],
        ),
        RareAct::ConscriptionLaw { .. } => i18n.tr_args(
            "folder-offer-law-means",
            &[("what", arg(law(i18n, o, "-desc")))],
        ),
        RareAct::Devalue => {
            let (cut, from, to) = gold.map_or((0.0, 0.0, 0.0), |g| {
                (g.devaluation, g.parity, g.parity * (1.0 + g.devaluation))
            });
            i18n.tr_args(
                "folder-offer-devalue-means",
                &[
                    ("share", arg(pct(i18n, cut * 100.0, 0))),
                    ("from", arg(i18n.decimal(from, 1))),
                    ("to", arg(i18n.decimal(to, 1))),
                ],
            )
        }
    }
}

/// Draws the page of offer `o`; the answer goes in `out`. Returns whether there was one.
pub fn show(
    ui: &mut Ui,
    i18n: &I18n,
    o: &OfferLine,
    trade: Option<&TariffView>,
    gold: Option<&GoldView>,
    out: &mut Response,
) -> bool {
    bf_ui_kit::heading(ui, &title(i18n, o));
    let folder = match o.act {
        RareAct::Devalue => "folder-money",
        RareAct::NuclearProgramme { .. } | RareAct::ConscriptionLaw { .. } => "folder-defence",
        RareAct::Embargo { .. } | RareAct::LiftEmbargo { .. } => "folder-trade",
    };
    bf_ui_kit::small(
        ui,
        &i18n.tr_args(
            "folder-offer-by",
            &[
                ("folder", arg(i18n.tr(folder))),
                ("when", arg(month_year(i18n, o.since))),
            ],
        ),
    );
    bf_ui_kit::gap(ui, space::MD);
    bf_ui_kit::caption(ui, &i18n.tr("folder-offer-why"));
    bf_ui_kit::body(ui, &motive(i18n, o.motive, o.target.as_deref()));
    bf_ui_kit::gap(ui, space::SM);
    bf_ui_kit::caption(ui, &i18n.tr("folder-offer-changes"));
    bf_ui_kit::body(ui, &means(i18n, o, trade, gold));
    bf_ui_kit::gap(ui, space::SM);
    // Lifting gives back what imposing took: no restore point, as in the embargo decision.
    if !matches!(o.act, RareAct::LiftEmbargo { .. }) {
        bf_ui_kit::small(ui, &i18n.tr("embargo-restore-point"));
    }
    bf_ui_kit::small(ui, &i18n.tr("folder-offer-refuse-means"));
    bf_ui_kit::gap(ui, space::SM);
    let mut answered = false;
    ui.horizontal(|ui| {
        let yes = Button::primary(&i18n.tr("folder-offer-sign"))
            .size(ButtonSize::Small)
            .show(ui);
        if yes.clicked() || keys::single(ui, "journal.offer.yes", 'Y', yes.rect) {
            match (o.act, &o.target) {
                (RareAct::Embargo { .. }, Some(t)) => out.embargo = Some((t.clone(), true)),
                (RareAct::LiftEmbargo { .. }, Some(t)) => out.embargo = Some((t.clone(), false)),
                (RareAct::NuclearProgramme { share }, _) => out.programme = Some(share),
                (RareAct::ConscriptionLaw { law }, _) => out.law = Some(law),
                (RareAct::Devalue, _) => out.gold = Some(Some(GoldChoice::Devalue)),
                _ => {}
            }
            answered = true;
        }
        let no = Button::secondary(&i18n.tr("folder-offer-refuse"))
            .size(ButtonSize::Small)
            .show(ui);
        if no.clicked() || keys::single(ui, "journal.offer.no", 'N', no.rect) {
            out.refuse_offer = Some(o.act);
            answered = true;
        }
    });
    answered
}
