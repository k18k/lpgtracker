//! The CSV files that leave the app: exports and the automatic backup.

use uxide::prelude::*;

use super::native::Documents;
use crate::domain::csv::export_csv;
use crate::domain::time::{local, now};
use crate::domain::types::Dataset;

const BACKUP_NAME: &str = "lpgtracker-kopia.csv";
/// The copy inside the app, relative to its documents.
pub const BACKUP_PATH: &str = "backup/lpgtracker-kopia.csv";

fn export_name() -> String {
    let d = local(now());
    format!("lpgtracker-{}-{:02}-{:02}_{:02}{:02}.csv", d.year, d.month + 1, d.day, d.hour, d.minute)
}

/// Writes the readable copy inside the app and, if the owner chose a folder, the one
/// there, which survives even if the app itself cannot start any more. `done` learns
/// what went wrong with the folder.
pub fn back_up(data: &Dataset, done: impl FnOnce(Option<String>) + 'static) {
    let text = export_csv(data, now());
    // Best effort: the database itself is the primary store.
    Documents::store(BACKUP_PATH, text.clone()).then(|_| {});
    match &data.settings.backup_dir_uri {
        Some(folder) => Documents::write_to_folder(folder.clone(), BACKUP_NAME, text).then(|result| done(result.err())),
        None => done(None),
    }
}

pub fn share_export(data: &Dataset, done: impl FnOnce(Result<(), String>) + 'static) {
    Documents::share_text(export_name(), export_csv(data, now())).then(done);
}

/// Saves a copy into a folder the owner chooses; `done` gets its name, or None if
/// they changed their mind.
pub fn save_export(data: &Dataset, done: impl FnOnce(Result<Option<String>, String>) + 'static) {
    let text = export_csv(data, now());
    Documents::pick_folder().then(move |folder| match folder {
        Ok(Some(folder)) => {
            let name = export_name();
            Documents::write_to_folder(folder, name.clone(), text).then(|result| done(result.map(|()| Some(name))));
        }
        Ok(None) => done(Ok(None)),
        Err(error) => done(Err(error)),
    });
}

/// Lets the owner choose a file; `done` gets its name and text.
pub fn pick_csv(done: impl FnOnce(Result<(String, String), String>) + 'static) {
    pick_file(move |file| {
        let name = file.name.clone();
        file.read(move |bytes| {
            let text = bytes.and_then(|bytes| {
                String::from_utf8(bytes).map_err(|_| "To nie jest plik tekstowy w kodowaniu UTF-8.".to_string())
            });
            done(text.map(|text| (name, text)));
        });
    });
}
