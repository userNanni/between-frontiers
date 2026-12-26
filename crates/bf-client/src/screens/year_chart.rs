//! The chart of a figure year by year, as the tips draw it: a line over a faint band, with a few
//! round values at its left and the years under it.

use bf_ui_kit::theme::sans;
use bf_ui_kit::tokens::{color, radius, size, space};
use egui::{Pos2, Rect, Stroke, Ui, pos2, vec2};

const PLOT_H: f32 = 82.0;
/// Height of the row of years under the plot.
const AXIS_H: f32 = 16.0;
const INNER: f32 = 6.0;

/// A figure year by year, and the lines under its chart, written.
pub struct Series {
    /// Year and value, the years rising.
    pub points: Vec<(i32, f64)>,
    pub lines: Vec<String>,
    /// The least span the chart's height shows: a change of a tenth of a point does not fill it.
    pub floor: f64,
    /// The round values of the scale, written.
    pub marks: Vec<(f64, String)>,
    /// A level the figure goes to, dashed across the chart and always inside it.
    pub goal: Option<f64>,
}

impl Series {
    /// `write` writes a value of the scale, shorter than in the lines where it can.
    pub fn new(
        points: Vec<(i32, f64)>,
        lines: Vec<String>,
        floor: f64,
        write: impl Fn(f64) -> String,
    ) -> Self {
        Self::build(points, None, lines, floor, write)
    }

    /// The same with the level the figure goes to.
    pub fn toward(
        points: Vec<(i32, f64)>,
        goal: f64,
        lines: Vec<String>,
        floor: f64,
        write: impl Fn(f64) -> String,
    ) -> Self {
        Self::build(points, Some(goal), lines, floor, write)
    }

    fn build(
        points: Vec<(i32, f64)>,
        goal: Option<f64>,
        lines: Vec<String>,
        floor: f64,
        write: impl Fn(f64) -> String,
    ) -> Self {
        let mut marks: Vec<(f64, String)> = Vec::new();
        if let Some((lo, hi)) = window(&points, goal, floor) {
            for v in round_values(lo, hi) {
                let text = write(v);
                // Two values that round to the same text say nothing apart.
                if marks.last().is_none_or(|m| m.1 != text) {
                    marks.push((v, text));
                }
            }
        }
        Self {
            points,
            lines,
            floor,
            marks,
            goal,
        }
    }

    pub fn show(&self, ui: &mut Ui) {
        ui.add_space(space::XS);
        if let Some((lo, hi)) = window(&self.points, self.goal, self.floor) {
            self.plot(ui, lo, hi);
        }
        for l in &self.lines {
            ui.label(
                egui::RichText::new(l)
                    .font(sans(size::CAPTION))
                    .color(color::TEXT_MUTED),
            );
        }
    }

    fn plot(&self, ui: &mut Ui, lo: f64, hi: f64) {
        let (rect, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), PLOT_H + AXIS_H),
            egui::Sense::hover(),
        );
        let p = ui.painter();
        let font = sans(size::CAPTION);
        let marks: Vec<_> = self
            .marks
            .iter()
            .map(|(v, text)| {
                let g = p.layout_no_wrap(text.clone(), font.clone(), color::TEXT_MUTED);
                (*v, g)
            })
            .collect();
        let scale = marks.iter().map(|m| m.1.size().x).fold(0.0, f32::max) + space::XS;
        let plot = Rect::from_min_max(rect.min + vec2(scale, 0.0), rect.max - vec2(0.0, AXIS_H));
        p.rect_filled(plot, radius::SM, color::SURFACE_SUNKEN);
        let inner = plot.shrink(INNER);
        let (first, last) = (self.points[0].0, self.points[self.points.len() - 1].0);
        let years = (last - first).max(1) as f32;
        let x = |year: i32| inner.left() + inner.width() * (year - first) as f32 / years;
        let y = |v: f64| inner.bottom() - inner.height() * ((v - lo) / (hi - lo)) as f32;
        let hair = Stroke::new(1.0, color::BORDER);
        for (v, g) in marks {
            let at = y(v);
            p.hline(plot.x_range(), at, hair);
            let corner = pos2(plot.left() - space::XS - g.size().x, at - g.size().y / 2.0);
            p.galley(corner, g, color::TEXT_MUTED);
        }
        for year in year_marks(first, last, inner.width()) {
            let at = x(year);
            p.vline(at, plot.y_range(), hair);
            let g = p.layout_no_wrap(year.to_string(), font.clone(), color::TEXT_MUTED);
            // The first and the last stay under the plot.
            let left = (at - g.size().x / 2.0).clamp(plot.left(), plot.right() - g.size().x);
            p.galley(pos2(left, plot.bottom() + 2.0), g, color::TEXT_MUTED);
        }
        if let Some(goal) = self.goal {
            let at = y(goal);
            let ends = [pos2(plot.left(), at), pos2(plot.right(), at)];
            let stroke = Stroke::new(1.0, color::TEXT_MUTED);
            p.extend(egui::Shape::dashed_line(&ends, stroke, 4.0, 3.0));
        }
        let line: Vec<Pos2> = self.points.iter().map(|q| pos2(x(q.0), y(q.1))).collect();
        let end = line.last().copied();
        p.add(egui::Shape::line(line, Stroke::new(1.5, color::ACCENT)));
        if let Some(end) = end {
            p.circle_filled(end, 2.5, color::ACCENT);
        }
    }
}

/// The values the plot's height shows: at least the floor's span, centred on the figure's own, so
/// that a flat figure draws flat, and the goal with it. `None` with fewer than two years.
fn window(points: &[(i32, f64)], goal: Option<f64>, floor: f64) -> Option<(f64, f64)> {
    if points.len() < 2 {
        return None;
    }
    let values = || points.iter().map(|q| q.1).chain(goal);
    let lo = values().fold(f64::INFINITY, f64::min);
    let hi = values().fold(f64::NEG_INFINITY, f64::max);
    let half = (hi - lo).max(floor).max(1e-9) / 2.0;
    let middle = (lo + hi) / 2.0;
    Some((middle - half, middle + half))
}

/// Two to five round values from `lo` to `hi`, a step of 1, 2 or 5 times a power of ten apart: the
/// widest step that leaves two.
fn round_values(lo: f64, hi: f64) -> Vec<f64> {
    let top = 10f64.powf((hi - lo).log10().ceil());
    let mut out = Vec::new();
    for step in [1.0, 0.5, 0.2, 0.1, 0.05].map(|s| s * top) {
        // Whole multiples: a sum of steps would drift off the round value.
        let (from, to) = ((lo / step).ceil() as i64, (hi / step).floor() as i64);
        out = (from..=to).map(|k| k as f64 * step).collect();
        if out.len() >= 2 {
            break;
        }
    }
    out
}

/// The years marked under the plot: whole multiples of the step, or the two ends where fewer than
/// two of them fall between.
fn year_marks(first: i32, last: i32, width: f32) -> Vec<i32> {
    let step = year_step((last - first) as f32, width);
    let marks: Vec<i32> = (first..=last).filter(|y| y.rem_euclid(step) == 0).collect();
    if marks.len() < 2 {
        vec![first, last]
    } else {
        marks
    }
}

/// Years between the marks of an axis, so that they stay some 60 points apart.
pub fn year_step(years: f32, width: f32) -> i32 {
    let most = (width / 60.0).max(1.0);
    [1, 2, 5, 10, 20, 25, 50]
        .into_iter()
        .find(|s| years / *s as f32 <= most)
        .unwrap_or(100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scale_has_two_to_five_round_values() {
        for (lo, hi) in [
            (0.41, 0.46),
            (0.0, 1.0),
            (-3.0, 2.0),
            (6.1e6, 6.9e6),
            (4_304.0, 11_457.0),
            (99.9, 104.9),
            (-922e6, 4.5e9),
            (1.375e12, 1.52e12),
        ] {
            let v = round_values(lo, hi);
            assert!((2..=5).contains(&v.len()), "{lo} to {hi}: {v:?}");
            assert!(v.iter().all(|x| (lo..=hi).contains(x)), "{v:?}");
        }
        assert_eq!(round_values(0.0, 1.0), [0.0, 1.0]);
        assert_eq!(round_values(-5.0, 5.0), [-5.0, 0.0, 5.0]);
    }

    #[test]
    fn the_goal_is_inside_the_chart() {
        let points = [(1930, 10.0), (1931, 12.0)];
        assert_eq!(window(&points, None, 0.0), Some((10.0, 12.0)));
        assert_eq!(window(&points, Some(30.0), 0.0), Some((10.0, 30.0)));
        assert_eq!(window(&points, Some(4.0), 0.0), Some((4.0, 12.0)));
    }

    #[test]
    fn an_axis_marks_two_years_at_least() {
        assert_eq!(year_marks(1925, 1927, 110.0), [1925, 1927]);
        assert_eq!(year_marks(1925, 1927, 280.0), [1925, 1926, 1927]);
        assert_eq!(year_marks(1925, 1935, 280.0), [1925, 1930, 1935]);
    }

    #[test]
    fn the_years_of_the_axis_keep_their_distance() {
        for years in [1.0f32, 5.0, 10.0, 26.0, 101.0] {
            for width in [240.0f32, 480.0, 900.0] {
                let step = year_step(years, width);
                assert!(
                    width * step as f32 / years >= 55.0,
                    "{years} {width}: {step}"
                );
            }
        }
    }

    /// Every number of the axes inside the chart and clear of the others, from two closed years to
    /// a whole campaign, flat or steep, in a narrow tip and in a wide one.
    #[test]
    fn the_axes_keep_their_numbers_apart() {
        let ctx = egui::Context::default();
        bf_ui_kit::theme::install(&ctx);
        for years in [2, 3, 7, 26, 101] {
            for (from, by) in [(0.43, 0.0), (0.43, 0.003), (7.4e6, 9e4), (-9e8, 3.1e7)] {
                for width in [200.0, 340.0, 420.0] {
                    let points = (0..years)
                        .map(|k| (1925 + k, from + by * f64::from(k)))
                        .collect();
                    let s = Series::new(points, Vec::new(), f64::abs(from) * 0.1, |v| {
                        format!("{v:.2}")
                    });
                    let mut area = Rect::NOTHING;
                    let mut out = None;
                    // The fonts settle in the first frame.
                    for _ in 0..2 {
                        let input = egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(640.0, 480.0))),
                            ..Default::default()
                        };
                        let mut frame = ctx.run_ui(input, |ui| {
                            ui.set_max_width(width);
                            area = ui.scope(|ui| s.show(ui)).response.rect;
                        });
                        frame.textures_delta.clear();
                        out = Some(frame);
                    }
                    let texts: Vec<Rect> = out
                        .expect("a frame")
                        .shapes
                        .iter()
                        .filter_map(|c| match &c.shape {
                            egui::Shape::Text(t) => {
                                Some(Rect::from_min_size(t.pos, t.galley.size()))
                            }
                            _ => None,
                        })
                        .collect();
                    let case = format!("{years} years from {from} by {by} in {width}");
                    assert!(texts.len() >= 4, "{case}: {} numbers", texts.len());
                    for (k, a) in texts.iter().enumerate() {
                        assert!(area.expand(4.0).contains_rect(*a), "{case}: {a:?} {area:?}");
                        for b in &texts[k + 1..] {
                            assert!(!a.shrink(0.5).intersects(*b), "{case}: {a:?} {b:?}");
                        }
                    }
                }
            }
        }
    }
}
