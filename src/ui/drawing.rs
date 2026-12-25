//! Pictures described in Rust and drawn by the native views `DrawingView` and
//! `FigureView` (ios/Drawings.swift, android/pl/zwrotlpg/app).

use std::cell::Cell;
use std::rc::Rc;

use serde::Serialize;
use serde_json::{Value, json};
use uxide::prelude::*;
use uxide::{Native, on_cleanup};

use super::theme::{ON_PYLON_MUTED, SEAM, Style, shades};
use crate::data::native::Drawings;
use crate::domain::format::fmt_scaled;

/// A place across the picture: a share of its width and points added to it, since
/// Rust does not know how wide the view will be.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Across(pub f64, pub f64);

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Point {
    pub x: Across,
    pub y: f64,
}

pub fn at(share: f64, points: f64, y: f64) -> Point {
    Point { x: Across(share, points), y }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Line,
    Area,
    Dot,
    Bar,
    Text,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Mark {
    kind: Kind,
    color: [u32; 2],
    points: Vec<Point>,
    size: f64,
    opacity: f64,
    dashed: bool,
    text: String,
    side: i8,
}

impl Mark {
    fn new(kind: Kind, points: Vec<Point>, size: f64, color: Color) -> Mark {
        Mark { kind, color: shades(color), points, size, opacity: 1.0, dashed: false, text: String::new(), side: 0 }
    }

    pub fn line(points: Vec<Point>, width: f64, color: Color) -> Mark {
        Mark::new(Kind::Line, points, width, color)
    }

    pub fn dashed(points: Vec<Point>, color: Color) -> Mark {
        Mark { dashed: true, ..Mark::line(points, 1.0, color) }
    }

    /// The faint fill under a line.
    pub fn area(points: Vec<Point>, color: Color) -> Mark {
        Mark { opacity: 0.14, ..Mark::new(Kind::Area, points, 0.0, color) }
    }

    pub fn dot(middle: Point, radius: f64, color: Color) -> Mark {
        Mark::new(Kind::Dot, vec![middle], radius, color)
    }

    pub fn bar(from: Point, to: Point, corner: f64, color: Color) -> Mark {
        Mark::new(Kind::Bar, vec![from, to], corner, color)
    }

    /// Text to the left (-1) or to the right (1) of a place, or around it (0).
    pub fn text(place: Point, side: i8, content: String, color: Color) -> Mark {
        Mark { text: content, side, ..Mark::new(Kind::Text, vec![place], 11.0, color) }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Row {
    pub color: [u32; 2],
    pub label: String,
    pub value: String,
}

/// A place a finger can stop at, and what shows up then.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Stop {
    pub x: Across,
    pub marks: Vec<Mark>,
    pub title: String,
    pub rows: Vec<Row>,
}

/// `label` tells people who cannot see the picture what it shows.
pub fn picture(label: String, marks: Vec<Mark>, stops: Vec<Stop>) -> Value {
    let card = json!({
        "background": shades(super::theme::PYLON),
        "title": shades(ON_PYLON_MUTED),
        "value": shades(super::theme::ON_PYLON),
    });
    json!({ "kind": "drawing", "label": label, "marks": marks, "stops": stops, "card": card })
}

thread_local! {
    static LAST_ID: Cell<u32> = const { Cell::new(0) };
}

/// Shows what `content` returns, and again when the signals it reads change.
fn native(name: &str, height: f64, content: impl Fn() -> Value + 'static) -> Native {
    let id = signal(0.0);
    let current = Rc::new(Cell::new(0));
    let shown = current.clone();
    effect(move || {
        let next = LAST_ID.get() + 1;
        LAST_ID.set(next);
        let mut drawing = content();
        // iOS follows the app's appearance by itself; Android has to be told.
        drawing["mode"] = match theme_mode() {
            Mode::System => Value::Null,
            Mode::Light => json!("light"),
            Mode::Dark => json!("dark"),
        };
        Drawings::put(next, drawing).run();
        id.set(f64::from(next));
        let before = shown.replace(next);
        if before > 0 {
            Drawings::forget(before).run();
        }
    });
    on_cleanup(move || Drawings::forget(current.get()).run());
    Native::new(name).swift(name).kotlin(format!("pl.zwrotlpg.app.{name}")).value(id).height(height)
}

pub fn drawing(height: f64, content: impl Fn() -> Value + 'static) -> Native {
    native("DrawingView", height, content)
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
    native("FigureView", (size * 1.1).round(), move || {
        let figure = content();
        json!({
            "kind": "figure",
            "label": figure.label,
            "text": figure.text,
            "unit": figure.unit,
            "size": size,
            "color": shades(figure.color),
            "unitColor": shades(ON_PYLON_MUTED),
        })
    })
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
pub fn payback_track(content: impl Fn() -> (i64, i64) + 'static) -> Native {
    drawing(52.0, move || {
        let (net_gr, install_cost_gr) = content();
        let cell = cell_value_gr(install_cost_gr);
        let cells = ((install_cost_gr + cell - 1) / cell).max(1);
        let progress = (net_gr as f64 / cell as f64).clamp(0.0, cells as f64);
        let every = if cells > 30 { 10 } else { 5 };
        let share = |index: i64| index as f64 / cells as f64;
        let mut marks = Vec::new();
        for index in 0..cells {
            let height = if (index + 1) % every == 0 { 30.0 } else { 26.0 };
            let bar = |height: f64, color: Color| {
                Mark::bar(at(share(index), 1.0, 30.0 - height), at(share(index + 1), -1.0, 30.0), 1.5, color)
            };
            marks.push(bar(height, SEAM));
            let lit = (progress - index as f64).clamp(0.0, 1.0);
            if lit > 0.0 {
                marks.push(bar(height * lit, super::theme::LPG));
            }
        }
        for tick in (every..cells).step_by(every as usize) {
            marks.push(Mark::text(at(share(tick), 0.0, 43.0), 0, fmt_scaled(tick * cell, 2, 0), ON_PYLON_MUTED));
        }
        let percent = net_gr.clamp(0, install_cost_gr) * 100 / install_cost_gr.max(1);
        picture(format!("Zwrot kosztu instalacji: {percent}%"), marks, Vec::new())
    })
}

/// A horizontal bar whose parts follow each other: (value, color).
pub fn share_bar(label: String, parts: Vec<(i64, Color)>, max: i64) -> Native {
    drawing(12.0, move || {
        let mut marks = vec![Mark::bar(at(0.0, 0.0, 0.0), at(1.0, 0.0, 12.0), 3.0, super::theme::SURFACE_ALT)];
        let mut from = 0.0;
        for (value, color) in &parts {
            let to = from + (*value).max(0) as f64 / max.max(1) as f64;
            if to > from {
                marks.push(Mark::bar(at(from, 0.0, 0.0), at(to.min(1.0), 0.0, 12.0), 3.0, *color));
            }
            from = to;
        }
        picture(label.clone(), marks, Vec::new())
    })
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
