//! The whole app without a phone: SQLite is real, the other native parts are played.

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use uxide::headless::Headless;
use uxide::prelude::{Bytes, data_dir, ux};

use super::App;
use crate::data::db::{DB_FILE, replace_all};
use crate::domain::csv::export_csv;
use crate::domain::format::{fmt_date, fmt_time};
use crate::domain::time::{DAY, now};
use crate::domain::types::{Dataset, LpgFill, PetrolPurchase, Settings};

/// Files of the app: their paths in its folder, and what is in them.
type Files = Vec<(PathBuf, Vec<u8>)>;

fn files_in(folder: &Path) -> Files {
    let entries = fs::read_dir(folder).into_iter().flatten().map(|entry| entry.unwrap().path());
    entries
        .flat_map(|path| if path.is_dir() { files_in(&path) } else { vec![(path.clone(), fs::read(path).unwrap())] })
        .collect()
}

fn file(path: &str, content: &str) -> (PathBuf, Vec<u8>) {
    (path.into(), content.into())
}

const BACKUP: &str = "backup/lpgtracker-kopia.csv";
/// What stays when the app is closed.
struct Saved {
    /// The language of the phone.
    locale: &'static str,
    /// The app before, which holds the databases.
    app: Option<Headless>,
    files: Files,
}

struct Phone {
    locale: &'static str,
    app: Headless,
    /// The folder of the app, which goes away with it.
    folder: PathBuf,
    answered: Cell<usize>,
    /// Every file written to the owner's folder: its name.
    copied: Cell<Option<String>>,
    /// Whether the finger on the sensor is the right one.
    known_finger: Cell<bool>,
    /// Whether the phone has a code at all.
    has_code: Cell<bool>,
}

impl Phone {
    /// A new phone.
    fn start() -> Phone {
        Phone::with(Saved { locale: "pl-PL", app: None, files: Files::new() })
    }

    fn with(saved: Saved) -> Phone {
        Phone::prepared(saved, |_| {})
    }

    /// `prepare` runs before the app gets its first answers.
    fn prepared(Saved { locale, app: before, files }: Saved, prepare: impl FnOnce(&Phone)) -> Phone {
        let app = Headless::mount_in(locale, move || {
            for (path, content) in files {
                let path = data_dir().unwrap().join(path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, content).unwrap();
            }
            ux! { App {} }
        });
        let phone = Phone {
            locale,
            app,
            folder: data_dir().unwrap(),
            answered: Cell::new(0),
            copied: Cell::default(),
            known_finger: Cell::new(true),
            has_code: Cell::new(true),
        };
        prepare(&phone);
        match before {
            Some(before) => phone.app.use_database_of(&before),
            None => phone.app.use_database(),
        }
        phone.serve();
        phone
    }

    fn close(self) -> Saved {
        let inside = |path: PathBuf| path.strip_prefix(&self.folder).unwrap().into();
        let files = files_in(&self.folder).into_iter().map(|(path, content)| (inside(path), content)).collect();
        Saved { locale: self.locale, files, app: Some(self.app) }
    }

    /// Closes the app and starts it again with what it has saved.
    fn restart(self) -> Phone {
        Phone::with(self.close())
    }

    fn read(&self, path: &str) -> Option<String> {
        fs::read_to_string(self.folder.join(path)).ok()
    }

    /// Answers the native calls until there are no new ones.
    fn serve(&self) {
        // Some events, such as `set_active`, leave the calls of the database waiting. This does not.
        self.app.use_database_of(&self.app);
        while let Some(call) = self.app.native_calls().get(self.answered.get()).cloned() {
            self.answered.set(self.answered.get() + 1);
            let (name, arguments) = call.split_once('(').unwrap();
            let arguments: Value = serde_json::from_str(arguments.strip_suffix(')').unwrap()).unwrap();
            let text = |key: &str| arguments[key].as_str().unwrap_or_default().to_string();
            let answer = match name {
                // The splash screen goes away without an answer.
                "Database.run" | "Splash.keep" | "Splash.hide" => continue,
                "Folders.write" => {
                    self.copied.set(Some(text("name")));
                    Value::Null
                }
                "Folders.pick" => json!("content://com.android.externalstorage.documents/tree/primary%3AKopie"),
                "Exports.share" => Value::Null,
                "Device.knowsOwner" => json!(self.has_code.get()),
                "Device.unlock" => json!(self.known_finger.get()),
                "Device.lessMotion" => json!(true),
                "Dates.pickDate" => json!("2026-03-05"),
                "Dates.pickTime" => json!("17:45"),
                other => panic!("no answer for {other}"),
            };
            assert!(self.app.reply_native(name, answer), "{name}");
        }
    }

    fn open(&self, page: &str) {
        self.app.open_link(&format!("lpgtracker3://{page}"));
        self.serve();
    }

    #[track_caller]
    fn tap(&self, text: &str) {
        assert!(self.app.tap(text), "nothing to tap at {text:?} in {:#?}", self.app.texts());
        self.serve();
        self.healthy();
    }

    /// Presses a button of the open dialog.
    #[track_caller]
    fn answer(&self, yes: bool) {
        assert!(self.app.answer_dialog(yes));
        self.serve();
    }

    /// The last file handed to another app: its name and its text.
    fn shared(&self) -> (String, String) {
        let (name, bytes) = self.shared_bytes();
        (name, String::from_utf8(bytes).unwrap())
    }

    fn shared_bytes(&self) -> (String, Vec<u8>) {
        let calls = self.app.native_calls();
        let call = calls.iter().rev().find_map(|call| call.strip_prefix("Exports.share(")).unwrap();
        let file: Value = serde_json::from_str(call.strip_suffix(')').unwrap()).unwrap();
        let bytes: Bytes = serde_json::from_value(file["data"].clone()).unwrap();
        (file["name"].as_str().unwrap().into(), bytes.0)
    }

    #[track_caller]
    fn write(&self, example: &str, text: &str) {
        assert!(self.app.type_text(example, text), "no field {example:?}");
        self.serve();
    }

    #[track_caller]
    fn healthy(&self) {
        assert_eq!(self.app.errors(), Vec::<String>::new());
    }

    fn texts(&self) -> String {
        self.app.texts().join("\n").replace('\u{a0}', " ")
    }

    #[track_caller]
    fn sees(&self, text: &str) {
        assert!(self.texts().contains(text), "no {text:?} in:\n{}", self.texts());
    }

    #[track_caller]
    fn sees_no(&self, text: &str) {
        assert!(!self.texts().contains(text), "{text:?} is in:\n{}", self.texts());
    }

    /// The number of rows of a query.
    fn count(&self, query: &str) -> i64 {
        self.app.database(DB_FILE).read::<(i64,)>(query)[0].0
    }

    fn wait(&self, milliseconds: u32) {
        self.app.advance(milliseconds);
        self.serve();
    }
}

fn fill(id: &str, days_ago: i64, trip_km: Option<i64>, volume_ml: i64, cost_gr: i64) -> LpgFill {
    LpgFill {
        id: id.into(),
        at: now() - days_ago * DAY,
        trip_m: trip_km.map(|km| km * 1000),
        volume_ml,
        cost_gr,
        price_milli: 3190,
        petrol_price_milli: 6490,
        full: true,
        restart: false,
        odometer_km: None,
        note: String::new(),
        created_at: 1,
        updated_at: 1,
    }
}

/// Three fills, so two measurements, and one petrol purchase.
fn history() -> Dataset {
    Dataset {
        settings: Settings {
            car_name: "Rodzinne kombi".into(),
            install_cost_gr: 360_000,
            ref_consumption_ml100: 7500,
            tank_capacity_ml: Some(80_000),
            onboarded: true,
            last_lpg_price_milli: Some(3190),
            last_petrol_price_milli: Some(6490),
            ..Settings::default()
        },
        fills: vec![
            fill("a", 40, None, 40_000, 12_760),
            fill("b", 20, Some(400), 39_000, 12_441),
            fill("c", 2, Some(410), 41_000, 13_079),
        ],
        petrol: vec![PetrolPurchase {
            id: "p".into(),
            at: now() - 10 * DAY,
            cost_gr: 5000,
            volume_ml: None,
            price_milli: Some(6490),
            note: "zimny start".into(),
            created_at: 1,
            updated_at: 1,
        }],
    }
}

/// A phone on which the app already has this data.
fn phone_with(data: &Dataset) -> Phone {
    let empty = Phone::start();
    for step in replace_all(data) {
        empty.app.database(DB_FILE).run(step);
    }
    empty.restart()
}

#[test]
fn a_new_owner_goes_through_the_introduction_and_starts_with_a_full_tank() {
    let phone = Phone::start();
    phone.sees("Tak będzie wyglądać Twoja oszczędność");
    phone.tap("Zaczynamy");
    // Nothing about the car is guessed.
    phone.tap("Dalej");
    phone.sees("Samochód i instalacja");
    phone.write("np. Skoda Octavia", "Skoda Octavia");
    phone.write("np. 3600", "3900,50");
    phone.write("np. 7,5", "7,9");
    phone.tap("Dalej");
    phone.sees("Ceny i zbiornik");
    phone.write("np. 60", "80");
    phone.sees("Do pełna wejdzie ok. 64 l.");
    // The price of petrol is needed.
    phone.tap("Dalej");
    phone.sees("Ceny i zbiornik");
    phone.write("np. 6,49", "6,59");
    phone.write("np. 3,19", "3.15");
    phone.tap("Dalej");
    phone.tap("Gotowe");
    assert_eq!(phone.app.tabs(), ["Pulpit", "Historia", "Statystyki", "Ustawienia"]);
    phone.sees("Instalacja LPG 3901 zł");
    phone.sees("Pomiar trwa.");
    assert_eq!(phone.count("SELECT count(*) FROM lpg_fills WHERE volume_ml = 0 AND full = 1"), 1);

    let again = phone.restart();
    again.sees("Pomiar trwa.");
}

#[test]
fn a_history_in_a_file_opens_the_import() {
    let phone = Phone::start();
    phone.tap("Zaczynamy");
    phone.write("np. Skoda Octavia", "Skoda Octavia");
    phone.write("np. 3600", "3600");
    phone.write("np. 7,5", "7,9");
    phone.tap("Dalej");
    phone.write("np. 6,49", "6,59");
    phone.tap("Dalej");
    phone.tap("Mam już historię w pliku CSV");
    phone.tap("Gotowe");
    phone.wait(200);
    assert_eq!(phone.app.pushed_titles(), ["Import danych"]);
    assert_eq!(phone.count("SELECT count(*) FROM lpg_fills"), 0);
}

#[test]
fn a_refuel_is_measured_saved_and_can_be_undone() {
    let phone = phone_with(&history());
    phone.sees("Oszczędność na paliwie");
    phone.tap("Tankuj");
    phone.write("np. 38,5", "38,5");
    phone.write("np. 412,3", "405");
    // 38,5 l × 3,19 zł/l
    phone.sees("Spalanie LPG");
    phone.sees("9,51 l/100 km");
    phone.tap("Zapisz");
    phone.sees("Dodano tankowanie LPG");
    phone.sees("LPG 0004");
    assert_eq!(phone.count("SELECT cost_gr FROM lpg_fills ORDER BY at DESC LIMIT 1"), 12_282);
    assert_eq!(phone.count("SELECT trip_m FROM lpg_fills ORDER BY at DESC LIMIT 1"), 405_000);

    phone.wait(700);
    let text = phone.read(BACKUP).unwrap();
    assert!(text.contains("38.500"), "{text}");

    phone.tap("Cofnij");
    assert_eq!(phone.count("SELECT count(*) FROM lpg_fills"), 3);
    phone.sees("LPG 0003");
}

#[test]
fn an_incomplete_refuel_is_not_saved_and_says_what_is_missing() {
    let phone = phone_with(&history());
    phone.tap("Tankuj");
    phone.sees_no("Podaj liczbę zatankowanych litrów LPG.");
    phone.tap("Zapisz");
    phone.sees("Podaj liczbę zatankowanych litrów LPG.");
    phone.sees("Podaj dystans z licznika podróży");
    assert_eq!(phone.count("SELECT count(*) FROM lpg_fills"), 3);
}

#[test]
fn a_failed_write_keeps_the_form_and_the_old_numbers() {
    let phone = phone_with(&history());
    phone.tap("Tankuj");
    phone.write("np. 38,5", "38,5");
    phone.write("np. 412,3", "405");
    phone.app.fail_database("dysk jest pełny");
    phone.tap("Zapisz");
    phone.sees("Nie zapisano zmian: dysk jest pełny");
    phone.sees("Nowy wpis");
    phone.tap("Zapisz");
    phone.sees("LPG 0004");
}

#[test]
fn opening_and_saving_an_old_entry_changes_none_of_its_numbers() {
    let mut data = history();
    // The amount on the receipt is not exactly litres × price.
    data.fills[2].cost_gr = 13_100;
    let phone = phone_with(&data);
    phone.tap("LPG 0003");
    phone.sees("Jak to policzyłem");
    phone.tap("Edytuj wpis");
    phone.sees("Edycja wpisu");
    phone.tap("Zapisz zmiany");
    assert_eq!(phone.count("SELECT cost_gr FROM lpg_fills WHERE id = 'c'"), 13_100);
    assert_eq!(phone.count("SELECT price_milli FROM lpg_fills WHERE id = 'c'"), 3190);
    assert_eq!(phone.app.pushed_titles(), ["Tankowanie"]);
}

#[test]
fn the_start_with_a_full_tank_can_be_edited() {
    let mut data = history();
    data.fills[0].volume_ml = 0;
    data.fills[0].cost_gr = 0;
    let phone = phone_with(&data);
    phone.open("history");
    phone.tap("Start z pełnym zbiornikiem");
    phone.tap("Edytuj wpis");
    phone.tap("Więcej: pełny bak, przebieg, notatka");
    phone.write("np. trasa, stacja, zimno", "po montażu");
    phone.tap("Zapisz zmiany");
    phone.sees("po montażu");
    assert_eq!(phone.count("SELECT volume_ml FROM lpg_fills WHERE id = 'a'"), 0);
}

#[test]
fn deleting_asks_first_and_returns_to_the_history() {
    let phone = phone_with(&history());
    phone.open("history");
    phone.sees("4 wpisy");
    phone.tap("zimny start");
    phone.sees("Odjęte od oszczędności");
    phone.tap("Edytuj wpis");
    phone.tap("Usuń zakup");
    assert_eq!(phone.app.dialog_buttons(), ["Anuluj", "Usuń"]);
    phone.answer(false);
    phone.sees("Edycja wpisu");
    phone.tap("Usuń zakup");
    phone.answer(true);
    assert_eq!(phone.app.address(), "/history");
    phone.sees("3 wpisy");
    phone.sees("Usunięto zakup benzyny");
    phone.tap("Cofnij");
    phone.sees("4 wpisy");
}

#[test]
fn the_history_can_be_filtered_and_turned_around() {
    let phone = phone_with(&history());
    phone.open("history");
    phone.tap("Benzyna");
    phone.sees("1 z 4 wpisów");
    phone.tap("Wszystko");
    phone.tap("30 dni");
    phone.sees("3 z 4 wpisów");
    phone.tap("Całość");
    let place = |phone: &Phone, text: &str| phone.app.texts().iter().position(|own| own == text).unwrap();
    assert!(place(&phone, "0003") < place(&phone, "0002"));
    phone.tap("Od najnowszych");
    assert!(place(&phone, "0002") < place(&phone, "0003"));
}

#[test]
fn a_long_history_is_built_in_portions() {
    let mut data = history();
    data.fills = (0..200).map(|n| fill(&format!("f{n}"), 400 - n * 2, Some(400), 39_000, 12_441)).collect();
    let phone = phone_with(&data);
    phone.open("history");
    phone.sees("201 wpisów");
    phone.sees_no("LPG\n0001");
    while phone.app.tap("Pokaż starsze wpisy") {}
    phone.healthy();
    phone.sees("LPG\n0001");
}

#[test]
fn statistics_follow_the_period_and_the_basis() {
    let phone = phone_with(&history());
    phone.open("stats");
    phone.sees("Oszczędność netto · cała historia");
    phone.sees("2 pomiary");
    phone.sees("Koszt 100 km");
    phone.tap("7 dni");
    phone.sees("Oszczędność netto · ostatnie 7 dni");
    phone.sees("1 pomiar");
    phone.sees("Potrzebne są co najmniej dwa pełne pomiary w tym okresie.");
    phone.tap("Ostatnie 5");
    phone.sees("Za mało pomiarów, żeby liczyć osobno ostatnie 5.");
    phone.tap("Symulator cen");
    phone.write("np. 6,49", "");
    phone.sees("Uzupełnij wszystkie cztery pola.");
    phone.write("np. 6,49", "7");
    phone.sees("Oszczędność na 100 km");
}

#[test]
fn a_finger_on_a_chart_shows_its_values() {
    let phone = phone_with(&history());
    phone.open("stats");
    let chart = "Ceny LPG i benzyny z kolejnych tankowań.";
    let shapes = phone.app.shapes(chart).len();
    phone.sees_no("3,19\n");
    assert!(phone.app.hold(chart, Some((60.0, 50.0))));
    phone.healthy();
    phone.sees(&format!("{}\nLPG\n3,19\nBenzyna\n6,49", crate::domain::format::fmt_day(history().fills[0].at)));
    assert!(phone.app.shapes(chart).len() > shapes);
    assert!(phone.app.hold(chart, None));
    assert_eq!(phone.app.shapes(chart).len(), shapes);
}

#[test]
fn settings_are_checked_previewed_and_saved() {
    let phone = phone_with(&history());
    phone.open("settings");
    phone.sees_no("Zapisz ustawienia");
    phone.write("np. 7,5", "0");
    phone.tap("Zapisz ustawienia");
    phone.sees("Popraw pola");
    phone.write("np. 7,5", "9");
    phone.sees("Po zapisaniu oszczędności zmienią się z");
    phone.tap("Zapisz ustawienia");
    phone.sees("Zapisano ustawienia. Wyniki przeliczone.");
    phone.sees_no("Zapisz ustawienia");
    assert_eq!(phone.count("SELECT CAST(value AS INTEGER) FROM settings WHERE key = 'ref_consumption_ml100'"), 9000);

    phone.tap("Wybierz folder kopii");
    phone.sees("Folder kopii wybrany");
    phone.sees("Kopie");
    phone.wait(700);
    assert_eq!(phone.copied.take().unwrap(), "lpgtracker-kopia.csv");

    // Before the parts of the dashboard comes the date of the installation.
    assert!(phone.app.toggle(3));
    phone.serve();
    phone.healthy();
    phone.open("/");
    phone.sees_no("Bilans inwestycji");
    phone.sees("Benzyna kontra rzeczywistość");
}

#[test]
fn the_theme_changes_at_once() {
    let phone = phone_with(&history());
    phone.open("settings");
    phone.tap("Ciemny");
    assert_eq!(uxide::theme_mode(), uxide::Mode::Dark);
    phone.tap("Systemowy");
    assert_eq!(uxide::theme_mode(), uxide::Mode::System);
}

#[test]
fn the_date_and_the_hour_are_changed_one_by_one() {
    let data = history();
    let phone = phone_with(&data);
    phone.open("history");
    phone.tap("zimny start");
    phone.tap("Edytuj wpis");
    let at = data.petrol[0].at;
    phone.tap(&fmt_date(at));
    phone.sees("5 mar 2026");
    phone.sees(&fmt_time(at));
    phone.tap(&fmt_time(at));
    phone.sees("5 mar 2026");
    phone.sees("17:45");
}

#[test]
fn an_emptied_database_is_not_taken_for_a_new_phone() {
    let phone = Phone::with(Saved { files: vec![file(BACKUP, "copy")], ..Phone::start().close() });
    phone.sees("Baza jest pusta");
    phone.sees_no("Zaczynamy");
    phone.tap("Udostępnij kopię CSV");
    assert_eq!(phone.shared(), ("lpgtracker-kopia.csv".into(), "copy".into()));
}

#[test]
fn a_database_that_cannot_be_read_still_lets_the_data_out() {
    let files = vec![file("lpgtracker.db", "damaged")];
    let saved = Saved { files, ..Phone::start().close() };
    let phone = Phone::prepared(saved, |phone| phone.app.fail_database("dysk jest pełny"));
    phone.sees("dysk jest pełny");
    phone.tap("Udostępnij kopię CSV");
    phone.sees("Tego pliku jeszcze nie ma na urządzeniu.");
    phone.tap("Udostępnij plik bazy SQLite");
    assert_eq!(phone.shared(), ("lpgtracker.db".into(), "damaged".into()));
}

#[test]
fn an_export_contains_everything() {
    let data = history();
    let phone = phone_with(&data);
    phone.open("settings");
    phone.tap("Eksportuj CSV i udostępnij");
    let (name, text) = phone.shared();
    assert!(name.starts_with("lpgtracker-") && name.ends_with(".csv"), "{name}");
    let parsed = crate::domain::csv::parse_csv(&text);
    assert_eq!((parsed.fills.len(), parsed.petrol.len(), parsed.errors.len()), (3, 1, 0));
    assert_eq!(parsed.fills, crate::domain::csv::parse_csv(&export_csv(&data, now())).fills);
}

#[test]
fn screen_readers_get_names_and_choices() {
    let phone = phone_with(&history());
    phone.open("history");
    assert_eq!(phone.app.is_selected("Wszystko"), Some(true));
    assert_eq!(phone.app.is_selected("Benzyna"), Some(false));
    phone.tap("Tankuj");
    let labels = phone.app.labels();
    assert!(labels.iter().any(|label| label == "Zatankowano LPG"), "{labels:?}");
}

/// The switch comes after those of the dashboard.
const LOCK: usize = 6;
const LOCKS: &str = "SELECT count(*) FROM settings WHERE key = 'locks' AND value = 'true'";

#[test]
fn the_lock_closes_the_app_until_the_phone_knows_its_owner() {
    let mut data = history();
    data.settings.locks = true;
    let phone = phone_with(&data);
    phone.sees("Oszczędność na paliwie");

    let phone = Phone::prepared(phone.close(), |phone| phone.known_finger.set(false));
    phone.sees("Zwrot LPG jest zablokowany");
    phone.sees_no("Oszczędność na paliwie");
    phone.tap("Odblokuj");
    phone.sees("Zwrot LPG jest zablokowany");
    phone.known_finger.set(true);
    phone.tap("Odblokuj");
    phone.sees("Oszczędność na paliwie");

    // Without a code the phone cannot ask, and the data must not be lost behind the lock.
    let phone = Phone::prepared(phone.close(), |phone| {
        phone.known_finger.set(false);
        phone.has_code.set(false);
    });
    phone.sees("Oszczędność na paliwie");
}

#[test]
fn the_lock_can_be_turned_on_only_by_who_can_open_it() {
    let phone = phone_with(&history());
    phone.open("settings");
    let turn = || {
        assert!(phone.app.toggle(LOCK));
        phone.serve();
        phone.count(LOCKS)
    };
    phone.has_code.set(false);
    assert_eq!(turn(), 0);
    phone.sees("Najpierw ustaw blokadę ekranu");
    phone.has_code.set(true);
    phone.known_finger.set(false);
    assert_eq!(turn(), 0);
    phone.known_finger.set(true);
    assert_eq!(turn(), 1);
}

#[test]
fn all_data_can_be_removed_and_the_app_starts_anew() {
    let phone = phone_with(&history());
    phone.open("settings");
    phone.tap("Zapisz kopię teraz");
    assert!(phone.read(BACKUP).is_some());
    phone.tap("Usuń wszystkie dane");
    phone.answer(false);
    assert_eq!(phone.count("SELECT count(*) FROM lpg_fills"), 3);
    phone.tap("Usuń wszystkie dane");
    phone.answer(true);
    phone.sees("Zaczynamy");
    assert_eq!(phone.count("SELECT count(*) FROM lpg_fills"), 0);
    assert_eq!(phone.read(BACKUP), None);
    phone.restart().sees("Zaczynamy");
}

#[test]
fn privacy_and_licences_are_in_the_app() {
    let phone = phone_with(&history());
    phone.open("settings");
    phone.tap("Prywatność");
    phone.sees("Dane zostają u Ciebie");
    phone.app.back();
    phone.tap("Licencje");
    phone.sees("SIL OPEN FONT LICENSE");
    phone.sees("uxide");
}

#[test]
fn the_report_is_a_pdf() {
    let phone = phone_with(&history());
    phone.open("settings");
    phone.tap("Raport PDF");
    let (name, bytes) = phone.shared_bytes();
    assert_eq!(name, "zwrot-lpg.pdf");
    assert!(bytes.starts_with(b"%PDF-"));
    if let Ok(path) = std::env::var("SAVE_REPORT") {
        fs::write(path, bytes).unwrap();
    }
}

/// Every screen in English, without a word of Polish.
#[test]
fn the_app_speaks_english_too() {
    let english = |phone: &Phone| {
        phone.healthy();
        let texts = phone.texts() + &phone.app.labels().join("\n");
        let polish: Vec<&str> = texts
            .lines()
            .filter(|line| line.replace("zł", "").contains(|c| "ąćęłńóśźżĄĆĘŁŃÓŚŹŻ".contains(c)))
            .collect();
        assert_eq!(polish, Vec::<&str>::new());
    };
    let phone = Phone::with(Saved { locale: "en-GB", app: None, files: Files::new() });
    english(&phone);
    phone.tap("Get started");
    phone.write("e.g. Skoda Octavia", "Estate");
    phone.write("e.g. 3600", "3600");
    phone.write("e.g. 7.5", "7.5");
    english(&phone);
    phone.tap("Next");
    phone.write("e.g. 60", "60");
    phone.write("e.g. 6.49", "6.49");
    phone.sees("A full tank takes about 48 l.");
    english(&phone);
    phone.tap("Next");
    english(&phone);
    phone.tap("Done");
    assert_eq!(phone.app.tabs(), ["Dashboard", "History", "Statistics", "Settings"]);
    phone.sees("LPG installation 3600 zł");
    english(&phone);
    phone.tap("Refuel");
    phone.tap("Save");
    phone.sees("Enter how many litres of LPG you filled.");
    english(&phone);

    let mut data = history();
    data.settings.car_name = "Estate".into();
    data.petrol[0].note = String::new();
    let phone = phone_with(&data);
    let phone = Phone::with(Saved { locale: "en-GB", ..phone.close() });
    phone.sees("Saved on fuel");
    english(&phone);
    phone.tap("LPG 0003");
    phone.sees("How this is calculated");
    english(&phone);
    phone.open("history");
    phone.sees("4 entries");
    english(&phone);
    phone.tap("Petrol purchase");
    phone.sees("Cash model");
    english(&phone);
    phone.tap("Edit entry");
    english(&phone);
    phone.tap("Delete purchase");
    assert_eq!(phone.app.dialog_buttons(), ["Cancel", "Delete"]);
    phone.answer(true);
    phone.sees("3 entries");
    phone.sees("Petrol purchase deleted");
    phone.open("stats");
    phone.sees("2 measurements");
    english(&phone);
    phone.tap("Price simulator");
    phone.sees("After 10,000 km");
    english(&phone);
    phone.open("settings");
    english(&phone);
    phone.tap("Privacy");
    english(&phone);
    phone.app.back();
    phone.tap("PDF report");
    if let Ok(path) = std::env::var("SAVE_REPORT") {
        fs::write(path + ".en.pdf", phone.shared_bytes().1).unwrap();
    }
    phone.tap("Import from a CSV file");
    phone.sees("Choose a CSV file");
    english(&phone);
}
