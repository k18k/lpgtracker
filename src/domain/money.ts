/**
 * Exact money arithmetic.
 *
 * Hypothetical petrol cost = metres × ml/100km × milli-zł/l, which is an integer in
 * units of 1e-9 grosz ("nano-grosze"). Totals are summed in that exact unit and
 * rounded to whole grosze only once, at the edge (display, per-entry results).
 */

export const NANO_PER_GR = 1_000_000_000n;

/** Exact amount in nano-grosze. */
export type Exact = bigint;

export function exactFromGr(gr: number): Exact {
  return BigInt(gr) * NANO_PER_GR;
}

export function hypotheticalPetrolExact(distanceM: number, refMl100: number, petrolPriceMilli: number): Exact {
  return BigInt(distanceM) * BigInt(refMl100) * BigInt(petrolPriceMilli);
}

/** Divide and round half away from zero. */
export function divRound(n: bigint, d: bigint): bigint {
  if (d === 0n) throw new Error('division by zero');
  const neg = n < 0n !== d < 0n;
  const an = n < 0n ? -n : n;
  const ad = d < 0n ? -d : d;
  const q = (an + ad / 2n) / ad;
  return neg ? -q : q;
}

export function roundExactToGr(x: Exact): number {
  return Number(divRound(x, NANO_PER_GR));
}

export function sumExact(xs: Iterable<Exact>): Exact {
  let s = 0n;
  for (const x of xs) s += x;
  return s;
}

/** Amount paid for `volumeMl` at `priceMilli`, rounded to grosze like a pump does. */
export function costFromPrice(volumeMl: number, priceMilli: number): number {
  return Number(divRound(BigInt(volumeMl) * BigInt(priceMilli), 10_000n));
}

/** Unit price in milli-zł/l from a paid amount and volume. */
export function priceFromCost(costGr: number, volumeMl: number): number | null {
  if (volumeMl <= 0) return null;
  return Number(divRound(BigInt(costGr) * 10_000n, BigInt(volumeMl)));
}

/**
 * Parse a user-typed decimal ("3,49", "3.49", "1 234,5") into an integer scaled by
 * 10^scale. Returns null for anything that is not a plain non-negative decimal.
 * Digits beyond `scale` are rounded half up.
 */
export function parseDecimal(input: string, scale: number): number | null {
  const s = input.replace(/[\s  ]/g, '').replace(',', '.');
  if (!/^\d*\.?\d*$/.test(s) || s === '' || s === '.') return null;
  const [intPart = '', frac = ''] = s.split('.');
  const padded = (frac + '0'.repeat(scale + 1)).slice(0, scale + 1);
  const whole = BigInt((intPart || '0') + padded.slice(0, scale));
  const roundDigit = Number(padded[scale]);
  const v = whole + (roundDigit >= 5 ? 1n : 0n);
  if (v > BigInt(Number.MAX_SAFE_INTEGER)) return null;
  return Number(v);
}

/** Integer scaled by 10^scale -> plain "123.450" string (dot, no grouping). Used by CSV. */
export function toPlainDecimal(value: number, scale: number): string {
  const neg = value < 0;
  const digits = String(Math.abs(value)).padStart(scale + 1, '0');
  const int = digits.slice(0, digits.length - scale);
  const frac = digits.slice(digits.length - scale);
  return (neg ? '-' : '') + int + (scale > 0 ? '.' + frac : '');
}
