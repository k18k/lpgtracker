use uxide::Node;
use uxide::prelude::*;

use super::{open_fill, open_simulator};
use crate::data::store::Snapshot;
use crate::domain::forecast::Basis;
use crate::domain::format::*;
use crate::domain::periods::*;
use crate::domain::time::{DAY, now, start_of_month};
use crate::ui::chart::{BAR_HEIGHT, LINE_HEIGHT};
use crate::ui::chart::{Bar, LineChart, Series, bar_chart, legend};
use crate::ui::drawing::{chart_empty, drawing};
use crate::ui::fields::{moment, pair};
use crate::ui::labels::{confidence, km_distance, km_estimate, lpg_serial};
use crate::ui::parts::*;
use crate::ui::theme::*;

const PRESETS: [Preset; 8] = [
    Preset::Days7,
    Preset::Days30,
    Preset::Days90,
    Preset::Month,
    Preset::PreviousMonth,
    Preset::Year,
    Preset::All,
    Preset::Custom,
];

fn zl_axis(gr: i64) -> String {
    fmt_scaled(gr, 2, 0)
}

pub fn stats() -> impl IntoView {
    let store = use_store();
    let preset = signal(Preset::All);
    let from = signal(start_of_month(now(), -2));
    let to = signal(now());
    page(
        scroll(
            32,
            ux! { View { gap: 24,
                {Style::Headline.say("Statystyki")}
                match store.get() {
                    now => { {payback(&now)} }
                }
                match (store.get(), store.basis.get()) {
                    (now, basis) => { {forecast(&now, basis)} }
                }
                View {
                    gap: 12,
                    {Style::Title.say("Okres")}
                    {chips(&PRESETS.map(|preset| (preset, preset.label())), preset)}
                    if preset.get() == Preset::Custom {
                        {pair(moment("Od", from, true), moment("Do", to, true))}
                    }
                    {note(
                        Tone::Info,
                        "Pomiar LPG liczę w dniu pełnego tankowania, które go zamyka. Benzynę w dniu zakupu. Zakres nie wpływa na zwrot instalacji powyżej.",
                    )}
                }
                match (store.get(), preset.get(), (from.get(), to.get())) {
                    (now, preset, days) => {
                        View { gap: 24, {period(&now, preset, days)} }
                    }
                }
                match store.get() {
                    now => {
                        View { gap: 24, {records(&now)} }
                    }
                }
            } },
        ),
        false,
    )
}

/// The whole history, whatever period is chosen below.
fn payback(now: &Snapshot) -> View {
    let totals = &now.totals;
    let cost = totals.install_cost_gr;
    let color = if totals.net_gr >= 0 { GAIN } else { LOSS };
    let mut card = padded(16).child(
        Row::new()
            .gap(12)
            .child(stat_colored("Oszczędności", zl(totals.net_gr), Style::FigureM, color, MUTED))
            .child(stat("Zwrot", fmt_percent(totals.progress_bp, 2), Style::FigureM))
            .child(stat("Do zwrotu", zl_round(totals.remaining_gr), Style::FigureM)),
    );
    let series = cumulative_series(&now.ledger);
    card = if series.len() > 1 {
        let chart = LineChart {
            series: vec![Series {
                label: "Oszczędności netto",
                color: CHART_LPG,
                points: series.iter().map(|p| (p.at, p.net_gr, 4.0)).collect(),
            }],
            y: zl_axis,
            x: fmt_date,
            include_zero: true,
            dots: false,
            area: true,
            target: Some((cost, format!("koszt instalacji {}", zl_round(cost)))),
            summary: format!(
                "Narastające oszczędności netto od {}: obecnie {} z {} kosztu instalacji.",
                fmt_date(series[0].at),
                zl(totals.net_gr),
                zl(cost)
            ),
        };
        card.child(drawing(LINE_HEIGHT, move || chart.draw()))
    } else {
        card.child(chart_empty("Wykres narastających oszczędności pojawi się po pierwszym pełnym pomiarze."))
    };
    if let Some(first) = now.ledger.fills.first().filter(|_| totals.interval_count > 0) {
        let months = ((crate::domain::time::now() - first.at) as f64 / (30.44 * DAY as f64)).max(1.0);
        let pace = zl_round((totals.net_gr as f64 / months).round() as i64);
        let text = format!("Tempo amortyzacji: średnio {pace} miesięcznie od pierwszego tankowania.");
        card = card.child(Style::Caption.say(text).color(MUTED));
    }
    section("Zwrot instalacji", "cała historia", card)
}

fn forecast(now: &Snapshot, basis: Basis) -> View {
    let store = use_store();
    let window = now.data.settings.recent_window;
    let forecast = now.forecast(basis);
    let mut card = padded(12).child(segmented(
        vec![Segment::new(Basis::All, "Cała historia"), Segment::new(Basis::Recent, format!("Ostatnie {window}"))],
        move || store.basis.get(),
        move |basis| store.basis.set(basis),
    ));
    if basis == Basis::Recent && forecast.recent.is_none() {
        card = card.child(note(
            Tone::Info,
            format!("Za mało pomiarów, żeby liczyć osobno ostatnie {window}. Pokazuję całą historię."),
        ));
    }
    let Some(base) = forecast.base else {
        card = card.child(Style::Body.say("Prognoza pojawi się po pierwszym pełnym pomiarze spalania."));
        return section("Prognoza", confidence(forecast.confidence), card);
    };
    let per100 = |gr_per_km: f64| zl((gr_per_km * 100.0).round() as i64);
    let left = match base.remaining_km {
        _ if forecast.paid_back => "0".into(),
        None => "brak".into(),
        km => km_estimate(km),
    };
    card = card.child(Row::new().gap(12).child(stat("Na 100 km", per100(base.gr_per_km), Style::FigureM)).child(stat(
        "Km do zwrotu",
        left,
        Style::FigureM,
    )));
    if let (Some(all), Some(recent)) = (forecast.all, forecast.recent) {
        let text = format!(
            "Cała historia: {}/100 km · ostatnie {}: {}/100 km",
            per100(all.gr_per_km),
            recent.intervals,
            per100(recent.gr_per_km)
        );
        card = card.child(Style::Caption.say(text).color(MUTED));
    }
    if let (Some(better), Some(worse), false) = (forecast.optimistic, forecast.pessimistic, forecast.paid_back) {
        let scenario = |label: &str, km| stat(label, km_distance(km), Style::FigureS);
        card = card.child(
            Row::new()
                .gap(12)
                .child(scenario("Gorszy", worse.remaining_km))
                .child(scenario("Bazowy", base.remaining_km))
                .child(scenario("Lepszy", better.remaining_km)),
        );
    }
    let projections = forecast.projections.iter().fold(Row::new().gap(12), |row, (km, gr)| {
        row.child(stat(&fmt_km(km * 1000, 0), zl_round_signed(*gr), Style::FigureS))
    });
    card = card
        .child(hairline())
        .child(Style::Label.say("Jeśli przejedziesz jeszcze…").color(MUTED))
        .child(projections)
        .child(
            Style::Caption
                .say("Szacunek z dotychczasowej oszczędności netto na kilometr (z dokupioną benzyną). Nie jest to gwarancja ani data.")
                .color(MUTED),
        );
    section("Prognoza", confidence(forecast.confidence), card)
}

fn period(snapshot: &Snapshot, preset: Preset, days: (i64, i64)) -> Vec<Node> {
    let ledger = &snapshot.ledger;
    let resolved = resolve_range(preset, now(), days);
    let current = period_stats(ledger, resolved.range);
    let before = resolved.previous.map(|range| period_stats(ledger, Some(range)));

    let net_color = if current.net_gr >= 0 { ON_PYLON } else { LOSS_ON_PYLON };
    let mut sign = panel()
        .child(Style::Label.say(format!("Oszczędność netto · {}", resolved.label)).color(ON_PYLON_MUTED))
        .child(Style::Display.say(zl(current.net_gr)).color(net_color));
    let change = before
        .as_ref()
        .filter(|b| !b.empty)
        .and_then(|b| change_bp(current.net_gr, Some(b.net_gr)).map(|change| (change, b.net_gr)));
    if let Some((change, previous)) = change {
        let (path, color) =
            if change >= 0 { (shapes::RISING, GAIN_ON_PYLON) } else { (shapes::FALLING, LOSS_ON_PYLON) };
        let text = format!("{} względem poprzedniego okresu ({})", fmt_percent_signed(change), zl(previous));
        sign = sign.child(
            Row::new()
                .gap(4)
                .align(Align::Center)
                .child(icon(path, 16, color))
                .child(Style::Caption.say(text).color(ON_PYLON_MUTED).grow(1)),
        );
    } else if before.is_some() {
        let text = "Brak danych z poprzedniego okresu do porównania.";
        sign = sign.child(Style::Caption.say(text).color(ON_PYLON_MUTED));
    }
    let mut parts = vec![pylon(sign).into_view()];
    if current.empty {
        parts.push(chart_empty("W tym okresie nie ma żadnych wpisów.").into_view());
    } else {
        parts.push(section("Liczby okresu", "", numbers(&current)).into_view());
    }
    let months = monthly_buckets(ledger, resolved.range, now());
    if months.len() > 1 {
        parts.push(section("Oszczędności miesięcznie", "", monthly(&months)).into_view());
    }
    parts.extend(charts(snapshot, &resolved, &current));
    parts
}

fn numbers(p: &PeriodStats) -> Vec<Node> {
    let or_dash = |value: Option<i64>, format: fn(i64) -> String| value.map_or("—".into(), format);
    let measured = p.intervals.len();
    let extremes = p
        .min_consumption_cl100
        .zip(p.max_consumption_cl100)
        .map(|(min, max)| format!("min {} · max {} · średnia ważona", fmt_scaled(min, 2, 2), fmt_scaled(max, 2, 2)));
    let costs = p.lpg_per100_gr.zip(p.hypo_per100_gr);
    let share = p.petrol_share_bp.map(|bp| format!(" ({})", fmt_percent(bp, 0))).unwrap_or_default();
    let petrol_price = p
        .avg_petrol_price_milli
        .map_or("LPG, ważona litrami".into(), |milli| format!("benzyna (z zakupów) {}", fmt_price(milli)));
    lined([
        fact("Oszczędność przed benzyną", zl(p.gross_gr))
            .sub(format!("{measured} {}", plural(measured, "pomiar", "pomiary", "pomiarów")))
            .into_view(),
        fact("Dokupiona benzyna", zl(-p.petrol_gr))
            .color(if p.petrol_gr > 0 { LOSS } else { Color::Text })
            .sub(format!("{} {}", p.petrol_count, plural(p.petrol_count, "zakup", "zakupy", "zakupów")))
            .into_view(),
        fact("Zmierzony dystans", fmt_km(p.distance_m, 0)).into_view(),
        fact("Spalanie LPG", or_dash(p.consumption_cl100, fmt_consumption))
            .sub(extremes.unwrap_or_default())
            .into_view(),
        fact("Koszt przejazdu 100 km", or_dash(p.cost_per100_gr, zl)).sub("LPG + dokupiona benzyna").into_view(),
        fact("LPG kontra benzyna na 100 km", or_dash(costs.map(|(lpg, petrol)| petrol - lpg), zl_signed))
            .sub(costs.map(|(lpg, petrol)| format!("{} zamiast {}", zl(lpg), zl(petrol))).unwrap_or_default())
            .into_view(),
        fact("Oszczędność na kilometr", or_dash(p.net_per_km_gr, zl)).into_view(),
        fact("Wydatki na paliwo", zl(p.lpg_cash_gr + p.petrol_gr))
            .sub(format!("LPG {} · benzyna {}{share}", zl_round(p.lpg_cash_gr), zl_round(p.petrol_gr)))
            .into_view(),
        fact("Średnie ceny", or_dash(p.avg_lpg_price_milli, fmt_price)).sub(petrol_price).into_view(),
    ])
}

fn monthly(months: &[MonthBucket]) -> View {
    let bars: Vec<Bar> = months
        .iter()
        .map(|m| Bar {
            label: fmt_month(m.start),
            detail: fmt_month_long(m.start),
            value: m.stats.net_gr,
            color: if m.stats.net_gr >= 0 { CHART_LPG } else { LOSS },
        })
        .collect();
    let count = months.len();
    let picture = move || bar_chart(&bars, zl_axis, format!("Oszczędności netto w {count} miesiącach."));

    let cell = |text: String, align: Align| Style::Caption.say(text).align(align).grow(1);
    let mut lines = vec![
        ["Miesiąc", "Netto", "Dystans", "Spalanie"]
            .into_iter()
            .enumerate()
            .fold(Row::new().gap(8), |row, (index, name)| {
                let align = if index == 0 { Align::Start } else { Align::End };
                row.child(cell(name.into(), align).color(MUTED))
            })
            .into_view(),
    ];
    for index in (count.saturating_sub(6)..count).rev() {
        let stats = &months[index].stats;
        let color = if stats.net_gr < 0 { LOSS } else { Color::Text };
        let change = index.checked_sub(1).and_then(|before| change_bp(stats.net_gr, Some(months[before].stats.net_gr)));
        let mut net =
            View::new().grow(1).child(Style::Label.say(zl_round(stats.net_gr)).color(color).align(Align::End));
        if let Some(change) = change {
            let text = format!("{} m/m", fmt_percent_signed(change));
            net = net.child(Style::Caption.say(text).font_size(11).color(MUTED).align(Align::End));
        }
        let distance = if stats.distance_m > 0 { fmt_km(stats.distance_m, 0) } else { "—".into() };
        let consumption = stats.consumption_cl100.map_or("—".into(), |cl| fmt_scaled(cl, 2, 2));
        lines.push(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .child(cell(fmt_month(months[index].start), Align::Start))
                .child(net)
                .child(cell(distance, Align::End))
                .child(cell(consumption, Align::End))
                .into_view(),
        );
    }
    padded(12).child(drawing(BAR_HEIGHT, picture)).child(View::new().gap(8).child(lined(lines)))
}

fn charts(now: &Snapshot, range: &ResolvedRange, current: &PeriodStats) -> Vec<Node> {
    let intervals = &current.intervals;
    let line = |series: Vec<Series>, y: fn(i64) -> String, summary: String| LineChart {
        series,
        y,
        x: fmt_day,
        include_zero: false,
        dots: false,
        area: false,
        target: None,
        summary,
    };
    let show = |chart: LineChart| {
        let mut card = padded(8);
        if chart.series.len() > 1 {
            card = card.child(legend(&chart.series));
        }
        card.child(drawing(LINE_HEIGHT, move || chart.draw()))
    };
    let mut parts = Vec::new();

    if intervals.len() > 1 {
        let most = intervals.iter().map(|i| i.gross_gr.abs()).max().unwrap_or(1).max(1) as f64;
        // The dot shows the saving of the interval, from 4 to 9 points.
        let points = intervals
            .iter()
            .map(|i| (i.closing_at, i.consumption_cl100, 4.0 + 5.0 * i.gross_gr.max(0) as f64 / most))
            .collect();
        let average = current.consumption_cl100.map(fmt_consumption).unwrap_or_default();
        let chart = line(
            vec![Series { label: "Spalanie LPG", color: CHART_LPG, points }],
            |cl| fmt_scaled(cl, 2, 1),
            format!("Spalanie LPG w {} pomiarach, średnio {average}.", intervals.len()),
        );
        let hint = "Większa kropka = większa oszczędność w tym pomiarze. Przytrzymaj wykres, żeby zobaczyć wartości.";
        let card = show(LineChart { dots: true, ..chart }).child(Style::Caption.say(hint).color(MUTED));
        parts.push(section("Spalanie LPG w pomiarach", "", card).into_view());

        let costs = vec![
            Series {
                label: "LPG",
                color: CHART_LPG,
                points: intervals.iter().map(|i| (i.closing_at, i.lpg_cost_per100_gr, 4.0)).collect(),
            },
            Series {
                label: "Benzyna (gdyby)",
                color: CHART_PETROL,
                points: intervals.iter().map(|i| (i.closing_at, i.hypo_per100_gr, 4.0)).collect(),
            },
        ];
        let summary = "Koszt przejazdu 100 km na LPG w porównaniu z hipotetycznym kosztem na benzynie.";
        let chart = LineChart { include_zero: true, ..line(costs, zl_axis, summary.into()) };
        parts.push(section("Koszt 100 km", "", show(chart)).into_view());
    } else {
        let card = padded(8).child(chart_empty("Potrzebne są co najmniej dwa pełne pomiary w tym okresie."));
        parts.push(section("Spalanie LPG w pomiarach", "", card).into_view());
    }

    let priced: Vec<_> = now.ledger.fills.iter().filter(|f| !f.is_marker() && range.contains(f.at)).collect();
    if priced.len() > 1 {
        let prices = vec![
            Series {
                label: "LPG",
                color: CHART_LPG,
                points: priced.iter().map(|f| (f.at, f.price_milli, 4.0)).collect(),
            },
            Series {
                label: "Benzyna",
                color: CHART_PETROL,
                points: priced.iter().map(|f| (f.at, f.petrol_price_milli, 4.0)).collect(),
            },
        ];
        let summary = "Ceny LPG i benzyny z kolejnych tankowań.";
        let chart = line(prices, |milli| fmt_scaled(milli, 3, 2), summary.into());
        parts.push(section("Ceny paliw", "", show(chart)).into_view());
    }
    parts
}

/// The best and the worst interval, the milestones and the way to the simulator.
fn records(now: &Snapshot) -> Vec<Node> {
    let mut parts = Vec::new();
    if let Some((best, worst)) = best_and_worst(&now.ledger) {
        let rows = [("Najlepszy", best), ("Najgorszy", worst)].map(|(name, i)| {
            let about = [fmt_date(i.closing_at), fmt_km(i.distance_m, 0), fmt_consumption(i.consumption_cl100)];
            fact(
                format!("{name}: {}", lpg_serial(now.ledger.serial(&i.id))),
                format!("{}/100", zl(i.gross_per100_gr())),
            )
            .sub(about.join(" · "))
            .on_click(move || open_fill(i.id.clone()))
            .into_view()
        });
        parts.push(section("Najlepszy i najgorszy pomiar", "", lined(rows)).into_view());
    }
    let series = cumulative_series(&now.ledger);
    let marks = milestones(&series, now.totals.install_cost_gr).into_iter().map(|m| {
        let reached = m.reached_at.is_some();
        let badge = View::new()
            .width(36)
            .height(36)
            .corner_radius(8)
            .align(Align::Center)
            .justify(Justify::Center)
            .background(if reached { PYLON } else { SURFACE_ALT })
            .child(icon(shapes::TROPHY, 18, if reached { LPG } else { MUTED }));
        let when = m
            .reached_at
            .map_or_else(|| format!("brakuje {}", zl_round((m.threshold_gr - now.totals.net_gr).max(0))), fmt_date);
        let name = Style::Strong.say(m.label).color(if reached { Color::Text } else { MUTED });
        Row::new()
            .padding(14)
            .gap(12)
            .align(Align::Center)
            .child(badge)
            .child(View::new().grow(1).child(name).child(Style::Caption.say(zl_round(m.threshold_gr)).color(MUTED)))
            .child(Style::Caption.say(when).color(MUTED))
            .into_view()
    });
    parts.push(section("Progi oszczędności", "", lined(marks)).into_view());
    parts.push(
        Row::new()
            .padding(16)
            .gap(12)
            .align(Align::Center)
            .corner_radius(14)
            .background(Color::Surface)
            .child(icon(shapes::FLASK, 22, LPG_INK))
            .child(
                View::new()
                    .grow(1)
                    .child(Style::Strong.say("Symulator cen"))
                    .child(Style::Caption.say("Ile dawałoby LPG przy innych cenach paliw?").color(MUTED)),
            )
            .child(icon(icons::CHEVRON_RIGHT, 18, MUTED))
            .on_click(open_simulator)
            .into_view(),
    );
    parts
}
