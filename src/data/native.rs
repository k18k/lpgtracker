//! What Uxide has no element or function for yet, written in `ios/` and
//! `android/modules/`. The native side only does what it is told: the SQL, the
//! file formats and the drawings are made in Rust.

use serde::Serialize;
use serde_json::Value;
use uxide::prelude::*;

/// One SQL statement and what stands for its question marks: numbers, texts or null.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Step {
    pub sql: &'static str,
    pub args: Vec<Value>,
}

/// What a statement returned: rows of columns. Empty for one that only writes.
pub type Table = Vec<Vec<Value>>;

/// The system's SQLite.
#[native_module(ios, android)]
pub trait Database {
    /// Runs the steps in one transaction: all of them, or none if one fails.
    /// The file is in the folder `SQLite` of the app's documents.
    fn run(file: String, steps: Vec<Step>) -> Result<Vec<Table>, String>;
}

/// Files the owner can take out of the app.
#[native_module(ios, android)]
pub trait Documents {
    /// Writes a file inside the app's documents.
    fn store(path: String, text: String) -> Result<(), String>;
    /// Hands a file of the app's documents to another app. False if there is no such file.
    fn share_stored(path: String) -> Result<bool, String>;
    /// Hands a new file to another app.
    fn share_text(name: String, text: String) -> Result<(), String>;
    /// Lets the owner choose a folder outside the app and keeps the right to write there.
    fn pick_folder() -> Result<Option<String>, String>;
    /// What people call a folder from `pick_folder`.
    fn folder_name(folder: String) -> String;
    /// Writes a file in such a folder, over an older one of that name.
    fn write_to_folder(folder: String, name: String, text: String) -> Result<(), String>;
}

/// Corrects the number fields of Android, which lose a typed comma.
#[native_module(android)]
pub trait NumberFields {
    /// Works for all fields, also for those made later. Call it once.
    fn take_commas();
}

/// Questions in the system's own dialogs.
#[native_module(ios, android)]
pub trait Dialogs {
    /// Asks before something is lost. `action` names the button that does it.
    fn confirm(title: String, message: String, action: String) -> bool;
    /// Lets the user change the date, or with `time` the hour, of a moment.
    fn pick_moment(at: i64, time: bool) -> Option<i64>;
}

/// Holds what the native views `DrawingView` and `FigureView` show. A native
/// element of Uxide can only receive a number, so it receives the id of its drawing.
#[native_module(ios, android)]
pub trait Drawings {
    fn put(id: u32, drawing: Value);
    fn forget(id: u32);
}
