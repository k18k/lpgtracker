/**
 * Storage units (all integers, so sums never drift):
 * - money: grosze (1/100 zł)
 * - unit prices: "milli" = 1/1000 zł per litre (3,49 zł/l -> 3490)
 * - volume: millilitres
 * - distance: metres
 * - reference consumption: millilitres per 100 km (8,3 l/100 km -> 8300)
 * - timestamps: epoch milliseconds
 */

export type LpgFill = {
  id: string;
  at: number;
  /** Trip distance since the previous LPG entry (any kind). Null when unknown. */
  tripM: number | null;
  volumeMl: number;
  costGr: number;
  priceMilli: number;
  /** Petrol price at the time of this fill, used for the hypothetical petrol cost. */
  petrolPriceMilli: number;
  /** Tank filled to the brim (full-to-full method). */
  full: boolean;
  /**
   * Measurement restarts here: the interval that would end on this entry is not
   * trusted (missed entry, trip meter not reset, first fill after a break).
   */
  restart: boolean;
  odometerKm: number | null;
  note: string;
  createdAt: number;
  updatedAt: number;
};

export type PetrolPurchase = {
  id: string;
  at: number;
  costGr: number;
  volumeMl: number | null;
  priceMilli: number | null;
  note: string;
  createdAt: number;
  updatedAt: number;
};

export type Settings = {
  carName: string;
  installCostGr: number;
  installDate: number | null;
  refConsumptionMl100: number;
  tankCapacityMl: number | null;
  /** Usable share of the tank, percent (LPG tanks are filled to ~80%). */
  tankFillPct: number;
  lastLpgPriceMilli: number | null;
  lastPetrolPriceMilli: number | null;
  onboarded: boolean;
  theme: 'system' | 'light' | 'dark';
  /** Number of recent closed intervals used for the "recent" forecast. */
  recentWindow: number;
  /** SAF / file URI of the folder that receives the automatic CSV backup. */
  backupDirUri: string | null;
  dashboardHidden: string[];
};

export const DEFAULT_SETTINGS: Settings = {
  carName: 'Mini Cooper R50',
  installCostGr: 430000,
  installDate: null,
  refConsumptionMl100: 8300,
  tankCapacityMl: 80000,
  tankFillPct: 80,
  lastLpgPriceMilli: null,
  lastPetrolPriceMilli: null,
  onboarded: false,
  theme: 'system',
  recentWindow: 5,
  backupDirUri: null,
  dashboardHidden: [],
};

export type Dataset = {
  settings: Settings;
  fills: LpgFill[];
  petrol: PetrolPurchase[];
};
