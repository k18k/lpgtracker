/**
 * Polish number and date formatting, done by hand so results are identical on
 * Hermes, in Jest and in every locale build.
 */

const NBSP = ' ';
const MINUS = '−';

/** Group integer digits with non-breaking spaces; Polish leaves 4-digit numbers ungrouped. */
function groupInt(digits: string): string {
  if (digits.length <= 4) return digits;
  return digits.replace(/\B(?=(\d{3})+(?!\d))/g, NBSP);
}

/**
 * Format an integer scaled by 10^scale with `decimals` fraction digits
 * (rounded half away from zero), decimal comma.
 */
export function fmtScaled(value: number, scale: number, decimals: number, opts: { sign?: boolean } = {}): string {
  let v = BigInt(Math.round(value));
  const neg = v < 0n;
  if (neg) v = -v;
  if (decimals < scale) {
    const d = 10n ** BigInt(scale - decimals);
    v = (v + d / 2n) / d;
  } else if (decimals > scale) {
    v = v * 10n ** BigInt(decimals - scale);
  }
  const s = v.toString().padStart(decimals + 1, '0');
  const int = groupInt(s.slice(0, s.length - decimals));
  const frac = decimals > 0 ? ',' + s.slice(s.length - decimals) : '';
  const isZero = v === 0n;
  const sign = neg && !isZero ? MINUS : opts.sign && !isZero ? '+' : '';
  return sign + int + frac;
}

export function fmtZl(gr: number, opts: { sign?: boolean; decimals?: 0 | 2 } = {}): string {
  return fmtScaled(gr, 2, opts.decimals ?? 2, opts) + NBSP + 'zł';
}

/** Amount without the currency, for large display numbers. */
export function fmtZlBare(gr: number, decimals: 0 | 2 = 2): string {
  return fmtScaled(gr, 2, decimals);
}

export function fmtPrice(milli: number): string {
  return fmtScaled(milli, 3, 2) + NBSP + 'zł/l';
}

/** Price with full stored precision when it is not a round grosz value. */
export function fmtPricePrecise(milli: number): string {
  return fmtScaled(milli, 3, milli % 10 === 0 ? 2 : 3) + NBSP + 'zł/l';
}

export function fmtLitres(ml: number, decimals = 2): string {
  return fmtScaled(ml, 3, decimals) + NBSP + 'l';
}

export function fmtKm(m: number, decimals = 0): string {
  return fmtScaled(m, 3, decimals) + NBSP + 'km';
}

/** Consumption given in hundredths of l/100 km. */
export function fmtConsumption(cl100: number): string {
  return fmtScaled(cl100, 2, 2) + NBSP + 'l/100' + NBSP + 'km';
}

export function fmtPercent(basisPoints: number, decimals = 1, opts: { sign?: boolean } = {}): string {
  return fmtScaled(basisPoints, 2, decimals, opts) + NBSP + '%';
}

/** Value already in user units (no scale), used by charts and estimates. */
export function fmtNumber(n: number, decimals = 0): string {
  return fmtScaled(Math.round(n * 10 ** decimals), decimals, decimals);
}

/** Integer -> plain editable string with decimal comma ("3,49"), trimming trailing zeros past `min`. */
export function toInputDecimal(value: number | null | undefined, scale: number, min = 0): string {
  if (value == null) return '';
  const s = String(Math.abs(value)).padStart(scale + 1, '0');
  const int = s.slice(0, s.length - scale);
  let frac = scale > 0 ? s.slice(s.length - scale) : '';
  while (frac.length > min && frac.endsWith('0')) frac = frac.slice(0, -1);
  return (value < 0 ? '-' : '') + int + (frac ? ',' + frac : '');
}

export const MONTHS_SHORT = ['sty', 'lut', 'mar', 'kwi', 'maj', 'cze', 'lip', 'sie', 'wrz', 'paź', 'lis', 'gru'];
export const MONTHS_LONG = [
  'styczeń', 'luty', 'marzec', 'kwiecień', 'maj', 'czerwiec',
  'lipiec', 'sierpień', 'wrzesień', 'październik', 'listopad', 'grudzień',
];
const MONTHS_GENITIVE = [
  'stycznia', 'lutego', 'marca', 'kwietnia', 'maja', 'czerwca',
  'lipca', 'sierpnia', 'września', 'października', 'listopada', 'grudnia',
];
const WEEKDAYS_SHORT = ['nd', 'pn', 'wt', 'śr', 'cz', 'pt', 'sb'];

const pad = (n: number) => String(n).padStart(2, '0');

export function fmtDate(ms: number, opts: { year?: boolean } = {}): string {
  const d = new Date(ms);
  const y = opts.year === false ? '' : ' ' + d.getFullYear();
  return `${d.getDate()} ${MONTHS_SHORT[d.getMonth()]}${y}`;
}

export function fmtDateLong(ms: number): string {
  const d = new Date(ms);
  return `${d.getDate()} ${MONTHS_GENITIVE[d.getMonth()]} ${d.getFullYear()}`;
}

export function fmtTime(ms: number): string {
  const d = new Date(ms);
  return `${pad(d.getHours())}:${pad(d.getMinutes())}`;
}

export function fmtDateTime(ms: number): string {
  const d = new Date(ms);
  return `${WEEKDAYS_SHORT[d.getDay()]}, ${fmtDate(ms)}, ${fmtTime(ms)}`;
}

export function fmtMonth(ms: number, opts: { long?: boolean } = {}): string {
  const d = new Date(ms);
  return opts.long ? `${MONTHS_LONG[d.getMonth()]} ${d.getFullYear()}` : `${MONTHS_SHORT[d.getMonth()]} ${String(d.getFullYear()).slice(2)}`;
}

/** Polish plural: 1 tankowanie, 2–4 tankowania, 5+ tankowań. */
export function plural(n: number, one: string, few: string, many: string): string {
  const abs = Math.abs(n);
  if (abs === 1) return one;
  const d = abs % 10;
  const dd = abs % 100;
  if (d >= 2 && d <= 4 && (dd < 12 || dd > 14)) return few;
  return many;
}
