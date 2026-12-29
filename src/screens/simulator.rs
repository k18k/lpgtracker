//! What-if: the owner's measured consumption and petrol habit at other fuel prices.

use uxide::prelude::*;

use crate::domain::forecast::{SimulationInput, SimulationResult, simulate};
use crate::domain::format::{fmt_consumption, to_input, zl, zl_round_signed, zl_signed};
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
    let known = measured.map_or("jeszcze nie zmierzone".into(), |cl| format!("zmierzone: {}", fmt_consumption(cl)));

    page(
        ux! {
            View {
                {top_bar("Wstecz", "Symulator cen", "", || {})}
                {scroll(32, ux! {
                    View {
                        gap: 16,
                        {Style::Body.say(format!(
                            "Sprawdź, ile dawałoby LPG przy innych cenach. Biorę Twoje zmierzone spalanie i dotychczasowe dokupowanie benzyny ({} na 100 km).",
                            zl(habit.round() as i64),
                        )).color(MUTED)}
                        {pair(number("Cena LPG", lpg, "zł/l", "np. 3,19"), number("Cena benzyny", petrol, "zł/l", "np. 6,49"))}
                        {pair(
                            View::new()
                                .gap(4)
                                .child(number("Spalanie LPG", consumption, "l/100", "np. 9,8"))
                                .child(Style::Caption.say(known).color(MUTED)),
                            number("Spalanie benzyny", reference, "l/100", "np. 7,5"),
                        )}
                        match result.get() {
                            Some(result) => { {answer(result, habit)} }
                            None => { {note(Tone::Info, "Uzupełnij wszystkie cztery pola.")} }
                        }
                        {note(Tone::Info, "To symulacja, nie prognoza. Nie zmienia żadnych zapisanych danych.")}
                    }
                })}
            }
        },
        false,
    )
}

fn answer(r: SimulationResult, habit: f64) -> View {
    let whole = |gr: f64| zl(gr.round() as i64);
    let after = |label: &str, km: f64| {
        let saved = zl_round_signed((r.net_per100_gr * km / 100.0).round() as i64);
        stat_colored(label, saved, Style::FigureM, ON_PYLON, ON_PYLON_MUTED)
    };
    let remaining = r.remaining_km.map_or("brak".into(), |km| format!("{} km", km_estimate(Some(km))));
    pylon(vec![
        panel()
            .child(Style::Label.say("Oszczędność na 100 km").color(ON_PYLON_MUTED))
            .child(Style::Display.say(zl_signed(r.net_per100_gr.round() as i64)).color(if r.net_per100_gr >= 0.0 {
                LPG
            } else {
                LOSS_ON_PYLON
            }))
            .child(
                Style::Caption
                    .say(format!(
                        "benzyna {} − LPG {} − dokupiona benzyna {}",
                        whole(r.petrol_only_per100_gr),
                        whole(r.lpg_per100_gr),
                        whole(habit)
                    ))
                    .color(ON_PYLON_MUTED),
            )
            .into_view(),
        panel()
            .child(
                Row::new()
                    .gap(12)
                    .child(after("Po 1000 km", 1000.0))
                    .child(after("Po 10 000 km", 10_000.0))
                    .child(stat_colored("Do zwrotu", remaining, Style::FigureM, ON_PYLON, ON_PYLON_MUTED)),
            )
            .into_view(),
    ])
}
