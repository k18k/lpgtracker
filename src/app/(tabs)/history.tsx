import { router } from 'expo-router';
import { useMemo, useState } from 'react';
import { Pressable, SectionList, StyleSheet, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { useStore } from '@/data/store';
import { fmtConsumption, fmtDate, fmtKm, fmtLitres, fmtMonth, fmtTime, fmtZl } from '@/domain/format';
import type { FillInfo, Ledger } from '@/domain/ledger';
import { resolveRange, startOfMonth, type PresetId } from '@/domain/periods';
import type { LpgFill, PetrolPurchase } from '@/domain/types';
import { DateTimeField } from '@/ui/fields';
import { Fab } from '@/ui/Fab';
import { roleLabel, serial } from '@/ui/labels';
import { Button, Chip, FuelTab, IconButton, Txt } from '@/ui/primitives';
import { gutter, radius, space, useTheme } from '@/ui/theme';

type Item = { kind: 'lpg'; at: number; fill: LpgFill; info: FillInfo } | { kind: 'pb'; at: number; p: PetrolPurchase; n: number };
type Filter = 'all' | 'lpg' | 'pb';

const RANGES: { id: PresetId; label: string }[] = [
  { id: 'all', label: 'Całość' },
  { id: '30d', label: '30 dni' },
  { id: '90d', label: '90 dni' },
  { id: 'year', label: 'Ten rok' },
  { id: 'custom', label: 'Własny' },
];

export default function History() {
  const { ledger } = useStore();
  const { c } = useTheme();
  const insets = useSafeAreaInsets();
  const [filter, setFilter] = useState<Filter>('all');
  const [range, setRange] = useState<PresetId>('all');
  const [newestFirst, setNewestFirst] = useState(true);
  const [custom, setCustom] = useState(() => ({ start: startOfMonth(Date.now(), -2), end: Date.now() }));

  const sections = useMemo(() => buildSections(ledger, filter, range, custom, newestFirst), [ledger, filter, range, custom, newestFirst]);
  const total = ledger.fills.length + ledger.petrol.length;
  const shown = sections.reduce((s, x) => s + x.data.length, 0);

  return (
    <View style={{ flex: 1, backgroundColor: c.ground }}>
      <SectionList
        sections={sections}
        keyExtractor={(it) => (it.kind === 'lpg' ? it.fill.id : it.p.id)}
        stickySectionHeadersEnabled={false}
        contentContainerStyle={{ paddingTop: insets.top + space.m, paddingBottom: 112, paddingHorizontal: gutter }}
        ListHeaderComponent={
          <View style={{ gap: space.m, marginBottom: space.s }}>
            <View style={styles.headRow}>
              <View style={{ flex: 1 }}>
                <Txt v="headline" accessibilityRole="header">
                  Historia
                </Txt>
                <Txt v="caption" color={c.textMuted}>
                  {shown === total ? `${total} wpisów` : `${shown} z ${total} wpisów`}
                </Txt>
              </View>
              <IconButton name="sort" label={newestFirst ? 'Sortuj od najstarszych' : 'Sortuj od najnowszych'} onPress={() => setNewestFirst(!newestFirst)} />
            </View>
            <View style={styles.chips}>
              <Chip label="Wszystko" selected={filter === 'all'} onPress={() => setFilter('all')} />
              <Chip label="LPG" selected={filter === 'lpg'} onPress={() => setFilter('lpg')} />
              <Chip label="Benzyna" selected={filter === 'pb'} onPress={() => setFilter('pb')} />
            </View>
            <View style={styles.chips}>
              {RANGES.map((r) => (
                <Chip key={r.id} label={r.label} selected={range === r.id} onPress={() => setRange(r.id)} icon={r.id === 'custom' ? 'calendar' : undefined} />
              ))}
            </View>
            {range === 'custom' ? (
              <View style={{ flexDirection: 'row', gap: space.m }}>
                <View style={{ flex: 1 }}>
                  <DateTimeField label="Od" value={custom.start} onChange={(start) => setCustom({ ...custom, start })} dateOnly />
                </View>
                <View style={{ flex: 1 }}>
                  <DateTimeField label="Do" value={custom.end} onChange={(end) => setCustom({ ...custom, end })} dateOnly />
                </View>
              </View>
            ) : null}
          </View>
        }
        renderSectionHeader={({ section }) => (
          <View style={styles.sectionHead}>
            <Txt v="title" style={{ flex: 1, textTransform: 'capitalize' }}>
              {section.title}
            </Txt>
            <Txt v="caption" color={c.textMuted} num>
              {section.summary}
            </Txt>
          </View>
        )}
        renderItem={({ item, index, section }) => (
          <View
            style={[
              { backgroundColor: c.surface },
              index === 0 && { borderTopLeftRadius: radius.l, borderTopRightRadius: radius.l },
              index === section.data.length - 1 && { borderBottomLeftRadius: radius.l, borderBottomRightRadius: radius.l },
              index > 0 && { borderTopWidth: StyleSheet.hairlineWidth, borderTopColor: c.hairline },
              { overflow: 'hidden' },
            ]}
          >
            {item.kind === 'lpg' ? <FillRow fill={item.fill} info={item.info} ledger={ledger} /> : <PetrolRow p={item.p} n={item.n} />}
          </View>
        )}
        ListEmptyComponent={
          <View style={[styles.empty, { backgroundColor: c.surface }]}>
            <Txt v="title">{total === 0 ? 'Jeszcze nic tu nie ma' : 'Brak wpisów w tym widoku'}</Txt>
            <Txt v="body" color={c.textMuted}>
              {total === 0
                ? 'Każde tankowanie LPG i każdy zakup benzyny pojawi się tutaj, pogrupowany po miesiącach.'
                : 'Zmień filtr albo zakres dat, żeby zobaczyć więcej.'}
            </Txt>
            {total === 0 ? <Button kind="lpg" icon="add" label="Dodaj pierwsze tankowanie" onPress={() => router.push('/entry')} /> : null}
          </View>
        }
      />
      <Fab />
    </View>
  );
}

function buildSections(ledger: Ledger, filter: Filter, preset: PresetId, custom: { start: number; end: number }, newestFirst: boolean) {
  const { range } = resolveRange(preset, Date.now(), custom);
  const inRange = (at: number) => !range || (at >= range.start && at < range.end);
  const items: Item[] = [];
  if (filter !== 'pb') {
    for (const f of ledger.fills) if (inRange(f.at)) items.push({ kind: 'lpg', at: f.at, fill: f, info: ledger.fillInfo.get(f.id)! });
  }
  if (filter !== 'lpg') {
    ledger.petrol.forEach((p, i) => inRange(p.at) && items.push({ kind: 'pb', at: p.at, p, n: i + 1 }));
  }
  items.sort((a, b) => (newestFirst ? b.at - a.at : a.at - b.at));
  const groups = new Map<number, Item[]>();
  for (const it of items) {
    const m = startOfMonth(it.at);
    if (!groups.has(m)) groups.set(m, []);
    groups.get(m)!.push(it);
  }
  return [...groups.entries()].map(([m, data]) => {
    const spent = data.reduce((s, it) => s + (it.kind === 'lpg' ? it.fill.costGr : it.p.costGr), 0);
    return { title: fmtMonth(m, { long: true }), summary: `wydano ${fmtZl(spent, { decimals: 0 })}`, data };
  });
}

function FillRow({ fill, info, ledger }: { fill: LpgFill; info: FillInfo; ledger: Ledger }) {
  const { c } = useTheme();
  const iv = info.role === 'closing' ? ledger.intervals.find((i) => i.id === fill.id) : null;
  const marker = fill.volumeMl === 0;
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={`${serial('lpg', info.serial)}, ${fmtDate(fill.at)}, ${marker ? 'start z pełnym zbiornikiem' : `${fmtLitres(fill.volumeMl)}, ${fmtZl(fill.costGr)}`}${iv ? `, oszczędność ${fmtZl(iv.grossGr)}` : ''}`}
      onPress={() => router.push({ pathname: '/lpg/[id]', params: { id: fill.id } })}
      android_ripple={{ color: c.surfacePressed }}
      style={styles.row}
    >
      <View style={styles.rowLeft}>
        <FuelTab fuel="lpg" small />
        <Txt v="caption" color={c.textMuted} num>
          {String(info.serial).padStart(4, '0')}
        </Txt>
      </View>
      <View style={{ flex: 1, gap: 2 }}>
        <Txt v="bodyStrong" num>
          {fmtDate(fill.at, { year: false })}, {fmtTime(fill.at)}
        </Txt>
        <Txt v="caption" color={c.textMuted} num numberOfLines={1}>
          {marker ? 'Start z pełnym zbiornikiem' : [fill.tripM != null ? fmtKm(fill.tripM) : null, fmtLitres(fill.volumeMl), iv ? fmtConsumption(iv.consumptionCl100) : roleLabel[info.role]].filter(Boolean).join(' · ')}
        </Txt>
        {fill.note ? (
          <Txt v="caption" color={c.textMuted} numberOfLines={1} style={{ fontStyle: 'italic' }}>
            {fill.note}
          </Txt>
        ) : null}
      </View>
      <View style={{ alignItems: 'flex-end', gap: 2 }}>
        <Txt v="figureS" num>
          {marker ? '—' : fmtZl(fill.costGr)}
        </Txt>
        {iv ? (
          <Txt v="caption" color={iv.grossGr >= 0 ? c.gain : c.loss} num>
            {fmtZl(iv.grossGr, { sign: true })}
          </Txt>
        ) : null}
      </View>
    </Pressable>
  );
}

function PetrolRow({ p, n }: { p: PetrolPurchase; n: number }) {
  const { c } = useTheme();
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={`Zakup benzyny ${fmtDate(p.at)}, ${fmtZl(p.costGr)}`}
      onPress={() => router.push({ pathname: '/petrol/[id]', params: { id: p.id } })}
      android_ripple={{ color: c.surfacePressed }}
      style={styles.row}
    >
      <View style={styles.rowLeft}>
        <FuelTab fuel="pb" small />
        <Txt v="caption" color={c.textMuted} num>
          {String(n).padStart(4, '0')}
        </Txt>
      </View>
      <View style={{ flex: 1, gap: 2 }}>
        <Txt v="bodyStrong" num>
          {fmtDate(p.at, { year: false })}, {fmtTime(p.at)}
        </Txt>
        <Txt v="caption" color={c.textMuted} num numberOfLines={1}>
          {p.volumeMl ? fmtLitres(p.volumeMl) : 'Zakup benzyny'}
        </Txt>
        {p.note ? (
          <Txt v="caption" color={c.textMuted} numberOfLines={1} style={{ fontStyle: 'italic' }}>
            {p.note}
          </Txt>
        ) : null}
      </View>
      <Txt v="figureS" num color={c.loss}>
        −{fmtZl(p.costGr)}
      </Txt>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  headRow: { flexDirection: 'row', alignItems: 'center' },
  chips: { flexDirection: 'row', flexWrap: 'wrap', gap: space.s },
  sectionHead: { flexDirection: 'row', alignItems: 'baseline', paddingTop: space.xl, paddingBottom: space.s, paddingHorizontal: space.xs },
  row: { flexDirection: 'row', alignItems: 'center', gap: space.m, paddingHorizontal: space.l, paddingVertical: space.m, minHeight: 64 },
  rowLeft: { width: 44, gap: 4, alignItems: 'flex-start' },
  empty: { padding: space.xl, borderRadius: radius.l, gap: space.m, marginTop: space.l },
});
