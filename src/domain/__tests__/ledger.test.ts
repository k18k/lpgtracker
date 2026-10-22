import { buildLedger, compareInterval, computeTotals } from '../ledger';
import { dataset, day, fill, petrol } from './helpers';

/** Owner's reference case: 450 km, 40 l at 3,50, petrol 6,69, reference 8,3 l/100 km. */
function referenceCase(extraPetrol = false) {
  const anchor = fill({ id: 'a', day: 0, tripM: null, volumeMl: 38_000, costGr: 13_300 });
  const close = fill({ id: 'b', day: 7 });
  return dataset([anchor, close], extraPetrol ? [petrol({ id: 'pb', day: 3, costGr: 3000 })] : []);
}

describe('reference case from the brief', () => {
  it('computes the interval exactly', () => {
    const ledger = buildLedger(referenceCase());
    expect(ledger.intervals).toHaveLength(1);
    const iv = ledger.intervals[0];
    expect(iv.lpgCostGr).toBe(14_000); // 140,00 zł
    expect(iv.consumptionCl100).toBe(889); // 8,89 l/100 km
    expect(iv.lpgCostPer100Gr).toBe(3111); // 31,11 zł / 100 km
    expect(iv.hypoGr).toBe(24_987); // 249,87 zł
    expect(iv.grossGr).toBe(10_987); // 109,87 zł
    expect(iv.hypoPer100Gr).toBe(5553); // 55,527 -> 55,53 zł / 100 km
  });

  it('deducts petrol purchases without adding distance', () => {
    const data = referenceCase(true);
    const ledger = buildLedger(data);
    const t = computeTotals(ledger, data.settings);
    expect(t.grossGr).toBe(10_987);
    expect(t.petrolGr).toBe(3000);
    expect(t.netGr).toBe(7987); // 79,87 zł
    expect(t.measuredDistanceM).toBe(450_000);
    expect(ledger.intervals[0].petrolGr).toBe(3000);
  });

  it('does not count the anchor fill as an interval or as counted LPG cost', () => {
    const data = referenceCase();
    const t = computeTotals(buildLedger(data), data.settings);
    expect(t.lpgCountedGr).toBe(14_000);
    expect(t.lpgCashGr).toBe(27_300);
    expect(t.intervalCount).toBe(1);
  });
});

describe('payback', () => {
  it('handles no entries', () => {
    const data = dataset([]);
    const t = computeTotals(buildLedger(data), data.settings);
    expect(t.netGr).toBe(0);
    expect(t.remainingGr).toBe(430_000);
    expect(t.progressBp).toBe(0);
    expect(t.consumptionCl100).toBeNull();
  });

  it('keeps negative savings visible while clamping the visual progress', () => {
    const data = dataset([fill({ day: 0, tripM: null }), fill({ day: 5 })], [petrol({ day: 2, costGr: 50_000 })]);
    const t = computeTotals(buildLedger(data), data.settings);
    expect(t.netGr).toBe(10_987 - 50_000);
    expect(t.progressBp).toBeLessThan(0);
    expect(t.progressVisualBp).toBe(0);
    expect(t.remainingGr).toBe(430_000 + 50_000 - 10_987);
    expect(t.balanceGr).toBe(-(430_000 + 50_000 - 10_987));
  });

  it('goes past 100%', () => {
    const data = dataset([fill({ day: 0, tripM: null }), fill({ day: 5 })], [], { installCostGr: 5_000 });
    const t = computeTotals(buildLedger(data), data.settings);
    expect(t.progressBp).toBe(21_974);
    expect(t.progressVisualBp).toBe(10_000);
    expect(t.remainingGr).toBe(0);
    expect(t.balanceGr).toBe(5_987);
  });
});

describe('interval construction', () => {
  it('merges partial fills into the next full interval', () => {
    const data = dataset([
      fill({ id: 'a', day: 0, tripM: null }),
      fill({ id: 'p', day: 2, full: false, tripM: 200_000, volumeMl: 10_000, costGr: 3500 }),
      fill({ id: 'b', day: 4, tripM: 250_000, volumeMl: 30_000, costGr: 10_500 }),
    ]);
    const ledger = buildLedger(data);
    expect(ledger.intervals).toHaveLength(1);
    const iv = ledger.intervals[0];
    expect(iv.distanceM).toBe(450_000);
    expect(iv.volumeMl).toBe(40_000);
    expect(iv.lpgCostGr).toBe(14_000);
    expect(ledger.fillInfo.get('p')?.role).toBe('partial');
    expect(ledger.fillInfo.get('b')?.role).toBe('closing');
  });

  it('prices each segment with the petrol price recorded at that fill', () => {
    const data = dataset([
      fill({ day: 0, tripM: null }),
      fill({ day: 2, full: false, tripM: 100_000, petrolPriceMilli: 6000 }),
      fill({ day: 4, tripM: 100_000, petrolPriceMilli: 7000 }),
    ]);
    const iv = buildLedger(data).intervals[0];
    // 100 km * 8.3 l/100 * 6.00 + 100 km * 8.3 * 7.00 = 49.80 + 58.10
    expect(iv.hypoGr).toBe(10_790);
    expect(iv.petrolPriceMilli).toBe(6500);
  });

  it('never closes an interval from the first fill and leaves fills after the last full open', () => {
    const data = dataset([
      fill({ id: 'u', day: 0, full: false, tripM: null }),
      fill({ id: 'a', day: 1, tripM: 123_000 }),
      fill({ id: 'o', day: 3, full: false, tripM: 100_000 }),
    ]);
    const ledger = buildLedger(data);
    expect(ledger.intervals).toHaveLength(0);
    expect(ledger.fillInfo.get('u')?.role).toBe('unanchored');
    expect(ledger.fillInfo.get('a')?.role).toBe('anchor');
    expect(ledger.fillInfo.get('o')?.role).toBe('open');
    expect(ledger.openFillIds).toEqual(['o']);
  });

  it('discards an interval closed by a restart and re-anchors there', () => {
    const data = dataset([
      fill({ id: 'a', day: 0, tripM: null }),
      fill({ id: 'r', day: 5, restart: true, tripM: 900_000 }),
      fill({ id: 'c', day: 9 }),
    ]);
    const ledger = buildLedger(data);
    expect(ledger.discarded).toEqual([expect.objectContaining({ closingId: 'r', reason: 'restart' })]);
    expect(ledger.fillInfo.get('r')?.role).toBe('anchor');
    expect(ledger.intervals.map((i) => i.id)).toEqual(['c']);
  });

  it('discards an interval with an unknown trip distance', () => {
    const data = dataset([
      fill({ day: 0, tripM: null }),
      fill({ id: 'x', day: 2, full: false, tripM: null }),
      fill({ id: 'y', day: 4 }),
    ]);
    const ledger = buildLedger(data);
    expect(ledger.intervals).toHaveLength(0);
    expect(ledger.discarded[0].reason).toBe('missing-distance');
    expect(ledger.fillInfo.get('x')?.role).toBe('discarded');
  });

  it('a partial fill marked as restart drops the open interval until the next full fill', () => {
    const data = dataset([
      fill({ day: 0, tripM: null }),
      fill({ id: 'pr', day: 2, full: false, restart: true }),
      fill({ id: 'n', day: 4 }),
      fill({ id: 'm', day: 8 }),
    ]);
    const ledger = buildLedger(data);
    expect(ledger.fillInfo.get('pr')?.role).toBe('discarded');
    expect(ledger.fillInfo.get('n')?.role).toBe('anchor');
    expect(ledger.intervals.map((i) => i.id)).toEqual(['m']);
  });

  it('orders entries chronologically regardless of input order (out-of-order logging)', () => {
    const a = fill({ id: 'a', day: 0, tripM: null });
    const b = fill({ id: 'b', day: 5 });
    const c = fill({ id: 'c', day: 10, tripM: 300_000, volumeMl: 25_000, costGr: 8750 });
    const inOrder = buildLedger(dataset([a, b, c]));
    const shuffled = buildLedger(dataset([c, a, b]));
    expect(shuffled.intervals.map((i) => [i.id, i.grossGr])).toEqual(inOrder.intervals.map((i) => [i.id, i.grossGr]));
  });

  it('inserting a forgotten fill later rebuilds intervals', () => {
    const a = fill({ id: 'a', day: 0, tripM: null });
    const c = fill({ id: 'c', day: 10, tripM: 400_000 });
    const before = buildLedger(dataset([a, c]));
    expect(before.intervals[0].distanceM).toBe(400_000);
    const b = fill({ id: 'b', day: 5, tripM: 350_000 });
    const after = buildLedger(dataset([a, c, b]));
    expect(after.intervals.map((i) => i.id)).toEqual(['b', 'c']);
  });

  it('recalculates history when the reference consumption changes, keeping historic prices', () => {
    const fills = [fill({ day: 0, tripM: null }), fill({ day: 5, petrolPriceMilli: 6000 })];
    const low = buildLedger(dataset(fills, [], { refConsumptionMl100: 7000 })).intervals[0];
    const high = buildLedger(dataset(fills, [], { refConsumptionMl100: 9000 })).intervals[0];
    expect(low.hypoGr).toBe(18_900); // 450 * 0.07 * 6.00
    expect(high.hypoGr).toBe(24_300);
    expect(low.petrolPriceMilli).toBe(6000);
  });

  it('sums totals exactly without per-interval rounding drift', () => {
    // 3 intervals of 333 km at 6,69: each hypo = 184,90893 zł -> rounded 184,91 each (554,73),
    // exact total 554,72679 -> 554,73. Use a case where they differ:
    const fills = [fill({ day: 0, tripM: null })];
    for (let i = 1; i <= 3; i++) fills.push(fill({ day: i * 3, tripM: 100_100, volumeMl: 9000, costGr: 3150, petrolPriceMilli: 6695 }));
    const data = dataset(fills);
    const ledger = buildLedger(data);
    const t = computeTotals(ledger, data.settings);
    // per interval: 100.1 km * 8.3 * 6.695 / 100 = 55.6240685 zł
    expect(ledger.intervals[0].hypoGr).toBe(5562);
    expect(ledger.intervals.reduce((s, i) => s + i.hypoGr, 0)).toBe(16_686);
    expect(t.hypoGr).toBe(16_687); // 166.8722055 zł, rounded once
  });

  it('compares with the previous interval and the weighted average of others', () => {
    const data = dataset([
      fill({ day: 0, tripM: null }),
      fill({ id: 'b', day: 5, tripM: 400_000, volumeMl: 36_000 }),
      fill({ id: 'c', day: 10, tripM: 500_000, volumeMl: 40_000 }),
      fill({ id: 'd', day: 15, tripM: 450_000, volumeMl: 40_000 }),
    ]);
    const ledger = buildLedger(data);
    const cmp = compareInterval(ledger, 'd');
    expect(cmp.previous?.id).toBe('c');
    // (36 + 40) l / (400 + 500) km = 8,444 -> 844
    expect(cmp.othersConsumptionCl100).toBe(844);
  });

  it('attributes petrol to the interval window it falls in', () => {
    const data = dataset(
      [fill({ day: 0, tripM: null }), fill({ id: 'b', day: 5 }), fill({ id: 'c', day: 10 })],
      [petrol({ day: -3, costGr: 1000 }), petrol({ day: 7, costGr: 2000 }), petrol({ day: 12, costGr: 4000 })],
    );
    const ledger = buildLedger(data);
    expect(ledger.intervals.map((i) => i.petrolGr)).toEqual([0, 2000]);
    const t = computeTotals(ledger, data.settings);
    expect(t.petrolGr).toBe(7000); // cash model: every purchase counts
  });

  it('handles zero distance safely', () => {
    const data = dataset([fill({ day: 0, tripM: null }), fill({ day: 1, tripM: 0 })]);
    const ledger = buildLedger(data);
    expect(ledger.intervals).toHaveLength(0);
    expect(ledger.discarded[0].reason).toBe('no-distance');
    expect(computeTotals(ledger, data.settings).consumptionCl100).toBeNull();
  });

  it('keeps per-entry serial numbers chronological', () => {
    const data = dataset([fill({ id: 'z', day: 9 }), fill({ id: 'y', day: 1, tripM: null })]);
    const ledger = buildLedger(data);
    expect(ledger.fillInfo.get('y')?.serial).toBe(1);
    expect(ledger.fillInfo.get('z')?.serial).toBe(2);
  });
});

it('day helper sanity', () => {
  expect(day(1) - day(0)).toBe(86_400_000);
});
