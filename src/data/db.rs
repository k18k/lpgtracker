//! The database: plain, unencrypted SQLite on purpose, so that the file stays
//! readable by any SQLite tool if the app ever breaks.
//!
//! It has the tables of the first version of the app (made with Expo), whose file is
//! taken over at the first start, so an update keeps the owner's history. Money and
//! volumes are integers, see `domain/types.rs`.

use serde_json::{Map, Value};
use uxide::Rows;
use uxide::prelude::*;

use super::files;
use crate::domain::types::{Dataset, LpgFill, PetrolPurchase, Settings};

pub const DB_FILE: &str = "lpgtracker.db";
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

pub fn put_fill(f: &LpgFill) -> Sql {
    Sql::new(
        "INSERT OR REPLACE INTO lpg_fills (id, at, trip_m, volume_ml, cost_gr, price_milli, petrol_price_milli, full,
            restart, odometer_km, note, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(f.id.as_str())
    .bind(f.at)
    .bind(f.trip_m)
    .bind(f.volume_ml)
    .bind(f.cost_gr)
    .bind(f.price_milli)
    .bind(f.petrol_price_milli)
    .bind(f.full)
    .bind(f.restart)
    .bind(f.odometer_km)
    .bind(f.note.as_str())
    .bind(f.created_at)
    .bind(f.updated_at)
}

pub fn put_petrol(p: &PetrolPurchase) -> Sql {
    Sql::new(
        "INSERT OR REPLACE INTO petrol_purchases (id, at, cost_gr, volume_ml, price_milli, note, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(p.id.as_str())
    .bind(p.at)
    .bind(p.cost_gr)
    .bind(p.volume_ml)
    .bind(p.price_milli)
    .bind(p.note.as_str())
    .bind(p.created_at)
    .bind(p.updated_at)
}

pub fn delete_fill(id: &str) -> Sql {
    Sql::new("DELETE FROM lpg_fills WHERE id = ?").bind(id)
}

pub fn delete_petrol(id: &str) -> Sql {
    Sql::new("DELETE FROM petrol_purchases WHERE id = ?").bind(id)
}

/// The settings as named JSON values, the way the table keeps them.
fn settings_map(settings: &Settings) -> Map<String, Value> {
    match serde_json::to_value(settings) {
        Ok(Value::Object(map)) => map,
        _ => Map::new(),
    }
}

pub fn put_settings(settings: &Settings) -> Vec<Sql> {
    settings_map(settings)
        .into_iter()
        .map(|(key, value)| {
            Sql::new("INSERT OR REPLACE INTO settings (key, value) VALUES (?, ?)").bind(key).bind(value.to_string())
        })
        .collect()
}

/// Replaces everything there is, for an import.
pub fn replace_all(data: &Dataset) -> Vec<Sql> {
    let mut steps =
        ["DELETE FROM lpg_fills", "DELETE FROM petrol_purchases", "DELETE FROM settings"].map(Sql::new).to_vec();
    steps.extend(data.fills.iter().map(put_fill));
    steps.extend(data.petrol.iter().map(put_petrol));
    steps.extend(put_settings(&data.settings));
    steps
}

/// Runs the steps in one transaction; `done` learns whether they were saved.
pub fn write(steps: Vec<Sql>, done: impl FnOnce(Result<(), String>) + 'static) {
    Database::run(DB_FILE, steps).then(move |result| done(result.map(|_| ())));
}

/// Creates the tables if they are not there yet, and reads everything.
pub fn load(done: impl FnOnce(Result<Dataset, String>) + 'static) {
    files::prepare_database(move |prepared| match prepared {
        Ok(has_backup) => read_all(move |result| {
            done(result.and_then(|data| {
                // A backup is written after every change. Android deletes a database it finds
                // damaged and goes on with an empty one, which must not pass for a new phone.
                if has_backup && !data.settings.onboarded {
                    return Err("Baza jest pusta, choć aplikacja zapisywała już dane. Kopia CSV je zawiera.".into());
                }
                Ok(data)
            }));
        }),
        Err(error) => done(Err(error)),
    });
}

fn read_all(done: impl FnOnce(Result<Dataset, String>) + 'static) {
    Database::run(DB_FILE, vec![Sql::new("PRAGMA user_version")]).then(move |result| {
        let version =
            result.map(|tables| tables.first().and_then(|rows| rows.0.first()?.first()?.as_i64()).unwrap_or(0));
        match version {
            Err(error) => return done(Err(error)),
            Ok(version) if version > SCHEMA_VERSION => {
                return done(Err(format!("Baza pochodzi z nowszej wersji aplikacji (schemat {version}).")));
            }
            Ok(_) => {}
        }
        let mut steps = SCHEMA.map(Sql::new).to_vec();
        steps.extend([READ_SETTINGS, READ_FILLS, READ_PETROL].map(Sql::new));
        Database::run(DB_FILE, steps).then(move |result| done(result.and_then(|tables| read(&tables))));
    });
}

fn read(tables: &[Rows]) -> Result<Dataset, String> {
    let [.., settings, fills, petrol] = tables else {
        return Err("Baza nie odpowiedziała na wszystkie pytania.".into());
    };
    Ok(Dataset {
        settings: read_settings(settings),
        fills: fills.0.iter().map(|row| read_fill(row)).collect::<Option<_>>().ok_or("Uszkodzony wpis LPG w bazie.")?,
        petrol: petrol
            .0
            .iter()
            .map(|row| read_petrol(row))
            .collect::<Option<_>>()
            .ok_or("Uszkodzony zakup benzyny w bazie.")?,
    })
}

/// A damaged value falls back to the default instead of blocking the start.
fn read_settings(rows: &Rows) -> Settings {
    let mut settings = Settings::default();
    for row in &rows.0 {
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
