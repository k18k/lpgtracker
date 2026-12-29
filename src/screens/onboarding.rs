use uxide::Node;
use uxide::prelude::*;

use super::open_import;
use super::settings::SettingsForm;
use crate::domain::money::parse_decimal;
use crate::domain::time::now;
use crate::domain::types::{LpgFill, Settings};
use crate::domain::validate::new_id;
use crate::ui::drawing::{Figure, dial, figure};
use crate::ui::fields::*;
use crate::ui::parts::*;
use crate::ui::theme::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Start {
    FullNow,
    NextFill,
    Import,
}

pub fn onboarding() -> impl IntoView {
    let store = use_store();
    let form = SettingsForm::new(&store.settings());
    let step = signal(0_usize);
    let start = signal(Start::FullNow);

    let read = move || form.read(&store.settings());
    let ready = memo(move || match step.get() {
        // Every field starts with a good value, so a wrong one is on this step or was typed on it.
        1 => read().is_some_and(|settings| settings.install_cost_gr > 0),
        2 => read().is_some_and(|settings| {
            settings.last_petrol_price_milli.is_some_and(|milli| milli > 0)
                && settings.last_lpg_price_milli.is_none_or(|milli| milli > 0)
        }),
        _ => true,
    });
    let finish = move || {
        let Some(settings) = read() else { return };
        let choice = start.get_untracked();
        let first = (choice == Start::FullNow).then(|| full_tank(&settings));
        store.finish_onboarding(settings, first, move || {
            haptic();
            if choice == Start::Import {
                // The tabs have to be on screen first.
                after(100, open_import);
            }
        });
    };
    let next = move || {
        if !ready.get_untracked() {
            store.complain("Popraw pola: czegoś brakuje albo liczba jest spoza zakresu.");
        } else if step.get_untracked() < 3 {
            step.update(|step| *step += 1);
        } else {
            finish();
        }
    };
    let progress = (0..4).fold(Row::new().gap(4), |row, index| {
        let color = move || if index <= step.get() { LPG } else { SURFACE_ALT };
        row.child(View::new().grow(1).height(4).corner_radius(2).background_with(color).animate(240))
    });

    page(
        ux! {
            View {
                {scroll(16, ux! { View { gap: 24,
                    {progress}
                    match step.get() {
                        0 => { {welcome()} }
                        1 => { {car(form)} }
                        2 => { {prices(form)} }
                        _ => { {choose_start(start)} }
                    }
                } })}
                View {
                    padding: 16,
                    gap: 4,
                    match step.get() {
                        0 => { {action(Kind::Lpg, "", "Zaczynamy", next)} }
                        3 => { {action(Kind::Lpg, icons::CHECK, "Gotowe", next)} }
                        _ => { {action(Kind::Lpg, "", "Dalej", next).opacity_with(move || if ready.get() { 1.0 } else { 0.45 })} }
                    }
                    if step.get() > 0 {
                        {action(Kind::Plain, "", "Wstecz", move || step.update(|step| *step -= 1))}
                    }
                }
            }
        },
        false,
    )
}

/// The entry that says the tank is full now, without a purchase.
fn full_tank(settings: &Settings) -> LpgFill {
    let now = now();
    LpgFill {
        id: new_id("lpg"),
        at: now,
        trip_m: None,
        volume_ml: 0,
        cost_gr: 0,
        price_milli: settings.last_lpg_price_milli.unwrap_or(0),
        petrol_price_milli: settings.last_petrol_price_milli.unwrap_or(0),
        full: true,
        restart: false,
        odometer_km: None,
        note: "Start ewidencji z pełnym zbiornikiem".into(),
        created_at: now,
        updated_at: now,
    }
}

fn screen() -> View {
    View::new().gap(20).appear(Appear::Rise)
}

fn welcome() -> View {
    const PROMISES: [&str; 4] = [
        "Ile naprawdę oszczędzasz na LPG, po odjęciu każdej dokupionej benzyny.",
        "Ile z instalacji już się zwróciło i ile kilometrów jeszcze zostało.",
        "Spalanie liczone uczciwie: od pełnego do pełnego baku.",
        "Bez konta, reklam i internetu. Dane zostają w Twoim telefonie.",
    ];
    let example =
        || Figure { label: "Przykład: 1286,40 zł".into(), text: "1286,40".into(), unit: "zł", color: ON_PYLON };
    let promises = PROMISES.iter().fold(View::new().gap(12), |list, promise| {
        list.child(
            Row::new()
                .gap(12)
                .align(Align::Start)
                .child(View::new().width(6).height(20).corner_radius(1.5).background(LPG))
                .child(Style::Body.say(*promise).grow(1)),
        )
    });
    screen()
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .child(fuel_tab(Fuel::Lpg))
                .child(Style::Display.say("Zwrot LPG").grow(1)),
        )
        .child(pylon(
            panel()
                .child(Style::Label.say("Tak będzie wyglądać Twoja oszczędność").color(ON_PYLON_MUTED))
                .child(figure(68.0, example))
                .child(space(8))
                .child(dial(|| 0.36, || "Przykład: 36% zwrotu".into()))
                .child(Style::Caption.say("przykład, nie Twoje dane").color(ON_PYLON_MUTED)),
        ))
        .child(promises)
}

fn car(form: SettingsForm) -> View {
    let date = Node::when(
        move || form.knows_date.get(),
        move || vec![moment("Data montażu instalacji", form.install_date, true).into_view()],
        Vec::new,
    );
    screen()
        .child(Style::Headline.say("Samochód i instalacja"))
        .child(text_field("Samochód", form.car, "np. Skoda Octavia", false))
        .child(
            number("Koszt instalacji LPG", form.install_cost, "zł", "np. 4300").hint("Kwota, która ma się zwrócić."),
        )
        .child(number("Spalanie benzyny (punkt odniesienia)", form.reference, "l/100 km", "np. 8,3").hint(
            "Ile spalałby samochód na samej benzynie. Na tej podstawie liczę, ile kosztowałaby jazda bez LPG. Zmienisz to w każdej chwili, a historia się przeliczy.",
        ))
        .child(toggle("Znam datę montażu", "", Switch::new().value(form.knows_date)))
        .child(date)
}

fn prices(form: SettingsForm) -> View {
    let capacity = move || {
        let text =
            "Służy tylko do ostrzeżeń przy podejrzanych wpisach, np. gdy litrów jest więcej niż mieści zbiornik.";
        let usable = parse_decimal(&form.tank.get(), 3).zip(form.fill_pct.get().trim().parse::<i64>().ok());
        match usable.filter(|(ml, pct)| *ml > 0 && (1..=100).contains(pct)) {
            Some((ml, pct)) => format!("{text} Do pełna wejdzie ok. {} l.", (ml * pct / 100 + 500) / 1000),
            None => text.into(),
        }
    };
    let priced = |fuel: Fuel, field: NumberField| {
        View::new().gap(8).child(Row::new().child(fuel_tab(fuel)).child(stretch())).child(field)
    };
    screen()
        .child(Style::Headline.say("Ceny i zbiornik"))
        .child(
            Style::Body
                .say("Ceny zapamiętam jako domyślne przy kolejnych tankowaniach. Zmiana ceny nigdy nie zmienia tankowań już zapisanych.")
                .color(MUTED),
        )
        .child(pair(
            priced(Fuel::Lpg, number("Cena LPG", form.lpg_price, "zł/l", "np. 3,19")),
            priced(Fuel::Petrol, number("Cena benzyny", form.petrol_price, "zł/l", "np. 6,49")),
        ))
        .child(pair(
            number("Zbiornik LPG", form.tank, "l", "np. 80"),
            number("Napełnienie", form.fill_pct, "%", "np. 80%").whole(),
        ))
        .child(Style::Caption.text().color(MUTED).text_with(capacity))
}

fn choose_start(start: Signal<Start>) -> View {
    let option = |value: Start, path: &str, title: &str, sub: &str| {
        let selected = move || start.get() == value;
        let picture = View::new()
            .width(40)
            .height(40)
            .corner_radius(8)
            .align(Align::Center)
            .justify(Justify::Center)
            .background_with(move || if selected() { PYLON } else { SURFACE_ALT })
            .child(Icon::new().path(path).size(22).color_with(move || if selected() { LPG } else { MUTED }));
        Row::new()
            .padding(16)
            .gap(12)
            .align(Align::Start)
            .corner_radius(14)
            .background(Color::Surface)
            .border(2)
            .border_color_with(move || if selected() { Color::Text } else { HAIRLINE })
            .child(picture)
            .child(
                View::new().grow(1).gap(2).child(Style::Strong.say(title)).child(Style::Caption.say(sub).color(MUTED)),
            )
            .selected_with(selected)
            .on_click(move || {
                haptic();
                start.set(value);
            })
    };
    screen()
        .child(Style::Headline.say("Od czego zaczynamy?"))
        .child(option(
            Start::FullNow,
            shapes::TANK,
            "Mam teraz pełny zbiornik LPG",
            "Zaczynam pomiar od teraz. Wyzeruj licznik podróży, a przy następnym pełnym tankowaniu wpiszesz dystans.",
        ))
        .child(option(
            Start::NextFill,
            shapes::PUMP,
            "Zacznę przy najbliższym tankowaniu",
            "Pierwsze pełne tankowanie rozpocznie pomiar. Nie liczy się jeszcze do spalania.",
        ))
        .child(option(
            Start::Import,
            shapes::DOWNLOAD,
            "Mam już historię w pliku CSV",
            "Wczytam eksport ze starej wersji aplikacji albo z innego telefonu.",
        ))
}
