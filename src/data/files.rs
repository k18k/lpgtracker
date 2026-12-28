//! The app's files: exports, the automatic backup, and the place of the database.

use std::path::{Path, PathBuf};
use std::{fs, io};

use uxide::prelude::*;

use super::db::DB_FILE;
use crate::domain::csv::export_csv;
use crate::domain::time::{local, now};
use crate::domain::types::Dataset;

const BACKUP_NAME: &str = "lpgtracker-kopia.csv";

/// The folders that belong to the app. What is in them is the owners' data, so they
/// must not move.
struct Places {
    /// Where the first version of the app kept its files, and the backup is.
    documents: PathBuf,
    /// Where Uxide keeps its databases.
    databases: PathBuf,
}

fn places() -> io::Result<Places> {
    let data = data_dir().ok_or(io::ErrorKind::NotFound)?;
    // On iOS `data` is Library/Application Support, on Android it is files.
    let documents = if cfg!(target_os = "ios") { data.join("../../Documents") } else { data.clone() };
    let databases = if cfg!(target_os = "android") { data.join("../databases") } else { data };
    Ok(Places { documents, databases })
}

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

/// Has to be called before the database is opened. Says whether there is a backup,
/// which means that this app has saved something before.
pub fn prepare_database() -> Result<bool, String> {
    let taken = places().and_then(|places| take_over(&places).map(|()| backup_path(&places).exists()));
    taken.map_err(|error| format!("Nie można przenieść bazy: {error}"))
}

/// A file inside the app that the owner can take out if the app breaks.
#[derive(Debug, Clone, Copy)]
pub enum Stored {
    Backup,
    Database,
}

/// Hands the file to another app; false if there is none.
pub fn share_stored(stored: Stored) -> io::Result<bool> {
    let places = places()?;
    let (paths, name, mime) = match stored {
        Stored::Backup => (vec![backup_path(&places)], BACKUP_NAME, "text/csv"),
        Stored::Database => {
            (vec![places.databases.join(DB_FILE), old_database(&places)], DB_FILE, "application/vnd.sqlite3")
        }
    };
    let Some(path) = paths.into_iter().find(|path| path.exists()) else { return Ok(false) };
    share_file(name, mime, fs::read(path)?);
    Ok(true)
}

fn export_name() -> String {
    local(now()).strftime("lpgtracker-%Y-%m-%d_%H%M.csv").to_string()
}

/// Writes the readable copy inside the app and, if the owner chose a folder, the one
/// there, which survives even if the app itself cannot start any more. `done` learns
/// what went wrong with the folder.
pub fn back_up(data: &Dataset, done: impl FnOnce(Option<String>) + 'static) {
    let text = export_csv(data, now());
    // Best effort: the database itself is the primary store.
    let _ = places().and_then(|places| replace_file(&backup_path(&places), text.as_bytes()));
    match &data.settings.backup_dir_uri {
        Some(folder) => {
            let folder = UserFolder::from_url(folder.as_str());
            Folders::write(folder, BACKUP_NAME, Bytes::from(text.as_bytes())).then(|result| done(result.err()));
        }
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
