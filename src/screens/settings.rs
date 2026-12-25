use uxide::Node;
use uxide::prelude::*;

use super::{open_import, open_simulator};
use crate::data::files::{save_export, share_export};
use crate::data::native::Documents;
use crate::domain::format::{fmt_date_time, to_input, zl};
use crate::domain::ledger::{build_ledger, compute_totals};
use crate::domain::money::parse_decimal;
use crate::domain::time::now;
use crate::domain::types::{Settings, ThemeChoice};
use crate::ui::fields::*;
use crate::ui::parts::*;
use crate::ui::theme::*;

/// The parts of the dashboard that can be turned off, by the names kept in the database.
const DASHBOARD_PARTS: [(&str, &str); 5] = [
    ("delta", "Wynik ostatniego pomiaru"),
    ("comparison", "Benzyna kontra rzeczywistość"),
    ("balance", "Bilans"),
    ("forecast", "Prognoza zwrotu"),
    ("milestones", "Następny próg oszczędności"),
];

/// The fields about the car, the tank and the prices, as they are typed.
#[derive(Clone, Copy)]
pub struct SettingsForm {
    pub car: Signal<String>,
    pub install_cost: Signal<String>,
    pub knows_date: Signal<bool>,
    pub install_date: Signal<i64>,
    pub reference: Signal<String>,
    pub tank: Signal<String>,
    pub fill_pct: Signal<String>,
    pub lpg_price: Signal<String>,
    pub petrol_price: Signal<String>,
    pub recent: Signal<String>,
}

/// An empty text is None, a wrong one is an error.
fn optional(text: &str, scale: usize) -> Result<Option<i64>, ()> {
    if text.trim().is_empty() { Ok(None) } else { parse_decimal(text, scale).map(Some).ok_or(()) }
}

impl SettingsForm {
    pub fn new(s: &Settings) -> Self {
        let form = SettingsForm {
            car: signal(String::new()),
            install_cost: signal(String::new()),
            knows_date: signal(false),
            install_date: signal(now()),
            reference: signal(String::new()),
            tank: signal(String::new()),
            fill_pct: signal(String::new()),
            lpg_price: signal(String::new()),
            petrol_price: signal(String::new()),
            recent: signal(String::new()),
        };
        form.fill(s);
        form
    }

    pub fn fill(&self, s: &Settings) {
        self.car.set(s.car_name.clone());
        self.install_cost.set(to_input(Some(s.install_cost_gr), 2, 0));
        self.knows_date.set(s.install_date.is_some());
        if let Some(date) = s.install_date {
            self.install_date.set(date);
        }
        self.reference.set(to_input(Some(s.ref_consumption_ml100), 3, 1));
        self.tank.set(to_input(s.tank_capacity_ml, 3, 0));
        self.fill_pct.set(s.tank_fill_pct.to_string());
        self.lpg_price.set(to_input(s.last_lpg_price_milli, 3, 2));
        self.petrol_price.set(to_input(s.last_petrol_price_milli, 3, 2));
        self.recent.set(s.recent_window.to_string());
    }

    /// The settings with what is typed here, or None while something is wrong.
    pub fn read(&self, current: &Settings) -> Option<Settings> {
        let car_name = self.car.get().trim().to_string();
        let whole = |text: Signal<String>| text.get().trim().parse::<i64>().ok();
        let install_date = self.knows_date.get().then(|| self.install_date.get());
        let settings = Settings {
            car_name,
            install_cost_gr: parse_decimal(&self.install_cost.get(), 2)?,
            install_date,
            ref_consumption_ml100: parse_decimal(&self.reference.get(), 3)?,
            tank_capacity_ml: optional(&self.tank.get(), 3).ok()?,
            tank_fill_pct: whole(self.fill_pct)?,
            last_lpg_price_milli: optional(&self.lpg_price.get(), 3).ok()?,
            last_petrol_price_milli: optional(&self.petrol_price.get(), 3).ok()?,
            recent_window: whole(self.recent)?,
            ..current.clone()
        };
        let valid = !settings.car_name.is_empty()
            && settings.ref_consumption_ml100 > 0
            && (1..=100).contains(&settings.tank_fill_pct)
            && (2..=50).contains(&settings.recent_window);
        valid.then_some(settings)
    }
}

pub fn settings() -> impl IntoView {
    let store = use_store();
    let form = SettingsForm::new(&store.settings());
    // Prices follow new entries; whatever else is typed but not saved stays.
    let prices = memo(move || {
        let settings = store.settings();
        (settings.last_lpg_price_milli, settings.last_petrol_price_milli)
    });
    effect(move || {
        let (lpg, petrol) = prices.get();
        form.lpg_price.set(to_input(lpg, 3, 2));
        form.petrol_price.set(to_input(petrol, 3, 2));
    });
    // An import or its undo replaces everything.
    let imported = memo(move || store.imports.get());
    effect(move || {
        if imported.get() > 0 {
            form.fill(&store.peek().data.settings);
        }
    });

    let edited = memo(move || form.read(&store.settings()));
    let changed = memo(move || edited.get().is_none_or(|edited| edited != store.settings()));
    // What a new reference consumption does to the whole history, before it is saved.
    let preview = memo(move || {
        let now = store.get();
        let reference = parse_decimal(&form.reference.get(), 3).filter(|ml| *ml > 0)?;
        if reference == now.data.settings.ref_consumption_ml100 || now.data.fills.is_empty() {
            return None;
        }
        let mut data = now.data.clone();
        data.settings.ref_consumption_ml100 = reference;
        Some((now.totals.net_gr, compute_totals(&build_ledger(&data), &data.settings).net_gr))
    });
    let save = move || {
        let Some(edited) = edited.get_untracked() else {
            return store.complain("Popraw pola: czegoś brakuje albo liczba jest spoza zakresu.");
        };
        store.update_settings(
            move |settings| *settings = edited,
            move || {
                haptic();
                store.say("Zapisano ustawienia. Wyniki przeliczone.");
            },
        );
    };

    page(
        scroll(
            32,
            ux! { View { gap: 24,
                {Style::Headline.say("Ustawienia")}
                {section("Samochód i instalacja", "", ux! {
                    View {
                        padding: 16,
                        gap: 12,
                        {text_field("Samochód", form.car, "np. Mini Cooper", false)}
                        {number("Koszt instalacji", form.install_cost, "zł", "np. 4300")}
                        {toggle("Znam datę montażu", "", form.knows_date)}
                        if form.knows_date.get() {
                            {moment("Data montażu", form.install_date, true)}
                        }
                        {number("Spalanie benzyny (punkt odniesienia)", form.reference, "l/100 km", "np. 8,3")
                            .hint("Zmiana przelicza całą historię. Ceny paliw zapisane przy tankowaniach zostają bez zmian.")}
                        if let Some((before, after)) = preview.get() {
                            {note(
                                Tone::Warning,
                                format!("Po zapisaniu oszczędności zmienią się z {} na {}.", zl(before), zl(after)),
                            )}
                        }
                        {pair(
                            number("Zbiornik LPG", form.tank, "l", "np. 80"),
                            number("Napełnienie", form.fill_pct, "%", "np. 80%").whole(),
                        )}
                    }
                })}
                {section("Ceny domyślne", "", ux! {
                    View {
                        padding: 16,
                        gap: 12,
                        {Style::Caption
                            .say("Podpowiadane w nowym tankowaniu. Aktualizują się same po każdym wpisie. Nie zmieniają historii.")
                            .color(MUTED)}
                        {pair(
                            number("LPG", form.lpg_price, "zł/l", "np. 3,19"),
                            number("Benzyna", form.petrol_price, "zł/l", "np. 6,49"),
                        )}
                    }
                })}
                {section("Prognoza", "", padded(12).child(
                    number("Ostatnie tankowania do prognozy", form.recent, "", "np. 5")
                        .whole()
                        .hint("Ile ostatnich pełnych pomiarów bierze prognoza „ostatnie tankowania” (2–50)."),
                ))}
                if changed.get() {
                    {action(Kind::Lpg, icons::CHECK, "Zapisz ustawienia", save)}
                }
                {section("Dane i kopia zapasowa", "", data_and_backup())}
                {section("Pulpit", "", padded(16).child(dashboard_parts()))}
                {section("Wygląd", "", padded(12).child(segmented(
                    vec![
                        Segment::new(ThemeChoice::System, "Systemowy"),
                        Segment::new(ThemeChoice::Light, "Jasny"),
                        Segment::new(ThemeChoice::Dark, "Ciemny"),
                    ],
                    move || store.settings().theme,
                    move |theme| store.update_settings(move |settings| settings.theme = theme, || {}),
                )))}
                {section("Jak liczę oszczędności", "", ux! {
                    View {
                        padding: 16,
                        gap: 12,
                        {Style::Body.say("Dla każdego pomiaru od pełnego do pełnego baku liczę, ile kosztowałaby ta sama trasa na benzynie: dystans ÷ 100 × spalanie benzyny × cena benzyny z dnia tankowania. Od tego odejmuję zapłacone LPG.")}
                        {Style::Body.say("Każdy zakup benzyny odejmuję w całości w dniu zakupu (model kasowy). Pierwsze tankowanie i odcinki z brakującymi danymi nie wchodzą do pomiarów, żeby nie zgadywać spalania.")}
                        {Style::Body.say("Zwrot instalacji = oszczędności ÷ koszt instalacji. Pieniądze liczę w groszach i zaokrąglam tylko raz, na końcu.")}
                        {action(Kind::Tonal, shapes::FLASK, "Symulator cen", open_simulator)}
                    }
                })}
                {Style::Caption
                    .say("Zwrot LPG · działa offline · format eksportu lpgtracker-csv v1")
                    .color(MUTED)
                    .align(Align::Center)}
            } },
        ),
        false,
    )
}

fn data_and_backup() -> Vec<Node> {
    let store = use_store();
    let failed = move |error: String| store.complain(error);
    let share = move || {
        share_export(&store.peek().data, move |result| {
            if let Err(error) = result {
                failed(error);
            }
        });
    };
    let save = move || {
        save_export(&store.peek().data, move |result| match result {
            Ok(Some(name)) => store.say(format!("Zapisano {name}")),
            Ok(None) => {}
            Err(error) => failed(error),
        });
    };
    let choose = move || {
        Documents::pick_folder().then(move |result| match result {
            Ok(Some(folder)) => store.update_settings(
                move |settings| settings.backup_dir_uri = Some(folder),
                move || store.say("Folder kopii ustawiony"),
            ),
            Ok(None) => {}
            Err(error) => failed(error),
        });
    };
    let folder = memo(move || store.settings().backup_dir_uri);
    let folder_name = signal(String::new());
    effect(move || {
        if let Some(folder) = folder.get() {
            Documents::folder_name(folder).then(move |name| folder_name.set(name));
        }
    });

    vec![
        padded(12)
            .child(Style::Body.say(
                "Dane leżą tylko w tym telefonie, w zwykłej, nieszyfrowanej bazie. Eksport CSV przenosi całą historię i ustawienia na inny telefon.",
            ))
            .child(action(Kind::Filled, icons::SHARE, "Eksportuj CSV i udostępnij", share))
            .child(action(Kind::Tonal, shapes::FOLDER, "Zapisz CSV w folderze", save))
            .child(action(Kind::Tonal, shapes::DOWNLOAD, "Importuj z pliku CSV", open_import))
            .into_view(),
        hairline().into_view(),
        ux! {
            View {
                padding: 16,
                gap: 12,
                {Style::Strong.say("Automatyczna kopia")}
                {Style::Caption
                    .say("Po każdej zmianie zapisuję plik lpgtracker-kopia.csv we wskazanym folderze. Przetrwa nawet awarię aplikacji i da się go otworzyć w arkuszu albo pokazać asystentowi AI.")
                    .color(MUTED)}
                {Style::Body.text().text_with(move || {
                    if folder.get().is_some() { "Folder kopii wybrany" } else { "Folder kopii nie jest wybrany" }
                })}
                {Style::Caption.text().color(MUTED).text_with(move || match folder.get() {
                    Some(_) => folder_name.get(),
                    None => "Kopia jest wtedy tylko wewnątrz aplikacji.".into(),
                })}
                if let Some(error) = store.backup.get().folder_error {
                    {note(
                        Tone::Error,
                        format!("Nie udało się zapisać kopii w folderze: {error}. Wybierz folder ponownie."),
                    )}
                }
                if let Some(at) = store.backup.get().at {
                    {Style::Caption.say(format!("Ostatnia kopia: {}", fmt_date_time(at))).color(MUTED)}
                }
                {action(Kind::Tonal, shapes::FOLDER, "Wybierz folder kopii", choose)}
                {action(Kind::Outlined, "", "Zapisz kopię teraz", move || store.back_up_now())}
                if folder.get().is_some() {
                    {action(Kind::Plain, "", "Wyłącz kopię w folderze", move || {
                        store.update_settings(|settings| settings.backup_dir_uri = None, || {});
                    })}
                }
            }
        }
        .into_view(),
    ]
}

fn dashboard_parts() -> Vec<Node> {
    let store = use_store();
    let part = |(id, label): (&'static str, &'static str)| {
        let shown = move |settings: &Settings| !settings.dashboard_hidden.iter().any(|own| own == id);
        let visible = signal(shown(&store.settings()));
        effect(move || visible.set(shown(&store.settings())));
        effect(move || {
            let wanted = visible.get();
            if wanted != shown(&store.peek().data.settings) {
                store.update_settings(
                    move |settings| {
                        settings.dashboard_hidden.retain(|own| own != id);
                        if !wanted {
                            settings.dashboard_hidden.push(id.into());
                        }
                    },
                    || {},
                );
            }
        });
        toggle(label, "", visible).into_view()
    };
    DASHBOARD_PARTS.into_iter().map(part).collect()
}
