//! Map modes ("lenses"): political, one mineral resource, climate, one land use. Each recolours
//! the provinces through the palette table; borders, relief and labels stay.

use bf_sim::resources::{CLIMATES, FARMS, RESOURCES};

use crate::world::World;
use bf_ui_kit::palette::{Rgb, map as colors, opaque};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Lens {
    #[default]
    Political,
    /// Index into `RESOURCES`.
    Resource(usize),
    Climate,
    /// Index into `FARMS`.
    Farm(usize),
    /// Goods made and used in the state, live from the simulation: index into [`LOCAL_GOODS`].
    Local(usize),
    /// Sea zones, straits, ice and routes over a quieted political map (`map::sea`).
    Sea,
    /// Influence of the country in focus over each other one (`on`: of each over it), as a
    /// share of the influenced country's GDP. `issue` 0 is the largest issue, 1–5 one issue.
    Influence {
        issue: usize,
        on: bool,
    },
    /// Blocs of one kind (index into [`crate::blocs_view::KINDS`]); customs ties hatched.
    Blocs(usize),
    /// Who holds what in the wars: the countries at war in their colours, the states held by
    /// another than their owner in the occupier's colour, hatched; the rest faded.
    War,
    /// The player's drawn fronts (switch `fronts`): each front in its colour, its objective
    /// hatched in it, the line no front covers hatched in red; the front being drawn brighter.
    Fronts,
    /// Choosing on the map (`screens::map_pick`): what may be chosen in its country's colour,
    /// what is chosen brighter, everything else dark. Never offered in the picker of map modes.
    Pick,
    /// The gold standard: on gold in gold, behind exchange control hatched, floating faded.
    Gold,
    /// A metric of each state (index into `state_metric::METRICS`), from the monthly figures.
    State(usize),
}

/// Goods the infrastructure lens shows, in the simulation's `Catalogue::local` order (catalogue
/// order; `crates/bf-sim/tests/economy_catalogue.rs` holds it).
pub const LOCAL_GOODS: [&str; 2] = ["electricity", "transportation"];
/// The lens opens on transport.
pub const LOCAL_DEFAULT: usize = 1;

/// Shortage to plenty: red, ochre, green.
pub fn met_color(share: f32) -> [u8; 4] {
    use colors::{HALF, MET, SHORT};
    if share < 0.5 {
        mix(SHORT, HALF, share * 2.0)
    } else {
        mix(HALF, MET, (share - 0.5) * 2.0)
    }
}

impl Lens {
    pub fn resource_key(self) -> Option<&'static str> {
        match self {
            Lens::Resource(i) => RESOURCES.get(i).copied(),
            _ => None,
        }
    }

    pub fn farm_key(self) -> Option<&'static str> {
        match self {
            Lens::Farm(i) => FARMS.get(i).copied(),
            _ => None,
        }
    }
}

fn mix(a: Rgb, b: Rgb, t: f32) -> [u8; 4] {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2]), 255]
}

/// Colour of a deposit of `size` (1–5) of `key` on the resource ramp.
pub fn ramp_color(key: &str, size: u8) -> [u8; 4] {
    mix(
        colors::EMPTY,
        colors::resource(key),
        0.25 + 0.75 * (f32::from(size) / 5.0),
    )
}

/// Colour of one state in the lens, `None` meaning "nothing here".
pub fn state_color(world: &World, state: usize, lens: Lens, year: i32) -> Option<[u8; 4]> {
    match lens {
        Lens::Political
        | Lens::Sea
        | Lens::Influence { .. }
        | Lens::Blocs(_)
        | Lens::War
        | Lens::Fronts
        | Lens::Pick
        | Lens::Gold
        | Lens::State(_) => None,
        Lens::Resource(i) => {
            let key = RESOURCES[i];
            let size = world.deposits[state]
                .iter()
                .filter(|d| d.resource == key && d.discovered <= year)
                .map(|d| d.size)
                .max()?;
            Some(ramp_color(key, size))
        }
        Lens::Climate => {
            let land = world.land[state].as_ref()?;
            let (key, _) = land.climate.iter().max_by(|a, b| a.1.total_cmp(&b.1))?;
            let i = CLIMATES.iter().position(|c| c == key)?;
            let c = colors::CLIMATES[i];
            Some(opaque(c))
        }
        Lens::Farm(i) => {
            let key = FARMS[i];
            let land = world.land[state].as_ref()?;
            let s = land.farms.iter().find(|(k, _)| k == key).map(|(_, v)| *v)?;
            if s <= 0.0 {
                return None;
            }
            Some(mix(colors::EMPTY, colors::FARM_HIGH, s))
        }
        Lens::Local(i) => {
            let v = world.live_local.get(state)?.get(i).copied()?;
            (v >= 0.0).then(|| met_color(v))
        }
    }
}

/// Province palette for a lens; political falls back to country colours.
pub fn palette(world: &World, lens: Lens, year: i32) -> Vec<[u8; 4]> {
    let mut out = super::political_palette(world);
    if lens == Lens::Political {
        return out;
    }
    if lens == Lens::Sea {
        // The land stays political, faded, so the sea reads first.
        for c in &mut out {
            for v in c.iter_mut().take(3) {
                *v = ((*v as u16 + 2 * 150) / 3) as u8;
            }
        }
        return out;
    }
    if let Lens::Influence { issue, on } = lens {
        return influence_palette(world, out, issue, on);
    }
    if let Lens::Blocs(kind) = lens {
        return blocs_palette(world, out, kind);
    }
    if lens == Lens::War {
        return war_palette(world, out);
    }
    if lens == Lens::Fronts {
        return fronts_palette(world, out);
    }
    if lens == Lens::Pick {
        return pick_palette(world, out);
    }
    if lens == Lens::Gold {
        return gold_palette(world, out);
    }
    if let Lens::State(m) = lens {
        return state_palette(world, out, m);
    }
    let mut by_state = vec![None; world.states.len()];
    for (i, slot) in by_state.iter_mut().enumerate() {
        *slot = state_color(world, i, lens, year);
    }
    for p in &world.provinces {
        let color = p
            .state
            .and_then(|s| by_state[s])
            .unwrap_or(opaque(colors::EMPTY));
        out[p.def.id as usize] = color;
    }
    out
}

/// The ramp is logarithmic, from 0.01 % to 10 % of the influenced country's GDP.
pub const INFLUENCE_DECADES: [f64; 4] = [0.0001, 0.001, 0.01, 0.1];

/// Where a share of GDP falls on the influence ramp, 0–1.
pub fn influence_t(share: f64) -> f32 {
    if share <= 0.0 {
        return 0.0;
    }
    ((share.log10() + 4.0) / 3.0).clamp(0.0, 1.0) as f32
}

pub fn influence_color(share: f64) -> [u8; 4] {
    mix(
        colors::EMPTY,
        colors::INFLUENCE_HIGH,
        0.12 + 0.88 * influence_t(share),
    )
}

/// The share for country `tag` in the lens: over it (or of it over the focus, `on`), the given
/// issue or the largest. `None` where the pair is not in the influence at all; zero where it is
/// (a subject, say) and no channel measures anything yet.
pub fn influence_of(
    view: &crate::influence_view::InfluenceView,
    tag: &str,
    issue: usize,
    on: bool,
) -> Option<f64> {
    let pairs = if on { &view.on } else { &view.over };
    let p = pairs.iter().find(|p| p.other == tag)?;
    let v = if issue == 0 {
        p.top()
    } else {
        p.issues.get(issue - 1)?.influence
    };
    Some(v.max(0.0))
}

/// A pair the influence knows with no channel measured: paper, hatched (`HATCH_ALPHA`).
pub const UNMEASURED: [u8; 4] = hatched(colors::UNMEASURED);

fn influence_palette(world: &World, mut out: Vec<[u8; 4]>, issue: usize, on: bool) -> Vec<[u8; 4]> {
    let empty = opaque(colors::EMPTY);
    let view = world.live_influence.as_deref();
    for p in &world.provinces {
        let color = match (p.owner, view) {
            (Some(c), Some(v)) => {
                let tag = world.countries[c].tag();
                if tag == v.tag {
                    opaque(colors::FOCUS)
                } else {
                    match influence_of(v, tag, issue, on) {
                        Some(x) if x > 0.0 => influence_color(x),
                        Some(_) => UNMEASURED,
                        None => empty,
                    }
                }
            }
            _ => empty,
        };
        out[p.def.id as usize] = color;
    }
    out
}

/// Colour of the bloc at `i` of the kind's list: the leader's full, the members' lighter.
pub fn bloc_color(i: usize, leader: bool) -> [u8; 4] {
    let c = colors::BLOCS[i % colors::BLOCS.len()];
    if leader {
        opaque(c)
    } else {
        mix(c, colors::BLOC_MEMBER, 0.35)
    }
}

/// Alpha that asks the shader to hatch a province (customs ties in the blocs lens).
pub const HATCH_ALPHA: u8 = 128;

/// The colour, hatched on the map.
const fn hatched(c: Rgb) -> [u8; 4] {
    [c[0], c[1], c[2], HATCH_ALPHA]
}

/// The blocs of the kind, in the order the legend lists them: largest first.
pub fn blocs_of_kind(view: &crate::blocs_view::BlocsView, kind: usize) -> Vec<usize> {
    let Some(k) = crate::blocs_view::KINDS.get(kind) else {
        return Vec::new();
    };
    let mut list: Vec<usize> = (0..view.blocs.len())
        .filter(|&i| view.blocs[i].kind == *k)
        .collect();
    list.sort_by(|a, b| {
        view.blocs[*b]
            .members
            .len()
            .cmp(&view.blocs[*a].members.len())
            .then_with(|| view.blocs[*a].key.cmp(&view.blocs[*b].key))
    });
    list
}

/// Faded: a country outside the wars, most of the way to the paper of "nothing here".
pub fn faded(c: (u8, u8, u8)) -> [u8; 4] {
    mix([c.0, c.1, c.2], colors::EMPTY, 0.8)
}

/// Choosing on the map: the places that may be chosen keep their country's colour (a front that
/// already holds them gives its own), the chosen ones go halfway to white, the rest is dark.
fn pick_palette(world: &World, mut out: Vec<[u8; 4]>) -> Vec<[u8; 4]> {
    let political = out.clone();
    for c in &mut out {
        let [r, g, b, _] = faded((c[0], c[1], c[2]));
        *c = [r / 2, g / 2, b / 2, 255];
    }
    let Some(pick) = &world.live_pick else {
        return out;
    };
    for p in &world.provinces {
        let Some(id) = p.state.and_then(|s| world.states.get(s)).map(|s| s.def.id) else {
            continue;
        };
        if !pick.valid.contains(&id) {
            continue;
        }
        let slot = p.def.id as usize;
        let c = political[slot];
        let own = pick
            .held
            .get(&id)
            .map_or([c[0], c[1], c[2]], |f| colors::FRONTS[*f]);
        out[slot] = if pick.chosen.contains(&id) {
            mix(own, [255; 3], 0.55)
        } else {
            opaque(own)
        };
    }
    out
}

fn fronts_palette(world: &World, mut out: Vec<[u8; 4]>) -> Vec<[u8; 4]> {
    for c in &mut out {
        *c = faded((c[0], c[1], c[2]));
    }
    let Some(v) = world.live_fronts.as_deref() else {
        return out;
    };
    // Map state id → colour: the fronts, their objectives hatched, the line left open in red.
    let mut by_state: std::collections::BTreeMap<u16, [u8; 4]> = Default::default();
    for f in &v.fronts {
        let c = colors::FRONTS[f.colour];
        for s in &f.states {
            by_state.insert(*s, opaque(c));
        }
        if let Some(o) = f.objective {
            by_state.insert(o, hatched(c));
        }
    }
    for (s, _) in &v.uncovered {
        by_state.insert(*s, hatched(colors::UNCOVERED));
    }
    // The front being drawn: its states lit, the rest of the line it may take in grey.
    if let Some((front, states)) = &world.live_front_draft {
        let c = front
            .and_then(|id| v.front(id))
            .map_or(colors::FRONTS[v.fronts.len() % 8], |f| {
                colors::FRONTS[f.colour]
            });
        let lit = |x: u8| x.saturating_add(40);
        for l in &v.line {
            by_state.insert(l.state, opaque(colors::FRONT_LINE));
        }
        for s in states {
            by_state.insert(*s, [lit(c[0]), lit(c[1]), lit(c[2]), 255]);
        }
    }
    for p in &world.provinces {
        let Some(id) = p.state.and_then(|s| world.states.get(s)).map(|s| s.def.id) else {
            continue;
        };
        if let Some(c) = by_state.get(&id) {
            out[p.def.id as usize] = *c;
        }
    }
    out
}

fn war_palette(world: &World, mut out: Vec<[u8; 4]>) -> Vec<[u8; 4]> {
    let color_of = |tag: &str| {
        world
            .countries
            .iter()
            .find(|c| c.tag() == tag)
            .map_or(colors::UNOWNED, |c| c.def.color)
    };
    let view = world.live_control.as_deref();
    for p in &world.provinces {
        let Some(owner) = p.owner.map(|c| &world.countries[c]) else {
            continue;
        };
        let state_id = p.state.and_then(|s| world.states.get(s)).map(|s| s.def.id);
        let occupier = view.zip(state_id).and_then(|(v, id)| v.occupier(id));
        let at_war = view.is_some_and(|v| v.at_war.iter().any(|t| t == owner.tag()));
        let color = match occupier {
            Some(by) => {
                let c = color_of(by);
                [c.0, c.1, c.2, HATCH_ALPHA]
            }
            None if at_war => {
                let c = owner.def.color;
                [c.0, c.1, c.2, 255]
            }
            None => faded(owner.def.color),
        };
        out[p.def.id as usize] = color;
    }
    out
}

/// The gold standard's lens: on gold, behind control, floating (the country's colour faded).
fn gold_palette(world: &World, mut out: Vec<[u8; 4]>) -> Vec<[u8; 4]> {
    use bf_sim::econ::gold::Regime;
    let view = world.live_gold.as_deref();
    for p in &world.provinces {
        let Some(owner) = p.owner.map(|c| &world.countries[c]) else {
            continue;
        };
        let regime = view.and_then(|v| v.iter().find(|c| c.tag == owner.tag()).map(|c| c.regime));
        out[p.def.id as usize] = match regime {
            Some(Regime::Gold) => opaque(colors::GOLD_ON),
            Some(Regime::Control) => hatched(colors::GOLD_CONTROL),
            _ => faded(owner.def.color),
        };
    }
    out
}

/// The colour of a state's metric at `t` (0–1) on the ramp.
pub fn state_color_at(t: f32) -> [u8; 4] {
    mix(colors::EMPTY, colors::STATE_HIGH, 0.08 + 0.92 * t)
}

/// Each state in the colour of its metric, between the lowest and highest of the world; a state
/// the simulation does not run, or with nothing to measure, stays paper.
fn state_palette(world: &World, mut out: Vec<[u8; 4]>, m: usize) -> Vec<[u8; 4]> {
    use crate::state_metric as sm;
    let empty = opaque(colors::EMPTY);
    let Some(view) = world.live_states.as_deref() else {
        for p in &world.provinces {
            out[p.def.id as usize] = empty;
        }
        return out;
    };
    let areas = world.state_areas();
    let values: Vec<Option<f64>> = (0..world.states.len())
        .map(|s| view.states.get(s).and_then(|f| sm::value(f, areas[s], m)))
        .collect();
    let range = sm::range(m, values.iter().flatten().copied());
    for p in &world.provinces {
        let v = p.state.and_then(|s| values.get(s).copied().flatten());
        out[p.def.id as usize] = match (v, range) {
            (Some(v), Some((lo, hi))) => state_color_at(sm::position(m, v, lo, hi)),
            _ => empty,
        };
    }
    out
}

fn blocs_palette(world: &World, mut out: Vec<[u8; 4]>, kind: usize) -> Vec<[u8; 4]> {
    let empty = opaque(colors::EMPTY);
    let Some(view) = world.live_blocs.as_deref() else {
        for p in &world.provinces {
            out[p.def.id as usize] = empty;
        }
        return out;
    };
    let order = blocs_of_kind(view, kind);
    let k = crate::blocs_view::KINDS[kind.min(crate::blocs_view::KINDS.len() - 1)];
    let member = crate::blocs_view::by_country(view, k);
    let customs = if k == bf_sim::influence::BlocKind::Military {
        crate::blocs_view::in_customs(view)
    } else {
        Vec::new()
    };
    for p in &world.provinces {
        let mut color = empty;
        if let Some(c) = p.owner {
            let tag = world.countries[c].tag();
            if let Some((_, b)) = member.iter().find(|(t, _)| t == tag)
                && let Some(i) = order.iter().position(|x| x == b)
            {
                // A bloc without a leader paints every member in the full tone.
                let leader = view.blocs[*b].leader.as_deref().is_none_or(|l| l == tag);
                color = bloc_color(i, leader);
            }
            if customs.contains(&tag) {
                color[3] = HATCH_ALPHA;
            }
        }
        out[p.def.id as usize] = color;
    }
    out
}
