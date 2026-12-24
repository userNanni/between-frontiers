//! What the folders of the player's government propose and did (`bf_sim::delegation`,
//! `folder_delegation`, docs/delegation.pt-BR.md), for the government's trade tab and the
//! Agendas: countries by tag, ready to be named.

use bf_sim::delegation::{Delegation, Lever, Motive, RareAct};
use bf_sim::game::GameWorld;

/// An act a folder asks the player to sign.
#[derive(Clone, Debug, PartialEq)]
pub struct OfferLine {
    pub act: RareAct,
    /// The country it falls on; `None` for a devaluation.
    pub target: Option<String>,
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
}

pub fn read(world: &GameWorld, ci: usize, points_move: bool) -> FolderView {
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
        points_move,
        offers: d
            .open()
            .filter_map(|o| {
                let target = match o.act {
                    RareAct::Embargo { target } | RareAct::LiftEmbargo { target } => {
                        Some(tag(target)?)
                    }
                    RareAct::Devalue => None,
                };
                Some(OfferLine {
                    act: o.act,
                    target,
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
    }
}
