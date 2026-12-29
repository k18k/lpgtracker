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
                {top_bar(t!("common.back"), title, t!("common.edit"), move || open_entry(Entry::Fill(edited.clone())))}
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
        return vec![Style::Body.say(t!("common.gone")).into_view()];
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
            .child(Style::Label.say(t!("fill.saving")).color(ON_PYLON_MUTED))
            .child(Style::Display.say(zl_signed(interval.gross_gr)).color(color))
            .child(Style::Caption.say(t!("fill.before_petrol")).color(ON_PYLON_MUTED));
    } else {
        let title = if fill.is_marker() { t!("word.marker") } else { role(info.role) };
        let reason = ledger
            .discarded
            .iter()
            .find(|discarded| discarded.fill_ids.iter().any(|own| own == id))
            .map(|discarded| discard_reason(discarded.reason));
        let about = match reason {
            Some(reason) => t!("role.reason", about: explain_role(info.role), reason: reason),
            None => explain_role(info.role),
        };
        top = top.child(Style::Title.say(title).color(ON_PYLON)).child(Style::Caption.say(about).color(ON_PYLON_MUTED));
    }
    let mut panels = vec![top.into_view()];
    if !fill.is_marker() {
        let trip = fill.trip_m.map_or("—".into(), |m| fmt_km(m, usize::from(m % 1000 != 0)));
        let mini = |label: String, value: String| stat_colored(label, value, Style::FigureS, ON_PYLON, ON_PYLON_MUTED);
        panels.push(
            panel()
                .child(
                    Row::new()
                        .gap(12)
                        .child(mini(t!("word.distance"), trip))
                        .child(mini("LPG".into(), fmt_litres(fill.volume_ml)))
                        .child(mini(t!("word.paid"), zl(fill.cost_gr))),
                )
                .into_view(),
        );
    }

    let mut parts = vec![pylon(panels).into_view()];
    if let Some(interval) = closed {
        parts.push(section(t!("fill.calculation"), "", calculation(now, interval)).into_view());
        parts.push(section(t!("fill.comparison"), "", comparison(now, interval)).into_view());
    }
    parts.push(section(t!("fill.facts"), "", lined(facts(fill))).into_view());
    if closed.is_some() {
        parts.push(note(Tone::Info, explain_role(info.role)).into_view());
    }
    let edited = id.to_string();
    let edit = move || open_entry(Entry::Fill(edited.clone()));
    parts.push(action(Kind::Outlined, icons::EDIT, t!("common.edit_entry"), edit).into_view());
    parts
}

fn facts(fill: &LpgFill) -> Vec<Node> {
    let price = if fill.is_marker() { "—".into() } else { fmt_price_precise(fill.price_milli) };
    let mut facts = vec![
        fact(t!("word.lpg_price"), price).into_view(),
        fact(t!("fill.petrol_that_day"), fmt_price_precise(fill.petrol_price_milli)).into_view(),
        fact(t!("fill.full"), if fill.full { t!("common.yes") } else { t!("common.no") }).into_view(),
    ];
    if fill.restart {
        facts.push(fact(t!("word.from_zero"), t!("common.yes")).into_view());
    }
    if let Some(km) = fill.odometer_km {
        facts.push(fact(t!("fill.odometer"), fmt_km(km * 1000, 0)).into_view());
    }
    if !fill.note.is_empty() {
        facts.push(written_note(&fill.note));
    }
    facts
}

/// One step of the calculation: what, from which numbers, and the result.
fn step(label: String, formula: String, result: String) -> View {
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
        steps = steps.child(step(t!("fill.stretch"), parts.join(" + "), sum));
    }
    let petrol_litres = fmt_scaled(reference, 3, if reference % 100 == 0 { 1 } else { 2 });
    let saved = format!("{} ({})", zl_signed(i.gross_gr), fmt_percent(i.saving_pct_bp, 0));
    steps = steps
        .child(step(
            t!("word.lpg_consumption"),
            format!("{} ÷ {km} × 100", fmt_litres(i.volume_ml)),
            fmt_consumption(i.consumption_cl100),
        ))
        .child(step(
            t!("fill.lpg_cost"),
            format!("{} ÷ {km} × 100", zl(i.lpg_cost_gr)),
            format!("{} / 100 km", zl(i.lpg_cost_per100_gr)),
        ))
        .child(step(
            t!("word.same_trip"),
            format!("{km} ÷ 100 × {petrol_litres} l × {}", fmt_price_precise(i.petrol_price_milli)),
            zl(i.hypo_gr),
        ))
        .child(
            View::new()
                .gap(2)
                .child(Style::Label.say(t!("word.saving")).color(MUTED))
                .child(Style::Caption.say(format!("{} − {}", zl(i.hypo_gr), zl(i.lpg_cost_gr))))
                .child(Style::FigureM.say(format!("= {saved}")).color(if i.gross_gr >= 0 { GAIN } else { LOSS })),
        );
    if i.petrol_gr > 0 {
        steps = steps.child(step(
            t!("fill.petrol_meanwhile"),
            format!("{} − {}", zl(i.gross_gr), zl(i.petrol_gr)),
            t!("fill.net", amount: zl_signed(i.gross_gr - i.petrol_gr)),
        ));
    }
    steps.child(Style::Caption.say(t!("fill.about", litres: fmt_scaled(reference, 3, 1))).color(MUTED))
}

fn comparison(now: &Snapshot, i: &Interval) -> Vec<Node> {
    let others = compare_interval(&now.ledger, &i.id);
    let previous = others.previous.as_ref();
    lined([
        compare(
            t!("word.consumption"),
            i.consumption_cl100,
            previous.map(|p| p.consumption_cl100),
            others.others_consumption_cl100,
            fmt_consumption,
            true,
        ),
        compare(
            t!("fill.lpg_cost_100"),
            i.lpg_cost_per100_gr,
            previous.map(|p| p.lpg_cost_per100_gr),
            others.others_lpg_per100_gr,
            zl,
            true,
        ),
        compare(
            t!("word.saving_100"),
            i.gross_per100_gr(),
            previous.map(Interval::gross_per100_gr),
            others.others_gross_per100_gr,
            zl,
            false,
        ),
    ])
}

fn compare(
    label: String,
    now: i64,
    previous: Option<i64>,
    average: Option<i64>,
    format: fn(i64) -> String,
    lower_is_better: bool,
) -> Node {
    let delta = |label: String, reference: Option<i64>| {
        let column = View::new().grow(1).gap(2).child(Style::Caption.say(label).color(MUTED));
        let (Some(reference), Some(change)) = (reference, change_bp(now, reference)) else {
            return column.child(Style::Caption.say(t!("common.no_data")).color(MUTED));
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
        .child(
            Row::new()
                .gap(16)
                .child(delta(t!("fill.vs_previous"), previous))
                .child(delta(t!("fill.vs_average"), average)),
        )
        .into_view()
}
