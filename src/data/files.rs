//! The app's files: exports, the automatic backup, and the place of the database.

use std::path::{Path, PathBuf};
use std::{fs, io};

use uxide::prelude::*;

use super::db::DB_FILE;
use super::native::{Documents, Places};
use crate::domain::csv::export_csv;
use crate::domain::time::{local, now};
use crate::domain::types::Dataset;

const BACKUP_NAME: &str = "lpgtracker-kopia.csv";

/// The copy inside the app.
fn backup_path(places: &Places) -> PathBuf {
    places.documents.join("backup").join(BACKUP_NAME)
}

/// Where the first version of the app, made with Expo, kept the database.
fn old_database(places: &Places) -> PathBuf {
    places.documents.join("SQLite").join(DB_FILE)
}

/// Writes next to the old file first, so that a full disk never leaves half a file.
fn replace_file(path: &Path, content: &[u8]) -> io::Result<()> {
    fs::create_dir_all(path.parent().unwrap_or(path))?;
    let next = path.with_extension("new");
    fs::write(&next, content)?;
    fs::File::open(&next)?.sync_all()?;
    fs::rename(next, path)
}

/// Copies the database of the first version to where Uxide looks for it. The old file
/// stays as it was. A copy that was interrupted starts again the next time.
fn take_over(places: &Places) -> io::Result<()> {
    let (old, new) = (old_database(places), places.databases.join(DB_FILE));
    if new.exists() || !old.exists() {
        return Ok(());
    }
    // What SQLite has not finished writing is in a file next to the database. The
    // database itself comes last: once it is there, all of it is.
    for ending in ["db-journal", "db-wal"] {
        let unfinished = old.with_extension(ending);
        if unfinished.exists() {
            replace_file(&new.with_extension(ending), &fs::read(unfinished)?)?;
        }
    }
    replace_file(&new, &fs::read(old)?)
}

/// Has to end before the database is opened. `done` learns whether there is a backup,
/// which means that this app has saved something before.
pub fn prepare_database(done: impl FnOnce(Result<bool, String>) + 'static) {
    Documents::places().then(move |places| {
        let taken = take_over(&places).map(|()| backup_path(&places).exists());
        done(taken.map_err(|error| format!("Nie można przenieść bazy: {error}")));
    });
}

/// A file inside the app that the owner can take out if the app breaks.
#[derive(Debug, Clone, Copy)]
pub enum Stored {
    Backup,
    Database,
}

/// Hands the file to another app; `done` gets false if there is none.
pub fn share_stored(stored: Stored, done: impl FnOnce(Result<bool, String>) + 'static) {
    Documents::places().then(move |places| {
        let (paths, name, mime) = match stored {
            Stored::Backup => (vec![backup_path(&places)], BACKUP_NAME, "text/csv"),
            Stored::Database => {
                (vec![places.databases.join(DB_FILE), old_database(&places)], DB_FILE, "application/vnd.sqlite3")
            }
        };
        let Some(path) = paths.into_iter().find(|path| path.exists()) else { return done(Ok(false)) };
        done(fs::read(path).map(|content| share_file(name, mime, content)).map(|()| true).map_err(|e| e.to_string()));
    });
}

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
    let copy = text.clone();
    Documents::places().then(move |places| {
        let _ = replace_file(&backup_path(&places), copy.as_bytes());
    });
    match &data.settings.backup_dir_uri {
        Some(folder) => Documents::write_to_folder(folder.clone(), BACKUP_NAME, text).then(|result| done(result.err())),
        None => done(None),
    }
}

pub fn share_export(data: &Dataset) {
    share_file(&export_name(), "text/csv", export_csv(data, now()));
}

/// Saves a copy where the owner chooses; `done` gets false if they changed their mind.
pub fn save_export(data: &Dataset, done: impl FnOnce(Result<bool, String>) + 'static) {
    save_file(&export_name(), "text/csv", export_csv(data, now()), done);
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
