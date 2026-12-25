//! What the folders of the player's government propose and did (`bf_sim::delegation`,
//! `folder_delegation`, docs/delegation.pt-BR.md), for the government's trade tab and the
//! Agendas: countries by tag, ready to be named.

use bf_sim::delegation::{Delegation, Lever, Motive, RareAct};
use bf_sim::game::GameWorld;
use bf_sim::politics::Politics;
use bf_sim::war::{Domain, Military};

/// An act a folder asks the player to sign.
#[derive(Clone, Debug, PartialEq)]
pub struct OfferLine {
    pub act: RareAct,
    /// The country it falls on; `None` for what falls on none.
    pub target: Option<String>,
    /// The law it asks for, by key.
    pub law: Option<String>,
    pub motive: Motive,
    pub since: (i32, u8),
}

impl OfferLine {
    /// A stable name of the act, for the screen and its keys.
    pub fn id(&self) -> String {
        let of = |kind: &str| format!("{kind}.{}", self.target.as_deref().unwrap_or_default());
        match self.act {
            RareAct::Embargo { .. } => of("embargo"),
            RareAct::LiftEmbargo { .. } => of("lift"),
            RareAct::Devalue => "devalue".to_owned(),
            RareAct::NuclearProgramme { .. } => "programme".to_owned(),
            RareAct::ConscriptionLaw { law } => format!("law.{law}"),
        }
    }
}

/// A partner's points moved by the trade folder, in thousandths.
#[derive(Clone, Debug, PartialEq)]
pub struct PointsMove {
    pub partner: String,
    pub from: i32,
    pub to: i32,
    pub motive: Motive,
    pub when: (i32, u8),
}

/// What the defence folder moved.
#[derive(Clone, Debug, PartialEq)]
pub enum DefenceChange {
    /// The military share of the state's purchases, in thousandths.
    Share { from: i32, to: i32 },
    /// Elements of a type of unit ordered in January.
    Ordered {
        unit: String,
        domain: Domain,
        elements: i32,
    },
    /// The months of service.
    Service { from: i32, to: i32 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct DefenceMove {
    pub change: DefenceChange,
    pub motive: Motive,
    pub when: (i32, u8),
}

/// What the treasury folder moved, per mille: of GDP a year, or of the purchases of the rule.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TreasuryChange {
    Cap { from: i32, to: i32 },
    Purchases { from: i32, to: i32 },
}

/// A move of the treasury folder.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TreasuryMove {
    pub change: TreasuryChange,
    pub motive: Motive,
    pub when: (i32, u8),
}

/// Which levers the folders move by themselves, by the campaign's rules.
#[derive(Clone, Copy, Default)]
pub struct Moves<'a> {
    /// The points by partner (`ai_economic_pressure`).
    pub points: bool,
    /// The military share of the purchases (`ai_budget`).
    pub military: bool,
    /// The deficit cap of a war, per mille of GDP a year (`ai_budget`).
    pub war_cap: Option<u16>,
    /// The cap opens only from level 1 of mobilization (`mobilization_levels`).
    pub levels: bool,
    /// The orders of January (`war`).
    pub orders: bool,
    pub units: Option<&'a Military>,
    /// The months of service (`ai_mobilise`, with the reserve by cohort).
    pub service: bool,
    pub laws: Option<&'a Politics>,
}

/// The research folder of the player's country, for the technology tree.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FocusFolder {
    /// The focus is the player's.
    pub taken: bool,
    /// The folder moves it by itself in January (`ai_mobilise`).
    pub moves: bool,
    /// Its last move: why and when.
    pub last: Option<(Motive, (i32, u8))>,
}

pub fn focus(world: &GameWorld, ci: usize, moves: bool) -> FocusFolder {
    let mine = world.delegation.country.map(usize::from) == Some(ci);
    FocusFolder {
        taken: bf_sim::delegation::taken(world, ci, Lever::ResearchFocus),
        moves,
        last: world
            .delegation
            .log
            .iter()
            .rfind(|m| mine && m.lever == Lever::ResearchFocus)
            .map(|m| (m.motive, (m.year, m.month))),
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FolderView {
    /// The points by partner are the player's.
    pub points_taken: bool,
    /// The folder moves the points by itself (`ai_economic_pressure`).
    pub points_move: bool,
    /// The offers waiting for an answer, the oldest first.
    pub offers: Vec<OfferLine>,
    /// The newest first.
    pub moves: Vec<PointsMove>,
    /// The military share of the purchases is the player's.
    pub military_taken: bool,
    /// The folder moves it by itself.
    pub military_moves: bool,
    /// The orders of January are the player's.
    pub orders_taken: bool,
    /// The folder orders by itself in January.
    pub orders_move: bool,
    /// The months of service are the player's.
    pub service_taken: bool,
    /// The folder moves them by itself in January.
    pub service_moves: bool,
    /// The weights of the public works are the player's.
    pub weights_taken: bool,
    /// What the defence folder did, the newest first.
    pub defence: Vec<DefenceMove>,
    /// The deficit cap is the player's.
    pub cap_taken: bool,
    /// The state's purchases are the player's.
    pub purchases_taken: bool,
    /// What the treasury folder opens the deficit cap to at war, per mille of GDP a year; `None`
    /// when it moves neither the cap nor the purchases by itself.
    pub war_cap: Option<u16>,
    /// It opens only from level 1 of mobilization, not at any war (`mobilization_levels`).
    pub levels: bool,
    /// What the treasury folder did, the newest first.
    pub treasury: Vec<TreasuryMove>,
}

pub fn read(world: &GameWorld, ci: usize, rules: Moves<'_>) -> FolderView {
    let tag = |i: u16| {
        world
            .countries
            .iter()
            .nth(usize::from(i))
            .map(|(_, c)| c.tag.clone())
    };
    let none = Delegation::default();
    let mine = world
        .delegation
        .country
        .is_some_and(|c| usize::from(c) == ci);
    let d = if mine { &world.delegation } else { &none };
    FolderView {
        points_taken: bf_sim::delegation::taken(world, ci, Lever::PartnerTariffs),
        points_move: rules.points,
        offers: d
            .open()
            .filter_map(|o| {
                let target = match o.act {
                    RareAct::Embargo { target } | RareAct::LiftEmbargo { target } => {
                        Some(tag(target)?)
                    }
                    RareAct::Devalue
                    | RareAct::NuclearProgramme { .. }
                    | RareAct::ConscriptionLaw { .. } => None,
                };
                let law = match o.act {
                    RareAct::ConscriptionLaw { law } => {
                        Some(rules.laws?.laws.get(usize::from(law))?.key.clone())
                    }
                    _ => None,
                };
                Some(OfferLine {
                    act: o.act,
                    target,
                    law,
                    motive: o.motive,
                    since: (o.year, o.month),
                })
            })
            .collect(),
        moves: d
            .log
            .iter()
            .rev()
            .filter(|m| m.lever == Lever::PartnerTariffs)
            .filter_map(|m| {
                Some(PointsMove {
                    partner: tag(m.subject)?,
                    from: m.from,
                    to: m.to,
                    motive: m.motive,
                    when: (m.year, m.month),
                })
            })
            .collect(),
        military_taken: bf_sim::delegation::taken(world, ci, Lever::MilitaryShare),
        military_moves: rules.military,
        orders_taken: bf_sim::delegation::taken(world, ci, Lever::ArmsOrders),
        orders_move: rules.orders,
        service_taken: bf_sim::delegation::taken(world, ci, Lever::ServiceMonths),
        service_moves: rules.service,
        weights_taken: bf_sim::delegation::taken(world, ci, Lever::WorksWeights),
        defence: d
            .log
            .iter()
            .rev()
            .filter_map(|m| {
                let change = match m.lever {
                    Lever::MilitaryShare => DefenceChange::Share {
                        from: m.from,
                        to: m.to,
                    },
                    Lever::ServiceMonths => DefenceChange::Service {
                        from: m.from,
                        to: m.to,
                    },
                    Lever::ArmsOrders => {
                        let t = rules.units?.types.get(usize::from(m.subject))?;
                        DefenceChange::Ordered {
                            unit: t.key.clone(),
                            domain: t.domain,
                            elements: m.to,
                        }
                    }
                    _ => return None,
                };
                Some(DefenceMove {
                    change,
                    motive: m.motive,
                    when: (m.year, m.month),
                })
            })
            .collect(),
        cap_taken: bf_sim::delegation::taken(world, ci, Lever::DeficitCap),
        purchases_taken: bf_sim::delegation::taken(world, ci, Lever::Purchases),
        war_cap: rules.war_cap,
        levels: rules.levels,
        treasury: d
            .log
            .iter()
            .rev()
            .filter_map(|m| {
                let (from, to) = (m.from, m.to);
                let change = match m.lever {
                    Lever::DeficitCap => TreasuryChange::Cap { from, to },
                    Lever::Purchases => TreasuryChange::Purchases { from, to },
                    _ => return None,
                };
                Some(TreasuryMove {
                    change,
                    motive: m.motive,
                    when: (m.year, m.month),
                })
            })
            .collect(),
    }
}
