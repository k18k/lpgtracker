import { exactFromGr, roundExactToGr } from './money';
import { consumptionCl100, per100Gr, type Interval, type Ledger } from './ledger';

/**
 * Period analytics. Attribution rules (shown on screen as well):
 * - an LPG interval belongs to the period containing its closing full fill;
 * - a petrol purchase belongs to the period containing its purchase date;
 * - LPG cash spending counts each fill on its own date.
 * Ranges are half-open [start, end) in local time.
 */

export type PresetId = '7d' | '30d' | '90d' | 'month' | 'prevMonth' | 'year' | 'all' | 'custom';

export const PRESETS: { id: PresetId; label: string }[] = [
  { id: '30d', label: '30 dni' },
  { id: '7d', label: '7 dni' },
  { id: '90d', label: '90 dni' },
  { id: 'month', label: 'Ten miesiąc' },
  { id: 'prevMonth', label: 'Poprzedni miesiąc' },
  { id: 'year', label: 'Ten rok' },
  { id: 'all', label: 'Całość' },
  { id: 'custom', label: 'Własny' },
];

export type Range = { start: number; end: number };

export type ResolvedRange = {
  range: Range | null; // null = whole history
  previous: Range | null;
  label: string;
};

export function startOfDay(ms: number): number {
  const d = new Date(ms);
  return new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
}

export function addDays(ms: number, days: number): number {
  const d = new Date(ms);
  return new Date(d.getFullYear(), d.getMonth(), d.getDate() + days, d.getHours(), d.getMinutes()).getTime();
}

export function startOfMonth(ms: number, offset = 0): number {
  const d = new Date(ms);
  return new Date(d.getFullYear(), d.getMonth() + offset, 1).getTime();
}

function startOfYear(ms: number, offset = 0): number {
  return new Date(new Date(ms).getFullYear() + offset, 0, 1).getTime();
}

export function resolveRange(preset: PresetId, now: number, custom?: Range): ResolvedRange {
  const today = startOfDay(now);
  const tomorrow = addDays(today, 1);
  const lastDays = (n: number, label: string): ResolvedRange => {
    const start = addDays(today, -(n - 1));
    return { range: { start, end: tomorrow }, previous: { start: addDays(start, -n), end: start }, label };
  };
  switch (preset) {
    case '7d':
      return lastDays(7, 'Ostatnie 7 dni');
    case '30d':
      return lastDays(30, 'Ostatnie 30 dni');
    case '90d':
      return lastDays(90, 'Ostatnie 90 dni');
    case 'month': {
      // Month to date, compared with the same days of the previous month.
      const start = startOfMonth(now);
      const prevStart = startOfMonth(now, -1);
      const elapsed = Math.round((tomorrow - start) / 86_400_000);
      const prevEnd = Math.min(addDays(prevStart, elapsed), start);
      return { range: { start, end: tomorrow }, previous: { start: prevStart, end: prevEnd }, label: 'Bieżący miesiąc' };
    }
    case 'prevMonth': {
      const start = startOfMonth(now, -1);
      const end = startOfMonth(now);
      return { range: { start, end }, previous: { start: startOfMonth(now, -2), end: start }, label: 'Poprzedni miesiąc' };
    }
    case 'year': {
      const start = startOfYear(now);
      const prevStart = startOfYear(now, -1);
      const elapsed = Math.round((tomorrow - start) / 86_400_000);
      return { range: { start, end: tomorrow }, previous: { start: prevStart, end: Math.min(addDays(prevStart, elapsed), start) }, label: 'Bieżący rok' };
    }
    case 'custom': {
      if (!custom) return { range: null, previous: null, label: 'Cała historia' };
      const start = startOfDay(Math.min(custom.start, custom.end));
      const end = addDays(startOfDay(Math.max(custom.start, custom.end)), 1);
      const days = Math.round((end - start) / 86_400_000);
      return { range: { start, end }, previous: { start: addDays(start, -days), end: start }, label: 'Własny zakres' };
    }
    case 'all':
    default:
      return { range: null, previous: null, label: 'Cała historia' };
  }
}

const inRange = (at: number, r: Range | null) => !r || (at >= r.start && at < r.end);

export type PeriodStats = {
  intervals: Interval[];
  distanceM: number;
  volumeMl: number;
  lpgCountedGr: number;
  hypoGr: number;
  grossGr: number;
  petrolGr: number;
  netGr: number;
  /** All LPG paid in the period (cash), including anchors and open fills. */
  lpgCashGr: number;
  fillCount: number;
  petrolCount: number;
  consumptionCl100: number | null;
  minConsumptionCl100: number | null;
  maxConsumptionCl100: number | null;
  /** (LPG counted + petrol) per 100 km. */
  costPer100Gr: number | null;
  lpgPer100Gr: number | null;
  hypoPer100Gr: number | null;
  netPerKmGr: number | null;
  /** Petrol share of total fuel cash in the period, basis points. */
  petrolShareBp: number | null;
  avgLpgPriceMilli: number | null;
  avgPetrolPriceMilli: number | null;
  empty: boolean;
};

export function periodStats(ledger: Ledger, range: Range | null): PeriodStats {
  const intervals = ledger.intervals.filter((i) => inRange(i.closingAt, range));
  const fills = ledger.fills.filter((f) => inRange(f.at, range));
  const petrol = ledger.petrol.filter((p) => inRange(p.at, range));

  const distanceM = intervals.reduce((s, i) => s + i.distanceM, 0);
  const volumeMl = intervals.reduce((s, i) => s + i.volumeMl, 0);
  const lpgCountedGr = intervals.reduce((s, i) => s + i.lpgCostGr, 0);
  const hypoExact = intervals.reduce((s, i) => s + i.hypoExact, 0n);
  const grossExact = hypoExact - exactFromGr(lpgCountedGr);
  const petrolGr = petrol.reduce((s, p) => s + p.costGr, 0);
  const netExact = grossExact - exactFromGr(petrolGr);
  const lpgCashGr = fills.reduce((s, f) => s + f.costGr, 0);
  const fillVol = fills.reduce((s, f) => s + f.volumeMl, 0);
  const petrolWithVol = petrol.filter((p) => p.volumeMl && p.volumeMl > 0);
  const pVol = petrolWithVol.reduce((s, p) => s + (p.volumeMl ?? 0), 0);
  const pCost = petrolWithVol.reduce((s, p) => s + p.costGr, 0);
  const cons = intervals.map((i) => i.consumptionCl100);
  const cash = lpgCashGr + petrolGr;
  const netGr = roundExactToGr(netExact);

  return {
    intervals,
    distanceM,
    volumeMl,
    lpgCountedGr,
    hypoGr: roundExactToGr(hypoExact),
    grossGr: roundExactToGr(grossExact),
    petrolGr,
    netGr,
    lpgCashGr,
    fillCount: fills.length,
    petrolCount: petrol.length,
    consumptionCl100: distanceM > 0 ? consumptionCl100(volumeMl, distanceM) : null,
    minConsumptionCl100: cons.length ? Math.min(...cons) : null,
    maxConsumptionCl100: cons.length ? Math.max(...cons) : null,
    costPer100Gr: distanceM > 0 ? per100Gr(lpgCountedGr + petrolGr, distanceM) : null,
    lpgPer100Gr: distanceM > 0 ? per100Gr(lpgCountedGr, distanceM) : null,
    hypoPer100Gr: distanceM > 0 ? Math.round((Number(hypoExact) / 1e9) * (100_000 / distanceM)) : null,
    netPerKmGr: distanceM > 0 ? (Number(netExact) / 1e9) / (distanceM / 1000) : null,
    petrolShareBp: cash > 0 ? Math.round((petrolGr * 10_000) / cash) : null,
    avgLpgPriceMilli: fillVol > 0 ? Math.round((fills.reduce((s, f) => s + f.costGr, 0) * 10_000) / fillVol) : null,
    avgPetrolPriceMilli: pVol > 0 ? Math.round((pCost * 10_000) / pVol) : null,
    empty: intervals.length === 0 && fills.length === 0 && petrol.length === 0,
  };
}

export type MonthBucket = { start: number; stats: PeriodStats };

/** Calendar months from the first to the last event (or the given range), empty months included. */
export function monthlyBuckets(ledger: Ledger, range: Range | null, now: number): MonthBucket[] {
  const times = [
    ...ledger.fills.map((f) => f.at),
    ...ledger.petrol.map((p) => p.at),
  ];
  if (times.length === 0) return [];
  const first = range ? Math.max(range.start, Math.min(...times)) : Math.min(...times);
  const last = range ? Math.min(range.end - 1, Math.max(now, Math.max(...times))) : Math.max(...times);
  const out: MonthBucket[] = [];
  for (let m = startOfMonth(first); m <= last; m = startOfMonth(m, 1)) {
    out.push({ start: m, stats: periodStats(ledger, { start: m, end: startOfMonth(m, 1) }) });
    if (out.length > 600) break;
  }
  return out;
}

export type CumulativePoint = { at: number; netGr: number; kind: 'interval' | 'petrol' | 'start'; refId: string };

/** Net fuel savings over time: + gross saving at each interval close, − each petrol purchase. */
export function cumulativeSeries(ledger: Ledger): CumulativePoint[] {
  type Ev = { at: number; deltaExact: bigint; kind: 'interval' | 'petrol'; refId: string; order: number };
  const events: Ev[] = [
    ...ledger.intervals.map((i) => ({ at: i.closingAt, deltaExact: i.grossExact, kind: 'interval' as const, refId: i.id, order: 0 })),
    ...ledger.petrol.map((p) => ({ at: p.at, deltaExact: -exactFromGr(p.costGr), kind: 'petrol' as const, refId: p.id, order: 1 })),
  ].sort((a, b) => a.at - b.at || a.order - b.order);
  if (events.length === 0) return [];
  const startAt = Math.min(events[0].at, ledger.fills[0]?.at ?? events[0].at);
  const out: CumulativePoint[] = [{ at: startAt, netGr: 0, kind: 'start', refId: '' }];
  let acc = 0n;
  for (const e of events) {
    acc += e.deltaExact;
    out.push({ at: e.at, netGr: roundExactToGr(acc), kind: e.kind, refId: e.refId });
  }
  return out;
}

export type Milestone = { thresholdGr: number; label: string; reachedAt: number | null };

export function milestones(series: CumulativePoint[], installCostGr: number): Milestone[] {
  const marks: { gr: number; label: string }[] = [
    { gr: 10_000, label: 'Pierwsze 100 zł' },
    { gr: 50_000, label: '500 zł' },
    { gr: 100_000, label: '1000 zł' },
  ];
  if (installCostGr > 0) {
    marks.push({ gr: Math.round(installCostGr / 4), label: 'Ćwierć instalacji' });
    marks.push({ gr: Math.round(installCostGr / 2), label: 'Połowa instalacji' });
    marks.push({ gr: Math.round((installCostGr * 3) / 4), label: 'Trzy czwarte' });
    marks.push({ gr: installCostGr, label: 'Instalacja spłacona' });
    marks.push({ gr: installCostGr * 2, label: 'Druga instalacja w kieszeni' });
  }
  marks.sort((a, b) => a.gr - b.gr);
  const unique = marks.filter((m, i) => i === 0 || m.gr !== marks[i - 1].gr);
  return unique.map((m) => ({
    thresholdGr: m.gr,
    label: m.label,
    reachedAt: series.find((p) => p.netGr >= m.gr)?.at ?? null,
  }));
}

export function bestAndWorst(ledger: Ledger): { best: Interval | null; worst: Interval | null } {
  const ivs = ledger.intervals.filter((i) => i.distanceM >= 50_000);
  if (ivs.length < 2) return { best: null, worst: null };
  const key = (i: Interval) => Number(i.grossExact) / i.distanceM;
  const sorted = [...ivs].sort((a, b) => key(b) - key(a));
  return { best: sorted[0], worst: sorted[sorted.length - 1] };
}

/** Change from previous to current, basis points of |previous|; null when not comparable. */
export function changeBp(current: number | null, previous: number | null): number | null {
  if (current == null || previous == null || previous === 0) return null;
  return Math.round(((current - previous) * 10_000) / Math.abs(previous));
}
