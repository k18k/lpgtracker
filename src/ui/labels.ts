import type { Confidence } from '@/domain/forecast';
import { fmtNumber, plural } from '@/domain/format';
import type { DiscardReason, FillRole } from '@/domain/ledger';

export const confidenceLabel: Record<Confidence, string> = {
  none: 'brak danych',
  low: 'mało danych',
  medium: 'umiarkowana pewność',
  high: 'stabilne dane',
};

export const roleLabel: Record<FillRole, string> = {
  anchor: 'Start pomiaru',
  closing: 'Pełne, zamyka pomiar',
  partial: 'Częściowe',
  open: 'W toku',
  discarded: 'Poza pomiarem',
  unanchored: 'Przed pierwszym pełnym',
};

export const roleExplain: Record<FillRole, string> = {
  anchor: 'Od tego pełnego baku liczy się następny pomiar. Paliwo z tego tankowania zostaje w zbiorniku, więc jego koszt nie wchodzi do bilansu oszczędności.',
  closing: 'Pełne tankowanie zamyka pomiar od poprzedniego pełnego baku. Ilość LPG z tego (i ewentualnych częściowych) tankowań to dokładnie to, co spaliłeś na tym dystansie.',
  partial: 'Tankowanie niepełne. Jego litry, koszt i dystans doliczają się do najbliższego pełnego tankowania.',
  open: 'Pomiar jeszcze trwa. Wynik pojawi się przy następnym pełnym tankowaniu.',
  discarded: 'Ten odcinek nie jest liczony, bo nie da się go wiarygodnie zmierzyć. Kolejne pełne tankowanie rozpoczyna nowy pomiar.',
  unanchored: 'Przed pierwszym pełnym bakiem nie ma od czego liczyć spalania.',
};

export const discardLabel: Record<DiscardReason, string> = {
  restart: 'pomiar zaczęty od nowa',
  'missing-distance': 'brak dystansu w jednym z tankowań',
  'no-distance': 'zerowy dystans',
};

export function kmEstimate(km: number | null): string {
  if (km == null) return '—';
  if (km < 1000) return `~${fmtNumber(Math.round(km / 10) * 10)}`;
  return `~${fmtNumber(Math.round(km / 100) * 100)}`;
}

export function monthsEstimate(months: number): string {
  if (months < 1.5) return 'około miesiąca';
  if (months < 18) {
    const m = Math.round(months);
    return `około ${m} ${plural(m, 'miesiąca', 'miesięcy', 'miesięcy')}`;
  }
  const y = Math.round(months / 6) / 2;
  return `około ${fmtNumber(y, y % 1 ? 1 : 0)} ${y <= 1 ? 'roku' : 'lat'}`;
}

export const serial = (kind: 'lpg' | 'pb', n: number) => `${kind === 'lpg' ? 'LPG' : 'PB'} ${String(n).padStart(4, '0')}`;
