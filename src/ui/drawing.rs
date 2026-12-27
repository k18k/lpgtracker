//! Small pictures of the dashboard, drawn on a `Canvas`, and the rolling number, which
//! is the native view `FigureView` (ios/Drawings.swift, android/pl/zwrotlpg/app).

use serde_json::{Value, json};
use uxide::Native;
use uxide::prelude::*;

use super::theme::{LPG, ON_PYLON_MUTED, SEAM, SURFACE_ALT, Style, shades};
use crate::domain::format::fmt_scaled;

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

pub fn figure(size: f64, content: impl Fn() -> Figure + 'static) -> Native {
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
}

/// How much one cell stands for, so that the track has at most 50 (4300 zł: 43 cells of 100 zł).
pub fn cell_value_gr(install_cost_gr: i64) -> i64 {
    [50, 100, 200, 250, 500, 1000, 2000, 5000]
        .into_iter()
        .map(|zl| zl * 100)
        .find(|cell| install_cost_gr <= cell * 50)
        .unwrap_or(1_000_000)
}

/// Payback as a segmented gauge: one lit cell per 100 zł recovered. The gauge ends
/// at 100%; the true figure is printed next to it.
pub fn payback_track(content: impl Fn() -> (i64, i64) + Copy + 'static) -> Canvas {
    let label = move || {
        let (net_gr, install_cost_gr) = content();
        let percent = net_gr.clamp(0, install_cost_gr.max(0)) * 100 / install_cost_gr.max(1);
        format!("Zwrot kosztu instalacji: {percent}%")
    };
    let shapes = move |size: Size| {
        let (net_gr, install_cost_gr) = content();
        let cell = cell_value_gr(install_cost_gr);
        let cells = ((install_cost_gr + cell - 1) / cell).max(1);
        let progress = (net_gr as f64 / cell as f64).clamp(0.0, cells as f64);
        let every = if cells > 30 { 10 } else { 5 };
        let width = size.width / cells as f64;
        let mut shapes = Vec::new();
        for index in 0..cells {
            let high = if (index + 1) % every == 0 { 30.0 } else { 26.0 };
            let bar = |high: f64, color: Color| {
                Shape::bar(index as f64 * width + 1.0, 30.0 - high, width - 2.0, high).corner_radius(1.5).fill(color)
            };
            shapes.push(bar(high, SEAM));
            let lit = (progress - index as f64).clamp(0.0, 1.0);
            if lit > 0.0 {
                shapes.push(bar(high * lit, LPG));
            }
        }
        for tick in (every..cells).step_by(every as usize) {
            let value = fmt_scaled(tick * cell, 2, 0);
            shapes.push(caption(value, tick as f64 * width, 43.0, Align::Center, ON_PYLON_MUTED));
        }
        shapes
    };
    Canvas::new().height(52).label(label).shapes(shapes)
}

/// A horizontal bar whose parts follow each other: (value, color).
pub fn share_bar(label: String, parts: Vec<(i64, Color)>, max: i64) -> Canvas {
    let shapes = move |size: Size| {
        let bar = |from: f64, to: f64, color: Color| {
            Shape::bar(from * size.width, 0, (to - from) * size.width, size.height).corner_radius(3).fill(color)
        };
        let mut shapes = vec![bar(0.0, 1.0, SURFACE_ALT)];
        let mut from = 0.0;
        for (value, color) in &parts {
            let to = (from + (*value).max(0) as f64 / max.max(1) as f64).min(1.0);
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
pub fn chart_empty(text: &str) -> View {
    View::new()
        .height(120)
        .padding(16)
        .corner_radius(8)
        .border(1)
        .align(Align::Center)
        .justify(Justify::Center)
        .child(Style::Caption.say(text).color(super::theme::MUTED).align(Align::Center))
}
