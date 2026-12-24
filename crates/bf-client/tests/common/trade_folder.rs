//! A campaign with the trade folder at work: points it moved, with why, and acts it proposes.

use bf_sim::delegation::{Delegation, FolderMove, Lever, Motive, Offer, RareAct};
use bf_sim::game::Session;

pub const RULES: &str = "payments_settle,gold_standard,trade_by_pair,ai_currency,ai_economic_pressure,folder_delegation";

/// Puts in `s`, played by `tag`, what the folders would have done after some quarters of tension.
pub fn set_folder(s: &mut Session, tag: &str) {
    let w = s.sim.world_mut();
    let at = |t: &str| w.countries.iter().position(|(_, c)| c.tag == t).unwrap() as u16;
    let (me, ita, sov, deu) = (at(tag), at("ITA"), at("SOV"), at("DEU"));
    let step = |subject, from, to, motive, month| FolderMove {
        lever: Lever::PartnerTariffs,
        subject,
        from,
        to,
        motive,
        year: 1925,
        month,
    };
    let offer = |act, motive| Offer {
        act,
        motive,
        year: 1925,
        month: 4,
        refused: false,
    };
    let table = w.tariffs.table_mut(usize::from(me));
    table.set_partner(ita, Some(100));
    table.set_partner(sov, Some(250));
    w.delegation = Delegation {
        country: Some(me),
        taken: Vec::new(),
        log: vec![
            step(ita, 0, 100, Motive::Hostility(214), 4),
            step(sov, 0, 100, Motive::Hostility(430), 1),
            step(sov, 100, 250, Motive::Hostility(455), 4),
        ],
        offers: vec![
            offer(RareAct::Embargo { target: deu }, Motive::Crisis),
            offer(
                RareAct::Devalue,
                Motive::Cover {
                    weeks: 9,
                    unemployment: 24,
                },
            ),
        ],
        signed: Vec::new(),
    };
}
