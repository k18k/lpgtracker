//! What-if: the owner's measured consumption and petrol habit at other fuel prices.

use uxide::prelude::*;

use crate::domain::forecast::{SimulationInput, SimulationResult, simulate};
use crate::domain::format::{fmt_consumption, fmt_km, to_input, zl, zl_round_signed, zl_signed};
use crate::domain::money::{parse_decimal, ratio};
use crate::ui::fields::{number, pair};
use crate::ui::labels::km_estimate;
use crate::ui::parts::*;
use crate::ui::theme::*;

pub fn simulator() -> impl IntoView {
    let now = use_store().peek();
    let (settings, totals) = (&now.data.settings, &now.totals);
    let measured = totals.consumption_cl100;
    // Without a measurement: LPG burns about 18% more litres than petrol.
    let assumed = ratio((settings.ref_consumption_ml100 * 118).into(), 1000, 1);

    let lpg = signal(to_input(settings.last_lpg_price_milli.or(Some(3200)), 3, 2));
    let petrol = signal(to_input(settings.last_petrol_price_milli.or(Some(6500)), 3, 2));
    let consumption = signal(to_input(measured.or(Some(assumed)), 2, 2));
    let reference = signal(to_input(Some(settings.ref_consumption_ml100), 3, 1));

    let distance = totals.measured_distance_m;
    let habit = if distance > 0 { totals.petrol_gr as f64 * 100_000.0 / distance as f64 } else { 0.0 };
    let remaining_gr = totals.remaining_gr;
    let result = memo(move || {
        let positive = |text: Signal<String>, scale: usize| parse_decimal(&text.get(), scale).filter(|v| *v > 0);
        Some(simulate(SimulationInput {
            lpg_price_milli: positive(lpg, 3)?,
            petrol_price_milli: positive(petrol, 3)?,
            lpg_consumption_cl100: positive(consumption, 2)?,
            ref_consumption_ml100: positive(reference, 3)?,
            petrol_per100_gr: habit,
            remaining_gr,
        }))
    });
    let known = measured
        .map_or_else(|| t!("simulator.not_measured"), |cl| t!("simulator.measured", consumption: fmt_consumption(cl)));

    page(
        ux! {
            View {
                {top_bar(t!("common.back"), t!("nav.simulator"), "", || {})}
                {scroll(32, ux! {
                    View {
                        gap: 16,
                        {Style::Body.say(t!("simulator.about", amount: zl(habit.round() as i64))).color(MUTED)}
                        {pair(number(t!("word.lpg_price"), lpg, "zł/l", "3.19"), number(t!("word.petrol_price"), petrol, "zł/l", "6.49"))}
                        {pair(
                            View::new()
                                .gap(4)
                                .child(number(t!("word.lpg_consumption"), consumption, "l/100", "9.8"))
                                .child(Style::Caption.say(known).color(MUTED)),
                            number(t!("word.petrol_consumption"), reference, "l/100", "7.5"),
                        )}
                        match result.get() {
                            Some(result) => { {answer(result, habit)} }
                            None => { {note(Tone::Info, t!("simulator.fill_in"))} }
                        }
                        {note(Tone::Info, t!("simulator.only"))}
                    }
                })}
            }
        },
        false,
    )
}

fn answer(r: SimulationResult, habit: f64) -> View {
    let whole = |gr: f64| zl(gr.round() as i64);
    let after = |km: i64| {
        let saved = zl_round_signed((r.net_per100_gr * km as f64 / 100.0).round() as i64);
        let label = t!("simulator.after", distance: fmt_km(km * 1000, 0));
        stat_colored(label, saved, Style::FigureM, ON_PYLON, ON_PYLON_MUTED)
    };
    let remaining = r.remaining_km.map_or(t!("word.none"), |km| format!("{} km", km_estimate(Some(km))));
    pylon(vec![
        panel()
            .child(Style::Label.say(t!("word.saving_100")).color(ON_PYLON_MUTED))
            .child(Style::Display.say(zl_signed(r.net_per100_gr.round() as i64)).color(if r.net_per100_gr >= 0.0 {
                LPG
            } else {
                LOSS_ON_PYLON
            }))
            .child(
                Style::Caption
                    .say(t!(
                        "simulator.formula",
                        petrol: whole(r.petrol_only_per100_gr),
                        lpg: whole(r.lpg_per100_gr),
                        bought: whole(habit)
                    ))
                    .color(ON_PYLON_MUTED),
            )
            .into_view(),
        panel()
            .child(Row::new().gap(12).child(after(1000)).child(after(10_000)).child(stat_colored(
                t!("word.to_payback"),
                remaining,
                Style::FigureM,
                ON_PYLON,
                ON_PYLON_MUTED,
            )))
            .into_view(),
    ])
}
