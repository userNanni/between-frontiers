//! The simulation runs off the interface thread, on the Laplace-Schelling engine. The interface
//! reads a published snapshot and sends commands; it never waits for a tick, only for a save.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bf_sim::game::{GameCommand, Session};
use bf_sim::research::Stage;
use laplace_schelling::calendar::Date;

use crate::journal::Journal;
use crate::live::LiveFigures;

/// Days per second at each speed, 1 to 5.
const DAYS_PER_SECOND: [f64; 5] = [1.0, 3.0, 8.0, 20.0, 60.0];
/// Most days the simulation owes the clock: past this it stops catching up.
const MAX_DEBT_DAYS: f64 = 32.0;
/// Longest run of ticks between two published snapshots. The command queue is read between
/// every two ticks, so a pause waits at most for the tick under way.
const BATCH_BUDGET: Duration = Duration::from_millis(50);

#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub date: Date,
    pub tick: u64,
    pub paused: bool,
    /// 1 to 5.
    pub speed: u8,
    /// Short state hash, refreshed when the game pauses and on the first of each month.
    pub hash: String,
    /// Tag the world says the player controls.
    pub player: Option<String>,
    /// Where the player's country stands in research; `None` without research data.
    pub research: Option<ResearchView>,
    /// Share of the demand for each local good (`Catalogue::local` order: electricity,
    /// transport) met in each map state (index = state id − 1), `-1` where no region runs.
    pub local: std::sync::Arc<Vec<[f32; 2]>>,
    /// Country figures for the HUD, read on the first snapshot and then once a month; `None`
    /// without an economy.
    pub figures: Option<Arc<LiveFigures>>,
    /// The player's treasury, currency and debt, read at every publication; `None` without a
    /// player or an economy.
    pub government: Option<Arc<crate::government::GovernmentView>>,
    /// The player's laws, interest groups and movements; `None` without the politics data.
    pub laws: Option<Arc<crate::laws_view::Live>>,
    /// The player's journal, read on the first snapshot and then once a month; `None` without
    /// a player, an economy or the rules.
    pub journal: Option<Arc<crate::journal::Journal>>,
    /// The player's population: pyramid, rates, fertility terms, migration; read on the first
    /// snapshot and then once a month.
    pub population: Option<Arc<crate::population::PopulationView>>,
    /// The player's pending independence demands, read once a month.
    pub demands: Option<Arc<crate::demands_view::DemandsView>>,
    /// H2: the historical entries of the player's country, read once a month; `None` with
    /// `history_entries` off.
    pub history: Option<Arc<crate::history_view::HistoryView>>,
    /// The player's colonial units by community, for the grant of the citizen's status (CM3);
    /// `None` with `community_support` off.
    pub status: Option<Arc<crate::status_view::StatusView>>,
    /// The player's debts between governments, read once a month.
    pub ledger: Option<Arc<crate::ledger_view::LedgerView>>,
    /// The influence around the player, read once a month; `None` without influence rules.
    pub influence: Option<Arc<crate::influence_view::InfluenceView>>,
    /// Who holds every state, read again when a border operation ran; `None` without the rules.
    pub owners: Option<Arc<bf_sim::borders::op::OwnersView>>,
    /// The ways the player's country can free land (the decision "Libertar território"), read
    /// once a month and when the borders or the player change.
    pub liberation: Option<Arc<LiberationView>>,
    /// The influence around the country the "Influence" lens looks at, read once a month and when
    /// that country changes; `None` without the lens on or without influence.
    pub lens_influence: Option<Arc<crate::influence_view::InfluenceView>>,
    /// The player's crises and wars, read when they change; `None` with the crisis switch off.
    pub crises: Option<Arc<crate::crisis_view::CrisisView>>,
    /// The demand the player is drafting, weighed as its target would weigh it.
    pub crisis_draft: Option<Arc<crate::crisis_view::DraftWeighing>>,
    /// The player's public works and what could be built, read once a month and when the queue
    /// or its order changes (the government's works tab).
    pub works: Option<Arc<crate::works_view::WorksView>>,
    /// The player's buildings, state by state, read once a month and when the works queue
    /// changes (the economy window).
    pub buildings: Option<Arc<crate::buildings_view::BuildingsView>>,
    /// The player's market good by good, read once a month (the economy window's goods tab).
    pub goods: Option<Arc<crate::goods_view::GoodsView>>,
    /// Every state's figures, read once a month (the state panel).
    pub states: Option<Arc<crate::state_view::StatesView>>,
    /// The monuments of the player's states; `None` with `monuments` off.
    pub monuments: Option<Arc<crate::monuments_view::MonumentsView>>,
    /// The production methods of the player's buildings, read once a month (the economy
    /// window).
    pub methods: Option<Arc<crate::methods_view::MethodsView>>,
    /// The blocs, read once a month, for the "Blocs" lens.
    pub blocs: Option<Arc<crate::blocs_view::BlocsView>>,
    /// The player's armed forces, read once a month; `None` without forces.
    pub forces: Option<Arc<crate::forces_view::ForcesView>>,
    /// The player's agreements, breaches and the reputations, read when they change; `None`
    /// without any agreement on record.
    pub agreements: Option<Arc<crate::agreements_view::AgreementsView>>,
    /// Every country's trade by partner, read once a month; `None` with trade by pair off.
    pub trade: Option<Arc<crate::trade_view::TradeView>>,
    /// The pairs of countries whose trade an embargo, a war or a blockade closes now.
    pub closed_trade: Arc<Vec<(u16, u16)>>,
    /// The player's tariffs, read when a week went by or the table changed.
    pub tariffs: Option<Arc<crate::tariff_view::TariffView>>,
    /// The relations' measures (switch `relations`), read once a month.
    pub relations: Option<Arc<RelationsView>>,
    /// The player's wars on land, read when the fighting changes; `None` without the war rule.
    pub war: Option<Arc<crate::war_view::WarView>>,
    /// The navy's task forces (`fleet_missions`), read when they or the week change.
    pub fleet: Option<Arc<crate::fleet_view::FleetScreen>>,
    /// The player's drawn fronts and divisions (switch `fronts`), read when they change or a
    /// week goes by; `None` with the rule off or no war.
    pub fronts: Option<Arc<crate::fronts_view::FrontsView>>,
    /// Who holds what in every war, for the map's war lens; `None` with no war.
    pub control: Option<Arc<crate::war_view::ControlView>>,
    /// Every country's exchange regime, for the gold standard's lens.
    pub gold_map: Option<Arc<Vec<crate::gold_view::MapCountry>>>,
    /// The negotiation table of the player's country, read when the table changes and weekly;
    /// `None` with the `negotiation` rule off.
    pub treaty_table: Option<Arc<crate::treaty_view::TableView>>,
    /// The proposal the player is drafting on the table, weighed.
    pub treaty_draft: Option<Arc<crate::treaty_view::Weighed>>,
}

/// What the decision to free land shows.
#[derive(Clone, Debug, PartialEq)]
pub struct LiberationView {
    pub tag: String,
    pub month: (i32, u8),
    pub changes: usize,
    pub options: Vec<bf_sim::borders::op::LiberationOption>,
    /// NLD3 (`secession_debt`): the debt leaves with every state by its income, colonies too.
    pub debt_by_income: bool,
}

fn liberation_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<LiberationView>>,
) -> Option<Arc<LiberationView>> {
    let tag = session.player()?;
    let date = session.clock().date;
    let w = session.world();
    let changes = w.borders.changes.len();
    if let Some(l) = last
        && l.tag == tag
        && l.month == (date.year, date.month)
        && l.changes == changes
    {
        return Some(Arc::clone(l));
    }
    let b = rules.as_ref()?.borders.as_ref()?;
    let c = w.countries.iter().position(|(_, c)| c.tag == tag)?;
    Some(Arc::new(LiberationView {
        tag: tag.to_owned(),
        month: (date.year, date.month),
        changes,
        options: bf_sim::borders::op::liberation_options(w, b, c),
        debt_by_income: b.secession_debt,
    }))
}

/// The player's research, copied out of the world for the interface.
#[derive(Clone, Debug, PartialEq)]
pub struct ResearchView {
    pub stages: Vec<Stage>,
    /// 0–1 toward the next stage.
    pub progress: Vec<f32>,
    pub focus: Option<u16>,
    /// Research effort per month.
    pub points: f32,
    /// Year each technology first reached each stage anywhere (0 = not yet).
    pub firsts: Vec<[i32; 5]>,
    /// The country runs a nuclear programme: the programme-only technologies are open to it.
    pub programme: bool,
    /// Who holds the focus; `None` with the folders off.
    pub folder: Option<crate::folder_view::FocusFolder>,
}

fn research_view(session: &Session, rules: &Rules) -> Option<ResearchView> {
    let w = session.world();
    let tag = session.player()?;
    let c = w.countries.iter().position(|(_, c)| c.tag == tag)?;
    let r = &w.research;
    Some(ResearchView {
        stages: r.stage.get(c)?.clone(),
        progress: r
            .progress
            .get(c)?
            .iter()
            .map(|p| p.to_f64_lossy() as f32)
            .collect(),
        focus: r.focus.get(c).copied().flatten(),
        points: r.points.get(c).map_or(0.0, |p| p.to_f64_lossy() as f32),
        firsts: r.firsts.clone(),
        programme: w.war.nuclear.of(c as u16).is_some(),
        folder: rules
            .as_ref()
            .filter(|r| r.switches.folder_delegation)
            .map(|r| crate::folder_view::focus(w, c, r.ai_mobilise.is_some())),
    })
}

pub enum Command {
    SetPaused(bool),
    /// The country the "Influence" lens looks at (`None`: the lens is off).
    LensFocus(Option<String>),
    /// The demand the player is drafting, to be weighed (`None`: no draft).
    CrisisDraft(Option<(String, bf_sim::treaty::Proposal)>),
    /// The proposal the player is drafting on the negotiation table, to be weighed: the other
    /// party and the proposal (`None`: no draft).
    TreatyDraft(Option<(String, bf_sim::treaty::Proposal)>),
    SetSpeed(u8),
    Issue(GameCommand),
    /// Writes the engine save to `path`; replies with the error text on failure.
    Save {
        path: PathBuf,
        /// More files that get the same bytes (a restore point beside the current state).
        copies: Vec<PathBuf>,
        label: String,
        reply: Sender<Result<(), String>>,
    },
}

/// What the snapshot reads with the world: the rules the session runs.
pub type Rules = Option<bf_sim::game::Rules>;

pub struct SimHandle {
    commands: Sender<Command>,
    snapshot: Arc<Mutex<Snapshot>>,
    /// Commands sent, and those whose effect the snapshot already shows.
    sent: AtomicU64,
    answered: Arc<AtomicU64>,
}

fn short(hash: &laplace_schelling::StateHash) -> String {
    hash.to_string().chars().take(12).collect()
}

/// The month's figures, read again only when the month changed since `last`.
fn figures_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<LiveFigures>>,
) -> Option<Arc<LiveFigures>> {
    let date = session.clock().date;
    match last {
        Some(f) if f.month == (date.year, date.month) => Some(Arc::clone(f)),
        _ => crate::live::read(session.world(), date)
            .map(|mut l| {
                let r = rules.as_ref();
                l.media = crate::live::media(
                    session.world(),
                    r.and_then(|r| r.media.as_deref()),
                    r.and_then(|r| r.politics.as_deref()),
                );
                if let Some(r) = r {
                    l.traded = Arc::new(crate::map::zones::traded(session.world(), &r.catalogue));
                }
                l
            })
            .map(Arc::new),
    }
}

/// The building of the monuments and the weeks each one in works takes at least, by region.
fn monuments_pace(session: &Session, r: &bf_sim::game::Rules) -> Option<(u16, Vec<(u32, u16)>)> {
    let setup = r.monuments.as_ref()?;
    Some((setup.kind, setup.pace(&session.world().monuments)))
}

/// The month's journal, read again only when the month changed since `last`.
fn journal_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<Journal>>,
) -> Option<Arc<Journal>> {
    let date = session.clock().date;
    match last {
        Some(j) if j.month == (date.year, date.month) => Some(Arc::clone(j)),
        _ => {
            let r = rules.as_ref()?;
            let pace = monuments_pace(session, r);
            let rules = crate::journal::Rules {
                catalogue: &r.catalogue,
                tree: r.tree.as_deref(),
                politics: r.politics.as_deref(),
                military: r.war.as_ref().map(|(m, _)| m.as_ref()),
                programme: r.fight.as_ref().and_then(|f| f.programme.as_deref()),
                gold: r.gold.as_deref(),
                peace: r.war.as_ref().map(|(_, p)| p.as_ref()),
                wage_floor: r.switches.small_market_wage_floor,
                civil: r
                    .fight
                    .as_ref()
                    .and_then(|f| f.colonial.as_deref())
                    .and_then(|c| c.civil.as_deref()),
                conduct: r.fight.as_ref().and_then(|f| f.conduct.as_deref()),
                slow: pace.as_ref().map(|(kind, of)| (*kind, of.as_slice())),
            };
            crate::journal::read(session.world(), session.player(), date, rules).map(Arc::new)
        }
    }
}

/// The month's population view, read again only when the month changed since `last`.
fn population_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<crate::population::PopulationView>>,
) -> Option<Arc<crate::population::PopulationView>> {
    let date = session.clock().date;
    match last {
        Some(p) if p.month == (date.year, date.month) => Some(Arc::clone(p)),
        _ => {
            let table = rules.as_ref().and_then(|r| r.communities.as_deref());
            let cat = rules.as_ref().map(|r| &*r.catalogue);
            let to_vacancy = rules
                .as_ref()
                .is_some_and(|r| r.switches.migration_to_vacancy);
            let spend_spare = rules
                .as_ref()
                .is_some_and(|r| r.switches.households_spend_spare);
            crate::population::read(
                session.world(),
                session.player(),
                date,
                table,
                cat,
                to_vacancy,
                spend_spare,
            )
            .map(Arc::new)
        }
    }
}

fn ledger_of(
    session: &Session,
    last: &Option<Arc<crate::ledger_view::LedgerView>>,
) -> Option<Arc<crate::ledger_view::LedgerView>> {
    let date = session.clock().date;
    match last {
        Some(l)
            if l.month == (date.year, date.month) && Some(l.tag.as_str()) == session.player() =>
        {
            Some(Arc::clone(l))
        }
        _ => crate::ledger_view::read(session.world(), session.player(), date).map(Arc::new),
    }
}

fn influence_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<crate::influence_view::InfluenceView>>,
) -> Option<Arc<crate::influence_view::InfluenceView>> {
    let date = session.clock().date;
    match last {
        Some(v)
            if v.month == (date.year, date.month) && Some(v.tag.as_str()) == session.player() =>
        {
            Some(Arc::clone(v))
        }
        _ => crate::influence_view::read(
            session.world(),
            rules.as_ref().and_then(|r| r.influence.as_deref()),
            session.player(),
            date,
        )
        .map(Arc::new),
    }
}

/// The month's forces of the player, read again when the month changed since `last`; every week in
/// a mobilization or at war with a rule whose numbers move by the week (`forces_view::week_read`).
fn forces_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<crate::forces_view::ForcesView>>,
) -> Option<Arc<crate::forces_view::ForcesView>> {
    let date = session.clock().date;
    // An order placed or cancelled, a formation disbanded, a war that begins or ends or another
    // level of mobilization shows at once, not at the turn of the month.
    let now = || {
        let w = session.world();
        let tag = session.player()?;
        let ci = w.countries.iter().position(|(_, c)| c.tag == tag)?;
        let peace = &rules.as_ref()?.war.as_ref()?.1;
        let stock = w.war.countries.get(ci).map(crate::forces_view::stock)?;
        let level = peace.mobilization.is_some();
        let level = level.then(|| w.mobilization.of(ci as u16));
        Some((
            stock,
            bf_sim::war::budget::at_war(w, ci),
            crate::forces_view::week_read(w, peace, ci, date),
            level,
        ))
    };
    match last {
        Some(f)
            if f.month == (date.year, date.month)
                && now() == Some((f.stock, f.at_war, f.week, f.levels.as_ref().map(|l| l.now)))
                // The January that sizes the army runs on its first Monday, not on the 1st.
                && f.by_class
                    .as_ref()
                    .is_none_or(|b| b.next_year == crate::forces_view::next_sizing(date)) =>
        {
            Some(Arc::clone(f))
        }
        _ => {
            let r = rules.as_ref()?;
            let (mil, peace) = r.war.as_ref()?;
            let mut v = crate::forces_view::read(
                session.world(),
                session.player()?,
                date,
                &r.catalogue,
                mil,
                peace,
                r.politics.as_deref(),
                r.switches.small_market_wage_floor,
            )?;
            if let Some(c) = v.came_from.as_mut() {
                c.settled = crate::forces_view::last_settlement(session.clock());
            }
            // Only a war weighed by the commitment (G8) tires more with more men called up.
            if let Some(l) = v.levels.as_mut() {
                let conduct = r.fight.as_ref().and_then(|x| x.conduct.as_deref());
                l.colonial &= conduct.is_some_and(|c| c.rules.support.duration_by_commitment);
            }
            // AL1–AL3: the treaty caps by type on what may be ordered.
            if let (Some(o), Some(ci)) = (
                v.orders.as_mut(),
                session
                    .world()
                    .countries
                    .iter()
                    .position(|(_, c)| Some(c.tag.as_str()) == session.player()),
            ) {
                crate::orders_view::add_caps(
                    o,
                    session.world(),
                    ci,
                    mil,
                    r.arms.as_deref().filter(|_| r.switches.arms_by_type),
                    &{
                        let d = session.clock().date;
                        format!("{:04}-{:02}-{:02}", d.year, d.month, d.day)
                    },
                );
            }
            // IA10: the doctrine that ends the standard of 1925, by its key.
            if let (Some(st), Some(tree)) = (v.standard.as_mut(), r.tree.as_deref()) {
                st.doctrine_key = st
                    .doctrine
                    .and_then(|t| tree.techs.get(usize::from(t)))
                    .map(|t| t.key.clone());
            }
            // The army's generation lives only with the war rule.
            if r.switches.war {
                let w = session.world();
                let tag = session.player()?;
                let ci = w.countries.iter().position(|(_, c)| c.tag == tag)?;
                // The goods that make a vehicle: what counts as wheels and tracks.
                let vehicles = peace
                    .composition
                    .as_ref()
                    .map(|rule| bf_sim::war::composition::vehicle_goods(rule, &r.catalogue))
                    .unwrap_or_default();
                v.army = Some(crate::army_view::read(
                    w,
                    mil,
                    r.politics.as_deref(),
                    r.tree.as_deref(),
                    &vehicles,
                    ci,
                    date.to_days(),
                    // FN6: the military budget of the week, for the school's cost.
                    w.econ.markets.get(ci).map(|m| {
                        bf_sim::econ::public::military_room(m, &r.catalogue).to_f64_lossy()
                    }),
                ));
            }
            // The nuclear programme, with the war switched on.
            {
                let w = session.world();
                let ci = w
                    .player_tag()
                    .and_then(|t| w.countries.iter().position(|(_, c)| c.tag == t));
                if let (Some(ps), Some(tree), Some(ci)) = (
                    r.fight.as_ref().and_then(|f| f.programme.as_deref()),
                    r.tree.as_deref(),
                    ci,
                ) {
                    v.programme =
                        crate::forces_view::programme_view(w, &r.catalogue, mil, ps, tree, ci).map(
                            |mut p| {
                                p.cap_rule = r.switches.warhead_cap;
                                p
                            },
                        );
                }
                // N-IA: the ally whose tested arsenal shelters the country.
                v.umbrella = ci
                    .and_then(|c| bf_sim::war::nuclear_ai::protector(mil, w, c as u16))
                    .and_then(|p| w.countries.iter().nth(usize::from(p)))
                    .map(|(_, c)| {
                        (
                            c.tag.clone(),
                            r.ai_nuclear.as_ref().is_some_and(|s| s.umbrella),
                        )
                    });
            }
            Some(Arc::new(v))
        }
    }
}

/// The demands, read again on a new month or when the answers changed (an answer just given
/// takes the demand off the list).
/// H2: the player's historical entries, read again when the month or the player changed.
fn history_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<crate::history_view::HistoryView>>,
) -> Option<Arc<crate::history_view::HistoryView>> {
    let date = session.clock().date;
    let tag = session.player()?;
    match last {
        Some(h) if h.month == (date.year, date.month) && h.tag == tag => Some(Arc::clone(h)),
        _ => crate::history_view::read(
            session.world(),
            rules.as_ref().and_then(|r| r.politics.as_deref()),
            // H5: the popular pressure only where the AI weighs it.
            rules.as_ref().and_then(|r| {
                r.ai_crisis
                    .as_ref()
                    .and_then(|s| s.push.as_deref())
                    .or_else(|| r.ai_join.as_ref().and_then(|s| s.push.as_deref()))
            }),
            // H6: the agendas, where some AI decision weighs them.
            rules.as_ref().and_then(|r| {
                r.ai_crisis
                    .as_ref()
                    .and_then(|s| s.agendas.as_deref())
                    .or_else(|| r.ai_join.as_ref().and_then(|s| s.agendas.as_deref()))
                    .or_else(|| r.ai_alliance.as_ref().and_then(|s| s.agendas.as_deref()))
                    .or_else(|| r.ai_mobilise.as_ref().and_then(|s| s.agendas.as_deref()))
            }),
            tag,
            date,
        )
        .map(|mut v| {
            // H8: the starting rule, from the rules in force.
            if let Some(r) = rules.as_ref() {
                v.rule = crate::history_view::StartingRule::of(&r.switches);
                if let (Some(p), Some(politics)) = (&r.history_pressure, &r.politics) {
                    v.sources = crate::history_view::sources(p, politics, session.world(), date);
                }
            }
            v.follow(last.as_deref());
            Arc::new(v)
        }),
    }
}

fn demands_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<crate::demands_view::DemandsView>>,
) -> Option<Arc<crate::demands_view::DemandsView>> {
    let date = session.clock().date;
    let w = session.world();
    let fresh = last.as_ref().is_some_and(|d| {
        d.month == (date.year, date.month)
            && Some(d.tag.as_str()) == session.player()
            && w.independence.answers.is_empty()
    });
    if fresh {
        return last.clone();
    }
    crate::demands_view::read(
        w,
        rules.as_ref().and_then(|r| r.independence.as_deref()),
        rules.as_ref().and_then(|r| r.borders.as_deref()),
        session.player(),
        date,
    )
    .map(Arc::new)
}

/// The units by community, read again on a new month or when a grant was given.
fn status_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<crate::status_view::StatusView>>,
) -> Option<Arc<crate::status_view::StatusView>> {
    let date = session.clock().date;
    let w = session.world();
    let fresh = last.as_ref().is_some_and(|v| {
        v.month == (date.year, date.month)
            && Some(v.tag.as_str()) == session.player()
            && v.grants == w.community_support.grants.len()
    });
    if fresh {
        return last.clone();
    }
    crate::status_view::read(
        w,
        rules.as_ref().and_then(|r| r.independence.as_deref()),
        session.player(),
        date,
    )
    .map(Arc::new)
}

/// What a snapshot carries that is read once a month, or when it changed.
#[derive(Clone, Default)]
struct Monthly {
    figures: Option<Arc<LiveFigures>>,
    journal: Option<Arc<Journal>>,
    population: Option<Arc<crate::population::PopulationView>>,
    demands: Option<Arc<crate::demands_view::DemandsView>>,
    history: Option<Arc<crate::history_view::HistoryView>>,
    status: Option<Arc<crate::status_view::StatusView>>,
    ledger: Option<Arc<crate::ledger_view::LedgerView>>,
    influence: Option<Arc<crate::influence_view::InfluenceView>>,
    owners: Option<Arc<bf_sim::borders::op::OwnersView>>,
    liberation: Option<Arc<LiberationView>>,
    forces: Option<Arc<crate::forces_view::ForcesView>>,
    lens_influence: Option<Arc<crate::influence_view::InfluenceView>>,
    blocs: Option<Arc<crate::blocs_view::BlocsView>>,
    crises: Option<Arc<crate::crisis_view::CrisisView>>,
    crisis_draft: Option<Arc<crate::crisis_view::DraftWeighing>>,
    works: Option<Arc<crate::works_view::WorksView>>,
    buildings: Option<Arc<crate::buildings_view::BuildingsView>>,
    goods: Option<Arc<crate::goods_view::GoodsView>>,
    states: Option<Arc<crate::state_view::StatesView>>,
    monuments: Option<Arc<crate::monuments_view::MonumentsView>>,
    methods: Option<Arc<crate::methods_view::MethodsView>>,
    agreements: Option<Arc<crate::agreements_view::AgreementsView>>,
    trade: Option<Arc<crate::trade_view::TradeView>>,
    closed_trade: Arc<Vec<(u16, u16)>>,
    tariffs: Option<Arc<crate::tariff_view::TariffView>>,
    relations: Option<Arc<RelationsView>>,
    war: Option<Arc<crate::war_view::WarView>>,
    fleet: Option<Arc<crate::fleet_view::FleetScreen>>,
    fronts: Option<Arc<crate::fronts_view::FrontsView>>,
    control: Option<Arc<crate::war_view::ControlView>>,
    treaty_table: Option<Arc<crate::treaty_view::TableView>>,
    treaty_draft: Option<Arc<crate::treaty_view::Weighed>>,
}

/// The player's works, read again on a new month or when the queue or its order changed.
fn works_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<crate::works_view::WorksView>>,
) -> Option<Arc<crate::works_view::WorksView>> {
    let date = session.clock().date;
    let w = session.world();
    let tag = session.player()?;
    let ci = w.countries.iter().position(|(_, c)| c.tag == tag)?;
    match last {
        Some(v)
            if v.month == (date.year, date.month)
                && v.signature == crate::works_view::signature(w, ci) =>
        {
            Some(Arc::clone(v))
        }
        _ => {
            let r = rules.as_ref()?;
            let pace = monuments_pace(session, r);
            crate::works_view::read(
                w,
                tag,
                &r.catalogue,
                r.tree.as_deref(),
                date,
                &r.switches,
                pace.as_ref().map(|(kind, of)| (*kind, of.as_slice())),
            )
            .map(Arc::new)
        }
    }
}

/// The player's buildings, read again on a new month or when the works queue changed.
fn buildings_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<crate::buildings_view::BuildingsView>>,
) -> Option<Arc<crate::buildings_view::BuildingsView>> {
    let date = session.clock().date;
    let w = session.world();
    let tag = session.player()?;
    let ci = w.countries.iter().position(|(_, c)| c.tag == tag)?;
    let queue = w.econ.markets.get(ci).map_or(0, |m| m.queue.len());
    match last {
        Some(v) if v.month == (date.year, date.month) && v.queue == queue => Some(Arc::clone(v)),
        _ => {
            let r = rules.as_ref()?;
            crate::buildings_view::read(w, tag, &r.catalogue, date).map(Arc::new)
        }
    }
}

/// The player's market by good, read again on a new month.
fn goods_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<crate::goods_view::GoodsView>>,
) -> Option<Arc<crate::goods_view::GoodsView>> {
    let date = session.clock().date;
    match last {
        Some(v) if v.month == (date.year, date.month) => Some(Arc::clone(v)),
        _ => {
            let r = rules.as_ref()?;
            let tag = session.player()?;
            crate::goods_view::read(session.world(), tag, &r.catalogue, date).map(Arc::new)
        }
    }
}

/// The monuments of the player's states, read again on a new month or when one begins or ends.
fn monuments_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<crate::monuments_view::MonumentsView>>,
) -> Option<Arc<crate::monuments_view::MonumentsView>> {
    let r = rules.as_ref()?;
    let (setup, politics, tree) = (
        r.monuments.as_ref()?,
        r.politics.as_ref()?,
        r.tree.as_ref()?,
    );
    let (tag, date, w) = (session.player()?, session.clock().date, session.world());
    match last {
        Some(v)
            if v.month == (date.year, date.month)
                && v.tag == tag
                && v.signature == crate::monuments_view::signature(w) =>
        {
            Some(Arc::clone(v))
        }
        _ => crate::monuments_view::read(w, tag, setup, &r.catalogue, politics, tree, date)
            .map(Arc::new),
    }
}

/// Every state's figures, read again on a new month.
fn states_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<crate::state_view::StatesView>>,
) -> Option<Arc<crate::state_view::StatesView>> {
    let date = session.clock().date;
    match last {
        Some(v) if v.month == (date.year, date.month) => Some(Arc::clone(v)),
        _ => {
            let r = rules.as_ref()?;
            crate::state_view::read(session.world(), &r.catalogue, date, &r.switches).map(Arc::new)
        }
    }
}

/// The player's production methods, read again on a new month.
fn methods_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<crate::methods_view::MethodsView>>,
) -> Option<Arc<crate::methods_view::MethodsView>> {
    let date = session.clock().date;
    let tag = session.player()?;
    match last {
        Some(v)
            if v.month == (date.year, date.month)
                && v.tag == tag
                && v.fixed == crate::methods_view::fixed_now(session.world(), tag) =>
        {
            Some(Arc::clone(v))
        }
        _ => {
            let r = rules.as_ref()?;
            crate::methods_view::read(
                session.world(),
                tag,
                &r.catalogue,
                r.tree.as_deref(),
                date,
                r.switches.fixed_methods,
                r.switches.gradual_switches,
            )
            .map(Arc::new)
        }
    }
}

/// The player's wars, read again when the fighting changed or a week went by.
/// The player's drawn fronts, read again when they change or a week went by.
fn fronts_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<crate::fronts_view::FrontsView>>,
) -> Option<Arc<crate::fronts_view::FrontsView>> {
    let r = rules.as_ref()?;
    let setup = r.fight.as_deref()?;
    let (military, _) = r.war.as_ref()?;
    let days = session.clock().date.to_days();
    let tag = session.player()?;
    match last {
        Some(v) if crate::fronts_view::fresh(v, session.world(), tag, days) => Some(Arc::clone(v)),
        _ => crate::fronts_view::read(session.world(), tag, setup, military, days).map(Arc::new),
    }
}

fn war_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<crate::war_view::WarView>>,
) -> Option<Arc<crate::war_view::WarView>> {
    let setup = rules.as_ref()?.fight.as_deref()?;
    let days = session.clock().date.to_days();
    let w = session.world();
    match last {
        Some(v)
            if v.signature == crate::war_view::signature(w, days)
                && session.player() == Some(v.me.as_str()) =>
        {
            Some(Arc::clone(v))
        }
        _ => {
            let rules = rules.as_ref()?;
            let front = rules.war.as_ref().map(|(m, _)| &m.rules.front);
            crate::war_view::read(
                w,
                session.player()?,
                setup,
                rules.politics.as_deref(),
                front,
                rules.war.as_ref().map(|(m, _)| m.as_ref()),
                Some(&rules.catalogue),
                days,
                rules.war.as_ref().is_some_and(|(_, p)| p.depot_ammunition),
            )
            .map(|mut v| {
                // N-IA: the chance of escalation the AI weighs, on each nuclear panel.
                if let (Some(e), Some((mil, _))) = (escalation_rule(rules), rules.war.as_ref()) {
                    for p in v.wars.iter_mut().filter_map(|x| x.nuclear.as_mut()) {
                        crate::nuclear_view::add_escalation(p, w, mil, e);
                    }
                }
                // MU1: the front's ammunition, for the warning of its rationing.
                if let Some((mil, peace)) = &rules.war
                    && let Some(ci) = w.countries.iter().position(|(_, c)| c.tag == v.me)
                {
                    v.ammunition = bf_sim::war::ammunition_reading(w, mil, peace, ci)
                        .map(|r| crate::forces_view::AmmunitionLine::of(&r));
                }
                // The wars that ended since the last reading, kept to say so.
                if let Some(l) = last.as_deref().filter(|l| l.me == v.me) {
                    let d = session.clock().date;
                    v.ended = crate::war_view::ended_since(w, l, &v, (d.year, d.month, d.day));
                }
                Arc::new(v)
            })
        }
    }
}

/// The player's navy, read again when its task forces or the week changed.
fn fleet_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<crate::fleet_view::FleetScreen>>,
) -> Option<Arc<crate::fleet_view::FleetScreen>> {
    let r = rules.as_ref()?;
    let sea = r.fight.as_deref()?.sea.as_deref()?;
    let (military, _) = r.war.as_ref()?;
    let tag = session.player()?;
    let w = session.world();
    let days = session.clock().date.to_days();
    let ci = w.countries.iter().position(|(_, c)| c.tag == tag)?;
    match last {
        Some(v)
            if v.me == tag && v.signature == crate::fleet_view::signature(w, ci as u16, days) =>
        {
            Some(Arc::clone(v))
        }
        _ => crate::fleet_view::read(w, tag, sea, military, days).map(Arc::new),
    }
}

/// The control of every war, read again when it changed.
fn control_of(
    session: &Session,
    last: &Option<Arc<crate::war_view::ControlView>>,
) -> Option<Arc<crate::war_view::ControlView>> {
    let now = crate::war_view::read_control(session.world())?;
    match last {
        Some(v) if **v == now => Some(Arc::clone(v)),
        _ => Some(Arc::new(now)),
    }
}

/// Every country's trade by partner, read again on a new month.
fn trade_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<crate::trade_view::TradeView>>,
) -> Option<Arc<crate::trade_view::TradeView>> {
    let date = session.clock().date;
    let secession = rules.as_ref().is_some_and(|r| r.switches.secession_trade);
    match last {
        Some(t) if t.month == (date.year, date.month) => Some(Arc::clone(t)),
        _ => {
            let geography = rules.as_ref().and_then(|r| r.trade.as_deref());
            crate::trade_view::read(session.world(), date, secession, geography).map(Arc::new)
        }
    }
}

/// The pairs whose trade is closed, the same value while they are the same.
fn closed_trade_of(
    session: &Session,
    rules: &Rules,
    last: &Arc<Vec<(u16, u16)>>,
) -> Arc<Vec<(u16, u16)>> {
    let war = rules
        .as_ref()
        .is_some_and(|r| r.switches.war && r.switches.trade_by_pair);
    let now = crate::trade_view::closed(session.world(), war);
    if **last == now {
        Arc::clone(last)
    } else {
        Arc::new(now)
    }
}

/// The player's tariffs, read again when a week went by or the table or the rule changed.
fn tariffs_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<crate::tariff_view::TariffView>>,
) -> Option<Arc<crate::tariff_view::TariffView>> {
    let r = rules.as_ref()?;
    let src = crate::tariff_view::Sources {
        catalogue: &r.catalogue,
        politics: r.politics.as_deref(),
        duties: r.duties.as_deref(),
    };
    let (w, date) = (session.world(), session.clock().date);
    match last {
        Some(v) if crate::tariff_view::fresh(v, session.player()?, w, date, &src) => {
            Some(Arc::clone(v))
        }
        _ => crate::tariff_view::read(w, session.player()?, date, &src).map(Arc::new),
    }
}

/// 3: the months a treaty signed at the table still holds the pair after it ends; `None` with
/// `crisis_after_peace` off or without the AI's crises.
fn peace_cooldown(r: &bf_sim::game::Rules) -> Option<u32> {
    r.ai_crisis
        .as_ref()
        .filter(|s| r.switches.crisis_after_peace && s.rules.after_peace)
        .map(|s| s.rules.cooldown_months)
}

/// The player's agreements, read again when they changed or the month turned.
fn agreements_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<crate::agreements_view::AgreementsView>>,
) -> Option<Arc<crate::agreements_view::AgreementsView>> {
    let date = session.clock().date;
    let month = (date.year, date.month);
    let w = session.world();
    match last {
        Some(v)
            if v.signature == crate::agreements_view::signature(w, month)
                && session.player() == Some(v.me.as_str()) =>
        {
            Some(Arc::clone(v))
        }
        _ => {
            let negotiation = rules.as_ref().is_some_and(|r| r.switches.negotiation);
            let ai_denounce = rules.as_ref().is_some_and(|r| r.switches.ai_denounce);
            let mut v = crate::agreements_view::read(
                w,
                session.player()?,
                month,
                negotiation,
                ai_denounce,
            )?;
            // 3: how long a treaty signed at the table holds the pair after it ends.
            v.peace_holds = rules.as_ref().and_then(peace_cooldown);
            // AL6: what denouncing a clause of caps by type is worth, a year of breaches.
            v.arms_value = rules
                .as_ref()
                .filter(|r| r.switches.arms_by_type)
                .and_then(|r| r.arms.as_deref())
                .and_then(|a| {
                    let ci = w.countries.iter().position(|(_, c)| c.tag == v.me)?;
                    let gdp = w.econ.markets.get(ci)?.gdp_last_year.to_f64_lossy();
                    Some(gdp * f64::from(a.breach_per_mille) * 12.0 / 1000.0)
                });
            Some(Arc::new(v))
        }
    }
}

/// What the monthly views read besides the session: the scenario's treaties (for the blocs)
/// and the country the influence lens looks at.
#[derive(Default)]
pub struct Extras {
    pub diplomacy: Option<Arc<bf_sim::diplomacy::DiplomacyFile>>,
    pub focus: Option<String>,
    /// The demand being drafted: target and proposal.
    pub draft: Option<(String, bf_sim::treaty::Proposal)>,
    /// The proposal being drafted on the negotiation table: the other party and the proposal.
    pub treaty_draft: Option<(String, bf_sim::treaty::Proposal)>,
    /// What the relations' measures need, with the switch `relations`: the setup and the
    /// communities' table.
    pub relations: Option<RelationsInput>,
}

/// The fixed inputs of `bf_sim::relations::measure`.
pub type RelationsInput = Arc<(
    bf_sim::relations::RelationsSetup,
    Option<Arc<bf_sim::demography::communities::CommunityTable>>,
)>;

/// The relations' measures of a month (`bf_sim::relations`), with the weights of their terms.
#[derive(Debug)]
pub struct RelationsView {
    pub month: (i32, u8),
    /// The yearly history reaches back to the year the trend is measured from.
    pub trend_known: bool,
    pub measures: bf_sim::relations::Relations,
    pub weights: bf_sim::relations::Weights,
    /// The countries' tags, in the simulation's order (the measures' indices).
    pub tags: Vec<String>,
    /// The AI's military budget of each country (switch `ai_budget`); for the player's, what the
    /// AI would fix.
    pub budget: Vec<bf_sim::war::budget::Plan>,
    /// The peace and war ceilings of the AI's budget, per mille of GDP.
    pub budget_rule: (u32, u32),
    /// NB1: the grievances of neutrals against blockaders (switch `blockade_grievance`), and the
    /// share lost a month without a cut, per mille.
    pub grievances: Vec<bf_sim::war::grievance::Grievance>,
    pub grievance_decay: Option<u32>,
    /// MF5b (switch `merchant_grievance`): the tonnes of each neutral's merchant ships the
    /// raiders sink this month, by (neutral, raider), and the grievance each thousand tonnes
    /// adds; `None` off.
    pub sunk: Vec<((u16, u16), u64)>,
    pub sunk_per_kilotonne: Option<u32>,
    /// IA15: each country's drive to rearm (switch `ai_mobilise`; for the player's, what the AI
    /// would read), and the rule's thresholds.
    pub drive: Vec<Drive>,
    pub drive_rule: Option<bf_sim::war::mobilise::MobiliseRule>,
    /// FN18: the revisionist movement the lost territory feeds (switch `lost_territory`).
    pub revisionism: Option<Revisionism>,
    /// FN17 (switch `threat_orders`): the share of the year's room each AI country would turn
    /// into ships and aircraft in January, and the rule (`threat_share`, the IA5 peace ceiling).
    pub orders: Vec<OrdersShare>,
    pub orders_rule: Option<(u32, u32)>,
    /// FN8 (switch `war_memory`): what each country remembers of its wars against another.
    pub memories: Vec<bf_sim::war::memory::Memory>,
    /// The player's country when read.
    pub me: Option<String>,
    /// H4: every casus belli the player holds, by target; without the switch, the breaches.
    pub causes: Vec<(u16, crate::crisis_view::CauseLine)>,
    /// H4: the others' grudge against each country, 0 to 1000; empty while none is kept.
    pub grudge: Vec<u16>,
    /// 3 (switch `crisis_after_peace`): the countries whose AI opens no crisis against the
    /// player, with the last month it holds; `None` while the treaty is in force.
    pub peace: Vec<(u16, Option<(i32, u8)>)>,
}

/// IA15 and FN21: one country's drive to rearm, per mille, as the AI reads it in January.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drive {
    pub country: u16,
    pub total: u32,
    /// FN21 (switch `revisionist_drive`): the part the revisionist movement adds.
    pub revisionist: Option<u32>,
    pub at_war: bool,
}

/// FN18: the `revisionism` movement: its cause (measure message id, bound) and its state by
/// country.
#[derive(Clone, Debug)]
pub struct Revisionism {
    pub cause: Vec<(String, bf_sim::politics::Bound)>,
    pub states: Vec<bf_sim::polity::MovementState>,
}

/// FN17: one AI country's orders of ships and aircraft by the threat ratio, as the January
/// step reads them (`war::system`, `ai_orders::AiOrderRule::share_of`).
#[derive(Clone, Debug, PartialEq)]
pub struct OrdersShare {
    pub country: u16,
    pub share: crate::orders_view::ThreatShare,
}

/// FN17: the orders' share of each country without a player, with `threat_orders` on.
fn orders_of(r: &bf_sim::game::Rules, world: &bf_sim::game::GameWorld) -> Vec<OrdersShare> {
    use laplace_schelling::Fixed;
    let Some((mil, peace)) = &r.war else {
        return Vec::new();
    };
    let Some(rule) = peace.ai_orders.as_ref().filter(|o| o.by_threat.is_some()) else {
        return Vec::new();
    };
    let player = world
        .countries
        .iter()
        .position(|(id, _)| Some(id) == world.player);
    (0..world.countries.len())
        .filter(|&ci| Some(ci) != player)
        .filter_map(|ci| {
            let m = world.econ.markets.get(ci)?;
            let c = world.war.countries.get(ci)?;
            if c.mobilized {
                return None;
            }
            let combat = r.fight.is_some() && bf_sim::war::budget::at_war(world, ci);
            let (needs, _) =
                bf_sim::war::system::needs_of(mil, peace, c, combat, Some((world, ci)));
            let price: Fixed = needs.iter().map(|(g, q)| *q * m.price[*g as usize]).sum();
            let room = bf_sim::econ::public::military_room(m, &r.catalogue) - price;
            Some(OrdersShare {
                country: ci as u16,
                share: crate::orders_view::threat_share(rule, room, m.gdp_last_year)?,
            })
        })
        .collect()
}

impl PartialEq for RelationsView {
    fn eq(&self, other: &Self) -> bool {
        self.month == other.month
            && self.measures.countries == other.measures.countries
            && self.measures.pairs == other.measures.pairs
            && self.me == other.me
            && self.causes == other.causes
            && self.grudge == other.grudge
            && self.peace == other.peace
    }
}

/// The relations' measures, read again on a new month.
fn relations_of(
    session: &Session,
    rules: &Rules,
    extras: &Extras,
    last: &Option<Arc<RelationsView>>,
) -> Option<Arc<RelationsView>> {
    let date = session.clock().date;
    match last {
        Some(v) if v.month == (date.year, date.month) && v.me.as_deref() == session.player() => {
            Some(Arc::clone(v))
        }
        _ => {
            let r = rules.as_ref()?;
            let input = extras.relations.as_deref()?;
            let (setup, table) = input;
            let measures = bf_sim::relations::measure(
                setup,
                &r.catalogue,
                session.world(),
                table.as_deref(),
                date.year,
            );
            let budget = match (&r.ai_budget, &r.war) {
                (Some(b), Some((mil, peace))) => bf_sim::war::budget::plans_from(
                    &b.rule,
                    mil,
                    peace,
                    &r.catalogue,
                    r.fight.is_some(),
                    session.world(),
                    &measures,
                    false,
                ),
                _ => Vec::new(),
            };
            let world = session.world();
            let drive = match (&r.ai_mobilise, &r.war) {
                (Some(s), Some((mil, peace))) => (0..world.countries.len())
                    .filter_map(|ci| {
                        let total =
                            s.drive(mil, peace, &r.catalogue, world, ci, r.fight.is_some())?;
                        Some(Drive {
                            country: ci as u16,
                            total,
                            revisionist: s.revisionism.map(|_| s.revisionist(world, ci).min(total)),
                            at_war: bf_sim::war::budget::at_war(world, ci),
                        })
                    })
                    .collect(),
                _ => Vec::new(),
            };
            let revisionism = r
                .lost_territory
                .as_ref()
                .and(r.politics.as_deref())
                .and_then(|p| {
                    let k = p.movement("revisionism")?;
                    let kind = p.movements.get(k)?;
                    Some(Revisionism {
                        cause: kind
                            .cause
                            .iter()
                            .map(|&(m, b)| (crate::journal::measure_key(m), b))
                            .collect(),
                        states: world
                            .politics
                            .movements
                            .iter()
                            .map(|c| c.get(k).copied().unwrap_or_default())
                            .collect(),
                    })
                });
            let years = || session.world().econ.history.iter().map(|h| h.year);
            Some(Arc::new(RelationsView {
                month: (date.year, date.month),
                trend_known: years()
                    .max()
                    .is_some_and(|y| years().any(|h| h == y - setup.rules.trend_years)),
                measures,
                budget,
                drive,
                drive_rule: r.ai_mobilise.as_ref().map(|s| s.rule.clone()),
                revisionism,
                budget_rule: r
                    .ai_budget
                    .as_ref()
                    .map_or((0, 0), |b| (b.rule.peace_cap, b.rule.war_cap)),
                weights: setup.rules.weights,
                grievances: session.world().grievance.pairs.clone(),
                memories: session.world().war_memory.pairs.clone(),
                me: session.player().map(str::to_owned),
                causes: session.player().map_or_else(Vec::new, |me| {
                    crate::crisis_view::causes(session.world(), r.casus_belli.as_deref(), date, me)
                }),
                grudge: session.world().casus_belli.grudge.clone(),
                peace: match (session.player(), peace_cooldown(r)) {
                    (Some(me), Some(months)) => {
                        crate::agreements_view::held_pairs(session.world(), me, date, months)
                    }
                    _ => Vec::new(),
                },
                grievance_decay: r.grievance.as_ref().map(|g| g.decay),
                sunk: match (
                    r.grievance.as_ref().and_then(|g| g.sunk.as_ref()),
                    r.war.as_ref(),
                ) {
                    (Some(k), Some((mil, _))) => {
                        bf_sim::war::grievance::sunk(k, mil, session.world())
                            .into_iter()
                            .collect()
                    }
                    _ => Vec::new(),
                },
                sunk_per_kilotonne: r
                    .grievance
                    .as_ref()
                    .and_then(|g| g.sunk.as_ref())
                    .map(|k| k.per_kilotonne),
                orders: orders_of(r, session.world()),
                orders_rule: r.war.as_ref().and_then(|(_, p)| {
                    let o = p.ai_orders.as_ref()?;
                    Some((o.threat_share, o.by_threat?))
                }),
                tags: session
                    .world()
                    .countries
                    .iter()
                    .map(|(_, c)| c.tag.clone())
                    .collect(),
            }))
        }
    }
}

/// The clause catalogue of the negotiation table, with the `negotiation` rule on.
fn table_catalogue(rules: &Rules) -> Option<&bf_sim::treaty::ClauseCatalogue> {
    let r = rules.as_ref()?;
    if !r.switches.negotiation {
        return None;
    }
    r.treaties.as_ref()?.clauses.as_deref()
}

/// The player's negotiation table, read again when it changed or a week went by.
fn treaty_table_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<crate::treaty_view::TableView>>,
) -> Option<Arc<crate::treaty_view::TableView>> {
    let cat = table_catalogue(rules)?;
    let date = session.clock().date;
    match last {
        Some(v)
            if v.signature == crate::treaty_view::signature(session.world(), date)
                && session.player() == Some(v.me.as_str()) =>
        {
            Some(Arc::clone(v))
        }
        _ => {
            // FN9: the war's end in the account, zero with `coalition_peace` off.
            let end_years = rules
                .as_ref()
                .and_then(|r| r.fight.as_ref())
                .and_then(|f| f.conduct.as_ref())
                .map_or(0, |c| c.rules.support.end_years);
            crate::treaty_view::read(session.world(), session.player()?, cat, date, end_years)
                .map(Arc::new)
        }
    }
}

/// The draft on the table, weighed again when the draft or the table changed.
fn treaty_draft_of(
    session: &Session,
    rules: &Rules,
    extras: &Extras,
    table: &Option<Arc<crate::treaty_view::TableView>>,
    last: &Monthly,
) -> Option<Arc<crate::treaty_view::Weighed>> {
    let (other, proposal) = extras.treaty_draft.as_ref()?;
    let cat = table_catalogue(rules)?;
    if let (Some(v), Some(t), Some(lt)) = (&last.treaty_draft, table, &last.treaty_table)
        && v.other == *other
        && v.proposal == *proposal
        && t.signature == lt.signature
    {
        return Some(Arc::clone(v));
    }
    let me = session.player()?;
    Some(Arc::new(crate::treaty_view::weigh(
        session.world(),
        cat,
        me,
        other,
        proposal,
        true,
    )))
}

/// The player's crises, read again when the conflicts changed since `last`.
fn crises_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<crate::crisis_view::CrisisView>>,
) -> Option<Arc<crate::crisis_view::CrisisView>> {
    let r = rules.as_ref()?;
    let setup = r.crisis.as_deref()?;
    let sig = crate::crisis_view::signature(session.world());
    match last {
        Some(v) if v.signature == sig && session.player() == Some(v.me.as_str()) => {
            Some(Arc::clone(v))
        }
        _ => crate::crisis_view::read(
            session.world(),
            session.player()?,
            Some(setup),
            r.war.as_ref().map(|(m, _)| m.as_ref()),
        )
        .map(|mut v| {
            // IA13 and FN12: how the AI reads each crisis.
            if let Some(s) = r.ai_crisis.as_deref() {
                crate::crisis_view::add_reach(
                    &mut v,
                    session.world(),
                    s,
                    session.clock().date.year,
                );
            }
            // N-IA: the chance of escalation the AI weighs, on each nuclear panel.
            if let (Some(e), Some((mil, _))) = (escalation_rule(r), r.war.as_ref()) {
                for p in v.crises.iter_mut().filter_map(|k| k.nuclear.as_mut()) {
                    crate::nuclear_view::add_escalation(p, session.world(), mil, e);
                }
            }
            Arc::new(v)
        }),
    }
}

/// N-IA (`Switches::ai_deterrence`): the AI's escalation rule, from the crisis's or the joining's
/// setup; `None` off.
fn escalation_rule(r: &bf_sim::game::Rules) -> Option<bf_sim::shadow::EscalationRules> {
    r.ai_crisis
        .as_deref()
        .or(r.ai_join.as_deref())
        .and_then(|s| s.rules.escalation)
}

/// The draft's weighing, again when the draft or the conflicts changed.
fn draft_of(
    session: &Session,
    rules: &Rules,
    extras: &Extras,
    last: &Option<Arc<crate::crisis_view::DraftWeighing>>,
) -> Option<Arc<crate::crisis_view::DraftWeighing>> {
    let (target, demand) = extras.draft.as_ref()?;
    if let Some(v) = last
        && v.target == *target
        && v.demand == *demand
    {
        return Some(Arc::clone(v));
    }
    let r = rules.as_ref()?;
    crate::crisis_view::weigh_draft(
        session.world(),
        session.player()?,
        r.crisis.as_deref(),
        r.war.as_ref().map(|(m, _)| m.as_ref()),
        r.casus_belli.as_deref(),
        target,
        demand,
    )
    .map(|mut w| {
        if w.source.is_some() {
            let world = session.world();
            let me = session.player().unwrap_or_default();
            let date = session.clock().date;
            let to = world.countries.iter().position(|(_, c)| c.tag == *target);
            w.causes = crate::crisis_view::causes(world, r.casus_belli.as_deref(), date, me)
                .into_iter()
                .filter(|(t, _)| Some(usize::from(*t)) == to)
                .map(|(_, c)| c)
                .collect();
        }
        Arc::new(w)
    })
}

/// The influence around the lens's country: the player's own view when it is the player.
fn lens_influence_of(
    session: &Session,
    rules: &Rules,
    focus: Option<&str>,
    player: &Option<Arc<crate::influence_view::InfluenceView>>,
    last: &Option<Arc<crate::influence_view::InfluenceView>>,
) -> Option<Arc<crate::influence_view::InfluenceView>> {
    let focus = focus?;
    let date = session.clock().date;
    for v in [player, last].into_iter().flatten() {
        if v.month == (date.year, date.month) && v.tag == focus {
            return Some(Arc::clone(v));
        }
    }
    crate::influence_view::read(
        session.world(),
        rules.as_ref().and_then(|r| r.influence.as_deref()),
        Some(focus),
        date,
    )
    .map(Arc::new)
}

/// The blocs, read again when the month or the borders changed since `last`.
fn blocs_of(
    session: &Session,
    rules: &Rules,
    extras: &Extras,
    last: &Option<Arc<crate::blocs_view::BlocsView>>,
) -> Option<Arc<crate::blocs_view::BlocsView>> {
    let date = session.clock().date;
    let changes = session.world().borders.changes.len();
    match last {
        Some(b) if b.month == (date.year, date.month) && b.changes == changes => {
            Some(Arc::clone(b))
        }
        _ => {
            let borders = rules.as_ref()?.borders.as_deref()?;
            let diplomacy = extras.diplomacy.as_deref()?;
            Some(Arc::new(crate::blocs_view::read(
                session.world(),
                diplomacy,
                borders,
                date,
            )))
        }
    }
}

/// The owners, read again only when a border operation ran since `last`.
fn owners_of(
    session: &Session,
    rules: &Rules,
    last: &Option<Arc<bf_sim::borders::op::OwnersView>>,
) -> Option<Arc<bf_sim::borders::op::OwnersView>> {
    let changes = session.world().borders.changes.len();
    match last {
        Some(o) if o.changes == changes => Some(Arc::clone(o)),
        _ => {
            let b = rules.as_ref()?.borders.as_ref()?;
            Some(Arc::new(bf_sim::borders::op::OwnersView::read(
                session.world(),
                b,
            )))
        }
    }
}

impl Monthly {
    fn read(session: &Session, rules: &Rules, extras: &Extras, last: &Monthly) -> Self {
        let influence = influence_of(session, rules, &last.influence);
        let treaty_table = treaty_table_of(session, rules, &last.treaty_table);
        let forces = forces_of(session, rules, &last.forces);
        let levels = forces.as_ref().and_then(|f| f.levels.as_ref());
        let journal = journal_of(session, rules, &last.journal).map(|j| j.with_levels(levels));
        Self {
            treaty_draft: treaty_draft_of(session, rules, extras, &treaty_table, last),
            treaty_table,
            lens_influence: lens_influence_of(
                session,
                rules,
                extras.focus.as_deref(),
                &influence,
                &last.lens_influence,
            ),
            blocs: blocs_of(session, rules, extras, &last.blocs),
            crises: crises_of(session, rules, &last.crises),
            crisis_draft: draft_of(session, rules, extras, &last.crisis_draft),
            works: works_of(session, rules, &last.works),
            buildings: buildings_of(session, rules, &last.buildings),
            goods: goods_of(session, rules, &last.goods),
            states: states_of(session, rules, &last.states),
            monuments: monuments_of(session, rules, &last.monuments),
            methods: methods_of(session, rules, &last.methods),
            agreements: agreements_of(session, rules, &last.agreements),
            trade: trade_of(session, rules, &last.trade),
            closed_trade: closed_trade_of(session, rules, &last.closed_trade),
            tariffs: tariffs_of(session, rules, &last.tariffs),
            relations: relations_of(session, rules, extras, &last.relations),
            war: war_of(session, rules, &last.war),
            fleet: fleet_of(session, rules, &last.fleet),
            fronts: fronts_of(session, rules, &last.fronts),
            control: control_of(session, &last.control),
            figures: figures_of(session, rules, &last.figures),
            journal,
            population: population_of(session, rules, &last.population),
            demands: demands_of(session, rules, &last.demands),
            history: history_of(session, rules, &last.history),
            status: status_of(session, rules, &last.status),
            ledger: ledger_of(session, &last.ledger),
            influence,
            owners: owners_of(session, rules, &last.owners),
            liberation: liberation_of(session, rules, &last.liberation),
            forces,
        }
    }
}

fn snapshot_of(
    session: &Session,
    paused: bool,
    speed: u8,
    hash: String,
    monthly: Monthly,
    rules: &Rules,
) -> Snapshot {
    Snapshot {
        date: session.clock().date,
        tick: session.clock().tick,
        paused,
        speed,
        hash,
        player: session.player().map(str::to_owned),
        research: research_view(session, rules),
        local: Arc::new(local_view(session)),
        figures: monthly.figures,
        journal: monthly.journal,
        population: monthly.population,
        demands: monthly.demands,
        history: monthly.history,
        status: monthly.status,
        ledger: monthly.ledger,
        influence: monthly.influence,
        owners: monthly.owners,
        liberation: monthly.liberation,
        forces: monthly.forces,
        lens_influence: monthly.lens_influence,
        blocs: monthly.blocs,
        crises: monthly.crises,
        crisis_draft: monthly.crisis_draft,
        works: monthly.works,
        buildings: monthly.buildings,
        goods: monthly.goods,
        states: monthly.states,
        monuments: monthly.monuments,
        methods: monthly.methods,
        agreements: monthly.agreements,
        trade: monthly.trade,
        closed_trade: monthly.closed_trade,
        tariffs: monthly.tariffs,
        relations: monthly.relations,
        war: monthly.war,
        fleet: monthly.fleet,
        fronts: monthly.fronts,
        control: monthly.control,
        treaty_table: monthly.treaty_table,
        treaty_draft: monthly.treaty_draft,
        gold_map: crate::gold_view::map(
            session.world(),
            rules.as_ref().and_then(|r| r.gold.as_deref()),
        )
        .map(Arc::new),
        government: crate::government::read(
            session.world(),
            session.player(),
            session.clock().date,
            rules.as_ref().and_then(|r| r.catalogue.research),
            rules.as_ref().and_then(|r| {
                let price = r
                    .catalogue
                    .goods
                    .iter()
                    .find(|g| g.key == "schooling")
                    .map_or(0.0, |g| g.base_price.to_f64_lossy());
                r.education.as_deref().map(|e| (e, price))
            }),
        )
        .map(|mut g| {
            // The purchases' view needs the catalogue, which the government's reading has not.
            g.purchases = purchases_of(session, rules);
            let w = session.world();
            g.gold = session
                .player()
                .and_then(|t| w.countries.iter().position(|(_, c)| c.tag == t))
                .and_then(|ci| {
                    let r = rules.as_ref()?;
                    crate::gold_view::read(w, ci, r.gold.as_deref(), r.capital.as_deref())
                });
            g.folders = rules.as_ref().is_some_and(|r| r.switches.folder_delegation);
            g.folder = session
                .player()
                .filter(|_| g.folders)
                .and_then(|t| w.countries.iter().position(|(_, c)| c.tag == t))
                .map(|ci| {
                    let moves = rules.as_ref().map_or_else(Default::default, |r| {
                        let units = r.war.as_ref().map(|(m, _)| m.as_ref());
                        let january = r.war.as_ref().is_some_and(|(_, p)| p.ai_orders.is_some());
                        crate::folder_view::Moves {
                            points: r.pressure.is_some(),
                            military: r.ai_budget.is_some(),
                            war_cap: r.ai_budget.as_ref().map(|b| b.rule.war_deficit),
                            levels: r
                                .war
                                .as_ref()
                                .is_some_and(|(_, p)| p.mobilization.is_some()),
                            orders: january && r.fight.is_some(),
                            units,
                            service: r.ai_mobilise.is_some()
                                && r.war
                                    .as_ref()
                                    .is_some_and(|(_, p)| p.reserve_cohorts.is_some()),
                            laws: r.politics.as_deref(),
                        }
                    });
                    crate::folder_view::read(w, ci, moves)
                });
            let rate_fixed = g.rate_fixed().is_some();
            if let Some(gold) = &mut g.gold {
                gold.folders = g.folders;
                gold.rate_fixed = rate_fixed;
            }
            g.admin = session
                .player()
                .and_then(|t| w.countries.iter().position(|(_, c)| c.tag == t))
                .and_then(|ci| {
                    let r = rules.as_ref();
                    crate::government::admin_line(
                        w,
                        ci,
                        r.and_then(|r| r.admin.as_deref()),
                        r.and_then(|r| r.tree.as_deref()),
                    )
                });
            g.propaganda = session
                .player()
                .and_then(|t| w.countries.iter().position(|(_, c)| c.tag == t))
                .and_then(|ci| {
                    let r = rules.as_ref()?;
                    crate::propaganda_view::read(
                        w,
                        ci,
                        r.media.as_deref(),
                        r.switches.media && r.switches.media_effects,
                    )
                });
            g.war_economy = session
                .player()
                .and_then(|t| w.countries.iter().position(|(_, c)| c.tag == t))
                .and_then(|ci| {
                    let r = rules.as_ref()?;
                    crate::war_economy_view::read(w, &r.catalogue, ci, r.war_economy.as_deref())
                });
            g.private_debt = session
                .player()
                .and_then(|t| w.countries.iter().position(|(_, c)| c.tag == t))
                .and_then(|ci| {
                    let r = rules.as_ref()?;
                    crate::private_debt_view::read(w, ci, r.private_debt.as_deref())
                });
            g.confidence = session
                .player()
                .and_then(|t| w.countries.iter().position(|(_, c)| c.tag == t))
                .and_then(|ci| {
                    let r = rules.as_ref()?;
                    let mut v = crate::confidence_view::read(w, ci, r.confidence.as_deref())?;
                    v.deadband = r
                        .confidence
                        .as_deref()
                        .filter(|_| r.switches.confidence_deadband)
                        .map(|c| c.deadband);
                    v.pull = r.switches.contagion_pull;
                    if let Some(rule) = r.confidence.as_deref() {
                        v.sources = crate::confidence_view::contagion_sources(w, ci, rule, v.pull);
                    }
                    Some(v)
                });
            g.mood = session
                .player()
                .and_then(|t| w.countries.iter().position(|(_, c)| c.tag == t))
                .and_then(|ci| crate::mood_view::read(w, ci, rules.as_ref()?.shares.as_deref()));
            g.foreign_capital = session
                .player()
                .and_then(|t| w.countries.iter().position(|(_, c)| c.tag == t))
                .and_then(|ci| {
                    let s = &rules.as_ref()?.switches;
                    crate::foreign_capital_view::read(w, ci, session.clock().date.year, s)
                });
            g
        })
        .map(Arc::new),
        laws: crate::laws_view::Live::read(session.world(), session.player())
            .map(|l| l.on(session.world(), session.clock().date))
            .map(Arc::new),
    }
}

/// The player's purchases lever (D3), read with the government's view.
fn purchases_of(session: &Session, rules: &Rules) -> Option<bf_sim::econ::levers::PurchasesView> {
    let w = session.world();
    let tag = session.player()?;
    let ci = w.countries.iter().position(|(_, c)| c.tag == tag)?;
    let m = w.econ.markets.get(ci)?;
    Some(bf_sim::econ::levers::purchases_view(
        m,
        &rules.as_ref()?.catalogue,
    ))
}

fn local_view(session: &Session) -> Vec<[f32; 2]> {
    let regions = &session.world().econ.regions;
    let n = regions
        .iter()
        .map(|r| usize::from(r.state))
        .max()
        .unwrap_or(0);
    let mut out = vec![[-1.0f32; 2]; n];
    for r in regions {
        let Some(slot) = usize::from(r.state)
            .checked_sub(1)
            .and_then(|i| out.get_mut(i))
        else {
            continue;
        };
        for (k, l) in r.local.iter().take(2).enumerate() {
            slot[k] = if l.demand > laplace_schelling::Fixed::ZERO {
                l.buy.to_f64_lossy() as f32
            } else {
                1.0
            };
        }
    }
    out
}

impl SimHandle {
    pub fn start(
        session: Session,
        rules: Rules,
        extras: Extras,
        repaint: impl Fn() + Send + 'static,
    ) -> Self {
        let monthly = Monthly::read(&session, &rules, &extras, &Monthly::default());
        let hash = short(&session.state_hash());
        let snapshot = Arc::new(Mutex::new(snapshot_of(
            &session,
            true,
            2,
            hash,
            monthly.clone(),
            &rules,
        )));
        let (tx, rx) = channel();
        let answered = Arc::new(AtomicU64::new(0));
        let shown = (Arc::clone(&snapshot), Arc::clone(&answered));
        std::thread::Builder::new()
            .name("simulation".into())
            .spawn(move || run(session, rules, extras, monthly, rx, shown, repaint))
            .expect("spawn simulation thread");
        Self {
            commands: tx,
            snapshot,
            sent: AtomicU64::new(0),
            answered,
        }
    }

    /// Whether the snapshot shows every command sent so far: what a test waits for, instead of
    /// a time that depends on how busy the machine is.
    pub fn settled(&self) -> bool {
        self.answered.load(Ordering::Acquire) >= self.sent.load(Ordering::Relaxed)
    }

    pub fn snapshot(&self) -> Snapshot {
        self.snapshot
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn send(&self, command: Command) {
        self.sent.fetch_add(1, Ordering::Relaxed);
        let _ = self.commands.send(command);
    }

    /// Asks the simulation thread to write a save and waits for it.
    pub fn save(&self, path: PathBuf, label: String) -> Result<(), String> {
        self.save_later(path, label)
            .recv_timeout(Duration::from_secs(30))
            .map_err(|e| e.to_string())?
    }

    /// Asks the simulation thread to write a save; the answer comes on the returned channel, so
    /// the interface keeps drawing meanwhile.
    pub fn save_later(&self, path: PathBuf, label: String) -> Receiver<Result<(), String>> {
        self.save_to(path, Vec::new(), label)
    }

    /// [`Self::save_later`] writing the same save to `path` and to each of `copies`: the world is
    /// serialised once.
    pub fn save_to(
        &self,
        path: PathBuf,
        copies: Vec<PathBuf>,
        label: String,
    ) -> Receiver<Result<(), String>> {
        let (reply, answer) = channel();
        self.send(Command::Save {
            path,
            copies,
            label,
            reply,
        });
        answer
    }
}

fn write_save(session: &Session, paths: &[&std::path::Path], label: &str) -> Result<(), String> {
    let bytes = session
        .save(crate::saves::GAME_VERSION, label)
        .map_err(|e| e.to_string())?;
    for path in paths {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, &bytes).map_err(|e| e.to_string())?;
        std::fs::rename(tmp, path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// The loop's state that commands change.
struct Control {
    /// Commands applied since the start.
    applied: u64,
    paused: bool,
    speed: u8,
    /// A command changed what the interface shows.
    changed: bool,
    /// The played country changed: the monthly views are read again now.
    reread: bool,
    /// The influence lens's country, as the last `LensFocus` set it.
    focus: Option<String>,
    /// The demand being drafted, as the last `CrisisDraft` set it.
    draft: Option<(String, bf_sim::treaty::Proposal)>,
    /// The proposal on the negotiation table, as the last `TreatyDraft` set it.
    treaty_draft: Option<(String, bf_sim::treaty::Proposal)>,
}

/// Applies one command.
fn apply(session: &mut Session, ctl: &mut Control, command: Command) {
    ctl.applied += 1;
    match command {
        Command::SetPaused(p) => {
            ctl.paused = p;
            ctl.changed = true;
        }
        Command::SetSpeed(s) => {
            ctl.speed = s.clamp(1, 5);
            ctl.changed = true;
        }
        Command::CrisisDraft(d) => {
            if ctl.draft != d {
                ctl.draft = d;
                ctl.changed = true;
            }
        }
        Command::TreatyDraft(d) => {
            if ctl.treaty_draft != d {
                ctl.treaty_draft = d;
                ctl.changed = true;
            }
        }
        Command::LensFocus(tag) => {
            if ctl.focus != tag {
                ctl.focus = tag;
                ctl.changed = true;
            }
        }
        // Holds at once, even paused (`Session::submit_as`): every view is read again and a
        // snapshot goes out now, so the screen shows the decision in the next frame.
        Command::Issue(c) => {
            session.submit(c);
            ctl.reread = true;
            ctl.changed = true;
        }
        Command::Save {
            path,
            copies,
            label,
            reply,
        } => {
            let paths: Vec<&std::path::Path> = std::iter::once(path.as_path())
                .chain(copies.iter().map(PathBuf::as_path))
                .collect();
            let _ = reply.send(write_save(session, &paths, &label));
        }
    }
}

/// Applies every command waiting; `false` when the interface is gone.
fn drain(session: &mut Session, ctl: &mut Control, rx: &Receiver<Command>) -> bool {
    loop {
        match rx.try_recv() {
            Ok(c) => apply(session, ctl, c),
            Err(std::sync::mpsc::TryRecvError::Empty) => return true,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => return false,
        }
    }
}

fn run(
    mut session: Session,
    rules: Rules,
    mut extras: Extras,
    mut monthly: Monthly,
    rx: Receiver<Command>,
    (shared, answered): (Arc<Mutex<Snapshot>>, Arc<AtomicU64>),
    repaint: impl Fn(),
) {
    let mut ctl = Control {
        applied: 0,
        paused: true,
        speed: 2,
        changed: false,
        reread: false,
        focus: extras.focus.clone(),
        draft: extras.draft.clone(),
        treaty_draft: extras.treaty_draft.clone(),
    };
    // The hash shown, and the tick it belongs to: computed only when a snapshot shows a new
    // one (on pause, and on the first of the month).
    let mut hash = shared
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .hash
        .clone();
    let mut hash_tick = session.clock().tick;
    let mut debt = 0.0f64;
    let mut last = Instant::now();
    loop {
        let timeout = if ctl.paused {
            Duration::from_millis(250)
        } else {
            Duration::from_millis(8)
        };
        ctl.changed = false;
        match rx.recv_timeout(timeout) {
            Ok(c) => apply(&mut session, &mut ctl, c),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
        }
        if !drain(&mut session, &mut ctl, &rx) {
            return;
        }
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f64();
        last = now;
        let mut month_turned = false;
        if ctl.paused {
            debt = 0.0;
        } else {
            debt = (debt + dt * DAYS_PER_SECOND[(ctl.speed - 1) as usize]).min(MAX_DEBT_DAYS);
            let batch = Instant::now();
            while debt >= 1.0 && !ctl.paused && batch.elapsed() < BATCH_BUDGET {
                session.sim.step();
                debt -= 1.0;
                ctl.changed = true;
                month_turned |= session.clock().date.day == 1;
                if !drain(&mut session, &mut ctl, &rx) {
                    return;
                }
            }
        }
        if ctl.changed {
            let tick = session.clock().tick;
            let reread = std::mem::take(&mut ctl.reread);
            // A command changes the world without a tick: its hash too.
            if (ctl.paused || month_turned) && (tick != hash_tick || reread) {
                hash = short(&session.state_hash());
                hash_tick = tick;
            }
            if reread {
                monthly = Monthly::default();
            }
            extras.focus.clone_from(&ctl.focus);
            extras.draft.clone_from(&ctl.draft);
            extras.treaty_draft.clone_from(&ctl.treaty_draft);
            monthly = Monthly::read(&session, &rules, &extras, &monthly);
            let snap = snapshot_of(
                &session,
                ctl.paused,
                ctl.speed,
                hash.clone(),
                monthly.clone(),
                &rules,
            );
            *shared.lock().unwrap_or_else(|e| e.into_inner()) = snap;
            repaint();
        }
        // After the snapshot: who sees the count sees what the commands did.
        answered.store(ctl.applied, Ordering::Release);
    }
}
