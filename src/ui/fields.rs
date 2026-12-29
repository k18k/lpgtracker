//! Form fields. The label stands above and the unit next to the platform's own field.

use jiff::civil::date;
use uxide::prelude::*;

use super::parts::icon;
use super::theme::*;
use crate::domain::format::{decimal_mark, fmt_date, fmt_time};
use crate::domain::time::{local, moment as moment_of};
use crate::domain::validate::{Field, Issue};

/// The platform's field in a box of the app, with a unit at its end. The box shows whether
/// somebody writes in it.
fn boxed(input: TextInput, unit: &str) -> Row {
    let active = signal(false);
    let input = input.bare(true).grow(1).on_focus(move || active.set(true)).on_blur(move || active.set(false));
    let row = Row::new()
        .padding_x(14)
        .padding_y(12)
        .gap(8)
        .align(Align::Center)
        .corner_radius(12)
        .background(FIELD)
        .border(1.5)
        .border_color_with(move || if active.get() { LPG_INK } else { HAIRLINE })
        .child(input);
    if unit.is_empty() { row } else { row.child(Style::Label.say(unit).color(MUTED)) }
}

/// A field for a number, typed as text with a comma or a dot.
pub struct NumberField {
    label: String,
    value: Signal<String>,
    example: String,
    unit: &'static str,
    hint: String,
    whole: bool,
    autofocus: bool,
}

/// `example`, with a decimal point, is shown in the empty field.
pub fn number(label: impl Into<String>, value: Signal<String>, unit: &'static str, example: &str) -> NumberField {
    let example = t!("common.example", value: example.replace('.', decimal_mark()));
    NumberField { label: label.into(), value, example, unit, hint: String::new(), whole: false, autofocus: false }
}

impl NumberField {
    pub fn hint(mut self, hint: String) -> Self {
        self.hint = hint;
        self
    }

    pub fn whole(mut self) -> Self {
        self.whole = true;
        self
    }

    pub fn autofocus(mut self, autofocus: bool) -> Self {
        self.autofocus = autofocus;
        self
    }

    /// Shows what is wrong with `field` in place of the hint.
    pub fn issues(self, field: Field, issues: impl Fn() -> Vec<Issue> + 'static) -> View {
        let hint = self.hint.clone();
        self.build().child(uxide::Node::switch(
            move || issues().into_iter().find(|issue| issue.field == field),
            move |issue| {
                let text = match issue {
                    Some(issue) => Style::Caption.say(issue.message).color(if issue.error { LOSS } else { LPG_INK }),
                    None if hint.is_empty() => return Vec::new(),
                    None => Style::Caption.say(hint.as_str()).color(MUTED),
                };
                vec![text.into_view()]
            },
        ))
    }

    fn build(self) -> View {
        let keyboard = if self.whole { Keyboard::Number } else { Keyboard::Decimal };
        let input = TextInput::new()
            .label(self.label.as_str())
            .value(self.value)
            .placeholder(self.example)
            .keyboard(keyboard)
            .autofocus(self.autofocus);
        ux! {
            View {
                gap: 6,
                {Style::Label.say(self.label.as_str()).color(MUTED)}
                {boxed(input, self.unit)}
            }
        }
    }
}

impl IntoView for NumberField {
    fn into_view(self) -> uxide::Node {
        let hint = self.hint.clone();
        let field = self.build();
        let field = if hint.is_empty() { field } else { field.child(Style::Caption.say(hint).color(MUTED)) };
        field.into_view()
    }
}

/// A field with its label above it.
pub fn labeled(label: impl Into<String>, input: TextInput) -> View {
    let label = label.into();
    View::new().gap(6).child(Style::Label.say(label.as_str()).color(MUTED)).child(boxed(input.label(label), ""))
}

pub fn text_field(
    label: impl Into<String>,
    value: Signal<String>,
    example: impl Into<String>,
    multiline: bool,
) -> View {
    labeled(label, TextInput::new().value(value).placeholder(example.into()).multiline(multiline))
}

/// A date and, unless `date_only`, an hour; tapping one opens the system's picker.
pub fn moment(label: impl Into<String>, at: Signal<i64>, date_only: bool) -> View {
    let part = move |path: &str, time: bool, show: fn(i64) -> String| {
        Row::new()
            .grow(1)
            .padding_x(14)
            .padding_y(13)
            .gap(8)
            .align(Align::Center)
            .corner_radius(12)
            .background(FIELD)
            .child(icon(path, 20, MUTED))
            .child(Style::Strong.text().text_with(move || show(at.get())).grow(1))
            .on_click(move || {
                haptic();
                let d = local(at.get_untracked()).datetime();
                if time {
                    let start = Time { hour: d.hour() as u32, minute: d.minute() as u32 };
                    pick_time(start, move |picked| {
                        at.set(moment_of(d.date().at(picked.hour as i8, picked.minute as i8, 0, 0)));
                    });
                } else {
                    let start = Date { year: d.year().into(), month: d.month() as u32, day: d.day() as u32 };
                    pick_date(start, move |picked| {
                        let day = date(picked.year as i16, picked.month as i8, picked.day as i8);
                        at.set(moment_of(day.at(d.hour(), d.minute(), 0, 0)));
                    });
                }
            })
    };
    let mut parts = Row::new().gap(8).child(part(icons::CALENDAR, false, fmt_date));
    if !date_only {
        parts = parts.child(part(icons::CLOCK, true, fmt_time));
    }
    View::new().gap(4).child(Style::Label.say(label).color(MUTED)).child(parts)
}

/// A row for `switch` that says what it is for.
pub fn toggle(label: impl Into<String>, sub: impl Into<String>, switch: Switch) -> Row {
    let (label, sub) = (label.into(), sub.into());
    let mut about = View::new().grow(1).gap(2).child(Style::Strong.say(label.as_str()));
    if !sub.is_empty() {
        about = about.child(Style::Caption.say(sub).color(MUTED));
    }
    Row::new().gap(12).align(Align::Center).child(about).child(switch.label(label))
}

/// Two fields next to each other.
pub fn pair(left: impl IntoView, right: impl IntoView) -> Row {
    Row::new()
        .gap(12)
        .align(Align::Start)
        .child(View::new().grow(1).child(left))
        .child(View::new().grow(1).child(right))
}
