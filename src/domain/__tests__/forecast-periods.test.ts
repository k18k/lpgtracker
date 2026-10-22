import { buildForecast, confidenceOf, simulate } from '../forecast';
import { buildLedger, computeTotals } from '../ledger';
import { bestAndWorst, changeBp, cumulativeSeries, milestones, monthlyBuckets, periodStats, resolveRange } from '../periods';
import { dataset, day, fill, petrol } from './helpers';

function history(n: number, opts: { petrolEvery?: number } = {}) {
  const fills = [fill({ day: 0, tripM: null })];
  const pb = [];
  for (let i = 1; i <= n; i++) {
    fills.push(fill({ id: `i${i}`, day: i * 7 }));
    if (opts.petrolEvery && i % opts.petrolEvery === 0) pb.push(petrol({ day: i * 7 - 2, costGr: 3000 }));
  }
  return dataset(fills, pb);
}

function forecastOf(data: ReturnType<typeof history>, basis: 'all' | 'recent' = 'all') {
  const ledger = buildLedger(data);
  const totals = computeTotals(ledger, data.settings);
  return { ledger, totals, f: buildForecast(ledger, totals, data.settings, basis) };
}

describe('forecast', () => {
  it('reports no forecast without measured intervals', () => {
    const { f } = forecastOf(dataset([fill({ day: 0, tripM: null })]));
    expect(f.confidence).toBe('none');
    expect(f.base).toBeNull();
    expect(f.projections).toEqual([]);
  });

  it('marks little data as low confidence', () => {
    const { f } = forecastOf(history(1));
    expect(f.confidence).toBe('low');
    // 109.87 zł per 450 km = 24.415 gr/km; 4300 - 109.87 = 4190.13 zł
    expect(f.base?.grPerKm).toBeCloseTo(24.415, 2);
    expect(f.base?.remainingKm).toBeCloseTo(419_013 / 24.4156, -1);
    expect(f.optimistic).toBeNull();
  });

  it('uses net savings per km including petrol purchases', () => {
    const { f, totals } = forecastOf(history(6, { petrolEvery: 2 }));
    expect(totals.petrolGr).toBe(9000);
    const expected = (6 * 10_987.15 - 9000) / (6 * 450);
    expect(f.all?.grPerKm).toBeCloseTo(expected, 3);
    expect(f.confidence).toBe('medium');
  });

  it('compares recent intervals with the whole history', () => {
    const data = history(8);
    // make the last intervals cheaper (better) -> recent rate higher
    data.fills.slice(-3).forEach((f) => (f.costGr = 10_000));
    const { f } = forecastOf(data, 'recent');
    expect(f.basis).toBe('recent');
    expect(f.recent!.grPerKm).toBeGreaterThan(f.all!.grPerKm);
    expect(f.optimistic!.grPerKm).toBeGreaterThanOrEqual(f.base!.grPerKm);
    expect(f.pessimistic!.grPerKm).toBeLessThanOrEqual(f.base!.grPerKm);
  });

  it('falls back to whole history when there are not enough intervals for "recent"', () => {
    const { f } = forecastOf(history(3), 'recent');
    expect(f.recent).toBeNull();
    expect(f.basis).toBe('all');
  });

  it('guards zero and negative saving rates', () => {
    const data = history(2);
    data.petrol.push(petrol({ day: 3, costGr: 100_000 }));
    const { f } = forecastOf(data);
    expect(f.base!.grPerKm).toBeLessThan(0);
    expect(f.base!.remainingKm).toBeNull();
  });

  it('reports zero remaining km once paid back', () => {
    const data = history(3);
    data.settings.installCostGr = 10_000;
    const { f } = forecastOf(data);
    expect(f.paidBack).toBe(true);
    expect(f.base!.remainingKm).toBe(0);
  });

  it('projects future savings', () => {
    const { f } = forecastOf(history(1));
    expect(f.projections.map((p) => p.km)).toEqual([1000, 5000, 10_000]);
    expect(f.projections[0].savingGr).toBe(Math.round(1000 * (10_987.15 / 450)));
  });

  it('confidence thresholds', () => {
    expect(confidenceOf(0, 0)).toBe('none');
    expect(confidenceOf(2, 5000)).toBe('low');
    expect(confidenceOf(5, 1000)).toBe('low');
    expect(confidenceOf(5, 3000)).toBe('medium');
    expect(confidenceOf(10, 6000)).toBe('high');
  });

  it('simulates other prices', () => {
    const r = simulate({ lpgPriceMilli: 3500, petrolPriceMilli: 6690, lpgConsumptionCl100: 889, refConsumptionMl100: 8300, petrolPer100Gr: 0, remainingGr: 430_000 });
    expect(r.lpgPer100Gr).toBeCloseTo(3111.5, 1);
    expect(r.petrolOnlyPer100Gr).toBeCloseTo(5552.7, 1);
    expect(r.remainingKm).toBeCloseTo((430_000 / (5552.7 - 3111.5)) * 100, -1);
    expect(simulate({ lpgPriceMilli: 9000, petrolPriceMilli: 6000, lpgConsumptionCl100: 900, refConsumptionMl100: 8300, petrolPer100Gr: 0, remainingGr: 1 }).remainingKm).toBeNull();
  });
});

describe('periods', () => {
  const now = new Date(2026, 4, 20, 10, 0).getTime(); // 20 May 2026

  it('resolves presets with comparable previous ranges', () => {
    const r7 = resolveRange('7d', now);
    expect(r7.range!.end - r7.range!.start).toBe(7 * 86_400_000);
    expect(r7.previous!.end).toBe(r7.range!.start);
    const month = resolveRange('month', now);
    expect(new Date(month.range!.start).getDate()).toBe(1);
    expect(new Date(month.previous!.start).getMonth()).toBe(3);
    expect(new Date(month.previous!.end).getDate()).toBe(21); // 1–20 April
    const prev = resolveRange('prevMonth', now);
    expect(new Date(prev.range!.start).getMonth()).toBe(3);
    expect(resolveRange('all', now).range).toBeNull();
    const custom = resolveRange('custom', now, { start: new Date(2026, 4, 10).getTime(), end: new Date(2026, 4, 1).getTime() });
    expect(new Date(custom.range!.start).getDate()).toBe(1);
    expect(new Date(custom.range!.end).getDate()).toBe(11);
  });

  it('attributes intervals by closing date and petrol by purchase date', () => {
    const data = dataset(
      [fill({ day: 0, tripM: null }), fill({ id: 'b', day: 10 }), fill({ id: 'c', day: 20, tripM: 300_000, volumeMl: 30_000 })],
      [petrol({ day: 15, costGr: 2500 }), petrol({ day: 25, costGr: 1000 })],
    );
    const ledger = buildLedger(data);
    const s = periodStats(ledger, { start: day(12), end: day(30) });
    expect(s.intervals.map((i) => i.id)).toEqual(['c']);
    expect(s.petrolGr).toBe(3500);
    expect(s.distanceM).toBe(300_000);
    expect(s.consumptionCl100).toBe(1000);
    expect(s.lpgCashGr).toBe(14_000);
  });

  it('uses weighted average consumption, not the mean of intervals', () => {
    const data = dataset([
      fill({ day: 0, tripM: null }),
      fill({ day: 5, tripM: 100_000, volumeMl: 12_000 }), // 12 l/100
      fill({ day: 10, tripM: 900_000, volumeMl: 72_000 }), // 8 l/100
    ]);
    const s = periodStats(buildLedger(data), null);
    expect(s.consumptionCl100).toBe(840); // 84 l / 1000 km, not (12+8)/2 = 10
    expect(s.minConsumptionCl100).toBe(800);
    expect(s.maxConsumptionCl100).toBe(1200);
  });

  it('returns empty stats for a period without events', () => {
    const data = history(2);
    const s = periodStats(buildLedger(data), { start: day(100), end: day(130) });
    expect(s.empty).toBe(true);
    expect(s.netGr).toBe(0);
    expect(s.consumptionCl100).toBeNull();
    expect(s.costPer100Gr).toBeNull();
  });

  it('builds monthly buckets including empty months', () => {
    const data = dataset([
      fill({ at: new Date(2026, 0, 5).getTime(), tripM: null }),
      fill({ at: new Date(2026, 3, 5).getTime() }),
    ]);
    const buckets = monthlyBuckets(buildLedger(data), null, now);
    expect(buckets).toHaveLength(4);
    expect(buckets[1].stats.empty).toBe(true);
    expect(buckets[3].stats.grossGr).toBe(10_987);
  });

  it('builds the cumulative series and milestones', () => {
    const data = history(2);
    data.petrol.push(petrol({ day: 3, costGr: 3000 }));
    const series = cumulativeSeries(buildLedger(data));
    expect(series[0].netGr).toBe(0);
    expect(series.map((p) => p.kind)).toEqual(['start', 'petrol', 'interval', 'interval']);
    expect(series[series.length - 1].netGr).toBe(2 * 10_987 - 3000 + 0); // exact sum rounds the same here
    const ms = milestones(series, 430_000);
    // after day 7 the balance is 109,87 − 30 = 79,87 zł; 100 zł is crossed on day 14
    expect(ms[0]).toEqual(expect.objectContaining({ thresholdGr: 10_000, reachedAt: day(14) }));
    expect(ms.find((m) => m.thresholdGr === 430_000)?.reachedAt).toBeNull();
  });

  it('finds best and worst intervals', () => {
    const data = dataset([
      fill({ day: 0, tripM: null }),
      fill({ id: 'good', day: 5, costGr: 10_000 }),
      fill({ id: 'bad', day: 10, costGr: 20_000 }),
    ]);
    const { best, worst } = bestAndWorst(buildLedger(data));
    expect(best?.id).toBe('good');
    expect(worst?.id).toBe('bad');
  });

  it('computes relative change', () => {
    expect(changeBp(150, 100)).toBe(5000);
    expect(changeBp(-50, -100)).toBe(5000);
    expect(changeBp(10, 0)).toBeNull();
    expect(changeBp(null, 5)).toBeNull();
  });
});
