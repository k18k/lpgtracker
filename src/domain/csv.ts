import { parseDecimal, toPlainDecimal } from './money';
import { DEFAULT_SETTINGS, type Dataset, type LpgFill, type PetrolPurchase, type Settings } from './types';

/**
 * LPG Tracker CSV, format "lpgtracker-csv", version 1. Documented in docs/CSV_FORMAT.md.
 *
 * One table, one row per record, the `record` column says what the row is:
 * meta | setting | lpg | petrol. RFC 4180 quoting, UTF-8 with BOM, comma delimiter,
 * dot as the decimal separator in exported numbers, ISO 8601 timestamps with offset.
 * The importer also accepts ';' as delimiter and decimal commas.
 */

export const CSV_FORMAT = 'lpgtracker-csv';
export const CSV_VERSION = 1;

export const COLUMNS = [
  'record', 'id', 'datetime', 'amount_pln', 'litres', 'price_pln_per_l', 'trip_km', 'full_tank',
  'restart', 'petrol_price_pln_per_l', 'odometer_km', 'note', 'created_at', 'updated_at', 'key', 'value',
] as const;

type Column = (typeof COLUMNS)[number];
type Row = Partial<Record<Column, string>>;

// ---------- writing ----------

const pad = (n: number, w = 2) => String(Math.abs(n)).padStart(w, '0');

/** ISO 8601 in local time with explicit offset, e.g. 2026-10-21T14:32:00.000+02:00 */
export function isoLocal(ms: number): string {
  const d = new Date(ms);
  const off = -d.getTimezoneOffset();
  const sign = off >= 0 ? '+' : '-';
  return (
    `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}` +
    `T${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}.${pad(d.getMilliseconds(), 3)}` +
    `${sign}${pad(Math.floor(Math.abs(off) / 60))}:${pad(Math.abs(off) % 60)}`
  );
}

function quote(v: string): string {
  return /[",;\r\n]/.test(v) || /^\s|\s$/.test(v) ? `"${v.replace(/"/g, '""')}"` : v;
}

function line(row: Row): string {
  return COLUMNS.map((c) => quote(row[c] ?? '')).join(',');
}

const num = (v: number | null, scale: number) => (v == null ? '' : toPlainDecimal(v, scale));

export function settingsToPairs(s: Settings): [string, string][] {
  return [
    ['car_name', s.carName],
    ['install_cost_pln', num(s.installCostGr, 2)],
    ['install_date', s.installDate == null ? '' : isoLocal(s.installDate)],
    ['ref_consumption_l_per_100km', num(s.refConsumptionMl100, 3)],
    ['tank_capacity_l', num(s.tankCapacityMl, 3)],
    ['tank_fill_pct', String(s.tankFillPct)],
    ['last_lpg_price_pln_per_l', num(s.lastLpgPriceMilli, 3)],
    ['last_petrol_price_pln_per_l', num(s.lastPetrolPriceMilli, 3)],
    ['recent_window', String(s.recentWindow)],
    ['theme', s.theme],
    ['dashboard_hidden', s.dashboardHidden.join('|')],
  ];
}

export function exportCsv(data: Dataset, now = Date.now()): string {
  const rows: string[] = [COLUMNS.join(',')];
  rows.push(line({ record: 'meta', key: 'format', value: CSV_FORMAT }));
  rows.push(line({ record: 'meta', key: 'version', value: String(CSV_VERSION) }));
  rows.push(line({ record: 'meta', key: 'exported_at', value: isoLocal(now) }));
  rows.push(line({ record: 'meta', key: 'units', value: 'PLN; litres; km; dot decimal separator' }));
  for (const [key, value] of settingsToPairs(data.settings)) rows.push(line({ record: 'setting', key, value }));
  for (const f of [...data.fills].sort((a, b) => a.at - b.at || a.createdAt - b.createdAt)) {
    rows.push(
      line({
        record: 'lpg',
        id: f.id,
        datetime: isoLocal(f.at),
        amount_pln: num(f.costGr, 2),
        litres: num(f.volumeMl, 3),
        price_pln_per_l: num(f.priceMilli, 3),
        trip_km: num(f.tripM, 3),
        full_tank: f.full ? 'true' : 'false',
        restart: f.restart ? 'true' : 'false',
        petrol_price_pln_per_l: num(f.petrolPriceMilli, 3),
        odometer_km: f.odometerKm == null ? '' : String(f.odometerKm),
        note: f.note,
        created_at: isoLocal(f.createdAt),
        updated_at: isoLocal(f.updatedAt),
      }),
    );
  }
  for (const p of [...data.petrol].sort((a, b) => a.at - b.at || a.createdAt - b.createdAt)) {
    rows.push(
      line({
        record: 'petrol',
        id: p.id,
        datetime: isoLocal(p.at),
        amount_pln: num(p.costGr, 2),
        litres: num(p.volumeMl, 3),
        price_pln_per_l: num(p.priceMilli, 3),
        note: p.note,
        created_at: isoLocal(p.createdAt),
        updated_at: isoLocal(p.updatedAt),
      }),
    );
  }
  return '﻿' + rows.join('\r\n') + '\r\n';
}

// ---------- reading ----------

/** RFC 4180 tokenizer; returns rows of fields with their 1-based starting line. */
export function tokenize(text: string, delimiter: string): { fields: string[]; line: number }[] {
  const out: { fields: string[]; line: number }[] = [];
  let field = '';
  let fields: string[] = [];
  let inQuotes = false;
  let lineNo = 1;
  let rowLine = 1;
  let i = 0;
  const pushRow = () => {
    fields.push(field);
    if (!(fields.length === 1 && fields[0] === '')) out.push({ fields, line: rowLine });
    fields = [];
    field = '';
  };
  while (i < text.length) {
    const ch = text[i];
    if (inQuotes) {
      if (ch === '"') {
        if (text[i + 1] === '"') {
          field += '"';
          i += 2;
          continue;
        }
        inQuotes = false;
        i++;
        continue;
      }
      if (ch === '\n') lineNo++;
      field += ch;
      i++;
      continue;
    }
    if (ch === '"' && field === '') {
      inQuotes = true;
      i++;
    } else if (ch === delimiter) {
      fields.push(field);
      field = '';
      i++;
    } else if (ch === '\r' || ch === '\n') {
      pushRow();
      if (ch === '\r' && text[i + 1] === '\n') i++;
      i++;
      lineNo++;
      rowLine = lineNo;
    } else {
      field += ch;
      i++;
    }
  }
  if (field !== '' || fields.length > 0) pushRow();
  return out;
}

export type ParsedCsv = {
  ok: boolean;
  errors: string[];
  warnings: string[];
  version: number | null;
  exportedAt: number | null;
  settings: Partial<Settings>;
  fills: LpgFill[];
  petrol: PetrolPurchase[];
};

const ISO_RE = /^(\d{4})-(\d{2})-(\d{2})(?:[T ](\d{2}):(\d{2})(?::(\d{2})(?:\.(\d{1,3}))?)?)?\s*(Z|[+-]\d{2}:?\d{2})?$/;

/** Parses ISO 8601; a timestamp without offset is read as local time. */
export function parseIso(s: string): number | null {
  const m = ISO_RE.exec(s.trim());
  if (!m) return null;
  const [, y, mo, d, h = '0', mi = '0', sec = '0', ms = '0', tz] = m;
  const [Y, M, D, H, Mi, S, Ms] = [Number(y), Number(mo) - 1, Number(d), Number(h), Number(mi), Number(sec), Number(ms.padEnd(3, '0'))];
  if (M > 11 || D < 1 || D > 31 || H > 23 || Mi > 59 || S > 59) return null;
  if (!tz) return new Date(Y, M, D, H, Mi, S, Ms).getTime();
  let offsetMin = 0;
  if (tz !== 'Z') {
    const t = tz.replace(':', '');
    offsetMin = (t[0] === '-' ? -1 : 1) * (Number(t.slice(1, 3)) * 60 + Number(t.slice(3, 5)));
  }
  return Date.UTC(Y, M, D, H, Mi, S, Ms) - offsetMin * 60_000;
}

function parseBool(s: string | undefined): boolean | null {
  const v = (s ?? '').trim().toLowerCase();
  if (['true', '1', 'tak', 'yes', 't'].includes(v)) return true;
  if (['false', '0', 'nie', 'no', 'f', ''].includes(v)) return false;
  return null;
}

export function parseCsv(input: string): ParsedCsv {
  const errors: string[] = [];
  const warnings: string[] = [];
  const result: ParsedCsv = { ok: false, errors, warnings, version: null, exportedAt: null, settings: {}, fills: [], petrol: [] };
  const text = input.replace(/^﻿/, '');
  if (!text.trim()) {
    errors.push('Plik jest pusty.');
    return result;
  }
  const firstLine = text.slice(0, text.search(/\r?\n|$/));
  const delimiter = firstLine.split(';').length > firstLine.split(',').length ? ';' : ',';
  const rows = tokenize(text, delimiter);
  const header = rows[0].fields.map((h) => h.trim().toLowerCase());
  if (!header.includes('record') || !header.includes('id')) {
    errors.push('To nie jest plik eksportu LPG Tracker (brak kolumn „record” i „id”).');
    return result;
  }
  const col = (fields: string[], name: Column): string | undefined => {
    const i = header.indexOf(name);
    return i >= 0 ? fields[i] : undefined;
  };

  let format: string | null = null;
  const seenIds = new Set<string>();

  for (const { fields, line: ln } of rows.slice(1)) {
    const g = (name: Column) => (col(fields, name) ?? '').trim();
    const record = g('record').toLowerCase();
    const where = `Wiersz ${ln}`;
    const dec = (name: Column, scale: number, required: boolean): number | null | undefined => {
      const raw = g(name);
      if (raw === '') {
        if (required) errors.push(`${where}: brak wartości „${name}”.`);
        return required ? undefined : null;
      }
      const v = parseDecimal(raw, scale);
      if (v == null) {
        errors.push(`${where}: niepoprawna liczba w „${name}”: ${raw}`);
        return undefined;
      }
      return v;
    };
    const time = (name: Column, required: boolean): number | null | undefined => {
      const raw = g(name);
      if (raw === '') {
        if (required) errors.push(`${where}: brak daty „${name}”.`);
        return required ? undefined : null;
      }
      const t = parseIso(raw);
      if (t == null) {
        errors.push(`${where}: niepoprawna data „${name}”: ${raw}`);
        return undefined;
      }
      return t;
    };

    if (record === 'meta') {
      const key = g('key');
      const value = g('value');
      if (key === 'format') format = value;
      else if (key === 'version') result.version = Number(value);
      else if (key === 'exported_at') result.exportedAt = parseIso(value);
      continue;
    }

    if (record === 'setting') {
      applySetting(result.settings, g('key'), col(fields, 'value') ?? '', where, errors, warnings);
      continue;
    }

    if (record !== 'lpg' && record !== 'petrol') {
      warnings.push(`${where}: nieznany typ rekordu „${record}” pominięto.`);
      continue;
    }

    const id = g('id');
    if (!id) {
      errors.push(`${where}: brak identyfikatora.`);
      continue;
    }
    if (seenIds.has(id)) {
      errors.push(`${where}: identyfikator ${id} występuje w pliku więcej niż raz.`);
      continue;
    }
    seenIds.add(id);

    const at = time('datetime', true);
    const created = time('created_at', false);
    const updated = time('updated_at', false);
    const note = col(fields, 'note') ?? '';

    if (record === 'lpg') {
      const costGr = dec('amount_pln', 2, true);
      const volumeMl = dec('litres', 3, true);
      const priceMilli = dec('price_pln_per_l', 3, false);
      const tripM = dec('trip_km', 3, false);
      const petrolPriceMilli = dec('petrol_price_pln_per_l', 3, true);
      const odo = dec('odometer_km', 0, false);
      const full = parseBool(g('full_tank'));
      const restart = parseBool(g('restart'));
      if (full == null || restart == null) errors.push(`${where}: kolumny full_tank/restart przyjmują true/false.`);
      if (at == null || costGr == null || volumeMl == null || petrolPriceMilli == null || priceMilli === undefined || tripM === undefined || odo === undefined || full == null || restart == null) continue;
      // 0 l / 0 zł is allowed only for a "start with a full tank" marker.
      if (volumeMl < 0 || (volumeMl === 0 && (costGr !== 0 || !full))) {
        errors.push(`${where}: liczba litrów musi być większa od zera.`);
        continue;
      }
      if (petrolPriceMilli <= 0) {
        errors.push(`${where}: cena benzyny musi być większa od zera.`);
        continue;
      }
      result.fills.push({
        id,
        at,
        tripM,
        volumeMl,
        costGr,
        priceMilli: priceMilli ?? Math.round((costGr * 10_000) / volumeMl),
        petrolPriceMilli,
        full,
        restart,
        odometerKm: odo,
        note,
        createdAt: created ?? at,
        updatedAt: updated ?? created ?? at,
      });
    } else {
      const costGr = dec('amount_pln', 2, true);
      const volumeMl = dec('litres', 3, false);
      const priceMilli = dec('price_pln_per_l', 3, false);
      if (at == null || costGr == null || volumeMl === undefined || priceMilli === undefined) continue;
      if (costGr <= 0) {
        errors.push(`${where}: kwota zakupu benzyny musi być większa od zera.`);
        continue;
      }
      result.petrol.push({
        id,
        at,
        costGr,
        volumeMl: volumeMl && volumeMl > 0 ? volumeMl : null,
        priceMilli: priceMilli && priceMilli > 0 ? priceMilli : null,
        note,
        createdAt: created ?? at,
        updatedAt: updated ?? created ?? at,
      });
    }
  }

  if (format !== CSV_FORMAT) warnings.push('Brak znacznika formatu lpgtracker-csv; plik czytam według nagłówków kolumn.');
  if (result.version != null && result.version > CSV_VERSION) {
    errors.push(`Plik pochodzi z nowszej wersji aplikacji (format v${result.version}). Zaktualizuj aplikację.`);
  }
  if (result.fills.length === 0 && result.petrol.length === 0 && Object.keys(result.settings).length === 0 && errors.length === 0) {
    errors.push('Plik nie zawiera żadnych wpisów ani ustawień.');
  }
  result.ok = errors.length === 0;
  return result;
}

function applySetting(s: Partial<Settings>, key: string, rawValue: string, where: string, errors: string[], warnings: string[]) {
  const value = rawValue.trim();
  const dec = (scale: number) => {
    if (value === '') return null;
    const v = parseDecimal(value, scale);
    if (v == null) errors.push(`${where}: niepoprawna wartość ustawienia ${key}: ${value}`);
    return v;
  };
  switch (key) {
    case 'car_name':
      s.carName = rawValue.trim() || DEFAULT_SETTINGS.carName;
      break;
    case 'install_cost_pln': {
      const v = dec(2);
      if (v != null) s.installCostGr = v;
      break;
    }
    case 'install_date':
      s.installDate = value === '' ? null : parseIso(value);
      break;
    case 'ref_consumption_l_per_100km': {
      const v = dec(3);
      if (v != null && v > 0) s.refConsumptionMl100 = v;
      break;
    }
    case 'tank_capacity_l':
      s.tankCapacityMl = dec(3);
      break;
    case 'tank_fill_pct': {
      const v = Number(value);
      if (v > 0 && v <= 100) s.tankFillPct = v;
      break;
    }
    case 'last_lpg_price_pln_per_l':
      s.lastLpgPriceMilli = dec(3);
      break;
    case 'last_petrol_price_pln_per_l':
      s.lastPetrolPriceMilli = dec(3);
      break;
    case 'recent_window': {
      const v = Number(value);
      if (Number.isInteger(v) && v >= 2 && v <= 50) s.recentWindow = v;
      break;
    }
    case 'theme':
      if (value === 'system' || value === 'light' || value === 'dark') s.theme = value;
      break;
    case 'dashboard_hidden':
      s.dashboardHidden = value ? value.split('|').filter(Boolean) : [];
      break;
    default:
      warnings.push(`${where}: nieznane ustawienie „${key}” pominięto.`);
  }
}

// ---------- import planning ----------

export type ImportMode = 'replace' | 'merge';

export type ImportPlan = {
  mode: ImportMode;
  result: Dataset;
  added: number;
  identical: number;
  /** Same id, different content: the copy with the newer updated_at wins. */
  updated: number;
  keptExisting: number;
  /** Different id but same date (to the minute), litres and amount: skipped as probable duplicates. */
  probableDuplicates: number;
  removed: number;
  settingsChanged: (keyof Settings)[];
};

const minute = (ms: number) => Math.floor(ms / 60_000);
const fillSig = (f: LpgFill) => `lpg|${minute(f.at)}|${f.volumeMl}|${f.costGr}`;
const petrolSig = (p: PetrolPurchase) => `pb|${minute(p.at)}|${p.volumeMl ?? ''}|${p.costGr}`;

function sameFill(a: LpgFill, b: LpgFill) {
  return (
    a.at === b.at && a.tripM === b.tripM && a.volumeMl === b.volumeMl && a.costGr === b.costGr &&
    a.priceMilli === b.priceMilli && a.petrolPriceMilli === b.petrolPriceMilli && a.full === b.full &&
    a.restart === b.restart && a.odometerKm === b.odometerKm && a.note === b.note
  );
}

function samePetrol(a: PetrolPurchase, b: PetrolPurchase) {
  return a.at === b.at && a.costGr === b.costGr && a.volumeMl === b.volumeMl && a.priceMilli === b.priceMilli && a.note === b.note;
}

function mergeList<T extends { id: string; updatedAt: number }>(
  existing: T[],
  incoming: T[],
  same: (a: T, b: T) => boolean,
  sig: (x: T) => string,
  counts: { added: number; identical: number; updated: number; keptExisting: number; probableDuplicates: number },
): T[] {
  const byId = new Map(existing.map((x) => [x.id, x]));
  const sigs = new Set(existing.map(sig));
  for (const inc of incoming) {
    const cur = byId.get(inc.id);
    if (cur) {
      if (same(cur, inc)) counts.identical++;
      else if (inc.updatedAt > cur.updatedAt) {
        byId.set(inc.id, inc);
        counts.updated++;
      } else counts.keptExisting++;
      continue;
    }
    if (sigs.has(sig(inc))) {
      counts.probableDuplicates++;
      continue;
    }
    byId.set(inc.id, inc);
    sigs.add(sig(inc));
    counts.added++;
  }
  return [...byId.values()];
}

export function planImport(existing: Dataset, parsed: ParsedCsv, mode: ImportMode): ImportPlan {
  const settings: Settings = {
    ...(mode === 'replace' ? DEFAULT_SETTINGS : existing.settings),
    ...parsed.settings,
    onboarded: true,
    // Device-specific; never taken from a file.
    backupDirUri: existing.settings.backupDirUri,
  };
  const settingsChanged = (Object.keys(settings) as (keyof Settings)[]).filter(
    (k) => k !== 'onboarded' && JSON.stringify(settings[k]) !== JSON.stringify(existing.settings[k]),
  );
  const counts = { added: 0, identical: 0, updated: 0, keptExisting: 0, probableDuplicates: 0 };

  if (mode === 'replace') {
    return {
      mode,
      result: { settings, fills: parsed.fills, petrol: parsed.petrol },
      ...counts,
      added: parsed.fills.length + parsed.petrol.length,
      removed: existing.fills.length + existing.petrol.length,
      settingsChanged,
    };
  }
  const fills = mergeList(existing.fills, parsed.fills, sameFill, fillSig, counts);
  const petrol = mergeList(existing.petrol, parsed.petrol, samePetrol, petrolSig, counts);
  return { mode, result: { settings, fills, petrol }, ...counts, removed: 0, settingsChanged };
}

export function dateBounds(data: { fills: { at: number }[]; petrol: { at: number }[] }): { first: number; last: number } | null {
  const t = [...data.fills.map((f) => f.at), ...data.petrol.map((p) => p.at)];
  if (t.length === 0) return null;
  return { first: Math.min(...t), last: Math.max(...t) };
}
