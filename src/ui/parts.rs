//! Building blocks of the screens.

use uxide::Node;
use uxide::prelude::*;

use super::theme::*;
use crate::data::store::Store;

/// Outlines on a grid of 24×24 that Uxide does not have.
pub mod shapes {
    pub const PUMP: &str = "M4 21V5a2 2 0 0 1 2-2h6a2 2 0 0 1 2 2v16 M2.5 21h13 M7 7h4v4H7Z M14 13h2a2 2 0 0 1 2 2v2.5a1.5 1.5 0 0 0 3 0V9l-3.5-3.5";
    pub const TANK: &str = "M6 9a4 4 0 0 1 4-4h4a4 4 0 0 1 4 4v8a4 4 0 0 1-4 4h-4a4 4 0 0 1-4-4Z M9 5V2.5h6V5 M6 13h12";
    pub const CHART: &str = "M5 20v-8 M12 20V4 M19 20v-5 M3 20h18";
    pub const TROPHY: &str = "M8 4h8v6a4 4 0 0 1-8 0Z M8 6H4.5v1.5A3.5 3.5 0 0 0 8 11 M16 6h3.5v1.5A3.5 3.5 0 0 1 16 11 M12 14v4 M8.5 20.5h7 M12 18l-2 2.5 M12 18l2 2.5";
    pub const ROUTE: &str = "M6 21a2 2 0 1 0 0-4 2 2 0 0 0 0 4Z M18 7a2 2 0 1 0 0-4 2 2 0 0 0 0 4Z M8 19h7a3.5 3.5 0 0 0 0-7H9a3.5 3.5 0 0 1 0-7h7";
    pub const FLASK: &str = "M9 3h6 M10 3v6L4.5 18.5A1.7 1.7 0 0 0 6 21h12a1.7 1.7 0 0 0 1.5-2.5L14 9V3 M7.5 15h9";
    pub const FOLDER: &str = "M3 6a1 1 0 0 1 1-1h5l2 2.5h9a1 1 0 0 1 1 1V18a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1Z";
    pub const DOWNLOAD: &str = "M12 3v12 M7 10l5 5 5-5 M5 17v3h14v-3";
    pub const LOCK: &str = "M6 11h12v9H6Z M8.500 11V7.500a3.500 3.500 0 0 1 7 0V11 M12 14.500v2";
    pub const DOCUMENT: &str = "M6 3h8l4 4v14H6Z M14 3v4h4 M9 12h6 M9 16h6";
    pub const RISING: &str = "M6 18 18 6 M9 6h9v9";
    pub const FALLING: &str = "M6 6l12 12 M18 9v9H9";
}

pub fn icon(path: &str, size: u32, color: Color) -> Icon {
    Icon::new().path(path).size(size).color(color)
}

pub fn use_store() -> Store {
    use_context::<Store>()
}

/// Empty space of a fixed height.
pub fn space(height: u32) -> View {
    View::new().height(height)
}

/// Takes the free space of a row or a column.
pub fn stretch() -> View {
    View::new().grow(1)
}

pub fn hairline() -> View {
    View::new().height(0.5).background(HAIRLINE)
}

/// Puts thin lines between items.
pub fn lined(items: impl IntoIterator<Item = Node>) -> Vec<Node> {
    let mut lined = Vec::new();
    for item in items {
        if !lined.is_empty() {
            lined.push(hairline().into_view());
        }
        lined.push(item);
    }
    lined
}

/// How long the look of a choice takes to change, in milliseconds.
const CHANGE: u32 = 160;

/// Lets cards come one after the other, the first ones only.
pub fn one_by_one(cards: Vec<Node>) -> Vec<Node> {
    let come = |(index, card): (usize, Node)| {
        let time = 220 + 70 * index.min(4) as u32;
        View::new().appear(Appear::Rise).animate(time).child(card).into_view()
    };
    cards.into_iter().enumerate().map(come).collect()
}

// --- Buttons ------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The main action of the app.
    Lpg,
    Filled,
    Tonal,
    Outlined,
    Plain,
}

/// Asks before something is lost. `action` names the button that does it.
pub fn ask(title: String, message: String, action: String, confirmed: impl FnOnce() + 'static) {
    Dialog::new(&title).message(message).action(&action).cancel(t!("common.cancel")).destructive().ask(confirmed);
}

/// A designed button; `path` is its icon, or empty.
pub fn action(kind: Kind, path: &str, label: impl Into<String>, on_click: impl Fn() + 'static) -> Row {
    let (background, color) = match kind {
        Kind::Lpg => (Some(LPG), ON_LPG),
        Kind::Filled => (Some(Color::Text), Color::Background),
        Kind::Tonal => (Some(SURFACE_ALT), Color::Text),
        Kind::Outlined | Kind::Plain => (None, Color::Text),
    };
    let button = Row::new().padding(14).gap(8).align(Align::Center).justify(Justify::Center).corner_radius(14);
    let button = match background {
        Some(background) => button.background(background),
        None if kind == Kind::Outlined => button.border(1),
        None => button,
    };
    let button = if path.is_empty() { button } else { button.child(icon(path, 20, color)) };
    button.child(Style::Label.say(label).font_size(15).line_height(20).weight(Weight::Semibold).color(color)).on_click(
        move || {
            haptic();
            on_click();
        },
    )
}

/// A small choice that is on or off.
pub fn chip(label: String, selected: impl Fn() -> bool + Copy + 'static, on_click: impl Fn() + 'static) -> View {
    View::new()
        .padding_x(14)
        .padding_y(9)
        .corner_radius(20)
        .border(1)
        .border_color_with(move || if selected() { Color::Text } else { HAIRLINE })
        .background_with(move || if selected() { Color::Text } else { Color::Background })
        .animate(CHANGE)
        .selected_with(selected)
        .child(Style::Label.say(label).color_with(move || if selected() { Color::Background } else { Color::Text }))
        .on_click(move || {
            haptic();
            on_click();
        })
}

/// Chips in as many rows as they need.
pub fn chips<T: Copy + PartialEq + 'static>(
    choices: impl IntoIterator<Item = (T, String)>,
    selected: Signal<T>,
) -> Row {
    choices.into_iter().fold(Row::new().gap(8).wrap(true), |row, (value, label)| {
        row.child(chip(label, move || selected.get() == value, move || selected.set(value)))
    })
}

/// One choice of a few, side by side.
pub struct Segment<T> {
    pub value: T,
    pub label: String,
    pub badge: Option<Fuel>,
}

impl<T> Segment<T> {
    pub fn new(value: T, label: impl Into<String>) -> Self {
        Segment { value, label: label.into(), badge: None }
    }
}

pub fn segmented<T: Copy + PartialEq + 'static>(
    segments: Vec<Segment<T>>,
    selected: impl Fn() -> T + Copy + 'static,
    on_select: impl Fn(T) + Clone + 'static,
) -> Row {
    let mut row = Row::new().padding(4).gap(4).corner_radius(14).background(SURFACE_ALT);
    for Segment { value, label, badge } in segments {
        let on_select = on_select.clone();
        let mut segment = Row::new()
            .grow(1)
            .padding(10)
            .corner_radius(10)
            .gap(if badge.is_some() { 8 } else { 0 })
            .align(Align::Center)
            .justify(Justify::Center)
            .selected_with(move || selected() == value)
            .background_with(move || if selected() == value { Color::Surface } else { SURFACE_ALT })
            .animate(CHANGE)
            .on_click(move || {
                if selected() != value {
                    haptic();
                    on_select(value);
                }
            });
        if let Some(fuel) = badge {
            segment = segment.child(fuel_tab(fuel));
        }
        row = row.child(segment.child(Style::Label.say(label)));
    }
    row
}

// --- Content ------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fuel {
    Lpg,
    Petrol,
}

/// Fuel grade tab, as on a station totem.
pub fn fuel_tab(fuel: Fuel) -> View {
    let (name, background, color) = match fuel {
        Fuel::Lpg => ("LPG", LPG, ON_LPG),
        Fuel::Petrol => ("PB95", PETROL_ON_PYLON, ON_PETROL),
    };
    let name = Text::new().text(name).font("Barlow Condensed").weight(Weight::Bold).font_size(13).color(color);
    View::new().padding(4).corner_radius(4).background(background).child(name)
}

/// A titled card. `note` is a short remark next to the title, or empty.
pub fn section(title: impl Into<String>, note: impl Into<String>, body: impl IntoView) -> View {
    let note = note.into();
    let mut head = Row::new().gap(8).align(Align::Center).child(Style::Title.say(title).grow(1));
    if !note.is_empty() {
        head = head.child(Style::Caption.say(note).color(MUTED));
    }
    View::new().gap(8).child(head).child(View::new().background(Color::Surface).corner_radius(14).child(body))
}

/// The inside of a card that is not a list.
pub fn padded(gap: u32) -> View {
    View::new().padding(16).gap(gap)
}

/// A line of a list: what it is, more about it, and its value.
pub struct Fact {
    label: String,
    sub: String,
    value: String,
    color: Color,
    on_click: Option<Box<dyn Fn()>>,
}

pub fn fact(label: impl Into<String>, value: impl Into<String>) -> Fact {
    Fact { label: label.into(), sub: String::new(), value: value.into(), color: Color::Text, on_click: None }
}

impl Fact {
    pub fn sub(mut self, sub: impl Into<String>) -> Self {
        self.sub = sub.into();
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub fn on_click(mut self, on_click: impl Fn() + 'static) -> Self {
        self.on_click = Some(Box::new(on_click));
        self
    }
}

impl IntoView for Fact {
    fn into_view(self) -> Node {
        let mut about = View::new().grow(1).gap(2).child(Style::Body.say(self.label));
        if !self.sub.is_empty() {
            about = about.child(Style::Caption.say(self.sub).color(MUTED));
        }
        let mut row = Row::new().padding(14).gap(12).align(Align::Center).child(about);
        if !self.value.is_empty() {
            row = row.child(Style::FigureS.say(self.value).color(self.color));
        }
        if let Some(on_click) = self.on_click {
            row = row.child(icon(icons::CHEVRON_RIGHT, 18, MUTED)).on_click(on_click);
        }
        row.into_view()
    }
}

/// A number with its name above it, for a row of a few.
pub fn stat(label: impl Into<String>, value: impl Into<String>, style: Style) -> View {
    stat_colored(label, value, style, Color::Text, MUTED)
}

pub fn stat_colored(
    label: impl Into<String>,
    value: impl Into<String>,
    style: Style,
    color: Color,
    muted: Color,
) -> View {
    View::new().grow(1).gap(2).child(Style::Caption.say(label).color(muted)).child(style.say(value).color(color))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Info,
    Warning,
    Error,
}

pub fn note(tone: Tone, text: impl Into<String>) -> Row {
    let (background, path, color) = match tone {
        Tone::Info => (SURFACE_ALT, icons::INFO, MUTED),
        Tone::Warning => (LPG_SOFT, icons::ALERT, LPG_INK),
        Tone::Error => (LOSS_SOFT, icons::ALERT, LOSS),
    };
    Row::new()
        .padding(12)
        .gap(8)
        .corner_radius(8)
        .align(Align::Start)
        .background(background)
        .child(icon(path, 18, color))
        .child(Style::Caption.say(text).grow(1))
}

/// The dark sign that holds the panels.
pub fn pylon(panels: impl IntoView) -> View {
    View::new().padding(8).gap(8).corner_radius(24).background(PYLON).child(panels)
}

pub fn panel() -> View {
    View::new().padding(16).gap(4).corner_radius(18).background(PANEL)
}

// --- Screens ------------------------------------------------------------

/// A whole screen: its content and, above it, messages and the main action.
pub fn page(content: impl IntoView, with_action: bool) -> Layers {
    let refuel = || {
        let button = action(Kind::Lpg, icons::PLUS, t!("common.refuel"), || {
            crate::screens::open_entry(crate::screens::Entry::New)
        });
        Row::new().child(stretch()).child(button.corner_radius(28)).into_view()
    };
    page_with(content, with_action.then(refuel).into_iter().collect())
}

/// A screen with `floating` over the end of its content.
pub fn page_with(content: impl IntoView, floating: Vec<Node>) -> Layers {
    let store = use_store();
    ux! {
        Layers {
            background: Color::Background,
            {content}
            View {
                padding: 16,
                gap: 12,
                justify: Justify::End,
                if let Some(toast) = store.toast.get() {
                    {message(store, toast)}
                }
                {floating}
            }
        }
    }
}

fn message(store: Store, toast: crate::data::store::Toast) -> Row {
    let color = if toast.error { LOSS_ON_PYLON } else { ON_PYLON };
    let bar = Row::new()
        .padding(16)
        .gap(12)
        .align(Align::Center)
        .corner_radius(14)
        .background(PYLON)
        .border(1)
        .border_color(SEAM)
        .appear(Appear::Rise)
        .disappear(Appear::Fade)
        .child(Style::Body.say(toast.message).color(color).grow(1));
    let Some(undo) = toast.undo else { return bar };
    let label = Style::Label.say(t!("common.undo")).font_size(15).weight(Weight::Semibold).color(LPG);
    bar.child(View::new().child(label).on_click(move || {
        haptic();
        store.dismiss_toast();
        undo();
    }))
}

/// The scrolling part of a screen; `bottom` keeps its end clear of what floats there.
pub fn scroll(bottom: u32, content: impl IntoView) -> ScrollView {
    ScrollView::new().padding(16).gap(24).child(content).child(space(bottom))
}

/// The top bar of an opened screen. `right` names the action on its right, or is empty.
pub fn top_bar(back: String, title: impl Into<String>, right: impl Into<String>, on_right: impl Fn() + 'static) -> Row {
    let right = right.into();
    let side = |label: String| Style::Label.say(label).font_size(15).line_height(20).color(LPG_INK);
    let bar = Row::new()
        .padding(8)
        .gap(8)
        .align(Align::Center)
        .child(
            Row::new()
                .padding(8)
                .gap(4)
                .align(Align::Center)
                .child(icon(icons::CHEVRON_LEFT, 18, LPG_INK))
                .child(side(back))
                .on_click(pop),
        )
        .child(Style::Title.say(title).max_lines(1).grow(1));
    if right.is_empty() { bar } else { bar.child(View::new().padding(8).child(side(right)).on_click(on_right)) }
}
