import { DEFAULT_SETTINGS, type Dataset, type LpgFill, type PetrolPurchase, type Settings } from '../types';

let seq = 0;
const DAY = 86_400_000;
export const T0 = new Date(2026, 0, 10, 12, 0).getTime();
export const day = (n: number) => T0 + n * DAY;

export function fill(p: Partial<LpgFill> & { day?: number }): LpgFill {
  seq++;
  const at = p.at ?? day(p.day ?? seq);
  return {
    id: p.id ?? `f${seq}`,
    at,
    tripM: p.tripM === undefined ? 450_000 : p.tripM,
    volumeMl: p.volumeMl ?? 40_000,
    costGr: p.costGr ?? 14_000,
    priceMilli: p.priceMilli ?? 3500,
    petrolPriceMilli: p.petrolPriceMilli ?? 6690,
    full: p.full ?? true,
    restart: p.restart ?? false,
    odometerKm: p.odometerKm ?? null,
    note: p.note ?? '',
    createdAt: p.createdAt ?? at,
    updatedAt: p.updatedAt ?? at,
  };
}

export function petrol(p: Partial<PetrolPurchase> & { day?: number }): PetrolPurchase {
  seq++;
  const at = p.at ?? day(p.day ?? seq);
  return {
    id: p.id ?? `p${seq}`,
    at,
    costGr: p.costGr ?? 3000,
    volumeMl: p.volumeMl ?? null,
    priceMilli: p.priceMilli ?? null,
    note: p.note ?? '',
    createdAt: p.createdAt ?? at,
    updatedAt: p.updatedAt ?? at,
  };
}

export function dataset(fills: LpgFill[], petrolList: PetrolPurchase[] = [], s: Partial<Settings> = {}): Dataset {
  return { settings: { ...DEFAULT_SETTINGS, onboarded: true, ...s }, fills, petrol: petrolList };
}
