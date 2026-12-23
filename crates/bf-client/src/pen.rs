//! Drawings over the map: pen, highlighter, arrows, text and a laser that leaves nothing behind.
//!
//! They belong to the open campaign's screen and to nothing else: not written in the save, not
//! seen by the simulation. Every shape is kept in the map's texels, so it follows the camera.
//! This module is the model; `screens::pen` draws it and its toolbar.

use std::sync::Arc;

use egui::{Pos2, Rect, Vec2};

use crate::map::PenPointer;

/// Seconds a point of the laser's trail lasts.
pub const LASER_SECS: f64 = 1.0;
/// Steps the undo goes back.
const UNDO_STEPS: usize = 100;
/// Reach of the eraser and of the move tool around the pointer, in points.
pub const REACH: f32 = 9.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    Move,
    #[default]
    Pen,
    Marker,
    Arrow,
    Text,
    Eraser,
    Laser,
}

impl Tool {
    pub const ALL: [Tool; 7] = [
        Tool::Move,
        Tool::Pen,
        Tool::Marker,
        Tool::Arrow,
        Tool::Text,
        Tool::Eraser,
        Tool::Laser,
    ];

    /// The tool leaves something in the colour picked.
    pub fn has_color(self) -> bool {
        !matches!(self, Tool::Move | Tool::Eraser)
    }
}

/// Index of a drawing's colour in `screens::pen::COLORS`.
pub type Color = usize;

/// How thick a line is on the screen: it follows the zoom between two bounds, so that a line
/// drawn close is still seen from afar and one drawn from afar does not cover a country.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    /// Points at zoom 1.
    texels: f32,
    min: f32,
    max: f32,
}

impl Scale {
    fn new(points: f32, zoom: f32, min: f32, max: f32) -> Self {
        Self {
            texels: points / zoom,
            min,
            max,
        }
    }

    pub fn at(self, zoom: f32) -> f32 {
        (self.texels * zoom).clamp(self.min, self.max)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Stroke { points: Vec<Pos2>, marker: bool },
    Arrow { from: Pos2, to: Pos2 },
    Text { at: Pos2, text: String, wide: f32 },
}

/// One drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub shape: Shape,
    pub color: Color,
    /// Width of a line, or height of the letters.
    pub scale: Scale,
}

impl Item {
    /// The texels it covers at `zoom`, its thickness included.
    pub fn bounds(&self, zoom: f32) -> Rect {
        let size = self.scale.at(zoom) / zoom;
        match &self.shape {
            Shape::Stroke { points, .. } => Rect::from_points(points).expand(size / 2.0),
            // The head is a few widths across.
            Shape::Arrow { from, to } => Rect::from_two_pos(*from, *to).expand(size * 3.0),
            // `wide` is the text's width over its letters' height.
            Shape::Text { at, wide, .. } => {
                Rect::from_min_size(*at, Vec2::new(size * wide, size * 1.3))
            }
        }
    }

    /// `p` lies on it, within `reach` texels.
    fn hit(&self, p: Pos2, reach: f32, zoom: f32) -> bool {
        if !self.bounds(zoom).expand(reach).contains(p) {
            return false;
        }
        let near = reach + self.scale.at(zoom) / zoom / 2.0;
        match &self.shape {
            Shape::Stroke { points, .. } => match points.as_slice() {
                [one] => one.distance(p) <= near,
                all => all.windows(2).any(|w| to_segment(p, w[0], w[1]) <= near),
            },
            Shape::Arrow { from, to } => to_segment(p, *from, *to) <= near,
            Shape::Text { .. } => true,
        }
    }

    fn moved(&self, by: Vec2) -> Self {
        let mut out = self.clone();
        match &mut out.shape {
            Shape::Stroke { points, .. } => points.iter_mut().for_each(|p| *p += by),
            Shape::Arrow { from, to } => {
                *from += by;
                *to += by;
            }
            Shape::Text { at, .. } => *at += by,
        }
        out
    }
}

/// A text being written on the map.
#[derive(Clone, Debug)]
pub struct Writing {
    pub at: Pos2,
    pub text: String,
    pub color: Color,
    pub scale: Scale,
    /// Width over the letters' height, measured by the screen as it is written.
    pub wide: f32,
    /// The field has not taken the keyboard yet.
    pub fresh: bool,
    /// Was already on the map: the step to undo is recorded.
    reopened: bool,
}

/// What the button held down is doing.
#[derive(Clone, Debug)]
enum Gesture {
    Stroke(Vec<Pos2>),
    Arrow {
        from: Pos2,
        to: Pos2,
    },
    Erase {
        changed: bool,
    },
    Move {
        index: usize,
        last: Pos2,
        changed: bool,
    },
    Laser,
    /// A text opens here on the release: opened on the press, the release would count as a click
    /// outside its field and take the keyboard from it.
    Write(Pos2),
    /// The press belongs to the map (pan) or only ended a text.
    Nothing,
}

type Items = Vec<Arc<Item>>;

/// The drawings of the open campaign and the tool in hand.
#[derive(Default)]
pub struct Pen {
    /// The mode is on.
    pub on: bool,
    pub tool: Tool,
    /// Colour of the pen, the arrow, the text and the laser.
    ink: Option<Color>,
    /// The highlighter keeps a colour of its own.
    marker: Option<Color>,
    items: Items,
    undo: Vec<Items>,
    redo: Vec<Items>,
    gesture: Option<Gesture>,
    pub writing: Option<Writing>,
    /// The laser's trail: where, and when.
    laser: Vec<(Pos2, f64)>,
}

const RED: Color = 1;
const AMBER: Color = 3;

impl Pen {
    pub fn items(&self) -> &[Arc<Item>] {
        &self.items
    }

    pub fn color(&self) -> Color {
        match self.tool {
            Tool::Marker => self.marker.unwrap_or(AMBER),
            _ => self.ink.unwrap_or(RED),
        }
    }

    pub fn set_color(&mut self, color: Color) {
        match self.tool {
            Tool::Marker => self.marker = Some(color),
            _ => self.ink = Some(color),
        }
        if let Some(w) = &mut self.writing {
            w.color = color;
        }
    }

    pub fn pick(&mut self, tool: Tool) {
        self.commit_text();
        self.gesture = None;
        self.tool = tool;
    }

    /// Leaves the mode; the drawings stay on the map.
    pub fn leave(&mut self) {
        self.commit_text();
        self.gesture = None;
        self.on = false;
    }

    /// The primary button moves the map: the move tool, away from a drawing.
    pub fn pans(&self) -> bool {
        self.tool == Tool::Move && !matches!(self.gesture, Some(Gesture::Move { .. }))
    }

    /// The move tool would take a drawing at `p`.
    pub fn over_item(&self, p: Pos2, zoom: f32) -> bool {
        self.find(p, zoom).is_some()
    }

    fn find(&self, p: Pos2, zoom: f32) -> Option<usize> {
        self.items
            .iter()
            .rposition(|i| i.hit(p, REACH / zoom, zoom))
    }

    /// Records the drawings as they are, to come back to.
    fn step(&mut self) {
        if self.undo.len() == UNDO_STEPS {
            self.undo.remove(0);
        }
        self.undo.push(self.items.clone());
        self.redo.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self) {
        self.commit_text();
        self.gesture = None;
        if let Some(old) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.items, old));
        }
    }

    pub fn redo(&mut self) {
        self.commit_text();
        self.gesture = None;
        if let Some(new) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.items, new));
        }
    }

    /// Takes every drawing off the map; one undo brings them back.
    pub fn clear(&mut self) {
        self.commit_text();
        self.gesture = None;
        self.laser.clear();
        if !self.items.is_empty() {
            self.step();
            self.items.clear();
        }
    }

    pub fn add(&mut self, item: Item) {
        self.step();
        self.items.push(Arc::new(item));
    }

    /// The text being written goes on the map; an empty one goes nowhere.
    pub fn commit_text(&mut self) {
        let Some(w) = self.writing.take() else {
            return;
        };
        let text = w.text.trim();
        if text.is_empty() {
            return;
        }
        if !w.reopened {
            self.step();
        }
        self.items.push(Arc::new(Item {
            shape: Shape::Text {
                at: w.at,
                text: text.to_owned(),
                wide: w.wide,
            },
            color: w.color,
            scale: w.scale,
        }));
    }

    fn scale(&self, zoom: f32) -> Scale {
        match self.tool {
            Tool::Marker => Scale::new(16.0, zoom, 7.0, 44.0),
            Tool::Text => Scale::new(20.0, zoom, 10.0, 60.0),
            Tool::Arrow => Scale::new(4.0, zoom, 2.0, 11.0),
            _ => Scale::new(3.5, zoom, 1.8, 10.0),
        }
    }

    /// What the button is drawing now, not on the map yet.
    pub fn draft(&self, zoom: f32) -> Option<Item> {
        let shape = match self.gesture.as_ref()? {
            Gesture::Stroke(points) => Shape::Stroke {
                points: soften(points),
                marker: self.tool == Tool::Marker,
            },
            Gesture::Arrow { from, to } if from != to => Shape::Arrow {
                from: *from,
                to: *to,
            },
            _ => return None,
        };
        Some(Item {
            shape,
            color: self.color(),
            scale: self.scale(zoom),
        })
    }

    /// The laser's trail still seen at `now`, oldest first, with each point's age in seconds.
    pub fn laser(&mut self, now: f64) -> impl Iterator<Item = (Pos2, f64)> + '_ {
        self.laser.retain(|(_, at)| now - at < LASER_SECS);
        self.laser.iter().map(move |(p, at)| (*p, now - at))
    }

    /// Follows the primary button over the map.
    pub fn pointer(&mut self, p: &PenPointer, zoom: f32, now: f64) {
        let start = p.origin.or(p.hover).or_else(|| p.path.last().copied());
        if self.gesture.is_none() {
            // A click shorter than a frame begins and ends here.
            if !(p.down || p.clicked) {
                return;
            }
            let Some(start) = start else { return };
            self.press(start, zoom, now);
        }
        for &at in &p.path {
            self.drag(at, zoom, now);
        }
        if !p.down {
            self.release(zoom);
        }
    }

    fn press(&mut self, at: Pos2, zoom: f32, now: f64) {
        if self.writing.is_some() {
            // The click outside the text ends it, and does nothing else.
            self.commit_text();
            self.gesture = Some(Gesture::Nothing);
            return;
        }
        self.gesture = Some(match self.tool {
            Tool::Pen | Tool::Marker => Gesture::Stroke(vec![at]),
            Tool::Arrow => Gesture::Arrow { from: at, to: at },
            Tool::Eraser => Gesture::Erase { changed: false },
            Tool::Move => match self.find(at, zoom) {
                Some(index) => Gesture::Move {
                    index,
                    last: at,
                    changed: false,
                },
                None => Gesture::Nothing,
            },
            Tool::Laser => Gesture::Laser,
            Tool::Text => Gesture::Write(at),
        });
        self.drag(at, zoom, now);
    }

    fn drag(&mut self, at: Pos2, zoom: f32, now: f64) {
        let Some(mut gesture) = self.gesture.take() else {
            return;
        };
        match &mut gesture {
            Gesture::Stroke(points) => {
                // Closer than a point and a half says nothing about the curve.
                if points.last().is_none_or(|l| l.distance(at) * zoom >= 1.5) {
                    points.push(at);
                }
            }
            Gesture::Arrow { to, .. } => *to = at,
            Gesture::Erase { changed } => {
                if self.find(at, zoom).is_some() {
                    if !*changed {
                        self.step();
                        *changed = true;
                    }
                    self.items.retain(|i| !i.hit(at, REACH / zoom, zoom));
                }
            }
            Gesture::Move {
                index,
                last,
                changed,
            } => {
                let by = at - *last;
                if by != Vec2::ZERO {
                    if !*changed {
                        self.step();
                        *changed = true;
                    }
                    if let Some(i) = self.items.get_mut(*index) {
                        *i = Arc::new(i.moved(by));
                    }
                    *last = at;
                }
            }
            Gesture::Laser => self.laser.push((at, now)),
            Gesture::Write(_) | Gesture::Nothing => {}
        }
        self.gesture = Some(gesture);
    }

    fn release(&mut self, zoom: f32) {
        let color = self.color();
        let scale = self.scale(zoom);
        let shape = match self.gesture.take() {
            Some(Gesture::Stroke(points)) => Shape::Stroke {
                points: smooth(&points, zoom),
                marker: self.tool == Tool::Marker,
            },
            // A click is no arrow.
            Some(Gesture::Arrow { from, to }) if from.distance(to) * zoom >= 8.0 => {
                Shape::Arrow { from, to }
            }
            Some(Gesture::Write(at)) => return self.write_at(at, zoom),
            _ => return,
        };
        self.add(Item {
            shape,
            color,
            scale,
        });
    }

    /// Opens the text under `at` to change it, or a new one there.
    fn write_at(&mut self, at: Pos2, zoom: f32) {
        let old = self
            .find(at, zoom)
            .and_then(|i| match &self.items[i].shape {
                Shape::Text { at, text, wide } => Some((i, *at, text.clone(), *wide)),
                _ => None,
            });
        self.writing = Some(match old {
            Some((i, at, text, wide)) => {
                self.step();
                let item = self.items.remove(i);
                Writing {
                    at,
                    text,
                    color: item.color,
                    scale: item.scale,
                    wide,
                    fresh: true,
                    reopened: true,
                }
            }
            None => {
                let scale = self.scale(zoom);
                Writing {
                    // The click falls at the middle of the first letter.
                    at: at - Vec2::new(0.0, scale.at(zoom) / zoom * 0.65),
                    text: String::new(),
                    color: self.color(),
                    scale,
                    wide: 0.0,
                    fresh: true,
                    reopened: false,
                }
            }
        });
    }
}

fn to_segment(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let len = ab.length_sq();
    let t = if len > 0.0 {
        ((p - a).dot(ab) / len).clamp(0.0, 1.0)
    } else {
        0.0
    };
    p.distance(a + ab * t)
}

/// Takes the hand's tremor off: each point moves toward its neighbours, the ends stay.
fn soften(points: &[Pos2]) -> Vec<Pos2> {
    let mut out = points.to_vec();
    for _ in 0..2 {
        let from = out.clone();
        for i in 1..from.len().saturating_sub(1) {
            let (a, b, c) = (from[i - 1], from[i], from[i + 1]);
            out[i] = Pos2::new((a.x + 2.0 * b.x + c.x) / 4.0, (a.y + 2.0 * b.y + c.y) / 4.0);
        }
    }
    out
}

/// The stroke as it stays on the map: softened, without the points that add nothing to its
/// curve, and rounded through the ones left.
fn smooth(points: &[Pos2], zoom: f32) -> Vec<Pos2> {
    let kept = simplify(&soften(points), 0.6 / zoom);
    if kept.len() < 3 {
        return kept;
    }
    let mut out = vec![kept[0]];
    for i in 0..kept.len() - 1 {
        let p1 = kept[i];
        let p2 = kept[i + 1];
        let p0 = if i == 0 { p1 } else { kept[i - 1] };
        let p3 = *kept.get(i + 2).unwrap_or(&p2);
        let steps = ((p1.distance(p2) * zoom / 7.0).ceil() as usize).clamp(1, 10);
        for s in 1..=steps {
            let t = s as f32 / steps as f32;
            let (t2, t3) = (t * t, t * t * t);
            // Catmull-Rom.
            let f = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b
                    + (c - a) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2
                    + (3.0 * b - a - 3.0 * c + d) * t3)
            };
            out.push(Pos2::new(
                f(p0.x, p1.x, p2.x, p3.x),
                f(p0.y, p1.y, p2.y, p3.y),
            ));
        }
    }
    out
}

/// Ramer–Douglas–Peucker: drops the points closer than `off` to the line through the others.
fn simplify(points: &[Pos2], off: f32) -> Vec<Pos2> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let mut keep = vec![false; points.len()];
    keep[0] = true;
    keep[points.len() - 1] = true;
    let mut spans = vec![(0, points.len() - 1)];
    while let Some((a, b)) = spans.pop() {
        let far = (a + 1..b)
            .map(|i| (i, to_segment(points[i], points[a], points[b])))
            .max_by(|x, y| x.1.total_cmp(&y.1));
        if let Some((i, d)) = far
            && d > off
        {
            keep[i] = true;
            spans.push((a, i));
            spans.push((i, b));
        }
    }
    points
        .iter()
        .zip(keep)
        .filter_map(|(p, k)| k.then_some(*p))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32, y: f32) -> Pos2 {
        Pos2::new(x, y)
    }

    fn gesture(pen: &mut Pen, points: &[Pos2], zoom: f32) {
        for (i, p) in points.iter().enumerate() {
            pen.pointer(
                &PenPointer {
                    hover: Some(*p),
                    origin: Some(points[0]),
                    path: if i == 0 { vec![] } else { vec![*p] },
                    down: true,
                    clicked: false,
                },
                zoom,
                0.0,
            );
        }
        pen.pointer(&PenPointer::default(), zoom, 0.0);
    }

    #[test]
    fn a_stroke_is_smoothed_and_keeps_its_ends() {
        let mut pen = Pen::default();
        // A straight line with a tremor of a point.
        let raw: Vec<Pos2> = (0..200)
            .map(|i| at(100.0 + i as f32 * 2.0, 50.0 + (i % 2) as f32))
            .collect();
        gesture(&mut pen, &raw, 1.0);
        let Shape::Stroke { points, marker } = &pen.items()[0].shape else {
            panic!("no stroke");
        };
        assert!(!marker);
        assert_eq!(points[0], raw[0]);
        assert!(points.last().unwrap().distance(raw[199]) < 0.01);
        assert!(points.len() < 60, "{} points", points.len());
        assert!(points.iter().all(|p| (p.y - 50.5).abs() < 1.0));
    }

    #[test]
    fn undo_redo_and_clear() {
        let mut pen = Pen::default();
        gesture(&mut pen, &[at(0.0, 0.0), at(50.0, 0.0)], 1.0);
        pen.pick(Tool::Arrow);
        gesture(&mut pen, &[at(0.0, 100.0), at(80.0, 100.0)], 1.0);
        // A click with the arrow draws nothing.
        gesture(&mut pen, &[at(0.0, 200.0)], 1.0);
        assert_eq!(pen.items().len(), 2);
        pen.undo();
        assert_eq!(pen.items().len(), 1);
        pen.redo();
        assert_eq!(pen.items().len(), 2);
        pen.clear();
        assert!(pen.items().is_empty());
        pen.undo();
        assert_eq!(pen.items().len(), 2);
        // Drawing after an undo drops what was undone.
        pen.undo();
        gesture(&mut pen, &[at(0.0, 0.0), at(90.0, 90.0)], 1.0);
        assert!(!pen.can_redo());
        assert_eq!(pen.items().len(), 2);
    }

    #[test]
    fn the_eraser_takes_whole_drawings_in_one_step() {
        let mut pen = Pen::default();
        for y in [0.0, 40.0, 200.0] {
            gesture(&mut pen, &[at(0.0, y), at(100.0, y)], 1.0);
        }
        pen.pick(Tool::Eraser);
        gesture(
            &mut pen,
            &[at(50.0, -30.0), at(50.0, 0.0), at(50.0, 41.0)],
            1.0,
        );
        assert_eq!(pen.items().len(), 1);
        pen.undo();
        assert_eq!(pen.items().len(), 3);
        // A pass over nothing leaves no step.
        let steps = pen.undo.len();
        gesture(&mut pen, &[at(500.0, 500.0), at(600.0, 500.0)], 1.0);
        assert_eq!(pen.undo.len(), steps);
    }

    #[test]
    fn the_move_tool_takes_a_drawing_or_leaves_the_map_to_pan() {
        let mut pen = Pen::default();
        pen.pick(Tool::Arrow);
        gesture(&mut pen, &[at(0.0, 0.0), at(100.0, 0.0)], 1.0);
        pen.pick(Tool::Move);
        assert!(pen.pans());
        gesture(
            &mut pen,
            &[at(50.0, 0.0), at(60.0, 5.0), at(70.0, 10.0)],
            1.0,
        );
        assert_eq!(
            pen.items()[0].shape,
            Shape::Arrow {
                from: at(20.0, 10.0),
                to: at(120.0, 10.0)
            }
        );
        pen.undo();
        assert!(matches!(pen.items()[0].shape, Shape::Arrow { from, .. } if from == at(0.0, 0.0)));
        let before = pen.items().to_vec();
        gesture(&mut pen, &[at(300.0, 300.0), at(350.0, 300.0)], 1.0);
        assert_eq!(pen.items(), before);
    }

    #[test]
    fn a_text_is_written_changed_and_dropped_when_empty() {
        let mut pen = Pen::default();
        pen.pick(Tool::Text);
        gesture(&mut pen, &[at(10.0, 10.0)], 1.0);
        let w = pen.writing.as_mut().expect("writing");
        w.text = " Ruhr ".into();
        w.wide = 2.5;
        // The click outside ends it and opens no other.
        gesture(&mut pen, &[at(400.0, 400.0)], 1.0);
        assert!(pen.writing.is_none());
        assert!(matches!(&pen.items()[0].shape, Shape::Text { text, .. } if text == "Ruhr"));
        // Clicking the text opens it again; emptied, it goes, and an undo brings it back.
        gesture(&mut pen, &[at(20.0, 10.0)], 1.0);
        assert_eq!(pen.writing.as_ref().unwrap().text, "Ruhr");
        pen.writing.as_mut().unwrap().text.clear();
        pen.commit_text();
        assert!(pen.items().is_empty());
        pen.undo();
        assert_eq!(pen.items().len(), 1);
    }

    #[test]
    fn the_laser_leaves_nothing() {
        let mut pen = Pen::default();
        pen.pick(Tool::Laser);
        gesture(&mut pen, &[at(0.0, 0.0), at(50.0, 0.0)], 1.0);
        assert!(pen.items().is_empty() && !pen.can_undo());
        assert_eq!(pen.laser(0.5).count(), 2);
        assert_eq!(pen.laser(1.1).count(), 0);
    }

    #[test]
    fn a_line_follows_the_zoom_between_bounds() {
        let mut pen = Pen::default();
        gesture(&mut pen, &[at(0.0, 0.0), at(50.0, 0.0)], 1.0);
        let s = pen.items()[0].scale;
        assert_eq!(s.at(1.0), 3.5);
        assert_eq!(s.at(2.0), 7.0);
        assert_eq!(s.at(6.0), 10.0);
        assert_eq!(s.at(0.1), 1.8);
    }
}
