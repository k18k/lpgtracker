import type { SQLiteDatabase } from 'expo-sqlite';

import { DEFAULT_SETTINGS, type Dataset, type LpgFill, type PetrolPurchase, type Settings } from '@/domain/types';

/**
 * Plain, unencrypted SQLite on purpose: the file stays readable by any SQLite tool
 * if the app ever breaks. Money and volumes are integers (see domain/types.ts).
 */

export const DB_NAME = 'lpgtracker.db';
const SCHEMA_VERSION = 1;

export async function migrate(db: SQLiteDatabase) {
  // Rollback journal instead of WAL: the single .db file then always holds every
  // committed entry, so sharing just that file is a complete backup.
  await db.execAsync('PRAGMA journal_mode = DELETE');
  const row = await db.getFirstAsync<{ user_version: number }>('PRAGMA user_version');
  const version = row?.user_version ?? 0;
  if (version >= SCHEMA_VERSION) return;
  if (version < 1) {
    await db.execAsync(`
      CREATE TABLE IF NOT EXISTS settings (
        key TEXT PRIMARY KEY NOT NULL,
        value TEXT NOT NULL
      );
      CREATE TABLE IF NOT EXISTS lpg_fills (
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
      );
      CREATE INDEX IF NOT EXISTS lpg_fills_at ON lpg_fills(at);
      CREATE TABLE IF NOT EXISTS petrol_purchases (
        id TEXT PRIMARY KEY NOT NULL,
        at INTEGER NOT NULL,
        cost_gr INTEGER NOT NULL,
        volume_ml INTEGER,
        price_milli INTEGER,
        note TEXT NOT NULL DEFAULT '',
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL
      );
      CREATE INDEX IF NOT EXISTS petrol_purchases_at ON petrol_purchases(at);
    `);
  }
  await db.execAsync(`PRAGMA user_version = ${SCHEMA_VERSION}`);
}

type FillRow = {
  id: string; at: number; trip_m: number | null; volume_ml: number; cost_gr: number; price_milli: number;
  petrol_price_milli: number; full: number; restart: number; odometer_km: number | null; note: string;
  created_at: number; updated_at: number;
};
type PetrolRow = {
  id: string; at: number; cost_gr: number; volume_ml: number | null; price_milli: number | null; note: string;
  created_at: number; updated_at: number;
};

const toFill = (r: FillRow): LpgFill => ({
  id: r.id, at: r.at, tripM: r.trip_m, volumeMl: r.volume_ml, costGr: r.cost_gr, priceMilli: r.price_milli,
  petrolPriceMilli: r.petrol_price_milli, full: !!r.full, restart: !!r.restart, odometerKm: r.odometer_km,
  note: r.note, createdAt: r.created_at, updatedAt: r.updated_at,
});
const toPetrol = (r: PetrolRow): PetrolPurchase => ({
  id: r.id, at: r.at, costGr: r.cost_gr, volumeMl: r.volume_ml, priceMilli: r.price_milli, note: r.note,
  createdAt: r.created_at, updatedAt: r.updated_at,
});

export async function loadDataset(db: SQLiteDatabase): Promise<Dataset> {
  const [settingRows, fillRows, petrolRows] = await Promise.all([
    db.getAllAsync<{ key: string; value: string }>('SELECT key, value FROM settings'),
    db.getAllAsync<FillRow>('SELECT * FROM lpg_fills ORDER BY at, created_at'),
    db.getAllAsync<PetrolRow>('SELECT * FROM petrol_purchases ORDER BY at, created_at'),
  ]);
  const settings: Settings = { ...DEFAULT_SETTINGS };
  for (const { key, value } of settingRows) {
    if (key in settings) {
      try {
        (settings as Record<string, unknown>)[key] = JSON.parse(value);
      } catch {
        // A damaged value falls back to the default instead of blocking startup.
      }
    }
  }
  return { settings, fills: fillRows.map(toFill), petrol: petrolRows.map(toPetrol) };
}

type Executor = Pick<SQLiteDatabase, 'runAsync'>;

export async function upsertFill(db: Executor, f: LpgFill) {
  await db.runAsync(
    `INSERT OR REPLACE INTO lpg_fills (id, at, trip_m, volume_ml, cost_gr, price_milli, petrol_price_milli, full, restart, odometer_km, note, created_at, updated_at)
     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)`,
    f.id, f.at, f.tripM, f.volumeMl, f.costGr, f.priceMilli, f.petrolPriceMilli, f.full ? 1 : 0, f.restart ? 1 : 0,
    f.odometerKm, f.note, f.createdAt, f.updatedAt,
  );
}

export async function upsertPetrol(db: Executor, p: PetrolPurchase) {
  await db.runAsync(
    `INSERT OR REPLACE INTO petrol_purchases (id, at, cost_gr, volume_ml, price_milli, note, created_at, updated_at)
     VALUES (?, ?, ?, ?, ?, ?, ?, ?)`,
    p.id, p.at, p.costGr, p.volumeMl, p.priceMilli, p.note, p.createdAt, p.updatedAt,
  );
}

export async function deleteFillRow(db: Executor, id: string) {
  await db.runAsync('DELETE FROM lpg_fills WHERE id = ?', id);
}

export async function deletePetrolRow(db: Executor, id: string) {
  await db.runAsync('DELETE FROM petrol_purchases WHERE id = ?', id);
}

export async function saveSettings(db: Executor, s: Settings) {
  for (const [key, value] of Object.entries(s)) {
    await db.runAsync('INSERT OR REPLACE INTO settings (key, value) VALUES (?, ?)', key, JSON.stringify(value));
  }
}

/** Replaces the whole database content in one exclusive transaction (used by import). */
export async function replaceAll(db: SQLiteDatabase, data: Dataset) {
  await db.withExclusiveTransactionAsync(async (txn) => {
    await txn.runAsync('DELETE FROM lpg_fills');
    await txn.runAsync('DELETE FROM petrol_purchases');
    await txn.runAsync('DELETE FROM settings');
    for (const f of data.fills) await upsertFill(txn, f);
    for (const p of data.petrol) await upsertPetrol(txn, p);
    await saveSettings(txn, data.settings);
  });
}
