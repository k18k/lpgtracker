use uxide::Node;
use uxide::prelude::*;

use super::{Entry, open_entry};
use crate::data::store::Snapshot;
use crate::domain::format::{fmt_date_time, fmt_litres, fmt_price_precise, fmt_scaled, zl};
use crate::domain::money::ratio;
use crate::ui::labels::petrol_serial;
use crate::ui::parts::*;
use crate::ui::theme::*;

pub fn petrol_details(id: String) -> impl IntoView {
    let store = use_store();
    let number = store.peek().ledger.petrol.iter().position(|p| p.id == id).map_or(0, |index| index + 1);
    let edited = id.clone();
    page(
        ux! {
            View {
                {top_bar("Wstecz", petrol_serial(number), "Edytuj", move || open_entry(Entry::Petrol(edited.clone())))}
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
    let Some(p) = now.ledger.petrol.iter().find(|p| p.id == id) else {
        return vec![Style::Body.say("Tego wpisu już nie ma. Mógł zostać usunięty.").into_view()];
    };
    let share = ratio(p.cost_gr.into(), now.totals.petrol_gr.into(), 10_000);
    let interval = now.ledger.intervals.iter().find(|i| p.at > i.start_at && p.at <= i.closing_at);
    let mut facts = vec![
        fact("Litry", p.volume_ml.map_or("nie podano".into(), fmt_litres)).into_view(),
        fact("Cena za litr", p.price_milli.map_or("nie podano".into(), fmt_price_precise)).into_view(),
    ];
    if !p.note.is_empty() {
        facts.push(written_note(&p.note));
    }
    let measured = interval
        .map(|i| format!(" W statystykach odcinków trafia do pomiaru zakończonego {}.", fmt_date_time(i.closing_at)))
        .unwrap_or_default();
    let edited = id.to_string();
    vec![
        pylon(
            panel()
                .child(
                    Row::new()
                        .align(Align::Center)
                        .child(fuel_tab(Fuel::Petrol))
                        .child(stretch())
                        .child(Style::Caption.say(fmt_date_time(p.at)).color(ON_PYLON_MUTED)),
                )
                .child(space(8))
                .child(Style::Label.say("Odjęte od oszczędności").color(ON_PYLON_MUTED))
                .child(Style::Display.say(zl(-p.cost_gr)).color(LOSS_ON_PYLON))
                .child(
                    Style::Caption
                        .say(format!("{}% całej dokupionej benzyny", fmt_scaled(share, 2, 1)))
                        .color(ON_PYLON_MUTED),
                ),
        )
        .into_view(),
        section("Dane zakupu", "", lined(facts)).into_view(),
        note(
            Tone::Info,
            format!(
                "Model kasowy: cała kwota pomniejsza oszczędności w dniu zakupu. Benzyna nie dostaje kilometrów ani spalania.{measured}"
            ),
        )
        .into_view(),
        action(Kind::Outlined, icons::EDIT, "Edytuj wpis", move || open_entry(Entry::Petrol(edited.clone()))).into_view(),
    ]
}

/// What the owner wrote about an entry.
pub fn written_note(text: &str) -> Node {
    padded(4).child(Style::Caption.say("Notatka").color(MUTED)).child(Style::Body.say(text)).into_view()
}
