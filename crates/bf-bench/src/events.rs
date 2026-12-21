//! `--events-out`: the closed questions of the history scorecard ("did it happen? when?") in the
//! format of `docs/history.pt-BR.md`, "Placar de eventos" (fatia H0 of
//! `docs/history-rails.pt-BR.md`). Read only: the run is the same with or without the file.
//!
//! - **`events`**: the questions with a reference date and its source.
//!   - The dated law changes of `data/politics/laws.ron` (`history:`), each with its law as the
//!     source.
//!   - The independences of `data/history/borders.ron` (`Secession`, one question per heir, at
//!     its first date), with the Wikidata item and property whose date it is.
//! - **`source_kind`** of each question: `page` (a law, an act, a book page) or `wikidata` (a
//!   database item). HR12a (the owner, 2026-12-04): **`score`**, the main one, counts only the
//!   `page` questions; the dates from Wikidata alone count apart, in **`wikidata_only`**.
//!   - With `history_entries` on (H2): the milestones of each entry of
//!     `data/history/entries.ron` (`<tag>-<entry>-<milestone>`), with the act as source; the day
//!     an entry opened and closed goes to `unreferenced`.
//!   - With `characters` on (H7): each head of government of `data/history/characters.ron`
//!     whose office began after the start (`<tag>-head-<key>`), the day it appeared against the
//!     office's start, with the Wikidata item as source; the day each character appeared and died
//!     goes to `unreferenced`.
//! - **`unreferenced`**: what happened in the run with no reference line: the crises, the wars
//!   (by agreement and colonial) and the law changes the reference does not list. A crisis or a
//!   war has no reference date with a page source yet (HR12): nothing there is scored.

use std::collections::{BTreeMap, BTreeSet};

use bf_sim::borders::{BordersFile, ChangeKind};
use bf_sim::data::GameData;
use bf_sim::game::{GameWorld, Session};
use laplace_schelling::Date;
use serde::Serialize;

/// Version of the file's format (`docs/history.pt-BR.md`).
const VERSION: u32 = 2;

/// One closed question with its reference.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Event {
    pub id: String,
    pub country: String,
    pub question: String,
    pub reference_date: Option<String>,
    pub simulated_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// `page` or `wikidata` (HR12a).
    pub source_kind: &'static str,
}

/// Years either side of the reference date that count as on time (as `game.json`'s politics).
const WINDOW: i32 = 5;

/// The score of one layer of sources, over the questions whose reference date falls before the
/// end of the run.
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Layer {
    pub source_kind: &'static str,
    /// Every question of the layer, and those with a reference date before the run's end.
    pub questions: usize,
    pub due: usize,
    /// Of the due ones: within `WINDOW` years, earlier by more, later by more, not yet.
    pub on_time: usize,
    pub early: usize,
    pub late: usize,
    pub missed: usize,
    /// Questions whose reference date is after the run's end but happened in it anyway.
    pub ahead: usize,
}

/// Something that happened in the run with no reference line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Unreferenced {
    pub id: String,
    pub country: String,
    pub question: String,
    pub simulated_date: String,
}

#[derive(Debug, Serialize)]
pub struct EventsFile {
    pub version: u32,
    pub events: Vec<Event>,
    /// The main score: the questions with a page source (HR12a).
    pub score: Layer,
    /// The questions whose date comes from Wikidata alone, outside the main score (HR12a).
    pub wikidata_only: Layer,
    pub unreferenced: Vec<Unreferenced>,
}

/// What the run is watched for, a tick at a time.
pub struct Events {
    crises: BTreeSet<u32>,
    wars: BTreeSet<u32>,
    colonial: BTreeSet<u32>,
    /// The heirs of the reference's secessions, their first reference line.
    heirs: BTreeMap<String, (String, String)>,
    /// Whether each heir held a state at the last look, and the first day it came to hold one
    /// having held none.
    held: BTreeMap<String, bool>,
    born: BTreeMap<String, Date>,
    unreferenced: Vec<Unreferenced>,
    trace: Vec<String>,
    open_w: BTreeSet<u32>,
    open_c: BTreeSet<u32>,
    tested: BTreeSet<u16>,
}

fn iso(d: Date) -> String {
    format!("{:04}-{:02}-{:02}", d.year, d.month, d.day)
}

fn tag(w: &GameWorld, c: u16) -> String {
    w.countries
        .iter()
        .nth(usize::from(c))
        .map_or_else(|| format!("#{c}"), |(_, x)| x.tag.clone())
}

/// The reference's sovereignty changes (`data/history/borders.ron`).
fn borders() -> Option<BordersFile> {
    let path = crate::data_root::root().join("data/history/borders.ron");
    let text = std::fs::read_to_string(path).ok()?;
    ron::from_str(&text).ok()
}

/// The historical entries (`data/history/entries.ron`), for their keys, dates and sources.
fn entries() -> Option<bf_sim::history_entries::EntriesFile> {
    let path = crate::data_root::root().join("data/history/entries.ron");
    let text = std::fs::read_to_string(path).ok()?;
    ron::from_str(&text).ok()
}

/// The historical characters (`data/history/characters.ron`).
fn characters() -> Option<bf_sim::characters::CharactersFile> {
    let path = crate::data_root::root().join("data/history/characters.ron");
    let text = std::fs::read_to_string(path).ok()?;
    ron::from_str(&text).ok()
}

fn day_iso((y, m, d): bf_sim::history_entries::Day) -> String {
    format!("{y:04}-{m:02}-{d:02}")
}

/// "Wikidata Q956357 P576" out of a line's sources, or the item alone.
fn wikidata(source: &str, item: &str) -> String {
    source
        .split(';')
        .map(str::trim)
        .find(|s| s.starts_with("Wikidata "))
        .map_or_else(|| format!("Wikidata {item}"), str::to_owned)
}

/// The tags holding at least one region now.
fn holding(w: &GameWorld) -> BTreeSet<String> {
    let markets: BTreeSet<u16> = w.econ.regions.iter().map(|r| r.market).collect();
    markets.into_iter().map(|m| tag(w, m)).collect()
}

impl Events {
    pub fn new(s: &Session) -> Self {
        let mut heirs = BTreeMap::new();
        for c in borders().map(|b| b.changes).unwrap_or_default() {
            if c.kind == ChangeKind::Secession {
                heirs
                    .entry(c.to.clone())
                    .or_insert((c.date.clone(), wikidata(&c.source, &c.wikidata)));
            }
        }
        let now = holding(s.world());
        let held = heirs.keys().map(|t| (t.clone(), now.contains(t))).collect();
        Self {
            crises: BTreeSet::new(),
            wars: BTreeSet::new(),
            colonial: BTreeSet::new(),
            heirs,
            held,
            born: BTreeMap::new(),
            unreferenced: Vec::new(),
            trace: Vec::new(),
            open_w: BTreeSet::new(),
            open_c: BTreeSet::new(),
            tested: BTreeSet::new(),
        }
    }

    pub fn tick(&mut self, s: &Session) {
        let w = s.world();
        let date = s.clock().date;
        let c = &w.war.conflicts;
        {
            let side = |s: &[u16]| s.iter().map(|&m| tag(w, m)).collect::<Vec<_>>().join(",");
            let now: BTreeSet<u32> = c.wars.iter().map(|x| x.id).collect();
            for war in &c.wars {
                if self.open_w.insert(war.id) {
                    self.trace.push(format!(
                        "war_start {} {} {} | {}",
                        war.id,
                        iso(date),
                        side(&war.side_a),
                        side(&war.side_b)
                    ));
                }
            }
            let ended: Vec<u32> = self.open_w.difference(&now).copied().collect();
            for k in ended {
                self.open_w.remove(&k);
                self.trace.push(format!("war_end {k} {}", iso(date)));
            }
            let nowc: BTreeSet<u32> = w.war.colonial.iter().map(|x| x.war).collect();
            for k in &w.war.colonial {
                if self.open_c.insert(k.war) {
                    self.trace.push(format!(
                        "col_start {} {} {} {}",
                        k.war,
                        iso(date),
                        tag(w, k.owner),
                        tag(w, k.colony)
                    ));
                }
            }
            let endc: Vec<u32> = self.open_c.difference(&nowc).copied().collect();
            for k in endc {
                self.open_c.remove(&k);
                self.trace.push(format!("col_end {k} {}", iso(date)));
            }
            for &t in &w.war.nuclear.tested {
                if self.tested.insert(t) {
                    self.trace.push(format!("tested {} {}", tag(w, t), iso(date)));
                }
            }
            if date.day == 1 {
                for (i, cw) in w.war.countries.iter().enumerate() {
                    let t = tag(w, i as u16);
                    if !["USA", "GBR", "FRA", "GER", "SOV", "JAP", "ITA", "CHN"].contains(&t.as_str()) {
                        continue;
                    }
                    let called: f64 = cw
                        .formations
                        .iter()
                        .filter(|f| f.called_up)
                        .map(|f| f.elements.to_f64_lossy() * 1000.0)
                        .sum();
                    if called > 0.0 {
                        self.trace.push(format!("called {} {t} {called:.0}", iso(date)));
                    }
                }
            }
            if date.month == 1 && date.day == 1 {
                for &(k, men) in &w.war.fighting.losses {
                    self.trace.push(format!("losses {} {} {men}", date.year, tag(w, k)));
                }
                for &(k, dead) in &w.war.nuclear.dead {
                    self.trace.push(format!("nuclear_dead {} {} {dead}", date.year, tag(w, k)));
                }
                for (i, cw) in w.war.countries.iter().enumerate() {
                    let t = tag(w, i as u16);
                    if t == "CHN" || t == "CSR" || t == "JAP" {
                        let mut cats: BTreeMap<(u16, bool, bool, bool), f64> = BTreeMap::new();
                        for f in &cw.formations {
                            *cats.entry((f.unit, f.called_up, f.raised, f.colonial)).or_default() +=
                                f.elements.to_f64_lossy();
                        }
                        let soldiers: i64 = w
                            .econ
                            .regions
                            .iter()
                            .enumerate()
                            .filter(|(_, r)| usize::from(r.market) == i)
                            .map(|(ri, _)| w.war.soldiers.get(ri).copied().unwrap_or(0))
                            .sum();
                        self.trace.push(format!(
                            "army {} {t} soldiers {soldiers} mobilized {} reserve {} queue {} cats {:?}",
                            date.year,
                            cw.mobilized,
                            cw.reserve,
                            cw.queue.len(),
                            cats.iter()
                                .map(|((u, c, r, k), e)| format!("u{u}{}{}{}={e:.0}", if *c { "C" } else { "" }, if *r { "R" } else { "" }, if *k { "K" } else { "" }))
                                .collect::<Vec<_>>()
                        ));
                    }
                    if cw.mobilized {
                        self.trace.push(format!("mobilized {} {}", date.year, tag(w, i as u16)));
                    }
                }
            }
        }
        for k in &c.crises {
            if self.crises.insert(k.id) {
                let (by, target) = (tag(w, k.by), tag(w, k.target));
                self.unreferenced.push(Unreferenced {
                    id: format!("{by}-crisis-{}-{}", target.to_lowercase(), k.id),
                    country: by.clone(),
                    // H4: whether the demand came with a casus belli.
                    question: format!(
                        "Crise: {by} exige de {target}{}",
                        if k.casus_belli {
                            ""
                        } else {
                            " (sem motivo de guerra)"
                        }
                    ),
                    simulated_date: iso(date),
                });
            }
        }
        for war in &c.wars {
            if self.wars.insert(war.id) {
                let side = |s: &[u16]| s.iter().map(|&m| tag(w, m)).collect::<Vec<_>>();
                let (a, b) = (side(&war.side_a), side(&war.side_b));
                let first = a.first().cloned().unwrap_or_default();
                let target = b.first().cloned().unwrap_or_default();
                let (y, m, d) = war.since;
                self.unreferenced.push(Unreferenced {
                    id: format!("{first}-war-{}-{}", target.to_lowercase(), war.id),
                    country: first,
                    question: format!("Guerra: {} contra {}", a.join(", "), b.join(", ")),
                    simulated_date: iso(Date::new(y, m, d)),
                });
            }
        }
        for k in &w.war.colonial {
            if self.colonial.insert(k.war) {
                let (owner, colony) = (tag(w, k.owner), tag(w, k.colony));
                self.unreferenced.push(Unreferenced {
                    id: format!("{owner}-colonial-war-{}-{}", colony.to_lowercase(), k.war),
                    country: owner.clone(),
                    question: format!("Guerra colonial: {owner} contra {colony}"),
                    simulated_date: iso(date),
                });
            }
        }
        // The heirs, once a month: a country born (or restored) holds a state it did not.
        if date.day == 1 {
            let now = holding(w);
            for (t, before) in self.held.iter_mut() {
                let is = now.contains(t);
                if is && !*before {
                    self.born.entry(t.clone()).or_insert(date);
                }
                *before = is;
            }
        }
    }

    pub fn finish(self, data: &GameData, s: &Session) -> EventsFile {
        let w = s.world();
        if let Ok(p) = std::env::var("BF_WAR_TRACE") {
            let _ = std::fs::write(p, self.trace.join("\n"));
        }
        let mut events = Vec::new();
        let mut unreferenced = self.unreferenced;
        if let (Some(p), Some(laws)) = (data.politics.as_ref(), data.laws_1925.as_ref()) {
            let tags: Vec<&str> = w.countries.iter().map(|(_, c)| c.tag.as_str()).collect();
            let board = bf_sim::polity::score_against_history(p, &laws.history, &tags, &w.politics);
            for row in &board.rows {
                let source = laws
                    .history
                    .iter()
                    .find(|h| h.tag == row.tag && h.law == row.law && h.date == row.reference)
                    .map(|h| h.source.clone());
                events.push(Event {
                    id: format!(
                        "{}-law-{}-{}",
                        row.tag,
                        row.law.replace('_', "-"),
                        &row.reference[..4]
                    ),
                    country: row.tag.clone(),
                    question: format!("Lei em vigor: {}", row.law),
                    reference_date: Some(row.reference.clone()),
                    simulated_date: row.simulated.map(iso),
                    source,
                    source_kind: "page",
                });
            }
            for (t, law, d) in board.extra {
                unreferenced.push(Unreferenced {
                    id: format!("{t}-law-{}-{}", law.replace('_', "-"), iso(d)),
                    country: t,
                    question: format!("Lei em vigor: {law}"),
                    simulated_date: iso(d),
                });
            }
        }
        for (t, (date, source)) in &self.heirs {
            events.push(Event {
                id: format!("{t}-independence"),
                country: t.clone(),
                question: format!("Independência: {t}"),
                reference_date: Some(date.clone()),
                simulated_date: self.born.get(t).map(|&d| iso(d)),
                source: Some(source.clone()),
                source_kind: "wikidata",
            });
        }
        // H2: the entries' milestones, with the switch on.
        if let Some(file) = entries().filter(|_| !w.history_entries.is_empty()) {
            for (def, st) in file.entries.iter().zip(&w.history_entries.entries) {
                let id = format!("{}-{}", def.country, def.key.replace('_', "-"));
                for (m, reached) in def.milestones.iter().zip(&st.milestones) {
                    events.push(Event {
                        id: format!("{id}-{}", m.key.replace('_', "-")),
                        country: def.country.clone(),
                        question: format!("Marco de {}: {}", def.key, m.key),
                        reference_date: Some(m.reference_date.clone()),
                        simulated_date: reached.map(day_iso),
                        source: Some(m.source.clone()),
                        source_kind: "page",
                    });
                }
                if let Some(opened) = st.opened {
                    unreferenced.push(Unreferenced {
                        id: format!("{id}-opened"),
                        country: def.country.clone(),
                        question: format!("Entrada aberta: {}", def.key),
                        simulated_date: day_iso(opened),
                    });
                }
                if let Some((closed, success)) = st.closed {
                    unreferenced.push(Unreferenced {
                        id: format!("{id}-closed"),
                        country: def.country.clone(),
                        question: format!(
                            "Entrada fechada ({}): {}",
                            if success { "sucesso" } else { "falha" },
                            def.key
                        ),
                        simulated_date: day_iso(closed),
                    });
                }
            }
        }
        // H7: the heads of government's offices, with the switch on.
        if let Some(file) = characters().filter(|_| !w.characters.is_empty()) {
            // Offices begun before the scenario's start are seated, not drawn: no question.
            let start = "1925-01-01";
            for (def, st) in file.characters.iter().zip(&w.characters.characters) {
                let id = format!("{}-{}", def.country, def.key.replace('_', "-"));
                if let Some(o) = def.office.as_ref().filter(|o| o.start.as_str() >= start) {
                    events.push(Event {
                        id: format!("{}-head-{}", def.country, def.key.replace('_', "-")),
                        country: def.country.clone(),
                        question: format!("Chefe de governo: {}", def.name),
                        reference_date: Some(o.start.clone()),
                        simulated_date: st.appeared.map(day_iso),
                        source: Some(format!("Wikidata {} P39 {}", def.wikidata, o.position)),
                        source_kind: "wikidata",
                    });
                }
                for (what, d) in [("appeared", st.appeared), ("died", st.died)] {
                    if let Some(d) = d {
                        unreferenced.push(Unreferenced {
                            id: format!("{id}-{what}"),
                            country: def.country.clone(),
                            question: format!(
                                "Personagem {}: {}",
                                if what == "appeared" {
                                    "surgiu"
                                } else {
                                    "morreu"
                                },
                                def.name
                            ),
                            simulated_date: day_iso(d),
                        });
                    }
                }
            }
        }
        // A country's law adopted twice in one reference year would share an id: the first
        // keeps it.
        let mut ids = BTreeSet::new();
        events.retain(|e| ids.insert(e.id.clone()));
        unreferenced.retain(|e| ids.insert(e.id.clone()));
        let end = iso(s.clock().date);
        // HR12a: the main score is the page layer; Wikidata alone is a layer apart.
        let main = score("page", &events, &end);
        let wikidata_only = score("wikidata", &events, &end);
        EventsFile {
            version: VERSION,
            events,
            score: main,
            wikidata_only,
            unreferenced,
        }
    }
}

fn year(d: &str) -> i32 {
    d.get(..4).and_then(|y| y.parse().ok()).unwrap_or(0)
}

/// The score of the questions of one `source_kind` at the run's end (`YYYY-MM-DD`).
fn score(kind: &'static str, events: &[Event], end: &str) -> Layer {
    let mut l = Layer {
        source_kind: kind,
        ..Layer::default()
    };
    for e in events.iter().filter(|e| e.source_kind == kind) {
        l.questions += 1;
        let Some(reference) = e.reference_date.as_deref() else {
            continue;
        };
        let due = reference < end;
        match (&e.simulated_date, due) {
            (None, true) => l.missed += 1,
            (None, false) => {}
            (Some(_), false) => l.ahead += 1,
            (Some(d), true) => {
                let delay = year(d) - year(reference);
                if delay < -WINDOW {
                    l.early += 1;
                } else if delay > WINDOW {
                    l.late += 1;
                } else {
                    l.on_time += 1;
                }
            }
        }
        l.due += usize::from(due);
    }
    l
}

pub fn write(e: Events, data: &GameData, s: &Session, path: &str) -> Result<(), String> {
    let json = serde_json::to_string_pretty(&e.finish(data, s)).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| format!("{path}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> GameData {
        GameData::load(&crate::data_root::root()).unwrap()
    }

    #[test]
    fn a_layer_scores_only_its_own_questions() {
        let q = |id: &str, kind, reference: &str, simulated: Option<&str>| Event {
            id: id.into(),
            country: "GBR".into(),
            question: String::new(),
            reference_date: Some(reference.into()),
            simulated_date: simulated.map(str::to_owned),
            source: Some("x".into()),
            source_kind: kind,
        };
        let events = [
            q("a", "page", "1928-07-02", Some("1931-03-01")),
            q("b", "page", "1926-01-01", None),
            q("c", "page", "1940-01-01", Some("1932-01-01")),
            q("d", "page", "1927-01-01", Some("1934-01-01")),
            q("e", "wikidata", "1932-03-01", Some("1932-04-01")),
        ];
        let page = score("page", &events, "1935-01-01");
        assert_eq!(
            page,
            Layer {
                source_kind: "page",
                questions: 4,
                due: 3,
                on_time: 1,
                early: 0,
                late: 1,
                missed: 1,
                ahead: 1,
            }
        );
        assert_eq!(score("wikidata", &events, "1935-01-01").on_time, 1);
    }

    #[test]
    fn the_source_is_the_wikidata_part_of_the_line() {
        let line = "https://en.wikipedia.org/wiki/Manchukuo; Wikidata Q30623 P571";
        assert_eq!(wikidata(line, "Q30623"), "Wikidata Q30623 P571");
        assert_eq!(wikidata("https://x", "Q1"), "Wikidata Q1");
    }

    /// On 1 January 1925, before any tick: every dated law change and every heir is a question
    /// with its reference date and source, nothing has happened yet, and ids are unique.
    #[test]
    fn the_questions_of_1925_carry_their_sources() {
        let data = data();
        let s = crate::game::new_session(&data, 1, 1);
        let file = Events::new(&s).finish(&data, &s);
        let laws = file
            .events
            .iter()
            .filter(|e| e.id.contains("-law-"))
            .count();
        let heirs = file
            .events
            .iter()
            .filter(|e| e.id.ends_with("-independence"))
            .count();
        assert!(laws >= 100, "{laws} law questions");
        assert!(heirs >= 100, "{heirs} independences");
        assert_eq!(laws + heirs, file.events.len());
        for e in &file.events {
            assert!(e.reference_date.is_some(), "{}", e.id);
            assert!(
                e.source.as_deref().is_some_and(|s| !s.is_empty()),
                "{}",
                e.id
            );
            assert_eq!(e.simulated_date, None, "{}", e.id);
        }
        let mck = file.events.iter().find(|e| e.id == "MCK-independence");
        let mck = mck.expect("Manchukuo is an heir of the reference");
        assert_eq!(mck.reference_date.as_deref(), Some("1932-03-01"));
        assert_eq!(mck.source.as_deref(), Some("Wikidata Q30623 P571"));
        assert!(file.unreferenced.is_empty());
        assert!(file.events.iter().all(|e| e.source_kind
            == if e.id.contains("-law-") {
                "page"
            } else {
                "wikidata"
            }));
        // HR12a: the main score counts the laws only; the independences, dated by Wikidata
        // alone, count in their own layer.
        let page = &file.score;
        assert_eq!((page.source_kind, page.questions), ("page", laws));
        assert_eq!((page.due, page.on_time, page.ahead), (0, 0, 0));
        assert_eq!(
            (file.wikidata_only.source_kind, file.wikidata_only.questions),
            ("wikidata", heirs)
        );
        let ids: BTreeSet<&str> = file.events.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids.len(), file.events.len());
    }
}
