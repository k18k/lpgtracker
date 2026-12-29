//! The dashboard: what LPG has saved so far and how far payback is.

use std::rc::Rc;

use uxide::Node;
use uxide::prelude::*;

use super::{Page, Tabbed, open_fill};
use crate::data::store::Snapshot;
use crate::domain::forecast::{Basis, Confidence, Forecast};
use crate::domain::format::*;
use crate::domain::ledger::FillRole;
use crate::domain::periods::{cumulative_series, milestones};
use crate::ui::drawing::{Figure, dial, figure, share_bar};
use crate::ui::labels::{confidence, km_distance, km_estimate, lpg_serial, months_estimate};
use crate::ui::parts::*;
use crate::ui::theme::*;

pub fn dashboard() -> impl IntoView {
    let store = use_store();
    let car = move || store.get().data.settings.car_name.clone();
    let installation = move || {
        let settings = store.settings();
        let cost = zl_round(settings.install_cost_gr);
        match settings.install_date {
            Some(at) => t!("dashboard.installation_since", cost: cost, date: fmt_date(at)),
            None => t!("dashboard.installation", cost: cost),
        }
    };
    page(
        scroll(
            72,
            ux! { View { gap: 24,
                View {
                    {Style::Headline.text().text_with(car)}
                    {Style::Caption.text().color(MUTED).text_with(installation)}
                }
                {totem()}
                match (store.get(), store.basis.get()) {
                    (now, basis) => {
                        View { gap: 24, {one_by_one(cards(&now, basis))} }
                    }
                }
            } },
        ),
        true,
    )
}

/// The dark sign. It stays while the data changes, so that its digits can roll.
fn totem() -> View {
    let store = use_store();
    let tabs = use_context::<Tabbed>();
    let forecast = memo(move || store.get().forecast(store.basis.get()));
    let headline = move || {
        let net = store.get().totals.net_gr;
        if forecast.get().paid_back {
            t!("dashboard.paid_back")
        } else if net < 0 {
            t!("dashboard.below_zero")
        } else {
            t!("dashboard.saved")
        }
    };
    let saved = move || {
        let net = store.get().totals.net_gr;
        Figure {
            label: format!("{}: {}", headline(), zl(net)),
            text: fmt_scaled(net, 2, 2),
            unit: "zł",
            color: if net < 0 { LOSS_ON_PYLON } else { ON_PYLON },
        }
    };
    let share = move || store.get().totals.progress_bp as f64 / 10_000.0;
    let dial_name = move || t!("dashboard.dial", percent: fmt_percent(store.get().totals.progress_bp, 0));
    let progress = move || t!("dashboard.progress", percent: fmt_percent(store.get().totals.progress_bp, 2));
    let goal = move || {
        let totals = store.get().totals.clone();
        if forecast.get().paid_back {
            t!("dashboard.over_cost", amount: zl_signed(totals.balance_gr))
        } else {
            t!("dashboard.of_cost", amount: zl_round(totals.install_cost_gr))
        }
    };
    let remaining = move || {
        let left = store.get().totals.remaining_gr;
        Figure {
            label: t!("dashboard.remaining", amount: zl(left)),
            text: fmt_scaled(left, 2, 0),
            unit: "zł",
            color: ON_PYLON,
        }
    };
    let distance = move || {
        let forecast = forecast.get();
        let (text, color) = match forecast.base.and_then(|base| base.remaining_km) {
            _ if forecast.paid_back => ("0".into(), LPG),
            Some(km) => (km_estimate(Some(km)), ON_PYLON),
            None => ("—".into(), ON_PYLON_MUTED),
        };
        Figure { label: t!("dashboard.distance_left", km: text.as_str()), text, unit: "", color }
    };
    let certainty = move || {
        let forecast = forecast.get();
        if forecast.base.is_some_and(|base| base.remaining_km.is_none()) && !forecast.paid_back {
            t!("dashboard.never")
        } else {
            t!("dashboard.estimate", confidence: confidence(forecast.confidence))
        }
    };
    let light = move || match forecast.get().confidence {
        Confidence::High => GAIN_ON_PYLON,
        Confidence::Medium => LPG,
        _ => ON_PYLON_MUTED,
    };
    let last_result = move || {
        let now = store.get();
        let last = now.ledger.intervals.last().filter(|_| !hidden(&now, "delta"))?;
        let text = t!("dashboard.last_result", amount: zl_signed(last.gross_gr), distance: fmt_km(last.distance_m, 0));
        Some((text, last.gross_gr >= 0))
    };
    let muted = |style: Style, text: String| style.say(text).color(ON_PYLON_MUTED);

    pylon(vec![
        ux! {
            View {
                padding: 16,
                gap: 4,
                corner_radius: 18,
                background: PANEL,
                {Style::Label.text().color(ON_PYLON_MUTED).text_with(headline)}
                {figure(68.0, saved)}
                if let Some((text, gain)) = last_result() {
                    {Style::Label.say(text).color(if gain { LPG } else { LOSS_ON_PYLON })}
                }
                {space(12)}
                {dial(share, dial_name)}
                Row {
                    gap: 8,
                    align: Align::Center,
                    {Style::FigureS.text().color(ON_PYLON).text_with(progress).grow(1)}
                    {Style::Caption.text().color(ON_PYLON_MUTED).text_with(goal)}
                }
            }
        }
        .into_view(),
        Row::new()
            .gap(6)
            .child(
                panel()
                    .grow(1)
                    .child(muted(Style::Label, t!("word.to_payback")))
                    .child(figure(44.0, remaining))
                    .child(muted(Style::Caption, t!("dashboard.of_installation")))
                    .child(stretch()),
            )
            .child(
                panel()
                    .grow(1)
                    .child(muted(Style::Label, t!("word.km_to_payback")))
                    .child(figure(44.0, distance))
                    .child(
                        Row::new()
                            .gap(6)
                            .align(Align::Center)
                            .child(View::new().width(8).height(8).corner_radius(4).background_with(light))
                            .child(Style::Caption.text().color(ON_PYLON_MUTED).text_with(certainty).grow(1)),
                    )
                    .child(stretch())
                    .on_click(move || tabs.show(Page::Stats)),
            )
            .into_view(),
        Row::new()
            .gap(6)
            .child(spent(Fuel::Lpg, t!("dashboard.spent_lpg"), |now| {
                (now.data.settings.last_lpg_price_milli, now.totals.lpg_cash_gr)
            }))
            .child(spent(Fuel::Petrol, t!("dashboard.spent_petrol"), |now| {
                (now.data.settings.last_petrol_price_milli, now.totals.petrol_gr)
            }))
            .into_view(),
    ])
}

/// The last price of a fuel and all the money spent on it.
fn spent(fuel: Fuel, label: String, numbers: fn(&Snapshot) -> (Option<i64>, i64)) -> View {
    let store = use_store();
    let price = move || numbers(&store.get()).0.map_or("—".into(), |milli| fmt_scaled(milli, 3, 2));
    panel()
        .grow(1)
        .child(
            Row::new()
                .align(Align::Center)
                .child(fuel_tab(fuel))
                .child(stretch())
                .child(Style::FigureS.text().color(ON_PYLON).text_with(price)),
        )
        .child(space(4))
        .child(Style::FigureM.text().color(ON_PYLON).text_with(move || zl_round(numbers(&store.get()).1)))
        .child(Style::Caption.say(label).color(ON_PYLON_MUTED))
}

/// Whether the owner turned a part of the dashboard off in the settings.
fn hidden(now: &Snapshot, part: &str) -> bool {
    now.data.settings.dashboard_hidden.iter().any(|own| own == part)
}

fn cards(now: &Rc<Snapshot>, basis: Basis) -> Vec<Node> {
    let totals = &now.totals;
    let measured = totals.interval_count > 0;
    let forecast = now.forecast(basis);
    let mut cards = Vec::new();
    if now.ledger.fills.is_empty() {
        cards.push(first_steps());
    } else if !measured {
        cards.push(remark(shapes::ROUTE, Style::Body.say(t!("dashboard.measuring"))));
    }
    cards.extend(last_fill(now));
    if measured && !hidden(now, "comparison") {
        cards.push(section(t!("dashboard.comparison"), "", comparison(now)).into_view());
    }
    if measured && !hidden(now, "balance") {
        cards.push(section(t!("dashboard.balance"), "", balance(now)).into_view());
    }
    if !hidden(now, "forecast") && !forecast.paid_back && forecast.base.is_some() {
        cards.push(section(t!("dashboard.forecast"), confidence(forecast.confidence), payback(&forecast)).into_view());
    }
    if measured && !hidden(now, "milestones") {
        let series = cumulative_series(&now.ledger);
        let next = milestones(&series, totals.install_cost_gr).into_iter().find(|m| m.reached_at.is_none());
        cards.extend(next.map(|next| {
            let missing = zl((next.threshold_gr - totals.net_gr).max(0));
            let text = View::new()
                .child(Style::Strong.say(t!("dashboard.next_mark", name: next.label)))
                .child(Style::Caption.say(t!("word.missing", amount: missing)).color(MUTED));
            remark(shapes::TROPHY, text)
        }));
    }
    cards
}

fn remark(path: &str, content: impl IntoView) -> Node {
    Row::new()
        .padding(16)
        .gap(12)
        .align(Align::Center)
        .corner_radius(14)
        .background(Color::Surface)
        .child(icon(path, 22, LPG_INK))
        .child(View::new().grow(1).child(content))
        .into_view()
}

fn first_steps() -> Node {
    let steps = [t!("dashboard.step_1"), t!("dashboard.step_2"), t!("dashboard.step_3"), t!("dashboard.step_4")];
    let steps = steps.into_iter().enumerate().fold(padded(12), |list, (index, step)| {
        let number = View::new()
            .width(28)
            .height(28)
            .corner_radius(6)
            .background(PYLON)
            .align(Align::Center)
            .justify(Justify::Center)
            .child(Style::FigureS.say((index + 1).to_string()).color(LPG));
        list.child(Row::new().gap(12).align(Align::Start).child(number).child(Style::Body.say(step).grow(1)))
    });
    section(t!("dashboard.first_steps"), "", steps).into_view()
}

fn last_fill(now: &Snapshot) -> Option<Node> {
    let fill = now.ledger.fills.last()?;
    let info = now.ledger.fill_info.get(&fill.id)?;
    let small = |label: String, value: String| stat(label, value, Style::FigureS);
    let trip = fill.trip_m.map_or("—".into(), |m| fmt_km(m, 0));
    let mut card = padded(8)
        .child(
            Row::new()
                .align(Align::Center)
                .child(Style::FigureS.say(lpg_serial(info.serial)).color(LPG_INK).grow(1))
                .child(Style::Caption.say(fmt_date(fill.at)).color(MUTED)),
        )
        .child(
            Row::new()
                .gap(12)
                .child(small(t!("word.distance"), trip))
                .child(small("LPG".into(), fmt_litres(fill.volume_ml)))
                .child(small(t!("word.paid"), zl(fill.cost_gr))),
        );
    card = match now.ledger.interval(&fill.id) {
        Some(result) => {
            let color = if result.gross_gr >= 0 { GAIN } else { LOSS };
            let saved = zl_signed(result.gross_gr);
            card.child(hairline()).child(
                Row::new()
                    .gap(12)
                    .child(small(t!("word.consumption"), fmt_consumption(result.consumption_cl100)))
                    .child(small(t!("word.on_petrol"), zl(result.hypo_gr)))
                    .child(stat_colored(t!("word.saving"), saved, Style::FigureS, color, MUTED)),
            )
        }
        None => {
            let text = if info.role == FillRole::Anchor {
                t!("dashboard.waits_for_full")
            } else {
                t!("dashboard.waits_for_partial")
            };
            card.child(Style::Caption.say(text).color(MUTED))
        }
    };
    let id = fill.id.clone();
    Some(section(t!("dashboard.last_fill"), "", card.on_click(move || open_fill(id.clone()))).into_view())
}

fn comparison(now: &Snapshot) -> View {
    let totals = &now.totals;
    let paid = totals.lpg_counted_gr + totals.petrol_gr;
    let max = totals.hypo_gr.max(paid).max(1);
    let bar = |label: String, value: i64, parts: Vec<(i64, Color)>| {
        let name = format!("{label}: {}", zl(value));
        View::new()
            .gap(4)
            .child(
                Row::new()
                    .gap(8)
                    .align(Align::Center)
                    .child(Style::Caption.say(label).color(MUTED).grow(1))
                    .child(Style::FigureS.say(zl(value))),
            )
            .child(share_bar(name, parts, max))
    };
    let reference = fmt_consumption((now.data.settings.ref_consumption_ml100 + 5) / 10);
    padded(12)
        .child(bar(t!("word.same_trip"), totals.hypo_gr, vec![(totals.hypo_gr, MUTED)]))
        .child(bar(
            t!("dashboard.paid_both"),
            paid,
            vec![(totals.lpg_counted_gr, LPG), (totals.petrol_gr, PETROL)],
        ))
        .child(
            Style::Caption
                .say(t!("dashboard.measured_on", distance: fmt_km(totals.measured_distance_m, 0), consumption: reference))
                .color(MUTED),
        )
}

fn balance(now: &Snapshot) -> Vec<Node> {
    let totals = &now.totals;
    let or_dash = |value: Option<i64>, format: fn(i64) -> String| value.map_or("—".into(), format);
    let count = totals.interval_count;
    let color = if totals.balance_gr >= 0 { GAIN } else { LOSS };
    lined([
        fact(t!("word.distance_measured"), fmt_km(totals.measured_distance_m, 0))
            .sub(t!("dashboard.full_measurements", count: count))
            .into_view(),
        fact(t!("word.saving_100"), or_dash(totals.net_per100_gr, zl)).sub(t!("dashboard.after_petrol")).into_view(),
        fact(t!("word.average_consumption"), or_dash(totals.consumption_cl100, fmt_consumption))
            .sub(t!("dashboard.weighted"))
            .into_view(),
        fact(t!("word.saving_before_petrol"), zl(totals.gross_gr)).sub(t!("dashboard.lpg_only")).into_view(),
        fact(t!("word.balance"), zl_signed(totals.balance_gr))
            .sub(t!("dashboard.balance_sub"))
            .color(color)
            .into_view(),
    ])
}

fn payback(forecast: &Forecast) -> View {
    let mut card = padded(12);
    let Some(base) = forecast.base else { return card };
    if base.remaining_km.is_none() {
        card = card.child(Style::Body.say(t!("payback.never")));
    } else {
        let amount = zl((base.gr_per_km * 100.0).round() as i64);
        let km = km_estimate(base.remaining_km);
        card = card.child(Style::Body.say(match forecast.rough_months.map(months_estimate) {
            Some(months) => t!("payback.left_months", amount: amount, km: km, months: months),
            None => t!("payback.left", amount: amount, km: km),
        }));
        if let (Some(better), Some(worse)) = (forecast.optimistic, forecast.pessimistic) {
            let scenario = |label: String, km| stat(label, km_distance(km), Style::FigureS);
            card = card.child(
                Row::new()
                    .gap(12)
                    .child(scenario(t!("word.worse"), worse.remaining_km))
                    .child(scenario(t!("word.base"), base.remaining_km))
                    .child(scenario(t!("word.better"), better.remaining_km)),
            );
        }
    }
    if forecast.confidence == Confidence::Low {
        card = card.child(Style::Caption.say(t!("payback.early")).color(MUTED));
    }
    card
}
