use std::rc::Rc;

use uxide::Node;
use uxide::prelude::*;

use super::{Page, Tabbed};
use crate::data::files::pick_csv;
use crate::data::native::Dialogs;
use crate::domain::csv::{ImportMode, ImportPlan, ParsedCsv, parse_csv, plan_import};
use crate::domain::format::*;
use crate::ui::parts::*;
use crate::ui::theme::*;

/// A chosen file.
#[derive(Clone)]
struct Chosen {
    name: String,
    parsed: Rc<ParsedCsv>,
}

impl PartialEq for Chosen {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.parsed, &other.parsed)
    }
}

pub fn import() -> impl IntoView {
    let store = use_store();
    let tabs = use_context::<Tabbed>();
    let chosen = signal(None::<Chosen>);
    let read_error = signal(None::<String>);
    let mode = signal(ImportMode::Merge);
    let busy = signal(false);

    let pick = move || {
        read_error.set(None);
        pick_csv(move |file| match file {
            Ok((name, text)) => chosen.set(Some(Chosen { name, parsed: Rc::new(parse_csv(&text)) })),
            Err(error) => read_error.set(Some(error)),
        });
    };
    let apply = move |plan: Rc<ImportPlan>| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        // If it fails, the store says so; the button works again after a while.
        after(1500, move || busy.set(false));
        store.apply_import((*plan).clone(), move || {
            haptic();
            tabs.show(Page::Dashboard);
        });
    };
    let confirm = move |plan: Rc<ImportPlan>| {
        let entries = store.peek().data.entries();
        if plan.mode == ImportMode::Merge || entries == 0 {
            return apply(plan);
        }
        let message = format!(
            "Obecne {entries} {} i ustawienia zostaną zastąpione zawartością pliku. Zaraz po imporcie możesz to cofnąć.",
            plural(entries, "wpis", "wpisy", "wpisów")
        );
        Dialogs::confirm("Zastąpić wszystkie dane?", message, "Zastąp").then(move |yes| {
            if yes {
                apply(plan);
            }
        });
    };

    page(
        ux! {
            View {
                {top_bar("Wstecz", "Import danych", "", || {})}
                {scroll(32, ux! { View { gap: 24,
                    if let Some(error) = read_error.get() {
                        {note(Tone::Error, format!("Nie udało się odczytać pliku: {error}"))}
                    }
                    match chosen.get() {
                        None => {
                            View {
                                gap: 16,
                                {Style::Body.say("Wybierz plik CSV wyeksportowany z tej aplikacji (np. ze starego telefonu). Zanim cokolwiek zmienię, pokażę, co jest w pliku.")}
                                {action(Kind::Lpg, shapes::DOWNLOAD, "Wybierz plik CSV", pick)}
                            }
                        }
                        Some(file) => {
                            View { gap: 24, {opened(&file, mode, pick, confirm)} }
                        }
                    }
                } })}
            }
        },
        false,
    )
}

fn opened(
    file: &Chosen,
    mode: Signal<ImportMode>,
    pick: impl Fn() + Copy + 'static,
    confirm: impl Fn(Rc<ImportPlan>) + Copy + 'static,
) -> Vec<Node> {
    if !file.parsed.ok() {
        return errors(file, pick);
    }
    let mut parts = contents(file);
    parts.push(review(file, mode, pick, confirm));
    parts
}

/// The choice of the mode, what importing would do, and the button that does it.
fn review(
    file: &Chosen,
    mode: Signal<ImportMode>,
    pick: impl Fn() + Copy + 'static,
    confirm: impl Fn(Rc<ImportPlan>) + Copy + 'static,
) -> Node {
    let (store, parsed) = (use_store(), file.parsed.clone());
    let plan = move |(now, mode): (Rc<crate::data::store::Snapshot>, ImportMode)| {
        let has_data = now.data.entries() > 0;
        let mode = if has_data { mode } else { ImportMode::Replace };
        let plan = Rc::new(plan_import(&now.data, &parsed, mode));
        let label = if has_data && mode == ImportMode::Replace { "Zastąp dane" } else { "Importuj" };
        let consequences = section("Co się stanie", "", consequences(&plan));
        let import = action(Kind::Lpg, icons::CHECK, label, move || confirm(plan.clone()));
        vec![consequences.into_view(), import.into_view()]
    };
    let plan = Rc::new(plan);
    ux! {
        View {
            gap: 24,
            if store.get().data.entries() > 0 {
                {choice(mode)}
            }
            match (store.get(), mode.get()) {
                now => { View { gap: 24, {plan(now)} } }
            }
            {action(Kind::Plain, "", "Wybierz inny plik", pick)}
        }
    }
    .into_view()
}

fn errors(file: &Chosen, pick: impl Fn() + 'static) -> Vec<Node> {
    let errors = &file.parsed.errors;
    let mut list = errors.iter().take(25).fold(padded(8), |list, error| list.child(Style::Caption.say(error)));
    if errors.len() > 25 {
        list = list.child(Style::Caption.say(format!("…i {} więcej", errors.len() - 25)).color(MUTED));
    }
    let text = format!("Plik „{}” ma błędy, więc niczego nie importuję. Popraw je albo wybierz inny plik.", file.name);
    vec![
        note(Tone::Error, text).into_view(),
        section(&format!("Błędy ({})", errors.len()), "", list).into_view(),
        action(Kind::Filled, "", "Wybierz inny plik", pick).into_view(),
    ]
}

fn contents(file: &Chosen) -> Vec<Node> {
    let parsed = &file.parsed;
    let dates = parsed.date_bounds().map_or("—".into(), |(a, b)| format!("{} – {}", fmt_date(a), fmt_date(b)));
    let mut facts = vec![
        fact("Plik", "").sub(&file.name).into_view(),
        fact("Tankowania LPG", parsed.fills.len().to_string()).into_view(),
        fact("Zakupy benzyny", parsed.petrol.len().to_string()).into_view(),
        fact("Zakres dat", "").sub(dates).into_view(),
    ];
    if let Some(at) = parsed.exported_at {
        facts.push(fact("Wyeksportowano", "").sub(fmt_date_time(at)).into_view());
    }
    let mut parts = vec![section("Zawartość pliku", "", lined(facts)).into_view()];

    let patch = &parsed.settings;
    let car = patch.car_name.as_ref().map(|name| fact("Samochód", name));
    let cost = patch.install_cost_gr.map(|gr| fact("Koszt instalacji", zl(gr)));
    let reference =
        patch.ref_consumption_ml100.map(|ml| fact("Spalanie benzyny", format!("{} l/100 km", fmt_scaled(ml, 3, 1))));
    let settings: Vec<Node> = [car, cost, reference].into_iter().flatten().map(IntoView::into_view).collect();
    if !settings.is_empty() {
        parts.push(section("Ustawienia z pliku", "", lined(settings)).into_view());
    }
    let warnings = &parsed.warnings;
    if !warnings.is_empty() {
        let mut text = warnings.iter().take(5).cloned().collect::<Vec<_>>().join("\n");
        if warnings.len() > 5 {
            text.push_str(&format!("\n…i {} więcej", warnings.len() - 5));
        }
        parts.push(note(Tone::Warning, text).into_view());
    }
    parts
}

fn choice(mode: Signal<ImportMode>) -> View {
    let explain = move || match mode.get() {
        ImportMode::Merge => {
            "Dodam nowe wpisy, pominę identyczne i prawdopodobne duplikaty. Przy tym samym wpisie w dwóch wersjach wygrywa nowsza edycja. Ustawienia z pliku zastąpią obecne."
        }
        ImportMode::Replace => "Usunę obecne wpisy i ustawienia, a w ich miejsce wczytam plik.",
    };
    View::new()
        .gap(12)
        .child(Style::Title.say("W telefonie są już dane"))
        .child(segmented(
            vec![Segment::new(ImportMode::Merge, "Scal"), Segment::new(ImportMode::Replace, "Zastąp")],
            move || mode.get(),
            move |chosen| mode.set(chosen),
        ))
        .child(Style::Caption.text().color(MUTED).text_with(explain))
}

fn consequences(plan: &ImportPlan) -> Vec<Node> {
    let count = |label: &str, count: usize| fact(label, count.to_string());
    let mut facts = vec![count("Nowe wpisy", plan.added)];
    if plan.mode == ImportMode::Merge {
        facts.extend([
            count("Już są, identyczne", plan.identical),
            count("Zaktualizowane (nowsza edycja)", plan.updated),
            count("Zostawione (w telefonie nowsze)", plan.kept_existing),
            count("Pominięte duplikaty", plan.probable_duplicates).sub("ta sama data, litry i kwota pod innym ID"),
        ]);
    } else {
        let color = if plan.removed > 0 { LOSS } else { Color::Text };
        facts.push(count("Usunięte obecne wpisy", plan.removed).color(color));
    }
    lined(facts.into_iter().map(IntoView::into_view))
}
