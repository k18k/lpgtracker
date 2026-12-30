//! Small pictures of the dashboard, drawn on a `Canvas`, and the rolling number, which
//! is the native view `FigureView` (ios/Drawings.swift, android/pl/zwrotlpg/app).

use serde_json::{Value, json};
use uxide::prelude::*;
use uxide::{Native, Node};

use super::device::glide;
use super::theme::{LPG, ON_PYLON, ON_PYLON_MUTED, PYLON, SEAM, SURFACE_ALT, Style, shades};

/// A small text in a picture, with its middle at `y`. It grows with the owner's text
/// size only as far as there is room.
pub fn caption(text: impl Into<String>, x: f64, y: f64, align: Align, color: Color) -> Shape {
    let size = 11.0 * (1.3 / text_scale()).min(1.0);
    Shape::text(text, x, y + size * 0.35).font_size(size).align(align).fill(color)
}

/// A number whose digits roll to a new value.
#[derive(Debug, Clone, PartialEq)]
pub struct Figure {
    /// What a screen reader says.
    pub label: String,
    pub text: String,
    pub unit: &'static str,
    pub color: Color,
}

pub fn figure(size: f64, content: impl Fn() -> Figure + 'static) -> Node {
    // Windows has no rolling view: the number changes at once.
    if cfg!(windows) {
        let figure = memo(content);
        let number = Style::Display.text().font_size(size).line_height((size * 1.1).round());
        let unit = Style::FigureM.text().color(ON_PYLON_MUTED);
        return Row::new()
            .gap(8)
            .align(Align::End)
            .label(move || figure.get().label)
            .child(number.color_with(move || figure.get().color).text(move || figure.get().text))
            // Both stand on one line.
            .child(
                View::new()
                    .padding_bottom((size * 0.12).round())
                    .child(unit.text(move || figure.get().unit.to_string())),
            )
            .into_view();
    }
    let data = move || {
        let figure = content();
        json!({
            "label": figure.label,
            "text": figure.text,
            "unit": figure.unit,
            "size": size,
            "color": shades(figure.color),
            "unitColor": shades(ON_PYLON_MUTED),
            // iOS follows the app's appearance by itself; Android has to be told.
            "mode": match theme_mode() {
                Mode::System => Value::Null,
                Mode::Light => json!("light"),
                Mode::Dark => json!("dark"),
            },
        })
    };
    Native::new("FigureView")
        .swift("FigureView")
        .kotlin("pl.zwrotlpg.app.FigureView")
        .data_with(data)
        .height((size * 1.1).round())
        .into_view()
}

/// Payback as the dial of a speedometer, with the needle at `share` of the way (from 0
/// to 1), where it moves gently. `name` is what a screen reader says.
pub fn dial(share: impl Fn() -> f64 + 'static, name: impl Fn() -> String + 'static) -> Canvas {
    const HEIGHT: f64 = 168.0;
    const MARKS: usize = 40;
    let share = glide(move || share().clamp(0.0, 1.0));
    let shapes = move |size: Size| {
        let share = share.get();
        let radius = (size.width / 2.0 - 4.0).min(HEIGHT - 20.0);
        let (x, y) = (size.width / 2.0, radius + 6.0);
        // A half circle from the left to the right.
        let at = |share: f64, far: f64| {
            let angle = std::f64::consts::PI * (1.0 - share);
            Point { x: x + angle.cos() * far, y: y - angle.sin() * far }
        };
        let mut shapes = Vec::new();
        for mark in 0..=MARKS {
            let place = mark as f64 / MARKS as f64;
            let main = mark % 10 == 0;
            let (deep, thick) = if main { (24.0, 4.0) } else { (15.0, 2.5) };
            let color = if place <= share { LPG } else { SEAM };
            shapes.push(Shape::line([at(place, radius - deep), at(place, radius)], thick, color));
        }
        // The needle gets thinner towards its end.
        let side = |turn: f64| {
            let angle = std::f64::consts::PI * (1.0 - share) + turn;
            Point { x: x + angle.cos() * 7.0, y: y - angle.sin() * 7.0 }
        };
        let quarter = std::f64::consts::FRAC_PI_2;
        shapes.push(Shape::area([side(quarter), at(share, radius - 32.0), side(-quarter)], ON_PYLON));
        shapes.push(Shape::dot(x, y, 11, ON_PYLON));
        shapes.push(Shape::dot(x, y, 4, PYLON));
        shapes
    };
    Canvas::new().height(HEIGHT).label(name).shapes(shapes)
}

/// A horizontal bar whose parts follow each other: (value, color). It grows to its length.
pub fn share_bar(label: String, parts: Vec<(i64, Color)>, max: i64) -> Canvas {
    let grown = glide(|| 1.0);
    let shapes = move |size: Size| {
        let grown = grown.get();
        let bar = |from: f64, to: f64, color: Color| {
            Shape::bar(from * size.width, 0, (to - from) * size.width, size.height).corner_radius(3).fill(color)
        };
        let mut shapes = vec![bar(0.0, 1.0, SURFACE_ALT)];
        let mut from = 0.0;
        for (value, color) in &parts {
            let to = (from + grown * (*value).max(0) as f64 / max.max(1) as f64).min(1.0);
            if to > from {
                shapes.push(bar(from, to, *color));
            }
            from = to;
        }
        shapes
    };
    Canvas::new().height(12).label(label).shapes(shapes)
}

/// What stands where a chart has too little data.
pub fn chart_empty(text: impl Into<String>) -> View {
    View::new()
        .height(120)
        .padding(16)
        .corner_radius(8)
        .border(1)
        .align(Align::Center)
        .justify(Justify::Center)
        .child(Style::Caption.say(text).color(super::theme::MUTED).align(Align::Center))
}
