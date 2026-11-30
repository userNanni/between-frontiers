//! Paid propaganda (MD4, `docs/politics.pt-BR.md`, "Mídia"), for its line of the Budget: what the
//! government fixed (in millionths of GDP a year) or the historical rule, the ceiling, what the
//! week spent and what it asked for (the civilian purchases may not cover it), and the share of
//! the free reach bought so far, a stock that moves toward what the spending buys. Read with the
//! government's view.

use bf_sim::game::GameWorld;
use laplace_schelling::Fixed;

#[derive(Clone, Debug, PartialEq)]
pub struct PropagandaView {
    /// The media and their effects run in this game (`media` and `media_effects`): without
    /// them a fixed value is kept and does nothing.
    pub on: bool,
    /// What the government fixed, millionths of GDP a year; `None`: the historical rule.
    pub fixed: Option<u16>,
    /// The most it may fix, millionths of GDP a year.
    pub ceiling: u16,
    /// The spending, as a share of GDP a year, that buys the whole free reach.
    pub full_cost: f64,
    /// What last week spent on it and what it asked for; `None` on the rule.
    pub spent: Option<f64>,
    pub want: Option<f64>,
    /// Share of the free reach bought, 0–1.
    pub paid: f64,
    pub gdp_last_year: f64,
}

/// The view of country `ci`; `None` without the media's rules (the `media` switch off and no
/// value fixed).
pub fn read(
    world: &GameWorld,
    ci: usize,
    media: Option<&bf_sim::media::MediaRules>,
    on: bool,
) -> Option<PropagandaView> {
    let m = world.econ.markets.get(ci)?;
    let rules = media.and_then(|r| r.propaganda.as_ref());
    let fixed = world.media.fixed(ci);
    let gdp = m.gdp_last_year;
    let want = rules.and_then(|p| bf_sim::media::propaganda_want(p, &world.media, ci, gdp));
    Some(PropagandaView {
        on: on && rules.is_some(),
        fixed,
        ceiling: rules.map_or(5_000, |p| p.ceiling),
        full_cost: rules.map_or(0.0, |p| p.full_cost.to_f64_lossy()),
        spent: m.propaganda_spent.map(Fixed::to_f64_lossy),
        want: want.map(Fixed::to_f64_lossy),
        paid: world.media.paid(ci).to_f64_lossy().clamp(0.0, 1.0),
        gdp_last_year: gdp.to_f64_lossy(),
    })
}
