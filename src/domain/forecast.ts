import { NANO_PER_GR } from './money';
import type { Interval, Ledger, Totals } from './ledger';
import type { Settings } from './types';

/**
 * Payback forecast. Rates are net fuel savings per kilometre:
 * (hypothetical petrol − LPG paid − petrol bought) / measured distance.
 * Estimates are floats on purpose: they are never stored or summed.
 */

export type Confidence = 'none' | 'low' | 'medium' | 'high';

export type Rate = {
  /** grosze saved per km, net of petrol purchases. */
  grPerKm: number;
  distanceKm: number;
  intervals: number;
};

export type Scenario = {
  grPerKm: number;
  /** null when the rate is zero or negative: payback is not reachable at this pace. */
  remainingKm: number | null;
};

export type Forecast = {
  paidBack: boolean;
  confidence: Confidence;
  all: Rate | null;
  recent: Rate | null;
  /** The rate used for the headline estimate. */
  basis: 'all' | 'recent';
  base: Scenario | null;
  optimistic: Scenario | null;
  pessimistic: Scenario | null;
  /** Average km driven per day over the measured span (for a rough month estimate). */
  kmPerDay: number | null;
  /** Months to payback at the base rate and km/day, only with enough history. */
  roughMonths: number | null;
  /** Projected extra net savings after driving N km at the base rate. */
  projections: { km: number; savingGr: number }[];
};

const exactToGr = (x: bigint) => Number(x) / Number(NANO_PER_GR);

function rateOf(intervals: Interval[], petrolGr: number): Rate | null {
  const distanceM = intervals.reduce((s, i) => s + i.distanceM, 0);
  if (distanceM <= 0) return null;
  const gross = exactToGr(intervals.reduce((s, i) => s + i.grossExact, 0n));
  return { grPerKm: (gross - petrolGr) / (distanceM / 1000), distanceKm: distanceM / 1000, intervals: intervals.length };
}

function scenario(remainingGr: number, grPerKm: number): Scenario {
  return { grPerKm, remainingKm: remainingGr > 0 && grPerKm > 0 ? remainingGr / grPerKm : remainingGr <= 0 ? 0 : null };
}

/** Distance-weighted quantile of per-interval net rates. */
function weightedQuantile(items: { v: number; w: number }[], q: number): number {
  const sorted = [...items].sort((a, b) => a.v - b.v);
  const total = sorted.reduce((s, x) => s + x.w, 0);
  let acc = 0;
  for (const x of sorted) {
    acc += x.w;
    if (acc >= total * q) return x.v;
  }
  return sorted[sorted.length - 1].v;
}

export function confidenceOf(intervals: number, distanceKm: number): Confidence {
  if (intervals === 0) return 'none';
  if (intervals < 3 || distanceKm < 1500) return 'low';
  if (intervals < 8 || distanceKm < 5000) return 'medium';
  return 'high';
}

export function buildForecast(
  ledger: Ledger,
  totals: Totals,
  settings: Settings,
  basis: 'all' | 'recent' = 'all',
): Forecast {
  const ivs = ledger.intervals;
  const remainingGr = totals.remainingGr;
  const paidBack = totals.netGr >= totals.installCostGr && totals.installCostGr > 0;

  // Whole history: every petrol purchase counts, also those outside measured intervals.
  const all =
    totals.measuredDistanceM > 0
      ? {
          grPerKm: exactToGr(totals.netExact) / (totals.measuredDistanceM / 1000),
          distanceKm: totals.measuredDistanceM / 1000,
          intervals: ivs.length,
        }
      : null;

  const n = Math.max(1, settings.recentWindow);
  const recentIvs = ivs.slice(-n);
  const recent = ivs.length > n ? rateOf(recentIvs, recentIvs.reduce((s, i) => s + i.petrolGr, 0)) : null;

  const chosen = basis === 'recent' && recent ? recent : all;
  const effectiveBasis = basis === 'recent' && recent ? 'recent' : 'all';
  const confidence = chosen ? confidenceOf(chosen.intervals, chosen.distanceKm) : 'none';

  let base: Scenario | null = null;
  let optimistic: Scenario | null = null;
  let pessimistic: Scenario | null = null;
  if (chosen) {
    base = scenario(remainingGr, chosen.grPerKm);
    const pool = effectiveBasis === 'recent' ? recentIvs : ivs;
    if (pool.length >= 3) {
      const items = pool.map((i) => ({
        v: (exactToGr(i.grossExact) - i.petrolGr) / (i.distanceM / 1000),
        w: i.distanceM,
      }));
      optimistic = scenario(remainingGr, Math.max(chosen.grPerKm, weightedQuantile(items, 0.75)));
      pessimistic = scenario(remainingGr, Math.min(chosen.grPerKm, weightedQuantile(items, 0.25)));
    }
  }

  let kmPerDay: number | null = null;
  let roughMonths: number | null = null;
  if (ivs.length > 0) {
    const days = (ivs[ivs.length - 1].closingAt - ivs[0].startAt) / 86_400_000;
    if (days >= 30) {
      kmPerDay = totals.measuredDistanceM / 1000 / days;
      if (base?.remainingKm != null && kmPerDay > 0 && confidence !== 'low') {
        roughMonths = base.remainingKm / kmPerDay / 30.44;
      }
    }
  }

  const projections = chosen
    ? [1000, 5000, 10000].map((km) => ({ km, savingGr: Math.round(km * chosen.grPerKm) }))
    : [];

  return { paidBack, confidence, all, recent, basis: effectiveBasis, base, optimistic, pessimistic, kmPerDay, roughMonths, projections };
}

export type SimulationInput = {
  lpgPriceMilli: number;
  petrolPriceMilli: number;
  /** Measured LPG consumption, hundredths of l/100 km. */
  lpgConsumptionCl100: number;
  refConsumptionMl100: number;
  /** Petrol bought per 100 km, grosze. */
  petrolPer100Gr: number;
  remainingGr: number;
};

export type SimulationResult = {
  lpgPer100Gr: number;
  petrolOnlyPer100Gr: number;
  netPer100Gr: number;
  remainingKm: number | null;
};

/** What-if model at given prices, using the owner's measured consumption and petrol habit. */
export function simulate(i: SimulationInput): SimulationResult {
  const lpgPer100Gr = (i.lpgConsumptionCl100 / 100) * (i.lpgPriceMilli / 10);
  const petrolOnlyPer100Gr = (i.refConsumptionMl100 / 1000) * (i.petrolPriceMilli / 10);
  const netPer100Gr = petrolOnlyPer100Gr - lpgPer100Gr - i.petrolPer100Gr;
  return {
    lpgPer100Gr,
    petrolOnlyPer100Gr,
    netPer100Gr,
    remainingKm: i.remainingGr <= 0 ? 0 : netPer100Gr > 0 ? (i.remainingGr / netPer100Gr) * 100 : null,
  };
}
