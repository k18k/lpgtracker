import { exportCsv, isoLocal, parseCsv, parseIso, planImport, tokenize } from '../csv';
import { buildLedger, computeTotals } from '../ledger';
import { dataset, day, fill, petrol } from './helpers';

function sample() {
  return dataset(
    [
      fill({ id: 'a', day: 0, tripM: null, note: 'Start, pełny bak' }),
      fill({ id: 'b', day: 5, note: 'Trasa „Kraków–Zakopane”, korki\nwiele "cudzysłowów"', odometerKm: 182_345 }),
      fill({ id: 'c', day: 9, full: false, tripM: 123_400, volumeMl: 12_345, costGr: 4321, priceMilli: 3499 }),
      fill({ id: 'd', day: 12, restart: true }),
    ],
    [petrol({ id: 'p1', day: 3, costGr: 3000, volumeMl: 4_480, priceMilli: 6690, note: 'Orlen; zimny start' }), petrol({ id: 'p2', day: 8, costGr: 5000 })],
    { carName: 'Mini Cooper R50 „Zielony”', installDate: day(-30), refConsumptionMl100: 8350, lastLpgPriceMilli: 3499 },
  );
}

describe('CSV export/import', () => {
  it('round-trips every record and setting exactly', () => {
    const data = sample();
    const csv = exportCsv(data, day(20));
    expect(csv.startsWith('﻿record,id,datetime')).toBe(true);
    const parsed = parseCsv(csv);
    expect(parsed.errors).toEqual([]);
    expect(parsed.ok).toBe(true);
    expect(parsed.version).toBe(1);
    expect(parsed.fills).toEqual(data.fills);
    expect(parsed.petrol).toEqual(data.petrol);
    expect(parsed.settings).toEqual(
      expect.objectContaining({ carName: data.settings.carName, installDate: day(-30), refConsumptionMl100: 8350, installCostGr: 430_000, lastLpgPriceMilli: 3499 }),
    );
  });

  it('reproduces the same results after import', () => {
    const data = sample();
    const parsed = parseCsv(exportCsv(data));
    const plan = planImport(dataset([]), parsed, 'replace');
    const a = computeTotals(buildLedger(data), data.settings);
    const b = computeTotals(buildLedger(plan.result), plan.result.settings);
    expect(b.netGr).toBe(a.netGr);
    expect(b.hypoExact).toBe(a.hypoExact);
    expect(b.intervalCount).toBe(a.intervalCount);
  });

  it('quotes commas, quotes and newlines and keeps Polish characters', () => {
    const csv = exportCsv(sample());
    expect(csv).toContain('"Trasa „Kraków–Zakopane”, korki\nwiele ""cudzysłowów"""');
    expect(csv).toContain('"Orlen; zimny start"');
    const rows = tokenize(csv.slice(1), ',');
    const b = rows.find((r) => r.fields[1] === 'b')!;
    expect(b.fields[11]).toBe('Trasa „Kraków–Zakopane”, korki\nwiele "cudzysłowów"');
  });

  it('accepts semicolon files with decimal commas (spreadsheet edited)', () => {
    const text = [
      'record;id;datetime;amount_pln;litres;price_pln_per_l;trip_km;full_tank;restart;petrol_price_pln_per_l;note',
      'lpg;x1;2026-03-01T10:00:00+01:00;140,00;40,000;3,50;;true;false;6,69;"Pierwszy; pełny"',
      'lpg;x2;2026-03-08T10:00:00+01:00;140,00;40,000;3,50;450,5;tak;nie;6,69;',
      'petrol;y1;2026-03-05;30,00;;;;;;;',
    ].join('\n');
    const parsed = parseCsv(text);
    expect(parsed.errors).toEqual([]);
    expect(parsed.fills[1].tripM).toBe(450_500);
    expect(parsed.fills[0].note).toBe('Pierwszy; pełny');
    expect(parsed.petrol[0].costGr).toBe(3000);
    expect(parsed.warnings.some((w) => w.includes('lpgtracker-csv'))).toBe(true);
  });

  it('rejects invalid files with readable errors', () => {
    expect(parseCsv('').errors[0]).toMatch(/pusty/);
    expect(parseCsv('a,b,c\n1,2,3').errors[0]).toMatch(/nie jest plik/);
    const bad = parseCsv(
      'record,id,datetime,amount_pln,litres,petrol_price_pln_per_l,full_tank,restart\n' +
        'lpg,1,nie-data,140,40,6.69,true,false\n' +
        'lpg,2,2026-01-01T10:00:00Z,abc,40,6.69,true,false\n' +
        'lpg,3,2026-01-01T10:00:00Z,140,0,6.69,true,false\n' +
        'lpg,3,2026-01-02T10:00:00Z,140,40,6.69,true,false\n' +
        'lpg,4,2026-01-02T10:00:00Z,140,40,6.69,może,false\n',
    );
    expect(bad.ok).toBe(false);
    expect(bad.errors.join('\n')).toMatch(/Wiersz 2: niepoprawna data/);
    expect(bad.errors.join('\n')).toMatch(/Wiersz 3: niepoprawna liczba/);
    expect(bad.errors.join('\n')).toMatch(/Wiersz 4: liczba litrów/);
    expect(bad.errors.join('\n')).toMatch(/Wiersz 5: identyfikator 3/);
    expect(bad.errors.join('\n')).toMatch(/Wiersz 6: kolumny full_tank/);
  });

  it('refuses files from a newer format version', () => {
    const parsed = parseCsv('record,id,key,value\nmeta,,format,lpgtracker-csv\nmeta,,version,99\n');
    expect(parsed.ok).toBe(false);
  });

  it('parses ISO timestamps with offsets and local ones', () => {
    expect(parseIso('2026-10-21T14:32:00.000+02:00')).toBe(Date.UTC(2026, 9, 21, 12, 32));
    expect(parseIso('2026-10-21T12:32:00Z')).toBe(Date.UTC(2026, 9, 21, 12, 32));
    expect(parseIso('2026-10-21')).toBe(new Date(2026, 9, 21).getTime());
    expect(parseIso('2026-13-01')).toBeNull();
    const t = new Date(2026, 6, 1, 8, 5, 3, 7).getTime();
    expect(parseIso(isoLocal(t))).toBe(t);
  });
});

describe('import planning', () => {
  it('merges: adds new, skips identical, newer version wins, flags probable duplicates', () => {
    const existing = sample();
    const incoming = parseCsv(exportCsv(existing));
    // newer edit of b
    const b = incoming.fills.find((f) => f.id === 'b')!;
    b.note = 'poprawione';
    b.updatedAt += 1000;
    // older edit of c must not override
    const c = incoming.fills.find((f) => f.id === 'c')!;
    c.note = 'stare';
    c.updatedAt -= 1000;
    // same fill as d under a different id (e.g. typed on two phones)
    incoming.fills.push({ ...existing.fills[3], id: 'dup' });
    // genuinely new
    incoming.petrol.push(petrol({ id: 'p3', day: 30, costGr: 2000 }));

    const plan = planImport(existing, incoming, 'merge');
    expect(plan.added).toBe(1);
    expect(plan.updated).toBe(1);
    expect(plan.keptExisting).toBe(1);
    expect(plan.probableDuplicates).toBe(1);
    expect(plan.identical).toBe(existing.fills.length + existing.petrol.length - 2);
    expect(plan.result.fills.find((f) => f.id === 'b')?.note).toBe('poprawione');
    expect(plan.result.fills.find((f) => f.id === 'c')?.note).toBe('');
    expect(plan.result.petrol).toHaveLength(3);
  });

  it('replace swaps everything but keeps the device backup folder', () => {
    const existing = sample();
    existing.settings.backupDirUri = 'content://folder';
    const incoming = parseCsv(exportCsv(dataset([fill({ id: 'z', day: 1, tripM: null })])));
    const plan = planImport(existing, incoming, 'replace');
    expect(plan.result.fills.map((f) => f.id)).toEqual(['z']);
    expect(plan.result.petrol).toEqual([]);
    expect(plan.removed).toBe(6);
    expect(plan.result.settings.backupDirUri).toBe('content://folder');
    expect(plan.result.settings.onboarded).toBe(true);
  });

  it('importing the same file twice changes nothing', () => {
    const existing = sample();
    const plan = planImport(existing, parseCsv(exportCsv(existing)), 'merge');
    expect(plan.added + plan.updated + plan.probableDuplicates).toBe(0);
    expect(plan.result.fills).toHaveLength(existing.fills.length);
  });
});

describe('documented example (docs/CSV_FORMAT.md)', () => {
  it('parses and reproduces the documented results', () => {
    // eslint-disable-next-line @typescript-eslint/no-require-imports
    const md: string = require('fs').readFileSync('docs/CSV_FORMAT.md', 'utf8');
    const csv = md.split('```csv\n')[1].split('```')[0];
    const parsed = parseCsv(csv);
    expect(parsed.errors).toEqual([]);
    const plan = planImport(dataset([]), parsed, 'replace');
    const ledger = buildLedger(plan.result);
    const t = computeTotals(ledger, plan.result.settings);
    expect(ledger.intervals[0].consumptionCl100).toBe(889);
    expect(ledger.intervals[0].hypoGr).toBe(24_987);
    expect(t.grossGr).toBe(10_987);
    expect(t.netGr).toBe(7987);
  });
});
