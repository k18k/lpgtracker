import { openDatabaseAsync, type SQLiteDatabase } from 'expo-sqlite';
import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';

import type { ImportPlan } from '@/domain/csv';
import { buildForecast, type Forecast } from '@/domain/forecast';
import { buildLedger, computeTotals, type Ledger, type Totals } from '@/domain/ledger';
import type { Dataset, LpgFill, PetrolPurchase, Settings } from '@/domain/types';
import { DB_NAME, deleteFillRow, deletePetrolRow, loadDataset, migrate, replaceAll, saveSettings, upsertFill, upsertPetrol } from './db';
import { writeExternalBackup, writeInternalBackup } from './files';

export type Toast = { id: number; message: string; undo?: () => Promise<void> | void; tone?: 'neutral' | 'error' };

export type BackupStatus = { at: number | null; externalError: string | null };

type Store = {
  data: Dataset;
  ledger: Ledger;
  totals: Totals;
  forecast: Forecast;
  forecastBasis: 'all' | 'recent';
  setForecastBasis: (b: 'all' | 'recent') => void;
  saveFill: (f: LpgFill, opts?: { undoLabel?: string }) => Promise<void>;
  deleteFill: (id: string) => Promise<void>;
  savePetrol: (p: PetrolPurchase, opts?: { undoLabel?: string }) => Promise<void>;
  deletePetrol: (id: string) => Promise<void>;
  updateSettings: (patch: Partial<Settings>) => Promise<void>;
  applyImport: (plan: ImportPlan) => Promise<void>;
  toast: Toast | null;
  showToast: (t: Omit<Toast, 'id'>) => void;
  dismissToast: () => void;
  backup: BackupStatus;
  backupNow: () => void;
};

const StoreContext = createContext<Store | null>(null);

export function useStore(): Store {
  const s = useContext(StoreContext);
  if (!s) throw new Error('useStore outside StoreProvider');
  return s;
}

type LoadState = { status: 'loading' } | { status: 'error'; error: Error } | { status: 'ready'; db: SQLiteDatabase; data: Dataset };

export function StoreProvider({ children, fallback, renderError }: { children: ReactNode; fallback: ReactNode; renderError: (e: Error) => ReactNode }) {
  const [state, setState] = useState<LoadState>({ status: 'loading' });

  useEffect(() => {
    let alive = true;
    (async () => {
      try {
        const db = await openDatabaseAsync(DB_NAME);
        await migrate(db);
        const data = await loadDataset(db);
        if (alive) setState({ status: 'ready', db, data });
      } catch (e) {
        if (alive) setState({ status: 'error', error: e instanceof Error ? e : new Error(String(e)) });
      }
    })();
    return () => {
      alive = false;
    };
  }, []);

  if (state.status === 'loading') return <>{fallback}</>;
  if (state.status === 'error') return <>{renderError(state.error)}</>;
  return (
    <ReadyStore db={state.db} initial={state.data}>
      {children}
    </ReadyStore>
  );
}

function ReadyStore({ db, initial, children }: { db: SQLiteDatabase; initial: Dataset; children: ReactNode }) {
  const [data, setData] = useState<Dataset>(initial);
  const [toast, setToast] = useState<Toast | null>(null);
  const [forecastBasis, setForecastBasis] = useState<'all' | 'recent'>('all');
  const [backup, setBackup] = useState<BackupStatus>({ at: null, externalError: null });
  // Always updated together with `data` in commit(), so callbacks read the latest state.
  const dataRef = useRef(data);
  const backupTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const toastSeq = useRef(0);

  const runBackup = useCallback(() => {
    const d = dataRef.current;
    let externalError: string | null = null;
    try {
      writeInternalBackup(d);
    } catch {
      // The internal copy is best effort; the database itself is the primary store.
    }
    if (d.settings.backupDirUri) {
      try {
        writeExternalBackup(d, d.settings.backupDirUri);
      } catch (e) {
        externalError = e instanceof Error ? e.message : String(e);
      }
    }
    setBackup({ at: Date.now(), externalError });
  }, []);

  const scheduleBackup = useCallback(() => {
    if (backupTimer.current) clearTimeout(backupTimer.current);
    backupTimer.current = setTimeout(runBackup, 600);
  }, [runBackup]);

  useEffect(() => () => {
    if (backupTimer.current) clearTimeout(backupTimer.current);
  }, []);

  const commit = useCallback(
    (next: Dataset) => {
      dataRef.current = next;
      setData(next);
      scheduleBackup();
    },
    [scheduleBackup],
  );

  const showToast = useCallback((t: Omit<Toast, 'id'>) => {
    toastSeq.current += 1;
    setToast({ ...t, id: toastSeq.current });
  }, []);

  const writeSettings = useCallback(
    async (settings: Settings) => {
      await saveSettings(db, settings);
    },
    [db],
  );

  const saveFill = useCallback(
    async (f: LpgFill, opts?: { undoLabel?: string }) => {
      const prev = dataRef.current;
      const before = prev.fills.find((x) => x.id === f.id) ?? null;
      const latest = prev.fills.every((x) => x.at <= f.at);
      const settings = latest ? { ...prev.settings, lastLpgPriceMilli: f.priceMilli, lastPetrolPriceMilli: f.petrolPriceMilli } : prev.settings;
      await db.withExclusiveTransactionAsync(async (txn) => {
        await upsertFill(txn, f);
        if (latest) await saveSettings(txn, settings);
      });
      commit({ ...prev, settings, fills: [...prev.fills.filter((x) => x.id !== f.id), f] });
      if (opts?.undoLabel) {
        showToast({
          message: opts.undoLabel,
          undo: async () => {
            const cur = dataRef.current;
            if (before) {
              await upsertFill(db, before);
              commit({ ...cur, fills: [...cur.fills.filter((x) => x.id !== f.id), before] });
            } else {
              await deleteFillRow(db, f.id);
              commit({ ...cur, fills: cur.fills.filter((x) => x.id !== f.id) });
            }
          },
        });
      }
    },
    [db, commit, showToast],
  );

  const deleteFill = useCallback(
    async (id: string) => {
      const prev = dataRef.current;
      const removed = prev.fills.find((x) => x.id === id);
      if (!removed) return;
      await deleteFillRow(db, id);
      commit({ ...prev, fills: prev.fills.filter((x) => x.id !== id) });
      showToast({
        message: 'Usunięto tankowanie LPG',
        undo: async () => {
          await upsertFill(db, removed);
          const cur = dataRef.current;
          commit({ ...cur, fills: [...cur.fills, removed] });
        },
      });
    },
    [db, commit, showToast],
  );

  const savePetrol = useCallback(
    async (p: PetrolPurchase, opts?: { undoLabel?: string }) => {
      const prev = dataRef.current;
      const before = prev.petrol.find((x) => x.id === p.id) ?? null;
      const latest = prev.petrol.every((x) => x.at <= p.at);
      const settings = latest && p.priceMilli ? { ...prev.settings, lastPetrolPriceMilli: p.priceMilli } : prev.settings;
      await db.withExclusiveTransactionAsync(async (txn) => {
        await upsertPetrol(txn, p);
        if (settings !== prev.settings) await saveSettings(txn, settings);
      });
      commit({ ...prev, settings, petrol: [...prev.petrol.filter((x) => x.id !== p.id), p] });
      if (opts?.undoLabel) {
        showToast({
          message: opts.undoLabel,
          undo: async () => {
            const cur = dataRef.current;
            if (before) {
              await upsertPetrol(db, before);
              commit({ ...cur, petrol: [...cur.petrol.filter((x) => x.id !== p.id), before] });
            } else {
              await deletePetrolRow(db, p.id);
              commit({ ...cur, petrol: cur.petrol.filter((x) => x.id !== p.id) });
            }
          },
        });
      }
    },
    [db, commit, showToast],
  );

  const deletePetrol = useCallback(
    async (id: string) => {
      const prev = dataRef.current;
      const removed = prev.petrol.find((x) => x.id === id);
      if (!removed) return;
      await deletePetrolRow(db, id);
      commit({ ...prev, petrol: prev.petrol.filter((x) => x.id !== id) });
      showToast({
        message: 'Usunięto zakup benzyny',
        undo: async () => {
          await upsertPetrol(db, removed);
          const cur = dataRef.current;
          commit({ ...cur, petrol: [...cur.petrol, removed] });
        },
      });
    },
    [db, commit, showToast],
  );

  const updateSettings = useCallback(
    async (patch: Partial<Settings>) => {
      const prev = dataRef.current;
      const settings = { ...prev.settings, ...patch };
      await writeSettings(settings);
      commit({ ...prev, settings });
    },
    [writeSettings, commit],
  );

  const applyImport = useCallback(
    async (plan: ImportPlan) => {
      const prev = dataRef.current;
      await replaceAll(db, plan.result);
      commit(plan.result);
      showToast({
        message: 'Zaimportowano dane',
        undo: async () => {
          await replaceAll(db, prev);
          commit(prev);
        },
      });
    },
    [db, commit, showToast],
  );

  const ledger = useMemo(() => buildLedger(data), [data]);
  const totals = useMemo(() => computeTotals(ledger, data.settings), [ledger, data.settings]);
  const forecast = useMemo(() => buildForecast(ledger, totals, data.settings, forecastBasis), [ledger, totals, data.settings, forecastBasis]);

  const value = useMemo<Store>(
    () => ({
      data,
      ledger,
      totals,
      forecast,
      forecastBasis,
      setForecastBasis,
      saveFill,
      deleteFill,
      savePetrol,
      deletePetrol,
      updateSettings,
      applyImport,
      toast,
      showToast,
      dismissToast: () => setToast(null),
      backup,
      backupNow: runBackup,
    }),
    [data, ledger, totals, forecast, forecastBasis, saveFill, deleteFill, savePetrol, deletePetrol, updateSettings, applyImport, toast, showToast, backup, runBackup],
  );

  return <StoreContext.Provider value={value}>{children}</StoreContext.Provider>;
}
