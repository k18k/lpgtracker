//! The database: plain, unencrypted SQLite on purpose, so that the file stays
//! readable by any SQLite tool if the app ever breaks.
//!
//! It is the only place the data is kept in. Money and volumes are integers, see
//! `domain/types.rs`.

use serde::Serialize;
use serde_json::{Map, Value, json};
use uxide::Rows;
use uxide::prelude::*;

use super::files;
use crate::domain::types::{Dataset, Settings};

pub const DB_FILE: &str = "lpgtracker.db";
/// The tables of the entries.
pub const FILLS: &str = "lpg_fills";
pub const PETROL: &str = "petrol_purchases";
const SCHEMA_VERSION: i64 = 1;

const SCHEMA: [&str; 6] = [
    "CREATE TABLE IF NOT EXISTS settings (
        key TEXT PRIMARY KEY NOT NULL,
        value TEXT NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS lpg_fills (
        id TEXT PRIMARY KEY NOT NULL,
        at INTEGER NOT NULL,
        trip_m INTEGER,
        volume_ml INTEGER NOT NULL,
        cost_gr INTEGER NOT NULL,
        price_milli INTEGER NOT NULL,
        petrol_price_milli INTEGER NOT NULL,
        full INTEGER NOT NULL,
        restart INTEGER NOT NULL,
        odometer_km INTEGER,
        note TEXT NOT NULL DEFAULT '',
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL
    )",
    "CREATE INDEX IF NOT EXISTS lpg_fills_at ON lpg_fills(at)",
    "CREATE TABLE IF NOT EXISTS petrol_purchases (
        id TEXT PRIMARY KEY NOT NULL,
        at INTEGER NOT NULL,
        cost_gr INTEGER NOT NULL,
        volume_ml INTEGER,
        price_milli INTEGER,
        note TEXT NOT NULL DEFAULT '',
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL
    )",
    "CREATE INDEX IF NOT EXISTS petrol_purchases_at ON petrol_purchases(at)",
    "PRAGMA user_version = 1",
];

/// What [`read`] needs. The columns are in the order of the fields of the types.
const READ: [&str; 3] = [
    "SELECT key, value FROM settings",
    "SELECT id, at, trip_m, volume_ml, cost_gr, price_milli, petrol_price_milli, full, restart, odometer_km, note,
        created_at, updated_at FROM lpg_fills ORDER BY at, created_at",
    "SELECT id, at, cost_gr, volume_ml, price_milli, note, created_at, updated_at FROM petrol_purchases
        ORDER BY at, created_at",
];
/// The names of the fields and their values, which are also those of the columns.
fn fields(value: &impl Serialize) -> Map<String, Value> {
    match serde_json::to_value(value) {
        Ok(Value::Object(map)) => map,
        _ => Map::new(),
    }
}

/// Adds an entry or takes the place of the one with its id.
pub fn put(table: &str, entry: &impl Serialize) -> Sql {
    let fields = fields(entry);
    let names = fields.keys().cloned().collect::<Vec<_>>().join(", ");
    let marks = vec!["?"; fields.len()].join(", ");
    let sql = Sql::new(format!("INSERT OR REPLACE INTO {table} ({names}) VALUES ({marks})"));
    fields.into_values().fold(sql, Sql::bind)
}

pub fn delete(table: &str, id: &str) -> Sql {
    Sql::new(format!("DELETE FROM {table} WHERE id = ?")).bind(id)
}

pub fn put_settings(settings: &Settings) -> Vec<Sql> {
    let row = |(key, value): (String, Value)| put("settings", &json!({ "key": key, "value": value.to_string() }));
    fields(settings).into_iter().map(row).collect()
}

/// Removes everything there is.
pub fn clear() -> Vec<Sql> {
    [FILLS, PETROL, "settings"].map(|table| Sql::new(format!("DELETE FROM {table}"))).to_vec()
}

/// Replaces everything there is, for an import.
pub fn replace_all(data: &Dataset) -> Vec<Sql> {
    let mut steps = clear();
    steps.extend(data.fills.iter().map(|fill| put(FILLS, fill)));
    steps.extend(data.petrol.iter().map(|purchase| put(PETROL, purchase)));
    steps.extend(put_settings(&data.settings));
    steps
}

/// The steps, and then reading everything in the same transaction, for [`read`].
fn then_read(mut steps: Vec<Sql>) -> Vec<Sql> {
    steps.extend(READ.map(Sql::new));
    steps
}

/// `done` gets what is in the database afterwards. Not `async`, because a task ends with
/// the screen that has started it.
pub fn save(steps: Vec<Sql>, done: impl FnOnce(Result<Dataset, String>) + 'static) {
    Database::run(DB_FILE, then_read(steps)).then(move |result| done(result.and_then(|tables| read(&tables))));
}

/// Creates the tables if they are not there yet, and reads everything.
pub async fn load() -> Result<Dataset, String> {
    let version = Database::run(DB_FILE, vec![Sql::new("PRAGMA user_version")]).await?;
    let version = version.first().and_then(|rows| rows.0.first()?.first()?.as_i64()).unwrap_or(0);
    if version > SCHEMA_VERSION {
        return Err(format!("Baza pochodzi z nowszej wersji aplikacji (schemat {version})."));
    }
    let data = read(&Database::run(DB_FILE, then_read(SCHEMA.map(Sql::new).to_vec())).await?)?;
    // A backup is written after every change, so an empty database beside one has lost
    // its data, and must not pass for a new phone.
    if !data.settings.onboarded && files::has_backup() {
        return Err("Baza jest pusta, choć aplikacja zapisywała już dane. Kopia CSV je zawiera.".into());
    }
    Ok(data)
}

fn read(tables: &[Rows]) -> Result<Dataset, String> {
    let [.., settings, fills, petrol] = tables else {
        return Err("Baza nie odpowiedziała na wszystkie pytania.".into());
    };
    Ok(Dataset {
        settings: read_settings(settings),
        fills: fills.read().map_err(|error| format!("Uszkodzony wpis LPG w bazie: {error}"))?,
        petrol: petrol.read().map_err(|error| format!("Uszkodzony zakup benzyny w bazie: {error}"))?,
    })
}

/// A damaged value falls back to the default instead of blocking the start.
fn read_settings(rows: &Rows) -> Settings {
    let mut settings = Settings::default();
    for row in &rows.0 {
        let [Value::String(key), Value::String(text)] = row.as_slice() else { continue };
        let Ok(value) = serde_json::from_str::<Value>(text) else { continue };
        let mut map = fields(&settings);
        if map.contains_key(key) {
            map.insert(key.clone(), value);
            settings = serde_json::from_value(Value::Object(map)).unwrap_or(settings);
        }
    }
    settings
}
