//! What Uxide has no function for yet, written in `ios/` and `android/modules/`.

use uxide::prelude::*;

/// A folder outside the app that the owner chooses.
#[native_module(ios, android)]
pub trait Documents {
    /// Lets the owner choose a folder outside the app and keeps the right to write there.
    fn pick_folder() -> Result<Option<String>, String>;
    /// What people call a folder from `pick_folder`.
    fn folder_name(folder: String) -> String;
    /// Writes a file in such a folder, over an older one of that name.
    fn write_to_folder(folder: String, name: String, text: String) -> Result<(), String>;
}
