use uxide::Node;
use uxide::prelude::*;

use super::{Entry, open_entry, open_fill, open_petrol};
use crate::data::store::Snapshot;
use crate::domain::format::*;
use crate::domain::ledger::{FillRole, Ledger};
use crate::domain::periods::{Preset, resolve_range};
use crate::domain::time::{now, start_of_month};
use crate::domain::types::{LpgFill, PetrolPurchase};
use crate::ui::fields::{moment, pair};
use crate::ui::labels::role;
use crate::ui::parts::*;
use crate::ui::theme::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Filter {
    All,
    Lpg,
    Petrol,
}

/// How many entries are built at first, and more with each tap.
const PORTION: usize = 60;

enum Item<'a> {
    Fill(&'a LpgFill),
    Petrol(&'a PetrolPurchase, usize),
}

impl Item<'_> {
    fn at(&self) -> i64 {
        match self {
            Item::Fill(fill) => fill.at,
            Item::Petrol(purchase, _) => purchase.at,
        }
    }

    fn cost_gr(&self) -> i64 {
        match self {
            Item::Fill(fill) => fill.cost_gr,
            Item::Petrol(purchase, _) => purchase.cost_gr,
        }
    }
}

/// What is shown: which fuel, when, in which order and how many.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Selection {
    filter: Filter,
    range: Preset,
    days: (i64, i64),
    newest_first: bool,
    limit: usize,
}

pub fn history() -> impl IntoView {
    let store = use_store();
    let filter = signal(Filter::All);
    let range = signal(Preset::All);
    let newest_first = signal(true);
    let limit = signal(PORTION);
    let from = signal(start_of_month(now(), -2));
    let to = signal(now());
    let view = memo(move || Selection {
        filter: filter.get(),
        range: range.get(),
        days: (from.get(), to.get()),
        newest_first: newest_first.get(),
        limit: limit.get(),
    });
    let summary = move || {
        let now = store.get();
        let (shown, total) = (items(&now.ledger, view.get()).len(), now.data.entries());
        let word = plural(total, "wpis", "wpisy", "wpisów");
        if shown == total { format!("{total} {word}") } else { format!("{shown} z {total} wpisów") }
    };

    page(
        scroll(
            72,
            ux! { View { gap: 24,
                Row {
                    gap: 12,
                    align: Align::Center,
                    View {
                        grow: 1,
                        {Style::Headline.say("Historia")}
                        {Style::Caption.text().color(MUTED).text_with(summary)}
                    }
                    View {
                        padding: 8,
                        on_click: move || {
                            haptic();
                            newest_first.update(|newest| *newest = !*newest);
                        },
                        {Style::Label.text().color(LPG_INK).text_with(move || {
                            if newest_first.get() { "Od najnowszych" } else { "Od najstarszych" }
                        })}
                    }
                }
                View {
                    gap: 12,
                    {chips(&[(Filter::All, "Wszystko"), (Filter::Lpg, "LPG"), (Filter::Petrol, "Benzyna")], filter)}
                    {chips(
                        &[Preset::All, Preset::Days30, Preset::Days90, Preset::Year, Preset::Custom]
                            .map(|preset| (preset, preset.label())),
                        range,
                    )}
                    if range.get() == Preset::Custom {
                        {pair(moment("Od", from, true), moment("Do", to, true))}
                    }
                }
                match (store.get(), view.get()) {
                    (now, view) => {
                        View { gap: 24, appear: Appear::Fade, {months(&now, view, limit)} }
                    }
                }
            } },
        ),
        true,
    )
}

fn items(ledger: &Ledger, view: Selection) -> Vec<Item<'_>> {
    let range = resolve_range(view.range, now(), view.days);
    let fills = ledger.fills.iter().filter(|_| view.filter != Filter::Petrol).map(Item::Fill);
    let petrol = ledger
        .petrol
        .iter()
        .enumerate()
        .filter(|_| view.filter != Filter::Lpg)
        .map(|(index, purchase)| Item::Petrol(purchase, index + 1));
    let mut items: Vec<Item> = fills.chain(petrol).filter(|item| range.contains(item.at())).collect();
    items.sort_by_key(Item::at);
    if view.newest_first {
        items.reverse();
    }
    items
}

fn months(now: &Snapshot, view: Selection, limit: Signal<usize>) -> Vec<Node> {
    let items = items(&now.ledger, view);
    if items.is_empty() {
        return vec![nothing(now.data.entries() == 0)];
    }
    let month = |item: &Item| start_of_month(item.at(), 0);
    let mut shown = 0;
    let mut cards = Vec::new();
    for group in items.chunk_by(|a, b| month(a) == month(b)) {
        // Whole months, so that their sums are true.
        if shown >= view.limit {
            let more = move || limit.update(|limit| *limit += PORTION);
            let label = if view.newest_first { "Pokaż starsze wpisy" } else { "Pokaż nowsze wpisy" };
            cards.push(action(Kind::Tonal, "", label, more).into_view());
            break;
        }
        shown += group.len();
        let spent: i64 = group.iter().map(Item::cost_gr).sum();
        let rows = group.iter().map(|item| match item {
            Item::Fill(fill) => fill_row(&now.ledger, fill),
            Item::Petrol(purchase, number) => petrol_row(purchase, *number),
        });
        let title = fmt_month_long(group[0].at());
        cards.push(section(&title, &format!("wydano {}", zl_round(spent)), lined(rows)).into_view());
    }
    cards
}

fn nothing(at_all: bool) -> Node {
    let (title, text) = if at_all {
        (
            "Jeszcze nic tu nie ma",
            "Każde tankowanie LPG i każdy zakup benzyny pojawi się tutaj, pogrupowany po miesiącach.",
        )
    } else {
        ("Brak wpisów w tym widoku", "Zmień filtr albo zakres dat, żeby zobaczyć więcej.")
    };
    let mut card = View::new()
        .padding(24)
        .gap(12)
        .corner_radius(14)
        .background(Color::Surface)
        .child(Style::Title.say(title))
        .child(Style::Body.say(text).color(MUTED));
    if at_all {
        card = card.child(action(Kind::Lpg, icons::PLUS, "Dodaj pierwsze tankowanie", || open_entry(Entry::New)));
    }
    card.into_view()
}

/// A line of the history: the fuel and the number, when and what, the amount.
fn row(fuel: Fuel, number: usize, at: i64, about: String, remark: &str, amounts: View) -> Row {
    let mut middle = View::new()
        .grow(1)
        .gap(2)
        .child(Style::Strong.say(format!("{}, {}", fmt_day(at), fmt_time(at))))
        .child(Style::Caption.say(about).color(MUTED).max_lines(2));
    if !remark.is_empty() {
        middle = middle.child(Style::Caption.say(remark).color(MUTED).max_lines(1));
    }
    Row::new()
        .padding(14)
        .gap(12)
        .align(Align::Center)
        .child(
            View::new()
                .min_width(40)
                .gap(4)
                .align(Align::Start)
                .child(fuel_tab(fuel))
                .child(Style::Caption.say(format!("{number:04}")).color(MUTED)),
        )
        .child(middle)
        .child(amounts)
}

fn fill_row(ledger: &Ledger, fill: &LpgFill) -> Node {
    let info = &ledger.fill_info[&fill.id];
    let interval = ledger.interval(&fill.id).filter(|_| info.role == FillRole::Closing);
    let about = if fill.is_marker() {
        "Start z pełnym zbiornikiem".to_string()
    } else {
        let result = interval.map_or(role(info.role).into(), |i| fmt_consumption(i.consumption_cl100));
        let distance = fill.trip_m.map(|m| fmt_km(m, 0));
        distance.into_iter().chain([fmt_litres(fill.volume_ml), result]).collect::<Vec<_>>().join(" · ")
    };
    let paid = if fill.is_marker() { "—".into() } else { zl(fill.cost_gr) };
    let mut amounts = View::new().gap(2).align(Align::End).child(Style::FigureS.say(paid));
    if let Some(interval) = interval {
        let color = if interval.gross_gr >= 0 { GAIN } else { LOSS };
        amounts = amounts.child(Style::Caption.say(zl_signed(interval.gross_gr)).color(color));
    }
    let id = fill.id.clone();
    row(Fuel::Lpg, info.serial, fill.at, about, &fill.note, amounts).on_click(move || open_fill(id.clone())).into_view()
}

fn petrol_row(purchase: &PetrolPurchase, number: usize) -> Node {
    let about = purchase.volume_ml.map_or("Zakup benzyny".into(), fmt_litres);
    let amounts = View::new().child(Style::FigureS.say(zl(-purchase.cost_gr)).color(LOSS));
    let id = purchase.id.clone();
    row(Fuel::Petrol, number, purchase.at, about, &purchase.note, amounts)
        .on_click(move || open_petrol(id.clone()))
        .into_view()
}
