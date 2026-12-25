//! The form for a refuel or a petrol purchase, new or changed.

use std::cell::RefCell;

use uxide::Node;
use uxide::prelude::*;

use super::{Entry, Page, Tabbed};
use crate::data::native::Dialogs;
use crate::domain::format::*;
use crate::domain::ledger::{FillRole, Interval, build_ledger, compare_interval};
use crate::domain::money::{cost_from_price, parse_decimal, price_from_cost, volume_from_cost};
use crate::domain::time::now;
use crate::domain::types::{Dataset, LpgFill, PetrolPurchase};
use crate::domain::validate::{Field, Issue, LpgDraft, new_id, validate_lpg, validate_petrol};
use crate::ui::fields::*;
use crate::ui::parts::*;
use crate::ui::theme::*;

const UNDO_HINT: &str = "Możesz cofnąć tę operację zaraz po usunięciu.";

pub fn entry(entry: Entry) -> impl IntoView {
    let now = use_store().peek();
    let title = if entry == Entry::New { "Nowy wpis" } else { "Edycja wpisu" };
    let fill = match &entry {
        Entry::Fill(id) => now.ledger.fill(id).cloned(),
        _ => None,
    };
    let purchase = match &entry {
        Entry::Petrol(id) => now.data.petrol.iter().find(|p| p.id == *id).cloned(),
        _ => None,
    };
    let fuel = signal(if purchase.is_some() { Fuel::Petrol } else { Fuel::Lpg });
    let segment = |fuel: Fuel, label: &str| Segment { badge: Some(fuel), ..Segment::new(fuel, label) };
    let choice = (entry == Entry::New).then(|| {
        View::new()
            .padding(16)
            .child(segmented(
                vec![segment(Fuel::Lpg, "Tankowanie"), segment(Fuel::Petrol, "Zakup")],
                move || fuel.get(),
                move |chosen| fuel.set(chosen),
            ))
            .into_view()
    });
    page(
        ux! {
            View {
                {top_bar("Zamknij", title, "", || {})}
                {choice.into_iter().collect::<Vec<Node>>()}
                match fuel.get() {
                    Fuel::Lpg => { {lpg_form(fill.clone())} }
                    Fuel::Petrol => { {petrol_form(purchase.clone())} }
                }
            }
        },
        false,
    )
}

/// The bar under a form: a remark and the button that saves.
fn save_bar(kind: Kind, editing: bool, remark: impl Fn() -> String + 'static, save: impl Fn() + 'static) -> View {
    let label = if editing { "Zapisz zmiany" } else { "Zapisz" };
    View::new().child(hairline()).child(
        Row::new()
            .padding(12)
            .gap(12)
            .align(Align::Center)
            .child(Style::Caption.text().color(MUTED).text_with(remark).grow(1))
            .child(compact(action(kind, icons::CHECK, label, save))),
    )
}

/// The issues to show: errors only after the first try to save.
fn visible(issues: Vec<Issue>, errors: bool) -> Vec<Issue> {
    issues.into_iter().filter(|issue| errors || !issue.error).collect()
}

// --- LPG ----------------------------------------------------------------

/// Litres, price and amount as they are typed.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Typed {
    volume: String,
    price: String,
    cost: String,
}

/// Which of the price and the amount follows from the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source {
    /// A saved entry nobody has touched: both are what they are.
    Saved,
    Price,
    Cost,
}

/// Fills in the price or the amount after a change: the last edited one of them wins.
fn derive(before: &Typed, mut typed: Typed, source: Source) -> (Typed, Source) {
    let source = if typed.cost != before.cost {
        Source::Cost
    } else if typed.price != before.price || source == Source::Saved {
        Source::Price
    } else {
        source
    };
    let volume = parse_decimal(&typed.volume, 3).filter(|ml| *ml > 0);
    if source == Source::Price {
        let cost = volume.zip(parse_decimal(&typed.price, 3)).map(|(ml, milli)| cost_from_price(ml, milli));
        typed.cost = to_input(cost, 2, 2);
    } else if let Some((ml, gr)) = volume.zip(parse_decimal(&typed.cost, 2)) {
        typed.price = to_input(price_from_cost(gr, ml), 3, 2);
    }
    (typed, source)
}

/// What saving would do: the result to show before that.
#[derive(Debug, Clone, PartialEq)]
struct Preview {
    role: FillRole,
    /// The measurement this fill closes, and the average consumption of the others.
    closes: Option<(Interval, Option<i64>)>,
}

fn preview(data: &Dataset, draft: &LpgFill) -> Option<Preview> {
    let mut data = data.clone();
    data.fills.retain(|fill| fill.id != draft.id);
    data.fills.push(draft.clone());
    let ledger = build_ledger(&data);
    let info = ledger.fill_info.get(&draft.id)?;
    let interval = info.interval_id.as_ref().and_then(|id| ledger.interval(id));
    let closes = interval.map(|i| (i.clone(), compare_interval(&ledger, &i.id).others_consumption_cl100));
    Some(Preview { role: info.role, closes })
}

fn lpg_form(existing: Option<LpgFill>) -> Vec<Node> {
    let store = use_store();
    let tabs = use_context::<Tabbed>();
    let editing = existing.is_some();
    let settings = store.settings();
    let old = existing.as_ref();
    let text = |value: String| signal(value);

    let at = signal(old.map_or_else(now, |f| f.at));
    let volume = text(to_input(old.map(|f| f.volume_ml), 3, 0));
    let price = text(to_input(old.map(|f| f.price_milli).or(settings.last_lpg_price_milli), 3, 2));
    let cost = text(to_input(old.map(|f| f.cost_gr), 2, 2));
    let trip = text(to_input(old.and_then(|f| f.trip_m), 3, 0));
    let petrol_price = text(to_input(old.map(|f| f.petrol_price_milli).or(settings.last_petrol_price_milli), 3, 2));
    let full = signal(old.is_none_or(|f| f.full));
    let restart = signal(old.is_some_and(|f| f.restart));
    let odometer = text(old.and_then(|f| f.odometer_km).map(|km| km.to_string()).unwrap_or_default());
    let remark = text(old.map(|f| f.note.clone()).unwrap_or_default());
    let more = signal(old.is_some_and(|f| f.odometer_km.is_some() || !f.note.is_empty() || f.restart || !f.full));
    let tried = signal(false);
    let marker = old.is_some_and(LpgFill::is_marker);
    let had_trip = old.is_some_and(|f| f.trip_m.is_some());

    let typed = move || Typed { volume: volume.get(), price: price.get(), cost: cost.get() };
    let last = RefCell::new((typed(), if editing { Source::Saved } else { Source::Price }));
    effect(move || {
        let current = typed();
        let (before, source) = last.borrow().clone();
        if current == before {
            return;
        }
        let (next, source) = derive(&before, current.clone(), source);
        // Remembered first: writing a field runs this effect again.
        last.replace((next.clone(), source));
        if next.price != current.price {
            price.set(next.price);
        }
        if next.cost != current.cost {
            cost.set(next.cost);
        }
    });

    let id = old.map_or_else(|| new_id("lpg"), |f| f.id.clone());
    let created_at = old.map(|f| f.created_at);
    let own = id.clone();
    let is_first = memo(move || store.get().data.fills.iter().all(|f| f.id == own || f.at >= at.get()));
    let draft = memo(move || LpgDraft {
        at: at.get(),
        trip_m: parse_decimal(&trip.get(), 3),
        volume_ml: parse_decimal(&volume.get(), 3),
        cost_gr: parse_decimal(&cost.get(), 2),
        price_milli: parse_decimal(&price.get(), 3),
        petrol_price_milli: parse_decimal(&petrol_price.get(), 3),
        full: full.get(),
        restart: restart.get(),
        is_first: is_first.get(),
    });
    let issues = memo(move || {
        let mut issues = validate_lpg(&draft.get(), &store.settings());
        if marker {
            // "Start with a full tank" has no litres and no cost, and that is right.
            issues.retain(|issue| !matches!(issue.field, Field::Volume | Field::Cost));
        }
        issues
    });
    let fill = memo(move || {
        let draft = draft.get();
        Some(LpgFill {
            id: id.clone(),
            at: draft.at,
            trip_m: draft.trip_m,
            volume_ml: draft.volume_ml.or(marker.then_some(0))?,
            cost_gr: draft.cost_gr.or(marker.then_some(0))?,
            price_milli: draft.price_milli.unwrap_or(0),
            petrol_price_milli: draft.petrol_price_milli?,
            full: draft.full,
            restart: draft.restart,
            odometer_km: odometer.get().trim().parse().ok(),
            note: remark.get().trim().to_string(),
            created_at: created_at.unwrap_or(0),
            updated_at: 0,
        })
    });
    // Before the form is complete, the result would be about something else.
    let complete = memo(move || !issues.get().iter().any(|issue| issue.error));
    let outcome = memo(move || preview(&store.get().data, &fill.get().filter(|_| complete.get())?));
    let shown = move || visible(issues.get(), tried.get());

    let save = move || {
        let fill = fill.get_untracked().filter(|_| !issues.get_untracked().iter().any(|issue| issue.error));
        let Some(fill) = fill else {
            tried.set(true);
            return store.complain("Uzupełnij zaznaczone pola.");
        };
        let now = now();
        let fill = LpgFill { created_at: created_at.unwrap_or(now), updated_at: now, ..fill };
        let message = if editing { "Zapisano zmiany" } else { "Dodano tankowanie LPG" };
        store.save_fill(fill, message, || {
            haptic();
            pop();
        });
    };
    let removed = old.map(|f| f.id.clone());
    let remove = move || {
        let Some(id) = removed.clone() else { return };
        let message = format!("Wyniki zostaną przeliczone. {UNDO_HINT}");
        Dialogs::confirm("Usunąć tankowanie?", message, "Usuń").then(move |yes| {
            if yes {
                store.delete_fill(&id, move || tabs.show(Page::History));
            }
        });
    };
    let distance_label = move || {
        if full.get() { "Dystans z licznika od poprzedniego tankowania" } else { "Dystans od poprzedniego tankowania" }
    };

    let content = ux! {
        View {
            gap: 16,
            {number("Zatankowano LPG", volume, "l", "np. 38,5")
                .autofocus(!editing)
                .issues(Field::Volume, shown)}
            if is_first.get() && !had_trip {
                {note(
                    Tone::Info,
                    "To pierwsze tankowanie: tylko rozpoczyna pomiar, więc dystans nie jest potrzebny. Wyzeruj licznik podróży po tankowaniu.",
                )}
            } else {
                match distance_label() {
                    label => { {number(label, trip, "km", "np. 412,3").issues(Field::Trip, shown)} }
                }
            }
            {pair(
                number("Cena LPG", price, "zł/l", "np. 3,19").issues(Field::Price, shown),
                number("Kwota", cost, "zł", "np. 122,82").issues(Field::Cost, shown),
            )}
            {number("Aktualna cena benzyny", petrol_price, "zł/l", "np. 6,49")
                .hint("Do porównania: tyle kosztowałaby jazda na benzynie.")
                .issues(Field::PetrolPrice, shown)}
            if let Some(outcome) = outcome.get() {
                {result(&outcome)}
            }
            {moment("Data i godzina", at, false)}
            if let Some(issue) = shown().into_iter().find(|issue| issue.field == Field::At) {
                {Style::Caption.say(issue.message).color(LPG_INK)}
            }
            Row {
                gap: 8,
                align: Align::Center,
                on_click: move || more.update(|more| *more = !*more),
                {Style::Strong.say("Więcej: pełny bak, przebieg, notatka").grow(1)}
                Icon {
                    path: icons::CHEVRON_DOWN,
                    size: 20,
                    color: MUTED,
                    animate: 180,
                    rotate: move || if more.get() { 180.0 } else { 0.0 },
                }
            }
            if more.get() {
                View {
                    gap: 12,
                    appear: Appear::Fade,
                    {toggle("Zatankowane do pełna", "Tylko pełne baki zamykają pomiar spalania.", full)}
                    {toggle(
                        "Pomiar od nowa",
                        "Zaznacz, gdy pominąłeś wpis albo nie wyzerowałeś licznika. Odcinek kończący się tutaj nie będzie liczony.",
                        restart,
                    )}
                    {number("Przebieg całkowity (opcjonalnie)", odometer, "km", "np. 184200").whole()}
                    {text_field("Notatka", remark, "np. trasa, stacja, zimno", true)}
                }
            }
        }
    };
    let mut parts = vec![content.into_view()];
    if editing {
        parts.push(action(Kind::Outlined, icons::TRASH, "Usuń tankowanie", remove).into_view());
    }
    vec![scroll(0, parts).into_view(), save_bar(Kind::Lpg, editing, move || fmt_date_time(at.get()), save).into_view()]
}

/// What the entry gives, on the dark sign.
fn result(preview: &Preview) -> View {
    let sign = View::new().padding(16).gap(12).corner_radius(14).background(PYLON);
    let Some((i, average)) = &preview.closes else {
        let text = match preview.role {
            FillRole::Anchor => {
                "Ten pełny bak rozpocznie pomiar. Spalanie i oszczędność zobaczysz przy następnym pełnym tankowaniu."
            }
            FillRole::Open => "Tankowanie częściowe: doliczę je do najbliższego pełnego baku.",
            FillRole::Discarded => "Ten odcinek nie wejdzie do pomiarów (pomiar od nowa albo brak dystansu).",
            _ => "Wynik pojawi się po pełnym tankowaniu.",
        };
        return sign.child(Style::Body.say(text).color(ON_PYLON));
    };
    let number = |label: &str, value: String, color: Color, sub: String| {
        let column = stat_colored(label, value, Style::FigureM, color, ON_PYLON_MUTED);
        if sub.is_empty() { column } else { column.child(Style::Caption.say(sub).color(ON_PYLON_MUTED)) }
    };
    let average = average.map(|cl| format!("średnio {}", fmt_consumption(cl))).unwrap_or_default();
    let cheaper = format!("{} taniej, przed dokupioną benzyną", fmt_percent(i.saving_pct_bp, 0));
    let color = if i.gross_gr >= 0 { LPG } else { LOSS_ON_PYLON };
    sign.child(
        Row::new()
            .gap(16)
            .align(Align::Start)
            .child(number("Spalanie LPG", fmt_consumption(i.consumption_cl100), ON_PYLON, average))
            .child(number("Koszt 100 km", zl(i.lpg_cost_per100_gr), ON_PYLON, String::new())),
    )
    .child(View::new().height(1).background(SEAM))
    .child(
        Row::new()
            .gap(16)
            .align(Align::Start)
            .child(number("Na benzynie byłoby", zl(i.hypo_gr), ON_PYLON, String::new()))
            .child(number("Oszczędność", zl_signed(i.gross_gr), color, cheaper)),
    )
}

// --- Petrol -------------------------------------------------------------

fn petrol_form(existing: Option<PetrolPurchase>) -> Vec<Node> {
    let store = use_store();
    let tabs = use_context::<Tabbed>();
    let editing = existing.is_some();
    let old = existing.as_ref();
    let last_price = store.settings().last_petrol_price_milli;

    let at = signal(old.map_or_else(now, |p| p.at));
    let cost = signal(to_input(old.map(|p| p.cost_gr), 2, 2));
    let volume = signal(to_input(old.and_then(|p| p.volume_ml), 3, 0));
    let price = signal(to_input(old.and_then(|p| p.price_milli).or(last_price), 3, 2));
    let remark = signal(old.map(|p| p.note.clone()).unwrap_or_default());
    let tried = signal(false);

    let cost_gr = memo(move || parse_decimal(&cost.get(), 2));
    let volume_ml = memo(move || parse_decimal(&volume.get(), 3).filter(|ml| *ml > 0));
    // The litres and the amount, when both are known, say what the price was.
    let paid_price = memo(move || price_from_cost(cost_gr.get()?, volume_ml.get()?).filter(|milli| *milli > 0));
    let price_milli =
        memo(move || paid_price.get().or_else(|| parse_decimal(&price.get(), 3)).filter(|milli| *milli > 0));
    let issues = memo(move || validate_petrol(at.get(), cost_gr.get(), price_milli.get()));
    let shown = move || visible(issues.get(), tried.get());
    let about_price = move || match (paid_price.get(), cost_gr.get(), price_milli.get(), volume_ml.get()) {
        (Some(milli), ..) => format!("Z kwoty i litrów wychodzi {}.", fmt_price_precise(milli)),
        (None, Some(gr), Some(milli), None) if gr > 0 => {
            let litres = volume_from_cost(gr, milli).map(fmt_litres).unwrap_or_default();
            format!("Przy tej cenie to ok. {litres}.")
        }
        _ => String::new(),
    };

    let (id, created_at) = (old.map(|p| p.id.clone()), old.map(|p| p.created_at));
    let saved_id = id.clone();
    let save = move || {
        let cost = cost_gr.get_untracked().filter(|_| !issues.get_untracked().iter().any(|issue| issue.error));
        let Some(cost_gr) = cost else {
            tried.set(true);
            return store.complain("Uzupełnij zaznaczone pola.");
        };
        let now = now();
        let purchase = PetrolPurchase {
            id: saved_id.clone().unwrap_or_else(|| new_id("pb")),
            at: at.get_untracked(),
            cost_gr,
            volume_ml: volume_ml.get_untracked(),
            price_milli: price_milli.get_untracked(),
            note: remark.get_untracked().trim().to_string(),
            created_at: created_at.unwrap_or(now),
            updated_at: now,
        };
        let message = if editing { "Zapisano zmiany" } else { "Dodano zakup benzyny" };
        store.save_petrol(purchase, message, || {
            haptic();
            pop();
        });
    };
    let remove = move || {
        let Some(id) = id.clone() else { return };
        let message = format!("Oszczędności zostaną przeliczone. {UNDO_HINT}");
        Dialogs::confirm("Usunąć zakup benzyny?", message, "Usuń").then(move |yes| {
            if yes {
                store.delete_petrol(&id, move || tabs.show(Page::History));
            }
        });
    };
    let summary = move || match cost_gr.get().filter(|gr| *gr > 0) {
        Some(gr) => format!("{} z oszczędności", zl(-gr)),
        None => fmt_date_time(at.get()),
    };

    let content = ux! {
        View {
            gap: 16,
            {number("Kwota zakupu", cost, "zł", "np. 60").autofocus(!editing).issues(Field::Cost, shown)}
            {pair(
                number("Litry (opcjonalnie)", volume, "l", "np. 9,2"),
                number("Cena za litr", price, "zł/l", "np. 6,49").issues(Field::Price, shown),
            )}
            {Style::Caption.text().color(MUTED).text_with(about_price)}
            {note(
                Tone::Info,
                "Cała kwota zmniejsza Twoje oszczędności w dniu zakupu. Benzyny nie łączę z kilometrami ani z konkretnym tankowaniem LPG.",
            )}
            {moment("Data zakupu", at, false)}
            if let Some(issue) = shown().into_iter().find(|issue| issue.field == Field::At) {
                {Style::Caption.say(issue.message).color(LPG_INK)}
            }
            {text_field("Notatka", remark, "np. zimny start, trasa", true)}
        }
    };
    let mut parts = vec![content.into_view()];
    if editing {
        parts.push(action(Kind::Outlined, icons::TRASH, "Usuń zakup", remove).into_view());
    }
    vec![scroll(0, parts).into_view(), save_bar(Kind::Filled, editing, summary, save).into_view()]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(volume: &str, price: &str, cost: &str) -> Typed {
        Typed { volume: volume.into(), price: price.into(), cost: cost.into() }
    }

    #[test]
    fn the_last_edited_of_price_and_amount_wins() {
        let start = typed("", "3,19", "");
        let (litres, source) = derive(&start, typed("38,5", "3,19", ""), Source::Price);
        assert_eq!((litres.cost.as_str(), source), ("122,82", Source::Price));
        let (paid, source) = derive(&litres, typed("38,5", "3,19", "120"), source);
        assert_eq!((paid.price.as_str(), source), ("3,117", Source::Cost));
        let (more, source) = derive(&paid, typed("40", "3,117", "120"), source);
        assert_eq!((more.price.as_str(), more.cost.as_str(), source), ("3,00", "120", Source::Cost));
        let (priced, _) = derive(&more, typed("40", "3,5", "120"), source);
        assert_eq!(priced.cost, "140,00");
    }

    #[test]
    fn a_deleted_amount_is_not_filled_in_at_once() {
        let before = typed("40", "3,00", "120,00");
        let (now, source) = derive(&before, typed("40", "3,00", ""), Source::Price);
        assert_eq!((now, source), (typed("40", "3,00", ""), Source::Cost));
    }
}
