//! The war window's "Navy" tab (MF1–MF6, `docs/war.pt-BR.md`, "Missões da frota"; switch
//! `fleet_missions`): the ships by type; each task force with its share of each type, its
//! mission, where it is and its voyage; a new task force, or a change to one, set in a draft
//! and sent with `GameCommand::SetFleetMission`; and taking one apart (an empty share). The
//! ships no task force takes follow the natural rule.

use bf_i18n::{Arg, I18n};
use bf_sim::game::GameCommand;
use bf_sim::war::sea::{FleetMission, FleetOrder};
use bf_ui_kit::tokens::{color, size, space};
use bf_ui_kit::{Button, ButtonSize};
use egui::{RichText, Ui};

use super::map_pick::{self, Place, Purpose, Request};
use crate::fleet_view::{FleetScreen, ForceLine};
use crate::keys;
use crate::world::World;

fn arg(s: String) -> Arg<'static> {
    Arg::String(s)
}

/// The share's step, per mille: a quarter.
const STEP: i32 = 250;

/// The kinds of mission, in the order the screen offers them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Natural,
    Control,
    Blockade,
    InPort,
    Escort,
    Bombard,
    AttackTrade,
}

impl Kind {
    const ALL: [Kind; 7] = [
        Kind::Natural,
        Kind::Control,
        Kind::Blockade,
        Kind::InPort,
        Kind::Escort,
        Kind::Bombard,
        Kind::AttackTrade,
    ];

    fn key(self) -> &'static str {
        match self {
            Kind::Natural => "natural",
            Kind::Control => "control",
            Kind::Blockade => "blockade",
            Kind::InPort => "in_port",
            Kind::Escort => "escort",
            Kind::Bombard => "bombard",
            Kind::AttackTrade => "attack_trade",
        }
    }

    fn of(m: FleetMission) -> Kind {
        match m {
            FleetMission::Natural => Kind::Natural,
            FleetMission::Control { .. } => Kind::Control,
            FleetMission::Blockade { .. } => Kind::Blockade,
            FleetMission::InPort => Kind::InPort,
            FleetMission::Escort { .. } => Kind::Escort,
            FleetMission::Bombard { .. } => Kind::Bombard,
            FleetMission::AttackTrade { .. } => Kind::AttackTrade,
        }
    }

    fn needs_zone(self) -> bool {
        matches!(
            self,
            Kind::Control | Kind::Escort | Kind::Bombard | Kind::AttackTrade
        )
    }

    fn needs_enemy(self) -> bool {
        matches!(self, Kind::Blockade | Kind::AttackTrade)
    }
}

/// A task force being set: its number, its share of each type, the mission and what it names.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft {
    pub force: u16,
    pub share: Vec<(String, u16)>,
    pub kind: Kind,
    pub zone: Option<u16>,
    pub enemy: Option<String>,
    pub state: Option<u16>,
}

impl Draft {
    /// A task force yet to be formed: the next number, no ship in it.
    pub fn new(v: &FleetScreen) -> Self {
        Self {
            force: v
                .forces
                .iter()
                .map(|f| f.force.id)
                .max()
                .map_or(1, |m| m + 1),
            share: v.ships.iter().map(|(k, _)| (k.clone(), 0)).collect(),
            ..Self::default()
        }
    }

    /// The order the draft makes, when everything it names is chosen.
    fn order(&self) -> Option<FleetOrder> {
        Some(match self.kind {
            Kind::Natural => FleetOrder::Natural,
            Kind::InPort => FleetOrder::InPort,
            Kind::Control => FleetOrder::Control { zone: self.zone? },
            Kind::Escort => FleetOrder::Escort { zone: self.zone? },
            Kind::Blockade => FleetOrder::Blockade {
                enemy: self.enemy.clone()?,
            },
            Kind::Bombard => FleetOrder::Bombard {
                zone: self.zone?,
                state: self.state?,
            },
            Kind::AttackTrade => FleetOrder::AttackTrade {
                zone: self.zone?,
                enemy: self.enemy.clone()?,
            },
        })
    }
}

/// The enemy's coastal states with a port in `zone`: what a bombardment there may name.
pub fn coast_of(v: &FleetScreen, zone: u16) -> impl Iterator<Item = &(u16, String, Vec<u16>)> {
    v.coast
        .iter()
        .filter(move |(_, _, ports)| ports.contains(&zone))
}

/// What the tab keeps between frames.
#[derive(Clone, Debug, Default)]
pub struct FleetUi {
    pub draft: Option<Draft>,
    /// The zone or the coastal state asked for on the map.
    pub pick: Option<Request>,
}

pub fn zone_name(i18n: &I18n, v: &FleetScreen, zone: u16) -> String {
    v.zone_key(zone)
        .map_or_else(|| zone.to_string(), |k| i18n.tr(&format!("sea-zone-{k}")))
}

fn state_name(i18n: &I18n, world: Option<&World>, state: u16) -> String {
    world
        .and_then(|w| w.states.get(usize::from(state).saturating_sub(1)))
        .map_or_else(
            || state.to_string(),
            |s| crate::text::state_name(i18n, &s.def),
        )
}

fn country(i18n: &I18n, tag: &str) -> String {
    crate::text::country_name(i18n, tag)
}

fn pct(i18n: &I18n, per_mille: u16) -> String {
    crate::text::pct_text(i18n, i18n.decimal(f64::from(per_mille) / 10.0, 0))
}

/// "half of the battleships, all the submarines".
fn shares(i18n: &I18n, share: &[(String, u16)]) -> String {
    let parts: Vec<String> = share
        .iter()
        .filter(|(_, s)| *s > 0)
        .map(|(k, s)| {
            i18n.tr_args(
                "fleet-share",
                &[
                    ("share", arg(pct(i18n, *s))),
                    ("unit", arg(i18n.tr(&format!("unit-{k}")))),
                ],
            )
        })
        .collect();
    if parts.is_empty() {
        i18n.tr("fleet-share-none")
    } else {
        parts.join(", ")
    }
}

/// A mission in words, with what it names.
fn mission_text(
    i18n: &I18n,
    world: Option<&World>,
    v: &FleetScreen,
    m: FleetMission,
    enemy: Option<&str>,
) -> String {
    let zone = |z: u16| arg(zone_name(i18n, v, z));
    let enemy = || arg(enemy.map_or_else(String::new, |t| country(i18n, t)));
    let key = format!("fleet-mission-{}-line", Kind::of(m).key());
    match m {
        FleetMission::Natural | FleetMission::InPort => i18n.tr(&key),
        FleetMission::Control { zone: z } | FleetMission::Escort { zone: z } => {
            i18n.tr_args(&key, &[("zone", zone(z))])
        }
        FleetMission::Blockade { .. } => i18n.tr_args(&key, &[("enemy", enemy())]),
        FleetMission::Bombard { zone: z, state } => i18n.tr_args(
            &key,
            &[
                ("zone", zone(z)),
                ("state", arg(state_name(i18n, world, state))),
            ],
        ),
        FleetMission::AttackTrade { zone: z, .. } => {
            i18n.tr_args(&key, &[("zone", zone(z)), ("enemy", enemy())])
        }
    }
}

fn line(ui: &mut Ui, text: &str, tint: egui::Color32) {
    ui.add(
        egui::Label::new(
            RichText::new(text)
                .font(bf_ui_kit::theme::sans(size::SMALL))
                .color(tint),
        )
        .wrap(),
    );
}

pub fn show(
    ui: &mut Ui,
    i18n: &I18n,
    world: Option<&World>,
    v: &FleetScreen,
    st: &mut FleetUi,
    commands: &mut Vec<GameCommand>,
) {
    ui.spacing_mut().item_spacing.y = space::XS;
    bf_ui_kit::heading(ui, &i18n.tr("fleet-title"));
    bf_ui_kit::small(ui, &i18n.tr("fleet-basis"));
    if !v.at_war {
        line(ui, &i18n.tr("fleet-peace"), color::TEXT_MUTED);
    }
    // The ships by type.
    if v.ships.is_empty() {
        bf_ui_kit::muted(ui, &i18n.tr("fleet-no-ships"));
        return;
    }
    let ships: Vec<String> = v
        .ships
        .iter()
        .map(|(k, n)| {
            i18n.tr_args(
                "fleet-ships-of",
                &[
                    ("n", arg(i18n.int(*n))),
                    ("unit", arg(i18n.tr(&format!("unit-{k}")))),
                ],
            )
        })
        .collect();
    line(
        ui,
        &i18n.tr_args("fleet-ships", &[("ships", arg(ships.join(", ")))]),
        color::TEXT,
    );
    bf_ui_kit::gap(ui, space::SM);

    // The task forces.
    if v.forces.is_empty() {
        line(ui, &i18n.tr("fleet-none"), color::TEXT_MUTED);
    }
    for (k, f) in v.forces.iter().enumerate() {
        force(ui, i18n, world, v, f, k, st, commands);
    }
    if st.draft.is_none() {
        let b = Button::secondary(&i18n.tr("fleet-new"))
            .size(ButtonSize::Small)
            .show(ui);
        if b.clicked() || keys::single(ui, "fleet.new", 'N', b.rect) {
            st.draft = Some(Draft::new(v));
        }
    }
    // The draft, below the list.
    if st.draft.is_some() {
        bf_ui_kit::gap(ui, space::SM);
        draft(ui, i18n, world, v, st, commands);
    }
}

#[allow(clippy::too_many_arguments)]
fn force(
    ui: &mut Ui,
    i18n: &I18n,
    world: Option<&World>,
    v: &FleetScreen,
    f: &ForceLine,
    k: usize,
    st: &mut FleetUi,
    commands: &mut Vec<GameCommand>,
) {
    let t = &f.force;
    ui.label(
        RichText::new(i18n.tr_args(
            "fleet-force",
            &[
                ("n", arg(t.id.to_string())),
                ("shares", arg(shares(i18n, &t.share))),
            ],
        ))
        .font(bf_ui_kit::theme::sans_semibold(size::BODY))
        .color(color::TEXT),
    );
    line(
        ui,
        &mission_text(i18n, world, v, t.mission, f.enemy.as_deref()),
        color::TEXT,
    );
    let where_ = match (t.sailing, t.at) {
        (Some((to, weeks)), _) => i18n.tr_args(
            "fleet-sailing",
            &[
                ("zone", arg(zone_name(i18n, v, to))),
                ("weeks", arg(weeks.to_string())),
                ("count", Arg::Num(f64::from(weeks))),
            ],
        ),
        (None, Some(at)) => i18n.tr_args("fleet-at", &[("zone", arg(zone_name(i18n, v, at)))]),
        (None, None) => i18n.tr("fleet-not-yet"),
    };
    line(ui, &where_, color::TEXT_MUTED);
    ui.horizontal(|ui| {
        let change = Button::ghost(&i18n.tr("fleet-change"))
            .size(ButtonSize::Small)
            .show(ui);
        if change.clicked()
            || keys::item(
                ui,
                'M',
                format!("fleet.change.{}", t.id),
                &(k + 1).to_string(),
                change.rect,
            )
        {
            // The draft starts from the force as it is, every type listed.
            let mut share: Vec<(String, u16)> =
                v.ships.iter().map(|(key, _)| (key.clone(), 0)).collect();
            for (key, s) in &t.share {
                match share.iter_mut().find(|(k2, _)| k2 == key) {
                    Some(e) => e.1 = *s,
                    None => share.push((key.clone(), *s)),
                }
            }
            st.draft = Some(Draft {
                force: t.id,
                share,
                kind: Kind::of(t.mission),
                zone: t.mission.zone(),
                enemy: f.enemy.clone(),
                state: match t.mission {
                    FleetMission::Bombard { state, .. } => Some(state),
                    _ => None,
                },
            });
        }
        let undo = Button::ghost(&i18n.tr("fleet-undo"))
            .size(ButtonSize::Small)
            .show(ui);
        if undo.clicked()
            || keys::item(
                ui,
                'R',
                format!("fleet.undo.{}", t.id),
                &(k + 1).to_string(),
                undo.rect,
            )
        {
            commands.push(GameCommand::SetFleetMission {
                tag: v.me.clone(),
                force: t.id,
                share: Vec::new(),
                mission: FleetOrder::Natural,
            });
        }
    });
    bf_ui_kit::gap(ui, space::XS);
}

/// The draft of a task force: the share of each type, the mission and what it names.
fn draft(
    ui: &mut Ui,
    i18n: &I18n,
    world: Option<&World>,
    v: &FleetScreen,
    st: &mut FleetUi,
    commands: &mut Vec<GameCommand>,
) {
    let FleetUi { draft, pick } = st;
    let Some(d) = draft.as_mut() else {
        return;
    };
    bf_ui_kit::caption(
        ui,
        &i18n.tr_args("fleet-draft", &[("n", arg(d.force.to_string()))]),
    );
    // The share of each type, a quarter at a time.
    for (row, (key, s)) in d.share.iter_mut().enumerate() {
        let label = i18n.tr(&format!("unit-{key}"));
        let delta = super::gov_ui::control_row(ui, &label, |ui| {
            super::gov_ui::stepper(
                ui,
                &pct(i18n, *s),
                &i18n.tr("fleet-share-tip"),
                *s > 0,
                *s < 1000,
                super::gov_ui::StepTips {
                    family: 'K',
                    id: &format!("fleet.share.{key}"),
                    row,
                },
            )
        });
        if delta != 0 {
            *s = (i32::from(*s) + delta * STEP).clamp(0, 1000) as u16;
        }
    }
    // The mission.
    bf_ui_kit::caption(ui, &i18n.tr("fleet-mission"));
    ui.horizontal_wrapped(|ui| {
        for (i, kind) in Kind::ALL.into_iter().enumerate() {
            let label = i18n.tr(&format!("fleet-mission-{}", kind.key()));
            let b = if d.kind == kind {
                Button::primary(&label)
            } else {
                Button::secondary(&label)
            }
            .size(ButtonSize::Small)
            .show(ui)
            .on_hover_text(i18n.tr(&format!("fleet-mission-{}-tip", kind.key())));
            if b.clicked()
                || keys::item(
                    ui,
                    'O',
                    format!("fleet.mission.{}", kind.key()),
                    &(i + 1).to_string(),
                    b.rect,
                )
            {
                d.kind = kind;
            }
        }
    });
    if d.kind.needs_enemy() {
        if v.enemies.is_empty() {
            line(ui, &i18n.tr("fleet-no-enemy"), color::DANGER);
        } else {
            bf_ui_kit::caption(ui, &i18n.tr("fleet-enemy"));
            ui.horizontal_wrapped(|ui| {
                for (i, (tag, _)) in v.enemies.iter().enumerate() {
                    let on = d.enemy.as_deref() == Some(tag.as_str());
                    let name = country(i18n, tag);
                    let b = if on {
                        Button::primary(&name)
                    } else {
                        Button::secondary(&name)
                    }
                    .size(ButtonSize::Small)
                    .show(ui);
                    if b.clicked()
                        || keys::item(
                            ui,
                            'I',
                            format!("fleet.enemy.{tag}"),
                            &(i + 1).to_string(),
                            b.rect,
                        )
                    {
                        d.enemy = Some(tag.clone());
                    }
                }
            });
        }
    }
    if d.kind.needs_zone() {
        bf_ui_kit::caption(ui, &i18n.tr("fleet-zone"));
        if map_pick::button(ui, i18n, "fleet.zone", "1") {
            *pick = Some(Request {
                purpose: Purpose::Zone,
                chosen: d.zone.map(Place::Zone).into_iter().collect(),
            });
        }
        ui.horizontal_wrapped(|ui| {
            for (i, &z) in v.zones.iter().enumerate() {
                let on = d.zone == Some(z);
                let mut name = zone_name(i18n, v, z);
                if v.own_gateway == Some(z) {
                    name = i18n.tr_args("fleet-zone-own", &[("zone", arg(name))]);
                } else if let Some((t, _)) = v.enemies.iter().find(|e| e.1 == Some(z)) {
                    name = i18n.tr_args(
                        "fleet-zone-enemy",
                        &[("zone", arg(name)), ("enemy", arg(country(i18n, t)))],
                    );
                }
                let b = if on {
                    Button::primary(&name)
                } else {
                    Button::secondary(&name)
                }
                .size(ButtonSize::Small)
                .show(ui);
                if b.clicked()
                    || keys::item(
                        ui,
                        'Z',
                        format!("fleet.zone.{z}"),
                        &(i + 1).to_string(),
                        b.rect,
                    )
                {
                    d.zone = Some(z);
                    d.state = None;
                }
            }
        });
    }
    if d.kind == Kind::Bombard {
        // The enemy's coastal states with a port in the zone.
        let states: Vec<&(u16, String, Vec<u16>)> =
            d.zone.map(|z| coast_of(v, z).collect()).unwrap_or_default();
        if d.zone.is_some() && states.is_empty() {
            line(ui, &i18n.tr("fleet-no-coast"), color::TEXT_MUTED);
        } else if !states.is_empty() {
            bf_ui_kit::caption(ui, &i18n.tr("fleet-coast"));
            if let Some(zone) = d.zone
                && map_pick::button(ui, i18n, "fleet.coast", "2")
            {
                *pick = Some(Request::states(Purpose::Coast(zone), d.state));
            }
            ui.horizontal_wrapped(|ui| {
                for (i, (sid, _, _)) in states.iter().enumerate() {
                    let on = d.state == Some(*sid);
                    let name = state_name(i18n, world, *sid);
                    let b = if on {
                        Button::primary(&name)
                    } else {
                        Button::secondary(&name)
                    }
                    .size(ButtonSize::Small)
                    .show(ui);
                    if b.clicked()
                        || keys::item(
                            ui,
                            'E',
                            format!("fleet.state.{sid}"),
                            &(i + 1).to_string(),
                            b.rect,
                        )
                    {
                        d.state = Some(*sid);
                    }
                }
            });
        }
    }
    // Send or drop.
    let order = d.order();
    let empty = d.share.iter().all(|(_, s)| *s == 0);
    if empty {
        line(ui, &i18n.tr("fleet-draft-empty"), color::TEXT_MUTED);
    } else if order.is_none() {
        line(ui, &i18n.tr("fleet-draft-incomplete"), color::TEXT_MUTED);
    }
    let mut done = false;
    ui.horizontal(|ui| {
        let ok = Button::primary(&i18n.tr("fleet-send"))
            .size(ButtonSize::Small)
            .enabled(order.is_some() && !empty)
            .show(ui);
        if order.is_some()
            && !empty
            && (ok.clicked() || keys::single(ui, "fleet.send", 'Y', ok.rect))
            && let Some(mission) = order.clone()
        {
            let mut share: Vec<(String, u16)> =
                d.share.iter().filter(|(_, s)| *s > 0).cloned().collect();
            share.sort();
            commands.push(GameCommand::SetFleetMission {
                tag: v.me.clone(),
                force: d.force,
                share,
                mission,
            });
            done = true;
        }
        let no = Button::ghost(&i18n.tr("fleet-drop"))
            .size(ButtonSize::Small)
            .show(ui);
        if no.clicked() || keys::single(ui, "fleet.drop", 'C', no.rect) {
            done = true;
        }
    });
    if done {
        st.draft = None;
    }
}
