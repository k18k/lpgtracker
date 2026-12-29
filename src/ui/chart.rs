//! Small, honest charts: one y-axis each, thin marks, a quiet grid, and the values
//! under the finger.

use uxide::prelude::*;

use super::drawing::caption;
use super::theme::{HAIRLINE, MUTED, ON_PYLON, ON_PYLON_MUTED, PYLON, Style};

/// Room for the axis labels and the marks at the edges.
const LEFT: f64 = 48.0;
const RIGHT: f64 = 12.0;
const TOP: f64 = 14.0;
const BOTTOM: f64 = 24.0;

const LINE_HEIGHT: f64 = 200.0;
const BAR_HEIGHT: f64 = 180.0;

type Format = fn(i64) -> String;

#[derive(Clone)]
pub struct Series {
    pub label: String,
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

    fn grid(&self, width: f64, format: Format) -> Vec<Shape> {
        let mut shapes = Vec::new();
        for tick in &self.ticks {
            let y = self.y(*tick);
            let (thick, color) = if *tick == 0.0 { (1.0, MUTED) } else { (0.5, HAIRLINE) };
            shapes.push(Shape::line([(LEFT, y), (width - RIGHT, y)], thick, color));
            shapes.push(caption(format(tick.round() as i64), LEFT - 6.0, y, Align::End, MUTED));
        }
        shapes
    }
}

/// The place that is `share` of the way through the inside of a chart this wide.
fn across(share: f64, width: f64) -> f64 {
    LEFT + share * (width - LEFT - RIGHT)
}

/// The line under the finger.
fn marker(x: f64, height: f64) -> Shape {
    Shape::line([(x, TOP), (x, height - BOTTOM)], 1, MUTED)
}

/// A place a finger can stop at, and the values it shows.
struct Stop {
    /// How far through the inside of the chart it is, from 0 to 1.
    share: f64,
    title: String,
    /// The color, the name and the value of each line.
    rows: Vec<(Color, String, String)>,
}

/// What `shown` needs to know about a chart.
pub trait Chart {
    fn height(&self) -> f64;
    /// Tells people who cannot see the chart what it shows.
    fn summary(&self) -> String;
    #[expect(private_interfaces)]
    fn stops(&self) -> Vec<Stop>;
    /// The chart on this width, with the stop under the finger pointed out.
    fn draw(&self, width: f64, held: Option<usize>) -> Vec<Shape>;
}

/// Shows a chart. A finger that rests on it gets the values there.
pub fn shown(chart: impl Chart + 'static) -> Layers {
    let held = signal(None::<usize>);
    let width = signal(0.0);
    let (height, summary, stops) = (chart.height(), chart.summary(), stored(chart.stops()));
    let shapes = move |size: Size| {
        width.set(size.width);
        chart.draw(size.width, held.get())
    };
    let hold = move |place: Option<Point>| {
        let nearest = place.and_then(|place| {
            let away = |stop: &Stop| (across(stop.share, width.get_untracked()) - place.x).abs();
            stops.with(|stops| (0..stops.len()).min_by(|a, b| away(&stops[*a]).total_cmp(&away(&stops[*b]))))
        });
        if nearest != held.get_untracked() {
            held.set(nearest);
            if nearest.is_some() {
                haptic();
            }
        }
    };
    ux! {
        Layers {
            height: height,
            Canvas { height: height, label: summary, shapes: shapes, on_hold: hold }
            if let Some(index) = held.get() {
                {stops.with(|stops| card(&stops[index]))}
            }
        }
    }
}

/// The values of a stop, on the side of the chart where the finger is not.
fn card(stop: &Stop) -> View {
    let mut card = View::new()
        .padding(8)
        .gap(3)
        .corner_radius(8)
        .background(PYLON)
        .child(Style::Caption.say(stop.title.as_str()).color(ON_PYLON_MUTED));
    for (color, name, value) in &stop.rows {
        let mut row = Row::new()
            .gap(6)
            .align(Align::Center)
            .child(View::new().width(8).height(8).corner_radius(2).background(*color));
        if !name.is_empty() {
            row = row.child(Style::Caption.say(name.as_str()).color(ON_PYLON_MUTED));
        }
        card = card.child(row.child(Style::Caption.say(value.as_str()).weight(Weight::Medium).color(ON_PYLON)));
    }
    View::new().align(if stop.share < 0.5 { Align::End } else { Align::Start }).child(card)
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
    /// The first and the last moment.
    fn ends(&self) -> Option<(i64, i64)> {
        let moments = || self.series.iter().flat_map(|s| &s.points).map(|point| point.0);
        moments().min().zip(moments().max())
    }

    fn share(&self, moment: i64) -> f64 {
        match self.ends() {
            Some((first, last)) if first != last => (moment - first) as f64 / (last - first) as f64,
            _ => 0.5,
        }
    }
}

impl Chart for LineChart {
    fn height(&self) -> f64 {
        LINE_HEIGHT
    }

    fn summary(&self) -> String {
        self.summary.clone()
    }

    #[expect(private_interfaces)]
    fn stops(&self) -> Vec<Stop> {
        let Some(primary) = self.series.first() else { return Vec::new() };
        let stop = |(moment, ..): &(i64, i64, f64)| {
            let value = |series: &Series| {
                let point = series.points.iter().find(|point| point.0 == *moment)?;
                Some((series.color, series.label.clone(), (self.y)(point.1)))
            };
            let rows = self.series.iter().filter_map(value).collect();
            Stop { share: self.share(*moment), title: (self.x)(*moment), rows }
        };
        primary.points.iter().map(stop).collect()
    }

    fn draw(&self, width: f64, held: Option<usize>) -> Vec<Shape> {
        let Some((first, last)) = self.ends() else { return Vec::new() };
        let values = self.series.iter().flat_map(|s| &s.points).map(|point| point.1);
        let values = values.chain(self.target.iter().map(|(y, _)| *y)).chain(self.include_zero.then_some(0));
        let (low, high) =
            values.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), y| (low.min(y as f64), high.max(y as f64)));
        let scale = Scale { ticks: nice_ticks(low, high, 4.0), height: LINE_HEIGHT };
        let place = |x: i64, y: i64| Point { x: across(self.share(x), width), y: scale.y(y as f64) };
        let dot = |at: Point, radius: f64, color: Color| {
            [Shape::dot(at.x, at.y, radius + 2.0, Color::Surface), Shape::dot(at.x, at.y, radius, color)]
        };

        let mut shapes = scale.grid(width, self.y);
        for series in &self.series {
            let line: Vec<Point> = series.points.iter().map(|(x, y, _)| place(*x, *y)).collect();
            if self.area {
                let floor = scale.y(scale.ticks[0].max(0.0));
                let ends = [line.last(), line.first()].into_iter().flatten().map(|p| Point { y: floor, ..*p });
                shapes.push(Shape::area(line.iter().copied().chain(ends), series.color.alpha(0.14)));
            }
            shapes.push(Shape::line(line, 2, series.color));
        }
        if self.dots {
            for series in &self.series {
                shapes
                    .extend(series.points.iter().flat_map(|(x, y, radius)| dot(place(*x, *y), *radius, series.color)));
            }
        }
        if let Some((value, name)) = &self.target {
            let y = scale.y(*value as f64);
            shapes.push(Shape::line([(LEFT, y), (width - RIGHT, y)], 1, Color::Text).dashed(4));
            shapes.push(caption(name.as_str(), width - RIGHT, y - 9.0, Align::End, Color::Text));
        }
        let bottom = LINE_HEIGHT - 8.0;
        shapes.push(caption((self.x)(first), LEFT, bottom, Align::Start, MUTED));
        if first != last {
            shapes.push(caption((self.x)(last), width - RIGHT, bottom, Align::End, MUTED));
        }
        let moment = held.and_then(|index| self.series.first()?.points.get(index)).map(|point| point.0);
        if let Some(moment) = moment {
            shapes.push(marker(across(self.share(moment), width), LINE_HEIGHT));
            for series in &self.series {
                let point = series.points.iter().find(|point| point.0 == moment);
                shapes.extend(
                    point.into_iter().flat_map(|(x, y, radius)| dot(place(*x, *y), radius + 2.0, series.color)),
                );
            }
        }
        shapes
    }
}

pub struct Bar {
    pub label: String,
    pub detail: String,
    pub value: i64,
    pub color: Color,
}

pub struct BarChart {
    pub bars: Vec<Bar>,
    pub format: Format,
    pub summary: String,
}

impl BarChart {
    /// Where the middle of a bar is.
    fn share(&self, index: usize) -> f64 {
        (index as f64 + 0.5) / self.bars.len().max(1) as f64
    }
}

impl Chart for BarChart {
    fn height(&self) -> f64 {
        BAR_HEIGHT
    }

    fn summary(&self) -> String {
        self.summary.clone()
    }

    #[expect(private_interfaces)]
    fn stops(&self) -> Vec<Stop> {
        let stop = |(index, bar): (usize, &Bar)| Stop {
            share: self.share(index),
            title: bar.detail.clone(),
            rows: vec![(bar.color, String::new(), (self.format)(bar.value))],
        };
        self.bars.iter().enumerate().map(stop).collect()
    }

    fn draw(&self, width: f64, held: Option<usize>) -> Vec<Shape> {
        let values = || self.bars.iter().map(|bar| bar.value as f64);
        let ticks = nice_ticks(values().fold(0.0, f64::min), values().fold(0.0, f64::max), 3.0);
        let scale = Scale { ticks, height: BAR_HEIGHT };
        let count = self.bars.len();
        // Some space is left between the bars; many of them get thin.
        let filled = if count > 24 { 0.8 } else { 0.62 };
        let wide = filled * (width - LEFT - RIGHT) / count.max(1) as f64;
        let every = count.div_ceil(6).max(1);
        let zero = scale.y(0.0);
        let mut shapes = scale.grid(width, self.format);
        for (index, bar) in self.bars.iter().enumerate() {
            let middle = across(self.share(index), width);
            if held == Some(index) {
                shapes.push(marker(middle, BAR_HEIGHT));
            }
            let top = scale.y(bar.value as f64);
            let end = if bar.value != 0 && (top - zero).abs() < 1.5 { zero - 1.5 } else { top };
            let body = Shape::bar(middle - wide / 2.0, zero.min(end), wide, (end - zero).abs());
            shapes.push(body.corner_radius(3).fill(bar.color));
            if index % every == 0 {
                shapes.push(caption(bar.label.as_str(), middle, BAR_HEIGHT - 8.0, Align::Center, MUTED));
            }
        }
        shapes
    }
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
                {Style::Caption.say(series.label.as_str()).color(MUTED)}
            }
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_are_round_and_cover_the_values() {
        assert_eq!(nice_ticks(0.0, 450_000.0, 4.0), [0.0, 200_000.0, 400_000.0, 600_000.0]);
        assert_eq!(nice_ticks(-120.0, 90.0, 4.0), [-200.0, -100.0, 0.0, 100.0]);
        assert_eq!(nice_ticks(5.0, 5.0, 4.0).first(), Some(&2.0));
        assert_eq!(nice_ticks(0.0, 0.0, 3.0), [-0.5, 0.0, 0.5]);
    }

    #[test]
    fn a_chart_of_one_moment_or_of_nothing_has_no_broken_numbers() {
        let mut chart = LineChart {
            series: vec![Series { label: "LPG".into(), color: Color::Text, points: vec![(5, 7, 4.0)] }],
            y: |v| v.to_string(),
            x: |v| v.to_string(),
            include_zero: false,
            dots: true,
            area: true,
            target: None,
            summary: "Opis".into(),
        };
        let sound = |shapes: Vec<Shape>| {
            let drawn = format!("{shapes:?}");
            !drawn.contains("NaN") && !drawn.contains("inf")
        };
        assert!(sound(chart.draw(300.0, Some(0))));
        chart.series[0].points.clear();
        assert_eq!(chart.draw(300.0, None), []);
        assert!(sound(
            BarChart { bars: Vec::new(), format: |v| v.to_string(), summary: String::new() }.draw(300.0, None)
        ));
    }
}
