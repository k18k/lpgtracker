use uxide::Node;
use uxide::prelude::*;

use super::open_import;
use super::settings::SettingsForm;
use crate::domain::format::{fmt_scaled, zl};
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
            store.complain(t!("common.fix_fields"));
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
                        0 => { {action(Kind::Lpg, "", t!("start.begin"), next)} }
                        3 => { {action(Kind::Lpg, icons::CHECK, t!("start.done"), next)} }
                        _ => { {action(Kind::Lpg, "", t!("start.next"), next).opacity_with(move || if ready.get() { 1.0 } else { 0.45 })} }
                    }
                    if step.get() > 0 {
                        {action(Kind::Plain, "", t!("common.back"), move || step.update(|step| *step -= 1))}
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
        note: t!("start.full_note"),
        created_at: now,
        updated_at: now,
    }
}

fn screen() -> View {
    View::new().gap(20).appear(Appear::Rise)
}

/// The saving on the picture of the welcome screen.
const EXAMPLE_GR: i64 = 128_640;

fn welcome() -> View {
    let promises = [t!("start.promise_1"), t!("start.promise_2"), t!("start.promise_3"), t!("start.promise_4")];
    let example = || Figure {
        label: t!("start.example", value: zl(EXAMPLE_GR)),
        text: fmt_scaled(EXAMPLE_GR, 2, 2),
        unit: "zł",
        color: ON_PYLON,
    };
    let promises = promises.into_iter().fold(View::new().gap(12), |list, promise| {
        list.child(
            Row::new()
                .gap(12)
                .align(Align::Start)
                .child(View::new().width(6).height(20).corner_radius(1.5).background(LPG))
                .child(Style::Body.say(promise).grow(1)),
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
                .child(Style::Label.say(t!("start.will_look")).color(ON_PYLON_MUTED))
                .child(figure(68.0, example))
                .child(space(8))
                .child(dial(|| 0.36, || t!("start.example_progress")))
                .child(Style::Caption.say(t!("start.not_yours")).color(ON_PYLON_MUTED)),
        ))
        .child(promises)
}

fn car(form: SettingsForm) -> View {
    let date = Node::when(
        move || form.knows_date.get(),
        move || vec![moment(t!("start.installed_at"), form.install_date, true).into_view()],
        Vec::new,
    );
    screen()
        .child(Style::Headline.say(t!("word.car_and_installation")))
        .child(text_field(t!("word.car"), form.car, t!("start.car_example"), false))
        .child(number(t!("start.lpg_install_cost"), form.install_cost, "zł", "3600").hint(t!("start.cost_hint")))
        .child(number(t!("start.reference"), form.reference, "l/100 km", "7.5").hint(t!("start.reference_hint")))
        .child(toggle(t!("start.knows_date"), "", Switch::new().value(form.knows_date)))
        .child(date)
}

fn prices(form: SettingsForm) -> View {
    let capacity = move || {
        let usable = parse_decimal(&form.tank.get(), 3).zip(form.fill_pct.get().trim().parse::<i64>().ok());
        match usable.filter(|(ml, pct)| *ml > 0 && (1..=100).contains(pct)) {
            Some((ml, pct)) => t!("start.capacity_litres", litres: (ml * pct / 100 + 500) / 1000),
            None => t!("start.capacity"),
        }
    };
    let priced = |fuel: Fuel, field: NumberField| {
        View::new().gap(8).child(Row::new().child(fuel_tab(fuel)).child(stretch())).child(field)
    };
    screen()
        .child(Style::Headline.say(t!("start.prices")))
        .child(Style::Body.say(t!("start.prices_about")).color(MUTED))
        .child(pair(
            priced(Fuel::Lpg, number(t!("word.lpg_price"), form.lpg_price, "zł/l", "3.19")),
            priced(Fuel::Petrol, number(t!("word.petrol_price"), form.petrol_price, "zł/l", "6.49")),
        ))
        .child(pair(
            number(t!("start.tank"), form.tank, "l", "60"),
            number(t!("start.fill_pct"), form.fill_pct, "%", "80%").whole(),
        ))
        .child(Style::Caption.text().color(MUTED).text_with(capacity))
}

fn choose_start(start: Signal<Start>) -> View {
    let option = |value: Start, path: &str, title: String, sub: String| {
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
        .child(Style::Headline.say(t!("start.where")))
        .child(option(Start::FullNow, shapes::TANK, t!("start.full_now"), t!("start.full_now_about")))
        .child(option(Start::NextFill, shapes::PUMP, t!("start.next_fill"), t!("start.next_fill_about")))
        .child(option(Start::Import, shapes::DOWNLOAD, t!("start.from_file"), t!("start.from_file_about")))
}
