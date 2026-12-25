//! Small, honest charts: one y-axis each, thin marks, a quiet grid, and the values
//! under the finger.

use serde_json::Value;
use uxide::prelude::*;

use super::drawing::{Across, Mark, Point, Row as Shown, Stop, at, picture};
use super::theme::{HAIRLINE, MUTED, Style, shades};

/// Room for the axis labels and the marks at the edges.
const LEFT: f64 = 48.0;
const RIGHT: f64 = 12.0;
const TOP: f64 = 14.0;
const BOTTOM: f64 = 24.0;

pub const LINE_HEIGHT: f64 = 200.0;
pub const BAR_HEIGHT: f64 = 180.0;

type Format = fn(i64) -> String;

#[derive(Clone)]
pub struct Series {
    pub label: &'static str,
    pub color: Color,
    /// Moments, values and the radius of the dot.
    pub points: Vec<(i64, i64, f64)>,
}

/// Round numbers that cover the values, from the lowest to the highest.
pub fn nice_ticks(min: f64, max: f64, count: f64) -> Vec<f64> {
    let (mut min, mut max) = (min, max);
    if min == max {
        let around = if min == 0.0 { 1.0 } else { min.abs() };
        min -= around / 2.0;
        max += around / 2.0;
    }
    let span = max - min;
    let magnitude = 10_f64.powf((span / count).log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0]
        .into_iter()
        .map(|m| m * magnitude)
        .find(|step| span / step <= count)
        .unwrap_or(10.0 * magnitude);
    let first = (min / step).floor() as i64;
    let last = (max / step - 0.001).ceil() as i64;
    (first..=last).map(|index| index as f64 * step).collect()
}

/// Where values are up and down in a chart of this height.
struct Scale {
    ticks: Vec<f64>,
    height: f64,
}

impl Scale {
    fn y(&self, value: f64) -> f64 {
        let (min, max) = (self.ticks[0], self.ticks[self.ticks.len() - 1]);
        let inner = self.height - TOP - BOTTOM;
        TOP + inner - (value - min) / (max - min) * inner
    }

    fn grid(&self, format: Format) -> Vec<Mark> {
        let mut marks = Vec::new();
        for tick in &self.ticks {
            let y = self.y(*tick);
            let (width, color) = if *tick == 0.0 { (1.0, MUTED) } else { (0.5, HAIRLINE) };
            marks.push(Mark::line(vec![at(0.0, LEFT, y), at(1.0, -RIGHT, y)], width, color));
            marks.push(Mark::text(at(0.0, LEFT - 6.0, y), -1, format(tick.round() as i64), MUTED));
        }
        marks
    }
}

/// The place that is `share` of the way through the chart's inner width.
fn across(share: f64) -> Across {
    Across(share, LEFT - share * (LEFT + RIGHT))
}

pub struct LineChart {
    pub series: Vec<Series>,
    pub y: Format,
    pub x: Format,
    pub include_zero: bool,
    pub dots: bool,
    pub area: bool,
    /// A dashed line at a value, with its name.
    pub target: Option<(i64, String)>,
    pub summary: String,
}

impl LineChart {
    pub fn draw(&self) -> Value {
        let all = || self.series.iter().flat_map(|s| &s.points);
        let values: Vec<f64> = all()
            .map(|(_, y, _)| *y)
            .chain(self.target.iter().map(|(y, _)| *y))
            .chain(self.include_zero.then_some(0))
            .map(|y| y as f64)
            .collect();
        let (Some(first), Some(last)) = (all().map(|p| p.0).min(), all().map(|p| p.0).max()) else {
            return picture(self.summary.clone(), Vec::new(), Vec::new());
        };
        let low = values.iter().copied().fold(f64::INFINITY, f64::min);
        let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let scale = Scale { ticks: nice_ticks(low, high, 4.0), height: LINE_HEIGHT };
        let place = |x: i64, y: i64| {
            let share = if first == last { 0.5 } else { (x - first) as f64 / (last - first) as f64 };
            Point { x: across(share), y: scale.y(y as f64) }
        };

        let mut marks = scale.grid(self.y);
        for series in &self.series {
            let line: Vec<Point> = series.points.iter().map(|(x, y, _)| place(*x, *y)).collect();
            if self.area {
                let floor = scale.y(scale.ticks[0].max(0.0));
                let ends = [line.last(), line.first()].into_iter().flatten().map(|p| Point { y: floor, ..*p });
                marks.push(Mark::area(line.iter().copied().chain(ends).collect(), series.color));
            }
            marks.push(Mark::line(line, 2.0, series.color));
        }
        if self.dots {
            for series in &self.series {
                for (x, y, radius) in &series.points {
                    marks.push(Mark::dot(place(*x, *y), radius + 2.0, Color::Surface));
                    marks.push(Mark::dot(place(*x, *y), *radius, series.color));
                }
            }
        }
        if let Some((value, name)) = &self.target {
            let y = scale.y(*value as f64);
            marks.push(Mark::dashed(vec![at(0.0, LEFT, y), at(1.0, -RIGHT, y)], Color::Text));
            marks.push(Mark::text(at(1.0, -RIGHT, y - 9.0), -1, name.clone(), Color::Text));
        }
        let bottom = LINE_HEIGHT - 8.0;
        marks.push(Mark::text(at(0.0, LEFT, bottom), 1, (self.x)(first), MUTED));
        if first != last {
            marks.push(Mark::text(at(1.0, -RIGHT, bottom), -1, (self.x)(last), MUTED));
        }
        picture(self.summary.clone(), marks, self.stops(place))
    }

    fn stops(&self, place: impl Fn(i64, i64) -> Point) -> Vec<Stop> {
        let Some(primary) = self.series.first() else { return Vec::new() };
        let stop = |(at_x, at_y, _): &(i64, i64, f64)| {
            let x = place(*at_x, *at_y).x;
            let ends = vec![Point { x, y: TOP }, Point { x, y: LINE_HEIGHT - BOTTOM }];
            let mut marks = vec![Mark::line(ends, 1.0, MUTED)];
            let mut rows = Vec::new();
            for series in &self.series {
                let Some((px, py, radius)) = series.points.iter().find(|point| point.0 == *at_x) else { continue };
                marks.push(Mark::dot(place(*px, *py), radius + 4.0, Color::Surface));
                marks.push(Mark::dot(place(*px, *py), radius + 2.0, series.color));
                let row = Shown { color: shades(series.color), label: series.label.into(), value: (self.y)(*py) };
                rows.push(row);
            }
            Stop { x, marks, title: (self.x)(*at_x), rows }
        };
        primary.points.iter().map(stop).collect()
    }
}

pub struct Bar {
    pub label: String,
    pub detail: String,
    pub value: i64,
    pub color: Color,
}

pub fn bar_chart(bars: &[Bar], format: Format, summary: String) -> Value {
    let values = || bars.iter().map(|bar| bar.value as f64);
    let ticks = nice_ticks(values().fold(0.0, f64::min), values().fold(0.0, f64::max), 3.0);
    let scale = Scale { ticks, height: BAR_HEIGHT };
    let count = bars.len().max(1) as f64;
    // Some space is left between the bars; many of them get thin.
    let filled = if count > 24.0 { 0.8 } else { 0.62 };
    let every = bars.len().div_ceil(6).max(1);
    let zero = scale.y(0.0);
    let mut marks = scale.grid(format);
    let mut stops = Vec::new();
    for (index, bar) in bars.iter().enumerate() {
        let middle = (index as f64 + 0.5) / count;
        let half = filled / count / 2.0;
        let top = scale.y(bar.value as f64);
        let end = if bar.value != 0 && (top - zero).abs() < 1.5 { zero - 1.5 } else { top };
        let body = Mark::bar(
            Point { x: across(middle - half), y: zero },
            Point { x: across(middle + half), y: end },
            3.0,
            bar.color,
        );
        if index % every == 0 {
            marks.push(Mark::text(Point { x: across(middle), y: BAR_HEIGHT - 8.0 }, 0, bar.label.clone(), MUTED));
        }
        let ends = vec![Point { x: across(middle), y: TOP }, Point { x: across(middle), y: BAR_HEIGHT - BOTTOM }];
        stops.push(Stop {
            x: across(middle),
            marks: vec![Mark::line(ends, 1.0, MUTED), body.clone()],
            title: bar.detail.clone(),
            rows: vec![Shown { color: shades(bar.color), label: String::new(), value: format(bar.value) }],
        });
        marks.push(body);
    }
    picture(summary, marks, stops)
}

/// The names of the lines above a chart.
pub fn legend(series: &[Series]) -> Row {
    series.iter().fold(Row::new().gap(16), |row, series| {
        row.child(ux! {
            Row {
                gap: 6,
                align: Align::Center,
                justify: Justify::SpaceBetween,
                View { width: 14, height: 3, corner_radius: 1.5, background: series.color }
                {Style::Caption.say(series.label).color(MUTED)}
            }
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_are_round_and_cover_the_values() {
        assert_eq!(nice_ticks(0.0, 430_000.0, 4.0), [0.0, 200_000.0, 400_000.0, 600_000.0]);
        assert_eq!(nice_ticks(-120.0, 90.0, 4.0), [-200.0, -100.0, 0.0, 100.0]);
        assert_eq!(nice_ticks(5.0, 5.0, 4.0).first(), Some(&2.0));
        assert_eq!(nice_ticks(0.0, 0.0, 3.0), [-0.5, 0.0, 0.5]);
    }

    #[test]
    fn a_chart_of_one_moment_or_of_nothing_has_no_broken_numbers() {
        let mut chart = LineChart {
            series: vec![Series { label: "LPG", color: Color::Text, points: vec![(5, 7, 4.0)] }],
            y: |v| v.to_string(),
            x: |v| v.to_string(),
            include_zero: false,
            dots: true,
            area: true,
            target: None,
            summary: "Opis".into(),
        };
        assert!(!chart.draw().to_string().contains("null"));
        chart.series[0].points.clear();
        assert_eq!(chart.draw()["marks"], serde_json::json!([]));
        assert!(!bar_chart(&[], |v| v.to_string(), String::new()).to_string().contains("null"));
    }
}
