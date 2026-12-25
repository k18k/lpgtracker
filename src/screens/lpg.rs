use uxide::Node;
use uxide::prelude::*;

use super::petrol::written_note;
use super::{Entry, open_entry};
use crate::data::store::Snapshot;
use crate::domain::format::*;
use crate::domain::ledger::{Interval, compare_interval};
use crate::domain::periods::change_bp;
use crate::domain::types::LpgFill;
use crate::ui::labels::{discard_reason, explain_role, lpg_serial, role};
use crate::ui::parts::*;
use crate::ui::theme::*;

pub fn fill_details(id: String) -> impl IntoView {
    let store = use_store();
    let title = lpg_serial(store.peek().ledger.serial(&id));
    let edited = id.clone();
    page(
        ux! {
            View {
                {top_bar("Wstecz", title, "Edytuj", move || open_entry(Entry::Fill(edited.clone())))}
                {scroll(64, ux! { View { gap: 24,
                    match store.get() {
                        now => { View { gap: 24, {details(&now, &id)} } }
                    }
                } })}
            }
        },
        false,
    )
}

fn details(now: &Snapshot, id: &str) -> Vec<Node> {
    let ledger = &now.ledger;
    let (Some(fill), Some(info)) = (ledger.fill(id), ledger.fill_info.get(id)) else {
        return vec![Style::Body.say("Tego wpisu już nie ma. Mógł zostać usunięty.").into_view()];
    };
    let interval = info.interval_id.as_ref().and_then(|own| ledger.interval(own));
    let closed = interval.filter(|interval| interval.id == id);

    let mut top = panel()
        .child(
            Row::new()
                .align(Align::Center)
                .child(fuel_tab(Fuel::Lpg))
                .child(stretch())
                .child(Style::Caption.say(fmt_date_time(fill.at)).color(ON_PYLON_MUTED)),
        )
        .child(space(8));
    if let Some(interval) = closed {
        let color = if interval.gross_gr >= 0 { LPG } else { LOSS_ON_PYLON };
        top = top
            .child(Style::Label.say("Oszczędność na tym odcinku").color(ON_PYLON_MUTED))
            .child(Style::Display.say(zl_signed(interval.gross_gr)).color(color))
            .child(Style::Caption.say("przed odjęciem dokupionej benzyny").color(ON_PYLON_MUTED));
    } else {
        let title = if fill.is_marker() { "Start z pełnym zbiornikiem" } else { role(info.role) };
        let reason = ledger
            .discarded
            .iter()
            .find(|discarded| discarded.fill_ids.iter().any(|own| own == id))
            .map(|discarded| format!(" Powód: {}.", discard_reason(discarded.reason)))
            .unwrap_or_default();
        top = top
            .child(Style::Title.say(title).color(ON_PYLON))
            .child(Style::Caption.say(format!("{}{reason}", explain_role(info.role))).color(ON_PYLON_MUTED));
    }
    let mut panels = vec![top.into_view()];
    if !fill.is_marker() {
        let trip = fill.trip_m.map_or("—".into(), |m| fmt_km(m, usize::from(m % 1000 != 0)));
        let mini = |label: &str, value: String| stat_colored(label, value, Style::FigureS, ON_PYLON, ON_PYLON_MUTED);
        panels.push(
            panel()
                .child(
                    Row::new()
                        .gap(12)
                        .child(mini("Dystans", trip))
                        .child(mini("LPG", fmt_litres(fill.volume_ml)))
                        .child(mini("Zapłacono", zl(fill.cost_gr))),
                )
                .into_view(),
        );
    }

    let mut parts = vec![pylon(panels).into_view()];
    if let Some(interval) = closed {
        parts.push(section("Jak to policzyłem", "", calculation(now, interval)).into_view());
        parts.push(section("Porównanie", "", comparison(now, interval)).into_view());
    }
    parts.push(section("Dane wpisu", "", lined(facts(fill))).into_view());
    if closed.is_some() {
        parts.push(note(Tone::Info, explain_role(info.role)).into_view());
    }
    let edited = id.to_string();
    let edit = move || open_entry(Entry::Fill(edited.clone()));
    parts.push(action(Kind::Outlined, icons::EDIT, "Edytuj wpis", edit).into_view());
    parts
}

fn facts(fill: &LpgFill) -> Vec<Node> {
    let price = if fill.is_marker() { "—".into() } else { fmt_price_precise(fill.price_milli) };
    let mut facts = vec![
        fact("Cena LPG", price).into_view(),
        fact("Cena benzyny tego dnia", fmt_price_precise(fill.petrol_price_milli)).into_view(),
        fact("Do pełna", if fill.full { "tak" } else { "nie" }).into_view(),
    ];
    if fill.restart {
        facts.push(fact("Pomiar od nowa", "tak").into_view());
    }
    if let Some(km) = fill.odometer_km {
        facts.push(fact("Przebieg", fmt_km(km * 1000, 0)).into_view());
    }
    if !fill.note.is_empty() {
        facts.push(written_note(&fill.note));
    }
    facts
}

/// One step of the calculation: what, from which numbers, and the result.
fn step(label: &str, formula: String, result: String) -> View {
    View::new()
        .gap(2)
        .child(Style::Label.say(label).color(MUTED))
        .child(Style::Caption.say(formula))
        .child(Style::FigureS.say(format!("= {result}")))
}

fn calculation(now: &Snapshot, i: &Interval) -> View {
    let reference = now.data.settings.ref_consumption_ml100;
    let members: Vec<&LpgFill> = i.fill_ids.iter().filter_map(|id| now.ledger.fill(id)).collect();
    let km = fmt_km(i.distance_m, 1);
    let mut steps = padded(16);
    if members.len() > 1 {
        let parts: Vec<String> = members
            .iter()
            .map(|m| format!("{} / {}", fmt_km(m.trip_m.unwrap_or(0), 1), fmt_litres(m.volume_ml)))
            .collect();
        let sum = format!("{km}, {}, {}", fmt_litres(i.volume_ml), zl(i.lpg_cost_gr));
        steps = steps.child(step("Odcinek od poprzedniego pełnego baku", parts.join(" + "), sum));
    }
    let petrol_litres = fmt_scaled(reference, 3, if reference % 100 == 0 { 1 } else { 2 });
    let saved = format!("{} ({})", zl_signed(i.gross_gr), fmt_percent(i.saving_pct_bp, 0));
    steps = steps
        .child(step(
            "Spalanie LPG",
            format!("{} ÷ {km} × 100", fmt_litres(i.volume_ml)),
            fmt_consumption(i.consumption_cl100),
        ))
        .child(step(
            "Koszt LPG",
            format!("{} ÷ {km} × 100", zl(i.lpg_cost_gr)),
            format!("{} / 100 km", zl(i.lpg_cost_per100_gr)),
        ))
        .child(step(
            "Ta sama trasa na benzynie",
            format!("{km} ÷ 100 × {petrol_litres} l × {}", fmt_price_precise(i.petrol_price_milli)),
            zl(i.hypo_gr),
        ))
        .child(
            View::new()
                .gap(2)
                .child(Style::Label.say("Oszczędność").color(MUTED))
                .child(Style::Caption.say(format!("{} − {}", zl(i.hypo_gr), zl(i.lpg_cost_gr))))
                .child(Style::FigureM.say(format!("= {saved}")).color(if i.gross_gr >= 0 { GAIN } else { LOSS })),
        );
    if i.petrol_gr > 0 {
        steps = steps.child(step(
            "Benzyna dokupiona w tym czasie",
            format!("{} − {}", zl(i.gross_gr), zl(i.petrol_gr)),
            format!("{} netto", zl_signed(i.gross_gr - i.petrol_gr)),
        ));
    }
    steps.child(
        Style::Caption
            .say(format!(
                "Cena benzyny pochodzi z dnia tankowania, spalanie benzyny z ustawień ({} l/100 km). Kwoty sumuję w pełnej precyzji i zaokrąglam raz, na końcu.",
                fmt_scaled(reference, 3, 1)
            ))
            .color(MUTED),
    )
}

fn comparison(now: &Snapshot, i: &Interval) -> Vec<Node> {
    let others = compare_interval(&now.ledger, &i.id);
    let previous = others.previous.as_ref();
    lined([
        compare(
            "Spalanie",
            i.consumption_cl100,
            previous.map(|p| p.consumption_cl100),
            others.others_consumption_cl100,
            fmt_consumption,
            true,
        ),
        compare(
            "Koszt LPG na 100 km",
            i.lpg_cost_per100_gr,
            previous.map(|p| p.lpg_cost_per100_gr),
            others.others_lpg_per100_gr,
            zl,
            true,
        ),
        compare(
            "Oszczędność na 100 km",
            i.gross_per100_gr(),
            previous.map(Interval::gross_per100_gr),
            others.others_gross_per100_gr,
            zl,
            false,
        ),
    ])
}

fn compare(
    label: &str,
    now: i64,
    previous: Option<i64>,
    average: Option<i64>,
    format: fn(i64) -> String,
    lower_is_better: bool,
) -> Node {
    let delta = |label: &str, reference: Option<i64>| {
        let column = View::new().grow(1).gap(2).child(Style::Caption.say(label).color(MUTED));
        let (Some(reference), Some(change)) = (reference, change_bp(now, reference)) else {
            return column.child(Style::Caption.say("brak danych").color(MUTED));
        };
        // Less than one percent is neither better nor worse.
        let color = match (now > reference) != lower_is_better {
            _ if change.abs() < 100 => MUTED,
            true => GAIN,
            false => LOSS,
        };
        let path = if now > reference { shapes::RISING } else { shapes::FALLING };
        column
            .child(
                Row::new()
                    .gap(4)
                    .align(Align::Center)
                    .child(icon(path, 16, color))
                    .child(Style::Label.say(fmt_percent_signed(change)).color(color)),
            )
            .child(Style::Caption.say(format(reference)).color(MUTED))
    };
    padded(8)
        .child(Row::new().gap(8).child(Style::Body.say(label).grow(1)).child(Style::FigureS.say(format(now))))
        .child(Row::new().gap(16).child(delta("vs poprzednie", previous)).child(delta("vs średnia", average)))
        .into_view()
}
