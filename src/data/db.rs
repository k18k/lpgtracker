//! The database: plain, unencrypted SQLite on purpose, so that the file stays
//! readable by any SQLite tool if the app ever breaks.
//!
//! It is the very file the first version of the app (made with Expo) wrote, with
//! the same tables, so an update keeps the owner's history. Money and volumes are
//! integers, see `domain/types.rs`.

use serde_json::{Map, Value, json};

use super::native::{Database, Step, Table};
use crate::domain::types::{Dataset, LpgFill, PetrolPurchase, Settings};

/// Relative to the app's documents, for sharing the raw file.
pub const DB_PATH: &str = "SQLite/lpgtracker.db";
const DB_FILE: &str = "lpgtracker.db";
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

const READ_SETTINGS: &str = "SELECT key, value FROM settings";
const READ_FILLS: &str = "SELECT id, at, trip_m, volume_ml, cost_gr, price_milli, petrol_price_milli, full, restart,
    odometer_km, note, created_at, updated_at FROM lpg_fills ORDER BY at, created_at";
const READ_PETROL: &str = "SELECT id, at, cost_gr, volume_ml, price_milli, note, created_at, updated_at
    FROM petrol_purchases ORDER BY at, created_at";

fn step(sql: &'static str, args: Vec<Value>) -> Step {
    Step { sql, args }
}

pub fn put_fill(f: &LpgFill) -> Step {
    step(
        "INSERT OR REPLACE INTO lpg_fills (id, at, trip_m, volume_ml, cost_gr, price_milli, petrol_price_milli, full,
            restart, odometer_km, note, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        vec![
            json!(f.id),
            json!(f.at),
            json!(f.trip_m),
            json!(f.volume_ml),
            json!(f.cost_gr),
            json!(f.price_milli),
            json!(f.petrol_price_milli),
            json!(i64::from(f.full)),
            json!(i64::from(f.restart)),
            json!(f.odometer_km),
            json!(f.note),
            json!(f.created_at),
            json!(f.updated_at),
        ],
    )
}

pub fn put_petrol(p: &PetrolPurchase) -> Step {
    step(
        "INSERT OR REPLACE INTO petrol_purchases (id, at, cost_gr, volume_ml, price_milli, note, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        vec![
            json!(p.id),
            json!(p.at),
            json!(p.cost_gr),
            json!(p.volume_ml),
            json!(p.price_milli),
            json!(p.note),
            json!(p.created_at),
            json!(p.updated_at),
        ],
    )
}

pub fn delete_fill(id: &str) -> Step {
    step("DELETE FROM lpg_fills WHERE id = ?", vec![json!(id)])
}

pub fn delete_petrol(id: &str) -> Step {
    step("DELETE FROM petrol_purchases WHERE id = ?", vec![json!(id)])
}

/// The settings as named JSON values, the way the table keeps them.
fn settings_map(settings: &Settings) -> Map<String, Value> {
    match serde_json::to_value(settings) {
        Ok(Value::Object(map)) => map,
        _ => Map::new(),
    }
}

pub fn put_settings(settings: &Settings) -> Vec<Step> {
    settings_map(settings)
        .into_iter()
        .map(|(key, value)| {
            step(
                "INSERT OR REPLACE INTO settings (key, value) VALUES (?, ?)",
                vec![json!(key), json!(value.to_string())],
            )
        })
        .collect()
}

/// Replaces everything there is, for an import.
pub fn replace_all(data: &Dataset) -> Vec<Step> {
    let mut steps = ["DELETE FROM lpg_fills", "DELETE FROM petrol_purchases", "DELETE FROM settings"]
        .map(|sql| step(sql, vec![]))
        .to_vec();
    steps.extend(data.fills.iter().map(put_fill));
    steps.extend(data.petrol.iter().map(put_petrol));
    steps.extend(put_settings(&data.settings));
    steps
}

/// Runs the steps in one transaction; `done` learns whether they were saved.
pub fn write(steps: Vec<Step>, done: impl FnOnce(Result<(), String>) + 'static) {
    Database::run(DB_FILE, steps).then(move |result| done(result.map(|_| ())));
}

/// Creates the tables if they are not there yet, and reads everything.
pub fn load(done: impl FnOnce(Result<Dataset, String>) + 'static) {
    Database::run(DB_FILE, vec![step("PRAGMA user_version", vec![])]).then(move |result| {
        let version = result.map(|tables| cell(&tables, 0).as_i64().unwrap_or(0));
        match version {
            Err(error) => return done(Err(error)),
            Ok(version) if version > SCHEMA_VERSION => {
                return done(Err(format!("Baza pochodzi z nowszej wersji aplikacji (schemat {version}).")));
            }
            Ok(_) => {}
        }
        let mut steps = SCHEMA.map(|sql| step(sql, vec![])).to_vec();
        steps.extend([READ_SETTINGS, READ_FILLS, READ_PETROL].map(|sql| step(sql, vec![])));
        Database::run(DB_FILE, steps).then(move |result| done(result.and_then(|tables| read(&tables))));
    });
}

/// The first value of a table.
fn cell(tables: &[Table], table: usize) -> &Value {
    tables.get(table).and_then(|rows| rows.first()).and_then(|row| row.first()).unwrap_or(&Value::Null)
}

fn read(tables: &[Table]) -> Result<Dataset, String> {
    let [.., settings, fills, petrol] = tables else {
        return Err("Baza nie odpowiedziała na wszystkie pytania.".into());
    };
    Ok(Dataset {
        settings: read_settings(settings),
        fills: fills.iter().map(|row| read_fill(row)).collect::<Option<_>>().ok_or("Uszkodzony wpis LPG w bazie.")?,
        petrol: petrol
            .iter()
            .map(|row| read_petrol(row))
            .collect::<Option<_>>()
            .ok_or("Uszkodzony zakup benzyny w bazie.")?,
    })
}

/// A damaged value falls back to the default instead of blocking the start.
fn read_settings(rows: &Table) -> Settings {
    let mut settings = Settings::default();
    for row in rows {
        let [Value::String(key), Value::String(text)] = row.as_slice() else { continue };
        let Ok(value) = serde_json::from_str::<Value>(text) else { continue };
        let mut map = settings_map(&settings);
        if map.contains_key(key) {
            map.insert(key.clone(), value);
            settings = serde_json::from_value(Value::Object(map)).unwrap_or(settings);
        }
    }
    settings
}

fn text(value: &Value) -> Option<String> {
    value.as_str().map(String::from)
}

/// A whole number, also one that SQLite kept as `3500.0`.
fn int(value: &Value) -> Option<i64> {
    value.as_i64().or_else(|| value.as_f64().filter(|number| number.fract() == 0.0).map(|number| number as i64))
}

fn read_fill(row: &[Value]) -> Option<LpgFill> {
    let [id, at, trip, volume, cost, price, petrol_price, full, restart, odometer, note, created, updated] = row else {
        return None;
    };
    Some(LpgFill {
        id: text(id)?,
        at: int(at)?,
        trip_m: int(trip),
        volume_ml: int(volume)?,
        cost_gr: int(cost)?,
        price_milli: int(price)?,
        petrol_price_milli: int(petrol_price)?,
        full: int(full)? != 0,
        restart: int(restart)? != 0,
        odometer_km: int(odometer),
        note: text(note)?,
        created_at: int(created)?,
        updated_at: int(updated)?,
    })
}

fn read_petrol(row: &[Value]) -> Option<PetrolPurchase> {
    let [id, at, cost, volume, price, note, created, updated] = row else { return None };
    Some(PetrolPurchase {
        id: text(id)?,
        at: int(at)?,
        cost_gr: int(cost)?,
        volume_ml: int(volume),
        price_milli: int(price),
        note: text(note)?,
        created_at: int(created)?,
        updated_at: int(updated)?,
    })
}
