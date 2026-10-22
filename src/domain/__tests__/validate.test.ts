import { DEFAULT_SETTINGS } from '../types';
import { validateLpg, validatePetrol, type LpgDraft } from '../validate';

const base: LpgDraft = {
  at: Date.now(),
  tripM: 450_000,
  volumeMl: 40_000,
  costGr: 14_000,
  priceMilli: 3500,
  petrolPriceMilli: 6690,
  full: true,
  restart: false,
  isFirst: false,
};

const errors = (d: Partial<LpgDraft>) => validateLpg({ ...base, ...d }, DEFAULT_SETTINGS).filter((i) => i.level === 'error').map((i) => i.field);
const warnings = (d: Partial<LpgDraft>) => validateLpg({ ...base, ...d }, DEFAULT_SETTINGS).filter((i) => i.level === 'warning').map((i) => i.field);

describe('LPG form validation', () => {
  it('accepts a normal fill', () => {
    expect(validateLpg(base, DEFAULT_SETTINGS)).toEqual([]);
  });

  it('requires volume, amount and petrol price', () => {
    expect(errors({ volumeMl: null, costGr: 0, petrolPriceMilli: null })).toEqual(['volume', 'cost', 'petrolPrice']);
  });

  it('requires a trip distance except for the first fill or a restart', () => {
    expect(errors({ tripM: null })).toEqual(['trip']);
    expect(errors({ tripM: 0 })).toEqual(['trip']);
    expect(errors({ tripM: null, isFirst: true })).toEqual([]);
    expect(errors({ tripM: null, restart: true })).toEqual([]);
  });

  it('warns about a misplaced decimal separator and an overfilled tank', () => {
    expect(warnings({ priceMilli: 35_000 })).toContain('price');
    expect(warnings({ petrolPriceMilli: 669 })).toContain('petrolPrice');
    expect(warnings({ volumeMl: 75_000 })).toContain('volume');
    expect(warnings({ volumeMl: 64_000, tripM: 600_000 })).toEqual([]);
  });

  it('warns about implausible consumption (likely a missed entry)', () => {
    expect(warnings({ tripM: 1_500_000 })).toContain('trip');
    expect(warnings({ tripM: 100_000 })).toContain('trip');
  });

  it('warns about future dates', () => {
    expect(warnings({ at: Date.now() + 86_400_000 })).toContain('at');
  });
});

describe('petrol form validation', () => {
  it('requires only the amount', () => {
    expect(validatePetrol({ at: Date.now(), costGr: 3000, volumeMl: null, priceMilli: null })).toEqual([]);
    expect(validatePetrol({ at: Date.now(), costGr: null, volumeMl: 5000, priceMilli: 6690 })[0].field).toBe('cost');
  });
});
