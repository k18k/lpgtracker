//! The app's files: exports, the automatic backup, and the place of the database.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::{fs, io};

use uxide::prelude::*;

use super::db::DB_FILE;
use crate::domain::csv::export_csv;
use crate::domain::time::{local, now};
use crate::domain::types::Dataset;

const BACKUP_NAME: &str = "lpgtracker-kopia.csv";

/// The copy inside the app. It and the database are the owners' data, so they must not
/// move. On iOS people can open this folder.
fn backup_path() -> io::Result<PathBuf> {
    // On iOS this is Library/Application Support, on Android it is files.
    let data = data_dir().ok_or(io::ErrorKind::NotFound)?;
    let documents = if cfg!(target_os = "ios") { data.join("../../Documents") } else { data };
    Ok(documents.join("backup").join(BACKUP_NAME))
}

/// Where Uxide keeps the database.
fn database_path() -> io::Result<PathBuf> {
    let data = data_dir().ok_or(io::ErrorKind::NotFound)?;
    Ok(if cfg!(target_os = "android") { data.join("../databases") } else { data }.join(DB_FILE))
}

/// Writes next to the old file first, so that a full disk never leaves half a file.
fn replace_file(path: &Path, content: &[u8]) -> io::Result<()> {
    fs::create_dir_all(path.parent().unwrap_or(path))?;
    let next = path.with_extension("new");
    // Windows lets only who writes a file ask for this.
    let mut file = fs::File::create(&next)?;
    file.write_all(content)?;
    file.sync_all()?;
    drop(file);
    fs::rename(next, path)
}

/// Whether there is a backup, which means that somebody has saved something here.
pub fn has_backup() -> bool {
    backup_path().is_ok_and(|path| path.exists())
}

/// Takes the copy inside the app away, together with the data it is of.
pub fn remove_backup() {
    let _ = backup_path().and_then(fs::remove_file);
}

/// A file inside the app that the owner can take out if the app breaks.
#[derive(Debug, Clone, Copy)]
pub enum Stored {
    Backup,
    Database,
}

/// Hands the file to another app; false if there is none.
pub fn share_stored(stored: Stored) -> io::Result<bool> {
    let (path, name, mime) = match stored {
        Stored::Backup => (backup_path()?, BACKUP_NAME, "text/csv"),
        Stored::Database => (database_path()?, DB_FILE, "application/vnd.sqlite3"),
    };
    if !path.exists() {
        return Ok(false);
    }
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
    let _ = backup_path().and_then(|path| replace_file(&path, text.as_bytes()));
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
            let text = bytes.and_then(|bytes| String::from_utf8(bytes).map_err(|_| t!("import.not_utf8")));
            done(text.map(|text| (name, text)));
        });
    });
}
