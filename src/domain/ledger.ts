import { exactFromGr, hypotheticalPetrolExact, roundExactToGr, type Exact } from './money';
import type { Dataset, LpgFill, PetrolPurchase, Settings } from './types';

/**
 * Full-to-full LPG accounting.
 *
 * Entries are ordered chronologically. The first full fill (or the first full fill
 * after a restart) is an *anchor*: it starts measurement and is not an interval.
 * Every later entry adds its trip distance, volume and cost to the open interval;
 * the next full fill closes it. A closed interval is trusted only when every entry
 * in it has a known trip distance and the closing fill is not marked as a restart.
 * Untrusted intervals are discarded rather than guessed.
 */

export type FillRole =
  | 'anchor' // starts measurement, its fuel sits in the tank
  | 'closing' // full fill that closes a trusted interval
  | 'partial' // partial fill inside a trusted interval
  | 'open' // after the last full fill, interval not closed yet
  | 'discarded' // part of an untrusted interval
  | 'unanchored'; // partial fill before any full fill

export type DiscardReason = 'restart' | 'missing-distance' | 'no-distance';

export type Interval = {
  /** Index in the closed-interval list (0-based, chronological). */
  index: number;
  /** Id of the full fill that closes the interval; it is also the interval id. */
  id: string;
  closingAt: number;
  startAt: number;
  fillIds: string[];
  distanceM: number;
  volumeMl: number;
  lpgCostGr: number;
  hypoExact: Exact;
  hypoGr: number;
  /** Saving before deducting petrol purchases. */
  grossExact: Exact;
  grossGr: number;
  /** Petrol bought in (startAt, closingAt]. */
  petrolGr: number;
  /** Weighted petrol price over the interval's segments, milli-zł/l. */
  petrolPriceMilli: number;
  lpgPriceMilli: number;
  /** Hundredths of l/100 km. */
  consumptionCl100: number;
  /** Grosze per 100 km. */
  lpgCostPer100Gr: number;
  hypoPer100Gr: number;
  /** Basis points: (hypo - lpg) / hypo. */
  savingPctBp: number;
};

export type DiscardedInterval = {
  closingId: string;
  closingAt: number;
  fillIds: string[];
  reason: DiscardReason;
};

export type FillInfo = {
  role: FillRole;
  /** Interval this fill belongs to (closing or partial). */
  intervalId: string | null;
  serial: number;
};

export type Ledger = {
  fills: LpgFill[];
  petrol: PetrolPurchase[];
  intervals: Interval[];
  discarded: DiscardedInterval[];
  fillInfo: Map<string, FillInfo>;
  /** Fills after the last full fill (open interval). */
  openFillIds: string[];
};

const byTime = <T extends { at: number; createdAt: number; id: string }>(a: T, b: T) =>
  a.at - b.at || a.createdAt - b.createdAt || (a.id < b.id ? -1 : a.id > b.id ? 1 : 0);

export function sortFills(fills: LpgFill[]): LpgFill[] {
  return [...fills].sort(byTime);
}

export function sortPetrol(petrol: PetrolPurchase[]): PetrolPurchase[] {
  return [...petrol].sort(byTime);
}

/** ratio a/b scaled, rounded half up, for non-negative integers. */
function ratio(a: number, b: number, scale: number): number {
  if (b <= 0) return 0;
  const n = BigInt(a) * BigInt(scale);
  const d = BigInt(b);
  return Number((n + d / 2n) / d);
}

function signedRatio(a: bigint, b: bigint, scale: bigint): number {
  if (b === 0n) return 0;
  const n = a * scale;
  const neg = n < 0n !== b < 0n;
  const an = n < 0n ? -n : n;
  const ab = b < 0n ? -b : b;
  const q = (an + ab / 2n) / ab;
  return Number(neg ? -q : q);
}

export function consumptionCl100(volumeMl: number, distanceM: number): number {
  return ratio(volumeMl, distanceM, 10_000);
}

export function per100Gr(costGr: number, distanceM: number): number {
  return ratio(costGr, distanceM, 100_000);
}

export function buildLedger(data: Dataset): Ledger {
  const { settings } = data;
  const fills = sortFills(data.fills);
  const petrol = sortPetrol(data.petrol);
  const fillInfo = new Map<string, FillInfo>();
  const intervals: Interval[] = [];
  const discarded: DiscardedInterval[] = [];

  fills.forEach((f, i) => fillInfo.set(f.id, { role: 'unanchored', intervalId: null, serial: i + 1 }));

  let anchored = false;
  let anchorAt = 0;
  let pending: LpgFill[] = [];

  const setRole = (f: LpgFill, role: FillRole, intervalId: string | null) => {
    const info = fillInfo.get(f.id)!;
    info.role = role;
    info.intervalId = intervalId;
  };

  for (const f of fills) {
    if (!anchored) {
      if (f.full) {
        anchored = true;
        anchorAt = f.at;
        setRole(f, 'anchor', null);
      } else {
        setRole(f, 'unanchored', null);
      }
      continue;
    }

    if (f.restart && !f.full) {
      // Measurement broken by a partial fill: drop what we have and wait for a full fill.
      const members = [...pending, f];
      discarded.push({ closingId: f.id, closingAt: f.at, fillIds: members.map((m) => m.id), reason: 'restart' });
      members.forEach((m) => setRole(m, 'discarded', null));
      pending = [];
      anchored = false;
      continue;
    }

    pending.push(f);
    if (!f.full) continue;

    const members = pending;
    pending = [];
    const startAt = anchorAt;
    anchorAt = f.at;

    let reason: DiscardReason | null = null;
    if (f.restart) reason = 'restart';
    else if (members.some((m) => m.tripM == null)) reason = 'missing-distance';
    else if (members.reduce((s, m) => s + (m.tripM ?? 0), 0) <= 0) reason = 'no-distance';

    if (reason) {
      discarded.push({ closingId: f.id, closingAt: f.at, fillIds: members.map((m) => m.id), reason });
      members.forEach((m) => setRole(m, 'discarded', null));
      // A discarded full fill still leaves a full tank: it anchors the next interval.
      setRole(f, 'anchor', null);
      continue;
    }

    const interval = makeInterval(intervals.length, startAt, f, members, settings, petrol);
    intervals.push(interval);
    members.forEach((m) => setRole(m, m === f ? 'closing' : 'partial', f.id));
  }

  pending.forEach((m) => setRole(m, 'open', null));

  return { fills, petrol, intervals, discarded, fillInfo, openFillIds: pending.map((m) => m.id) };
}

function makeInterval(
  index: number,
  startAt: number,
  closing: LpgFill,
  members: LpgFill[],
  settings: Settings,
  petrol: PetrolPurchase[],
): Interval {
  let distanceM = 0;
  let volumeMl = 0;
  let lpgCostGr = 0;
  let hypoExact = 0n;
  let petrolPriceWeighted = 0n;
  for (const m of members) {
    const trip = m.tripM ?? 0;
    distanceM += trip;
    volumeMl += m.volumeMl;
    lpgCostGr += m.costGr;
    hypoExact += hypotheticalPetrolExact(trip, settings.refConsumptionMl100, m.petrolPriceMilli);
    petrolPriceWeighted += BigInt(trip) * BigInt(m.petrolPriceMilli);
  }
  const grossExact = hypoExact - exactFromGr(lpgCostGr);
  const petrolGr = petrol
    .filter((p) => p.at > startAt && p.at <= closing.at)
    .reduce((s, p) => s + p.costGr, 0);
  const hypoGr = roundExactToGr(hypoExact);
  return {
    index,
    id: closing.id,
    closingAt: closing.at,
    startAt,
    fillIds: members.map((m) => m.id),
    distanceM,
    volumeMl,
    lpgCostGr,
    hypoExact,
    hypoGr,
    grossExact,
    grossGr: roundExactToGr(grossExact),
    petrolGr,
    petrolPriceMilli: distanceM > 0 ? Number((petrolPriceWeighted + BigInt(distanceM) / 2n) / BigInt(distanceM)) : 0,
    lpgPriceMilli: ratio(lpgCostGr, volumeMl, 10_000),
    consumptionCl100: consumptionCl100(volumeMl, distanceM),
    lpgCostPer100Gr: per100Gr(lpgCostGr, distanceM),
    hypoPer100Gr: Number((hypoExact * 100_000n + BigInt(distanceM) * 500_000_000n) / (BigInt(distanceM) * 1_000_000_000n)),
    savingPctBp: signedRatio(grossExact, hypoExact, 10_000n),
  };
}

export type Totals = {
  measuredDistanceM: number;
  measuredVolumeMl: number;
  /** LPG cost of fills inside trusted intervals (the cost that buys the measured distance). */
  lpgCountedGr: number;
  /** Every LPG złoty ever paid, including anchors, open and discarded fills. */
  lpgCashGr: number;
  petrolGr: number;
  petrolVolumeMl: number;
  hypoExact: Exact;
  hypoGr: number;
  grossExact: Exact;
  grossGr: number;
  /** Fuel saving after petrol purchases: hypo - LPG (counted) - petrol. */
  netExact: Exact;
  netGr: number;
  installCostGr: number;
  remainingGr: number;
  /** net - install cost; negative while not paid back. */
  balanceGr: number;
  /** Basis points, not clamped (can be negative or > 10000). */
  progressBp: number;
  /** Clamped to [0, 10000] for visuals. */
  progressVisualBp: number;
  consumptionCl100: number | null;
  lpgCostPer100Gr: number | null;
  hypoPer100Gr: number | null;
  netPer100Gr: number | null;
  intervalCount: number;
  fillCount: number;
  petrolCount: number;
};

export function computeTotals(ledger: Ledger, settings: Settings): Totals {
  let distance = 0;
  let volume = 0;
  let lpgCounted = 0;
  let hypo = 0n;
  for (const iv of ledger.intervals) {
    distance += iv.distanceM;
    volume += iv.volumeMl;
    lpgCounted += iv.lpgCostGr;
    hypo += iv.hypoExact;
  }
  const lpgCash = ledger.fills.reduce((s, f) => s + f.costGr, 0);
  const petrolGr = ledger.petrol.reduce((s, p) => s + p.costGr, 0);
  const petrolVolumeMl = ledger.petrol.reduce((s, p) => s + (p.volumeMl ?? 0), 0);
  const grossExact = hypo - exactFromGr(lpgCounted);
  const netExact = grossExact - exactFromGr(petrolGr);
  const netGr = roundExactToGr(netExact);
  const install = settings.installCostGr;
  const progressBp = install > 0 ? signedRatio(netExact, exactFromGr(install), 10_000n) : 0;
  return {
    measuredDistanceM: distance,
    measuredVolumeMl: volume,
    lpgCountedGr: lpgCounted,
    lpgCashGr: lpgCash,
    petrolGr,
    petrolVolumeMl,
    hypoExact: hypo,
    hypoGr: roundExactToGr(hypo),
    grossExact,
    grossGr: roundExactToGr(grossExact),
    netExact,
    netGr,
    installCostGr: install,
    remainingGr: Math.max(0, install - netGr),
    balanceGr: netGr - install,
    progressBp,
    progressVisualBp: Math.min(10_000, Math.max(0, progressBp)),
    consumptionCl100: distance > 0 ? consumptionCl100(volume, distance) : null,
    lpgCostPer100Gr: distance > 0 ? per100Gr(lpgCounted, distance) : null,
    hypoPer100Gr: distance > 0 ? signedRatio(hypo * 100_000n, BigInt(distance) * 1_000_000_000n, 1n) : null,
    netPer100Gr: distance > 0 ? signedRatio(netExact * 100_000n, BigInt(distance) * 1_000_000_000n, 1n) : null,
    intervalCount: ledger.intervals.length,
    fillCount: ledger.fills.length,
    petrolCount: ledger.petrol.length,
  };
}

export type IntervalComparison = {
  previous: Interval | null;
  /** Distance-weighted average over all trusted intervals except this one. */
  othersConsumptionCl100: number | null;
  othersLpgPer100Gr: number | null;
  othersGrossPer100Gr: number | null;
};

export function compareInterval(ledger: Ledger, intervalId: string): IntervalComparison {
  const idx = ledger.intervals.findIndex((i) => i.id === intervalId);
  const previous = idx > 0 ? ledger.intervals[idx - 1] : null;
  const others = ledger.intervals.filter((i) => i.id !== intervalId);
  const d = others.reduce((s, i) => s + i.distanceM, 0);
  if (d <= 0) return { previous, othersConsumptionCl100: null, othersLpgPer100Gr: null, othersGrossPer100Gr: null };
  const v = others.reduce((s, i) => s + i.volumeMl, 0);
  const c = others.reduce((s, i) => s + i.lpgCostGr, 0);
  const g = others.reduce((s, i) => s + i.grossExact, 0n);
  return {
    previous,
    othersConsumptionCl100: consumptionCl100(v, d),
    othersLpgPer100Gr: per100Gr(c, d),
    othersGrossPer100Gr: signedRatio(g * 100_000n, BigInt(d) * 1_000_000_000n, 1n),
  };
}
