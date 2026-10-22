import { consumptionCl100 } from './ledger';
import type { Settings } from './types';

export type Issue = { field: string; message: string; level: 'error' | 'warning' };

export type LpgDraft = {
  at: number;
  tripM: number | null;
  volumeMl: number | null;
  costGr: number | null;
  priceMilli: number | null;
  petrolPriceMilli: number | null;
  full: boolean;
  restart: boolean;
  /** True when this will be the first LPG entry (it only starts measurement). */
  isFirst: boolean;
};

export function validateLpg(d: LpgDraft, settings: Settings, now = Date.now()): Issue[] {
  const out: Issue[] = [];
  const err = (field: string, message: string) => out.push({ field, message, level: 'error' });
  const warn = (field: string, message: string) => out.push({ field, message, level: 'warning' });

  if (d.volumeMl == null || d.volumeMl <= 0) err('volume', 'Podaj, ile litrów LPG zatankowałeś.');
  if (d.costGr == null || d.costGr <= 0) err('cost', 'Podaj cenę za litr albo kwotę tankowania.');
  if (d.petrolPriceMilli == null || d.petrolPriceMilli <= 0) err('petrolPrice', 'Podaj aktualną cenę benzyny, bez niej nie policzę oszczędności.');
  if (!d.isFirst && !d.restart && (d.tripM == null || d.tripM <= 0)) {
    err('trip', 'Podaj dystans z licznika podróży albo zaznacz, że pomiar zaczyna się od nowa.');
  }
  if (d.at > now + 5 * 60_000) warn('at', 'Data jest w przyszłości.');

  if (d.priceMilli != null && d.priceMilli > 0 && (d.priceMilli < 1500 || d.priceMilli > 6000)) {
    warn('price', 'Nietypowa cena LPG. Sprawdź przecinek.');
  }
  if (d.petrolPriceMilli != null && d.petrolPriceMilli > 0 && (d.petrolPriceMilli < 3500 || d.petrolPriceMilli > 12000)) {
    warn('petrolPrice', 'Nietypowa cena benzyny. Sprawdź przecinek.');
  }
  if (d.volumeMl && settings.tankCapacityMl) {
    const usable = Math.round((settings.tankCapacityMl * settings.tankFillPct) / 100);
    if (d.volumeMl > usable * 1.08) {
      warn('volume', `To więcej, niż mieści zbiornik (ok. ${Math.round(usable / 1000)} l przy ${settings.tankFillPct}%).`);
    }
  }
  if (d.full && !d.isFirst && !d.restart && d.tripM && d.volumeMl && d.tripM >= 20_000) {
    const c = consumptionCl100(d.volumeMl, d.tripM);
    if (c < 400) warn('trip', 'Wychodzi bardzo niskie spalanie. Czy poprzednie tankowanie było wpisane?');
    if (c > 2500) warn('trip', 'Wychodzi bardzo wysokie spalanie. Sprawdź dystans.');
  }
  return out;
}

export type PetrolDraft = { at: number; costGr: number | null; volumeMl: number | null; priceMilli: number | null };

export function validatePetrol(d: PetrolDraft, now = Date.now()): Issue[] {
  const out: Issue[] = [];
  if (d.costGr == null || d.costGr <= 0) out.push({ field: 'cost', message: 'Podaj kwotę zakupu.', level: 'error' });
  if (d.at > now + 5 * 60_000) out.push({ field: 'at', message: 'Data jest w przyszłości.', level: 'warning' });
  if (d.priceMilli != null && d.priceMilli > 0 && (d.priceMilli < 3500 || d.priceMilli > 12000)) {
    out.push({ field: 'price', message: 'Nietypowa cena benzyny. Sprawdź przecinek.', level: 'warning' });
  }
  return out;
}

export function newId(prefix: string): string {
  const rnd = Array.from({ length: 10 }, () => Math.floor(Math.random() * 36).toString(36)).join('');
  return `${prefix}_${Date.now().toString(36)}${rnd}`;
}
