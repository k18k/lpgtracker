import { router, useLocalSearchParams } from 'expo-router';
import { ScrollView, StyleSheet, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { useStore } from '@/data/store';
import { fmtConsumption, fmtDateTime, fmtKm, fmtLitres, fmtPercent, fmtPricePrecise, fmtScaled, fmtZl } from '@/domain/format';
import { compareInterval } from '@/domain/ledger';
import { changeBp } from '@/domain/periods';
import { discardLabel, roleExplain, roleLabel, serial } from '@/ui/labels';
import { Button, FuelTab, Hairline, Icon, IconButton, Note, Row, Section, Txt } from '@/ui/primitives';
import { ScreenHeader } from '@/ui/ScreenHeader';
import { gutter, radius, space, useTheme } from '@/ui/theme';

export default function FillDetail() {
  const { id } = useLocalSearchParams<{ id: string }>();
  const { ledger, data } = useStore();
  const { c } = useTheme();
  const insets = useSafeAreaInsets();
  const fill = ledger.fills.find((f) => f.id === id);
  const info = fill ? ledger.fillInfo.get(fill.id) : undefined;

  if (!fill || !info) {
    return (
      <View style={{ flex: 1, backgroundColor: c.ground }}>
        <ScreenHeader title="Tankowanie" />
        <View style={{ padding: gutter }}>
          <Txt v="body">Tego wpisu już nie ma. Mógł zostać usunięty.</Txt>
        </View>
      </View>
    );
  }

  const interval = info.intervalId ? ledger.intervals.find((i) => i.id === info.intervalId) ?? null : null;
  const isClosing = interval?.id === fill.id;
  const cmp = isClosing && interval ? compareInterval(ledger, interval.id) : null;
  const members = interval ? interval.fillIds.map((fid) => ledger.fills.find((f) => f.id === fid)!).filter(Boolean) : [];
  const discarded = ledger.discarded.find((d) => d.fillIds.includes(fill.id));
  const ref = data.settings.refConsumptionMl100;
  const marker = fill.volumeMl === 0;

  const edit = () => router.push({ pathname: '/entry', params: { id: fill.id } });

  return (
    <View style={{ flex: 1, backgroundColor: c.ground }}>
      <ScreenHeader title={serial('lpg', info.serial)} right={<IconButton name="edit" label="Edytuj" onPress={edit} />} />
      <ScrollView contentContainerStyle={{ paddingHorizontal: gutter, paddingBottom: insets.bottom + space.xxl, gap: space.xl }}>
        <View style={[styles.pylon, { backgroundColor: c.pylon }]}>
          <View style={[styles.panel, { backgroundColor: c.pylonPanel }]}>
            <View style={styles.spread}>
              <FuelTab fuel="lpg" />
              <Txt v="caption" color={c.onPylonMuted} num>
                {fmtDateTime(fill.at)}
              </Txt>
            </View>
            {isClosing && interval ? (
              <>
                <Txt v="label" color={c.onPylonMuted} style={{ marginTop: space.m }}>
                  Oszczędność na tym odcinku
                </Txt>
                <Txt v="display" color={interval.grossGr >= 0 ? c.lpg : c.lossOnPylon} num>
                  {fmtZl(interval.grossGr, { sign: true })}
                </Txt>
                <Txt v="caption" color={c.onPylonMuted}>
                  przed odjęciem dokupionej benzyny
                </Txt>
              </>
            ) : (
              <>
                <Txt v="title" color={c.onPylon} style={{ marginTop: space.m }}>
                  {marker ? 'Start z pełnym zbiornikiem' : roleLabel[info.role]}
                </Txt>
                <Txt v="caption" color={c.onPylonMuted}>
                  {roleExplain[info.role]}
                  {discarded ? ` Powód: ${discardLabel[discarded.reason]}.` : ''}
                </Txt>
              </>
            )}
          </View>
          {!marker ? (
            <View style={[styles.panel, styles.row3, { backgroundColor: c.pylonPanel }]}>
              <Mini label="Dystans" value={fill.tripM != null ? fmtKm(fill.tripM, fill.tripM % 1000 ? 1 : 0) : '—'} />
              <Mini label="LPG" value={fmtLitres(fill.volumeMl)} />
              <Mini label="Zapłacono" value={fmtZl(fill.costGr)} />
            </View>
          ) : null}
        </View>

        {isClosing && interval ? (
          <Section title="Jak to policzyłem">
            <View style={{ padding: space.l, gap: space.l }}>
              {members.length > 1 ? (
                <Calc
                  label="Odcinek od poprzedniego pełnego baku"
                  formula={members.map((m) => `${fmtKm(m.tripM ?? 0, 1)} / ${fmtLitres(m.volumeMl)}`).join(' + ')}
                  result={`${fmtKm(interval.distanceM, 1)}, ${fmtLitres(interval.volumeMl)}, ${fmtZl(interval.lpgCostGr)}`}
                />
              ) : null}
              <Calc
                label="Spalanie LPG"
                formula={`${fmtLitres(interval.volumeMl)} ÷ ${fmtKm(interval.distanceM, 1)} × 100`}
                result={fmtConsumption(interval.consumptionCl100)}
              />
              <Calc
                label="Koszt LPG"
                formula={`${fmtZl(interval.lpgCostGr)} ÷ ${fmtKm(interval.distanceM, 1)} × 100`}
                result={`${fmtZl(interval.lpgCostPer100Gr)} / 100 km`}
              />
              <Calc
                label="Ta sama trasa na benzynie"
                formula={`${fmtKm(interval.distanceM, 1)} ÷ 100 × ${fmtScaled(ref, 3, ref % 100 ? 2 : 1)} l × ${fmtPricePrecise(interval.petrolPriceMilli)}`}
                result={fmtZl(interval.hypoGr)}
              />
              <Calc
                label="Oszczędność"
                formula={`${fmtZl(interval.hypoGr)} − ${fmtZl(interval.lpgCostGr)}`}
                result={`${fmtZl(interval.grossGr, { sign: true })} (${fmtPercent(interval.savingPctBp, 0)})`}
                strong
              />
              {interval.petrolGr > 0 ? (
                <Calc
                  label="Benzyna dokupiona w tym czasie"
                  formula={`${fmtZl(interval.grossGr)} − ${fmtZl(interval.petrolGr)}`}
                  result={`${fmtZl(interval.grossGr - interval.petrolGr, { sign: true })} netto`}
                />
              ) : null}
              <Txt v="caption" color={c.textMuted}>
                Cena benzyny pochodzi z dnia tankowania, spalanie benzyny z ustawień ({fmtScaled(ref, 3, 1)} l/100 km). Kwoty sumuję w pełnej precyzji i zaokrąglam raz, na końcu.
              </Txt>
            </View>
          </Section>
        ) : null}

        {cmp && interval ? (
          <Section title="Porównanie">
            <CompareRow label="Spalanie" now={interval.consumptionCl100} prev={cmp.previous?.consumptionCl100 ?? null} avg={cmp.othersConsumptionCl100} fmt={fmtConsumption} lowerIsBetter />
            <Hairline inset={space.l} />
            <CompareRow label="Koszt LPG na 100 km" now={interval.lpgCostPer100Gr} prev={cmp.previous?.lpgCostPer100Gr ?? null} avg={cmp.othersLpgPer100Gr} fmt={(v) => fmtZl(v)} lowerIsBetter />
            <Hairline inset={space.l} />
            <CompareRow
              label="Oszczędność na 100 km"
              now={Math.round((interval.grossGr * 100_000) / interval.distanceM)}
              prev={cmp.previous ? Math.round((cmp.previous.grossGr * 100_000) / cmp.previous.distanceM) : null}
              avg={cmp.othersGrossPer100Gr}
              fmt={(v) => fmtZl(v)}
            />
          </Section>
        ) : null}

        <Section title="Dane wpisu">
          <Row label="Cena LPG" value={marker ? '—' : fmtPricePrecise(fill.priceMilli)} />
          <Hairline inset={space.l} />
          <Row label="Cena benzyny tego dnia" value={fmtPricePrecise(fill.petrolPriceMilli)} />
          <Hairline inset={space.l} />
          <Row label="Do pełna" value={fill.full ? 'tak' : 'nie'} />
          {fill.restart ? (
            <>
              <Hairline inset={space.l} />
              <Row label="Pomiar od nowa" value="tak" />
            </>
          ) : null}
          {fill.odometerKm != null ? (
            <>
              <Hairline inset={space.l} />
              <Row label="Przebieg" value={`${fmtScaled(fill.odometerKm, 0, 0)} km`} />
            </>
          ) : null}
          {fill.note ? (
            <>
              <Hairline inset={space.l} />
              <View style={{ padding: space.l, gap: space.xs }}>
                <Txt v="caption" color={c.textMuted}>
                  Notatka
                </Txt>
                <Txt v="body">{fill.note}</Txt>
              </View>
            </>
          ) : null}
        </Section>

        {isClosing ? <Note>{roleExplain.closing}</Note> : null}
        <Button kind="outlined" icon="edit" label="Edytuj wpis" onPress={edit} />
      </ScrollView>
    </View>
  );
}

function Mini({ label, value }: { label: string; value: string }) {
  const { c } = useTheme();
  return (
    <View style={{ flex: 1, gap: 2 }} accessible accessibilityLabel={`${label}: ${value}`}>
      <Txt v="caption" color={c.onPylonMuted}>
        {label}
      </Txt>
      <Txt v="figureS" color={c.onPylon} num>
        {value}
      </Txt>
    </View>
  );
}

function Calc({ label, formula, result, strong }: { label: string; formula: string; result: string; strong?: boolean }) {
  const { c } = useTheme();
  return (
    <View style={{ gap: 2 }} accessible accessibilityLabel={`${label}: ${formula} równa się ${result}`}>
      <Txt v="label" color={c.textMuted}>
        {label}
      </Txt>
      <Txt v="caption" num>
        {formula}
      </Txt>
      <Txt v={strong ? 'figureM' : 'figureS'} num color={strong ? c.gain : undefined}>
        = {result}
      </Txt>
    </View>
  );
}

function CompareRow({ label, now, prev, avg, fmt, lowerIsBetter }: { label: string; now: number; prev: number | null; avg: number | null; fmt: (v: number) => string; lowerIsBetter?: boolean }) {
  const { c } = useTheme();
  const delta = (ref: number | null) => {
    const bp = changeBp(now, ref);
    if (bp == null || ref == null) return null;
    const better = lowerIsBetter ? now < ref : now > ref;
    return { text: `${fmtPercent(bp, 0, { sign: true })}`, color: Math.abs(bp) < 100 ? c.textMuted : better ? c.gain : c.loss, up: now > ref };
  };
  const dp = delta(prev);
  const da = delta(avg);
  return (
    <View style={{ padding: space.l, gap: space.s }}>
      <View style={styles.spread}>
        <Txt v="body">{label}</Txt>
        <Txt v="figureS" num>
          {fmt(now)}
        </Txt>
      </View>
      <View style={{ flexDirection: 'row', gap: space.l }}>
        <DeltaChip label="vs poprzednie" ref_={prev != null ? fmt(prev) : null} d={dp} />
        <DeltaChip label="vs średnia" ref_={avg != null ? fmt(avg) : null} d={da} />
      </View>
    </View>
  );
}

function DeltaChip({ label, ref_, d }: { label: string; ref_: string | null; d: { text: string; color: string; up: boolean } | null }) {
  const { c } = useTheme();
  return (
    <View style={{ flex: 1, gap: 2 }}>
      <Txt v="caption" color={c.textMuted}>
        {label}
      </Txt>
      {ref_ && d ? (
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 4 }}>
          <Icon name={d.up ? 'up' : 'down'} size={16} color={d.color} />
          <Txt v="label" color={d.color} num>
            {d.text}
          </Txt>
          <Txt v="caption" color={c.textMuted} num>
            ({ref_})
          </Txt>
        </View>
      ) : (
        <Txt v="caption" color={c.textMuted}>
          brak danych
        </Txt>
      )}
    </View>
  );
}

const styles = StyleSheet.create({
  pylon: { borderRadius: radius.l, padding: 6, gap: 6 },
  panel: { borderRadius: radius.m, padding: space.l, gap: space.xxs },
  row3: { flexDirection: 'row', gap: space.m },
  spread: { flexDirection: 'row', justifyContent: 'space-between', alignItems: 'center', gap: space.s },
});
