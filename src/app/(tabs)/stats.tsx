import { router, useFocusEffect } from 'expo-router';
import { useCallback, useMemo, useState } from 'react';
import { Pressable, ScrollView, StyleSheet, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { useStore } from '@/data/store';
import { fmtConsumption, fmtDate, fmtKm, fmtMonth, fmtNumber, fmtPercent, fmtPrice, fmtScaled, fmtZl, plural } from '@/domain/format';
import { bestAndWorst, changeBp, cumulativeSeries, milestones, monthlyBuckets, periodStats, PRESETS, resolveRange, startOfMonth, type PresetId } from '@/domain/periods';
import { BarChart, ChartEmpty, LineChart, type Series } from '@/ui/Chart';
import { DateTimeField } from '@/ui/fields';
import { confidenceLabel, kmEstimate, serial } from '@/ui/labels';
import { Chip, Hairline, Icon, Note, Row, Section, Segmented, Txt } from '@/ui/primitives';
import { gutter, radius, space, useTheme } from '@/ui/theme';

const zlAxis = (gr: number) => fmtScaled(gr, 2, 0);
const dateAxis = (ms: number) => fmtDate(ms, { year: false });

export default function Stats() {
  const { ledger, totals, forecast, forecastBasis, setForecastBasis, data } = useStore();
  const { c } = useTheme();
  const insets = useSafeAreaInsets();
  const [preset, setPreset] = useState<PresetId>('all');
  const [custom, setCustom] = useState(() => ({ start: startOfMonth(Date.now(), -2), end: Date.now() }));
  const [now, setNow] = useState(() => Date.now());
  // Ranges like "last 30 days" follow the clock each time the tab is shown.
  useFocusEffect(useCallback(() => setNow(Date.now()), []));

  const resolved = useMemo(() => resolveRange(preset, now, custom), [preset, custom, now]);
  const cur = useMemo(() => periodStats(ledger, resolved.range), [ledger, resolved]);
  const prev = useMemo(() => (resolved.previous ? periodStats(ledger, resolved.previous) : null), [ledger, resolved]);
  const months = useMemo(() => monthlyBuckets(ledger, resolved.range, now), [ledger, resolved, now]);
  const cumulative = useMemo(() => cumulativeSeries(ledger), [ledger]);
  const ms = useMemo(() => milestones(cumulative, data.settings.installCostGr), [cumulative, data.settings.installCostGr]);
  const bw = useMemo(() => bestAndWorst(ledger), [ledger]);

  const intervals = cur.intervals;
  const netChange = prev && !prev.empty ? changeBp(cur.netGr, prev.netGr) : null;
  const firstAt = ledger.fills[0]?.at ?? null;
  const monthsSpan = firstAt ? Math.max(1, (now - firstAt) / (30.44 * 86_400_000)) : null;
  const perMonth = monthsSpan && totals.intervalCount > 0 ? Math.round(totals.netGr / monthsSpan) : null;

  const maxSaving = Math.max(1, ...intervals.map((i) => Math.abs(i.grossGr)));
  const consSeries: Series[] = [
    {
      id: 'cons',
      label: 'Spalanie LPG',
      color: c.chartLpg,
      // dot size carries the interval's saving on a fixed ramp (4–9 px)
      points: intervals.map((i) => ({ x: i.closingAt, y: i.consumptionCl100, r: 4 + (5 * Math.max(0, i.grossGr)) / maxSaving })),
    },
  ];
  const costSeries: Series[] = [
    { id: 'lpg', label: 'LPG', color: c.chartLpg, points: intervals.map((i) => ({ x: i.closingAt, y: i.lpgCostPer100Gr })) },
    { id: 'pb', label: 'Benzyna (gdyby)', color: c.chartPb, points: intervals.map((i) => ({ x: i.closingAt, y: i.hypoPer100Gr })) },
  ];
  const priceFills = ledger.fills.filter((f) => f.volumeMl > 0 && (!resolved.range || (f.at >= resolved.range.start && f.at < resolved.range.end)));
  const priceSeries: Series[] = [
    { id: 'lpg', label: 'LPG', color: c.chartLpg, points: priceFills.map((f) => ({ x: f.at, y: f.priceMilli })) },
    { id: 'pb', label: 'Benzyna', color: c.chartPb, points: priceFills.map((f) => ({ x: f.at, y: f.petrolPriceMilli })) },
  ];
  const cumSeries: Series[] = [{ id: 'net', label: 'Oszczędności netto', color: c.chartLpg, points: cumulative.map((p) => ({ x: p.at, y: p.netGr })), area: true }];

  return (
    <View style={{ flex: 1, backgroundColor: c.ground }}>
      <ScrollView contentContainerStyle={{ paddingTop: insets.top + space.m, paddingHorizontal: gutter, paddingBottom: space.xxl * 3, gap: space.xl }}>
        <Txt v="headline" accessibilityRole="header">
          Statystyki
        </Txt>

        {/* Global payback, independent of the selected range */}
        <Section title="Zwrot instalacji" right={<Txt v="caption" color={c.textMuted}>cała historia</Txt>}>
          <View style={{ padding: space.l, gap: space.l }}>
            <View style={styles.kpis}>
              <Kpi label="Oszczędności" value={fmtZl(totals.netGr)} color={totals.netGr >= 0 ? c.gain : c.loss} />
              <Kpi label="Zwrot" value={fmtPercent(totals.progressBp)} />
              <Kpi label="Do zwrotu" value={fmtZl(totals.remainingGr, { decimals: 0 })} />
            </View>
            {cumulative.length > 1 ? (
              <LineChart
                series={cumSeries}
                height={210}
                includeZero
                target={{ y: data.settings.installCostGr, label: `koszt instalacji ${fmtZl(data.settings.installCostGr, { decimals: 0 })}` }}
                yFormat={zlAxis}
                xFormat={(ms2) => fmtDate(ms2)}
                summary={`Narastające oszczędności netto od ${fmtDate(cumulative[0].at)}: obecnie ${fmtZl(totals.netGr)} z ${fmtZl(data.settings.installCostGr)} kosztu instalacji.`}
              />
            ) : (
              <ChartEmpty text="Wykres narastających oszczędności pojawi się po pierwszym pełnym pomiarze." />
            )}
            {perMonth != null ? (
              <Txt v="caption" color={c.textMuted}>
                Tempo amortyzacji: średnio {fmtZl(perMonth, { decimals: 0 })} miesięcznie od pierwszego tankowania.
              </Txt>
            ) : null}
          </View>
        </Section>

        <Section
          title="Prognoza"
          right={<Txt v="caption" color={c.textMuted}>{confidenceLabel[forecast.confidence]}</Txt>}
        >
          <View style={{ padding: space.l, gap: space.m }}>
            <Segmented
              value={forecastBasis}
              onChange={setForecastBasis}
              options={[
                { value: 'all', label: 'Cała historia' },
                { value: 'recent', label: `Ostatnie ${data.settings.recentWindow}` },
              ]}
            />
            {forecastBasis === 'recent' && !forecast.recent ? (
              <Note>Za mało pomiarów, żeby liczyć osobno ostatnie {data.settings.recentWindow}. Pokazuję całą historię.</Note>
            ) : null}
            {forecast.base ? (
              <>
                <View style={styles.kpis}>
                  <Kpi label="Na 100 km" value={fmtZl(Math.round(forecast.base.grPerKm * 100))} />
                  <Kpi label="Km do zwrotu" value={forecast.paidBack ? '0' : forecast.base.remainingKm == null ? 'brak' : kmEstimate(forecast.base.remainingKm)} />
                </View>
                {forecast.all && forecast.recent ? (
                  <Txt v="caption" color={c.textMuted}>
                    Cała historia: {fmtZl(Math.round(forecast.all.grPerKm * 100))}/100 km · ostatnie {forecast.recent.intervals}: {fmtZl(Math.round(forecast.recent.grPerKm * 100))}/100 km
                  </Txt>
                ) : null}
                {forecast.optimistic && forecast.pessimistic && !forecast.paidBack ? (
                  <View style={styles.kpis}>
                    <Kpi small label="Gorszy" value={`${kmEstimate(forecast.pessimistic.remainingKm)} km`} />
                    <Kpi small label="Bazowy" value={`${kmEstimate(forecast.base.remainingKm)} km`} />
                    <Kpi small label="Lepszy" value={`${kmEstimate(forecast.optimistic.remainingKm)} km`} />
                  </View>
                ) : null}
                <Hairline />
                <Txt v="label" color={c.textMuted}>
                  Jeśli przejedziesz jeszcze…
                </Txt>
                <View style={styles.kpis}>
                  {forecast.projections.map((p) => (
                    <Kpi small key={p.km} label={`${fmtNumber(p.km)} km`} value={fmtZl(p.savingGr, { sign: true, decimals: 0 })} />
                  ))}
                </View>
                <Txt v="caption" color={c.textMuted}>
                  Szacunek z dotychczasowej oszczędności netto na kilometr (z dokupioną benzyną). Nie jest to gwarancja ani data.
                </Txt>
              </>
            ) : (
              <Txt v="body">Prognoza pojawi się po pierwszym pełnym pomiarze spalania.</Txt>
            )}
          </View>
        </Section>

        <View style={{ gap: space.m }}>
          <Txt v="title">Okres</Txt>
          <View style={styles.chips}>
            {PRESETS.map((p) => (
              <Chip key={p.id} label={p.label} selected={preset === p.id} onPress={() => setPreset(p.id)} />
            ))}
          </View>
          {preset === 'custom' ? (
            <View style={{ flexDirection: 'row', gap: space.m }}>
              <View style={{ flex: 1 }}>
                <DateTimeField label="Od" value={custom.start} onChange={(start) => setCustom({ ...custom, start })} dateOnly />
              </View>
              <View style={{ flex: 1 }}>
                <DateTimeField label="Do" value={custom.end} onChange={(end) => setCustom({ ...custom, end })} dateOnly />
              </View>
            </View>
          ) : null}
          <Note>Pomiar LPG liczę w dniu pełnego tankowania, które go zamyka. Benzynę w dniu zakupu. Zakres nie wpływa na zwrot instalacji powyżej.</Note>
        </View>

        <View style={[styles.pylon, { backgroundColor: c.pylon }]}>
          <View style={[styles.panel, { backgroundColor: c.pylonPanel }]}>
            <Txt v="label" color={c.onPylonMuted}>
              Oszczędność netto · {resolved.label.toLowerCase()}
            </Txt>
            <Txt v="display" color={cur.netGr >= 0 ? c.onPylon : c.lossOnPylon} num>
              {fmtZl(cur.netGr)}
            </Txt>
            {netChange != null ? (
              <View style={{ flexDirection: 'row', alignItems: 'center', gap: 4 }}>
                <Icon name={netChange >= 0 ? 'up' : 'down'} size={16} color={netChange >= 0 ? c.gainOnPylon : c.lossOnPylon} />
                <Txt v="caption" color={c.onPylonMuted} num>
                  {fmtPercent(netChange, 0, { sign: true })} względem poprzedniego okresu ({fmtZl(prev!.netGr)})
                </Txt>
              </View>
            ) : resolved.previous ? (
              <Txt v="caption" color={c.onPylonMuted}>
                Brak danych z poprzedniego okresu do porównania.
              </Txt>
            ) : null}
          </View>
        </View>

        {cur.empty ? (
          <ChartEmpty text="W tym okresie nie ma żadnych wpisów." />
        ) : (
          <Section title="Liczby okresu">
            <Row label="Oszczędność przed benzyną" value={fmtZl(cur.grossGr)} sub={`${cur.intervals.length} ${plural(cur.intervals.length, 'pomiar', 'pomiary', 'pomiarów')}`} />
            <Hairline inset={space.l} />
            <Row label="Dokupiona benzyna" value={fmtZl(-cur.petrolGr)} valueColor={cur.petrolGr ? c.loss : undefined} sub={`${cur.petrolCount} ${plural(cur.petrolCount, 'zakup', 'zakupy', 'zakupów')}`} />
            <Hairline inset={space.l} />
            <Row label="Zmierzony dystans" value={fmtKm(cur.distanceM)} />
            <Hairline inset={space.l} />
            <Row
              label="Spalanie LPG"
              value={cur.consumptionCl100 != null ? fmtConsumption(cur.consumptionCl100) : '—'}
              sub={cur.minConsumptionCl100 != null ? `min ${fmtScaled(cur.minConsumptionCl100, 2, 2)} · max ${fmtScaled(cur.maxConsumptionCl100!, 2, 2)} · średnia ważona` : undefined}
            />
            <Hairline inset={space.l} />
            <Row label="Koszt przejazdu 100 km" value={cur.costPer100Gr != null ? fmtZl(cur.costPer100Gr) : '—'} sub="LPG + dokupiona benzyna" />
            <Hairline inset={space.l} />
            <Row
              label="LPG kontra benzyna na 100 km"
              value={cur.lpgPer100Gr != null && cur.hypoPer100Gr != null ? fmtZl(cur.hypoPer100Gr - cur.lpgPer100Gr, { sign: true }) : '—'}
              sub={cur.lpgPer100Gr != null && cur.hypoPer100Gr != null ? `${fmtZl(cur.lpgPer100Gr)} zamiast ${fmtZl(cur.hypoPer100Gr)}` : undefined}
            />
            <Hairline inset={space.l} />
            <Row label="Oszczędność na kilometr" value={cur.netPerKmGr != null ? fmtZl(Math.round(cur.netPerKmGr)) : '—'} />
            <Hairline inset={space.l} />
            <Row
              label="Wydatki na paliwo"
              value={fmtZl(cur.lpgCashGr + cur.petrolGr)}
              sub={`LPG ${fmtZl(cur.lpgCashGr, { decimals: 0 })} · benzyna ${fmtZl(cur.petrolGr, { decimals: 0 })}${cur.petrolShareBp != null ? ` (${fmtPercent(cur.petrolShareBp, 0)})` : ''}`}
            />
            <Hairline inset={space.l} />
            <Row
              label="Średnie ceny"
              value={cur.avgLpgPriceMilli != null ? fmtPrice(cur.avgLpgPriceMilli) : '—'}
              sub={cur.avgPetrolPriceMilli != null ? `benzyna (z zakupów) ${fmtPrice(cur.avgPetrolPriceMilli)}` : 'LPG, ważona litrami'}
            />
          </Section>
        )}

        {months.length > 1 ? (
          <Section title="Oszczędności miesięcznie">
            <View style={{ padding: space.l, gap: space.m }}>
              <BarChart
                bars={months.map((m) => ({
                  key: String(m.start),
                  label: fmtMonth(m.start),
                  detail: fmtMonth(m.start, { long: true }),
                  value: m.stats.netGr,
                  color: m.stats.netGr >= 0 ? c.chartLpg : c.loss,
                }))}
                yFormat={zlAxis}
                summary={`Oszczędności netto w ${months.length} miesiącach.`}
              />
              <MonthTable months={months.slice(-6).reverse()} />
            </View>
          </Section>
        ) : null}

        <Section title="Spalanie LPG w pomiarach">
          <View style={{ padding: space.l, gap: space.s }}>
            {intervals.length > 1 ? (
              <>
                <LineChart
                  series={consSeries}
                  dots
                  yFormat={(v) => fmtScaled(v, 2, 1)}
                  xFormat={dateAxis}
                  summary={`Spalanie LPG w ${intervals.length} pomiarach, średnio ${cur.consumptionCl100 != null ? fmtConsumption(cur.consumptionCl100) : ''}.`}
                />
                <Txt v="caption" color={c.textMuted}>
                  Większa kropka = większa oszczędność w tym pomiarze. Przytrzymaj wykres, żeby zobaczyć wartości.
                </Txt>
              </>
            ) : (
              <ChartEmpty text="Potrzebne są co najmniej dwa pełne pomiary w tym okresie." />
            )}
          </View>
        </Section>

        {intervals.length > 1 ? (
          <Section title="Koszt 100 km">
            <View style={{ padding: space.l }}>
              <LineChart
                series={costSeries}
                includeZero
                yFormat={zlAxis}
                xFormat={dateAxis}
                summary="Koszt przejazdu 100 km na LPG w porównaniu z hipotetycznym kosztem na benzynie."
              />
            </View>
          </Section>
        ) : null}

        {priceFills.length > 1 ? (
          <Section title="Ceny paliw">
            <View style={{ padding: space.l }}>
              <LineChart
                series={priceSeries}
                yFormat={(v) => fmtScaled(v, 3, 2)}
                xFormat={dateAxis}
                summary="Ceny LPG i benzyny z kolejnych tankowań."
              />
            </View>
          </Section>
        ) : null}

        {bw.best && bw.worst ? (
          <Section title="Najlepszy i najgorszy pomiar">
            {[
              { k: 'Najlepszy', iv: bw.best },
              { k: 'Najgorszy', iv: bw.worst },
            ].map(({ k, iv }, idx) => (
              <View key={k}>
                {idx > 0 ? <Hairline inset={space.l} /> : null}
                <Row
                  label={`${k}: ${serial('lpg', ledger.fillInfo.get(iv.id)?.serial ?? 0)}`}
                  sub={`${fmtDate(iv.closingAt)} · ${fmtKm(iv.distanceM)} · ${fmtConsumption(iv.consumptionCl100)}`}
                  value={`${fmtZl(Math.round((iv.grossGr * 100_000) / iv.distanceM))}/100`}
                  onPress={() => router.push({ pathname: '/lpg/[id]', params: { id: iv.id } })}
                />
              </View>
            ))}
          </Section>
        ) : null}

        <Section title="Progi oszczędności">
          {ms.map((m, i) => (
            <View key={m.thresholdGr}>
              {i > 0 ? <Hairline inset={space.l} /> : null}
              <View style={styles.milestone} accessible accessibilityLabel={`${m.label}: ${m.reachedAt ? `osiągnięty ${fmtDate(m.reachedAt)}` : 'jeszcze nie'}`}>
                <View style={[styles.badge, { backgroundColor: m.reachedAt ? c.pylon : c.surfaceAlt }]}>
                  <Icon name="trophy" size={18} color={m.reachedAt ? c.lpg : c.textMuted} />
                </View>
                <View style={{ flex: 1 }}>
                  <Txt v="bodyStrong" color={m.reachedAt ? c.text : c.textMuted}>
                    {m.label}
                  </Txt>
                  <Txt v="caption" color={c.textMuted} num>
                    {fmtZl(m.thresholdGr, { decimals: 0 })}
                  </Txt>
                </View>
                <Txt v="caption" color={c.textMuted} num>
                  {m.reachedAt ? fmtDate(m.reachedAt) : `brakuje ${fmtZl(Math.max(0, m.thresholdGr - totals.netGr), { decimals: 0 })}`}
                </Txt>
              </View>
            </View>
          ))}
        </Section>

        <Pressable accessibilityRole="button" onPress={() => router.push('/simulator')} style={[styles.sim, { backgroundColor: c.surface }]}>
          <Icon name="science" size={22} color={c.lpgInk} />
          <View style={{ flex: 1 }}>
            <Txt v="bodyStrong">Symulator cen</Txt>
            <Txt v="caption" color={c.textMuted}>
              Ile dawałoby LPG przy innych cenach paliw?
            </Txt>
          </View>
          <Icon name="chevron" size={20} color={c.textMuted} />
        </Pressable>
      </ScrollView>
    </View>
  );
}

function Kpi({ label, value, color, small }: { label: string; value: string; color?: string; small?: boolean }) {
  const { c } = useTheme();
  return (
    <View style={{ flex: 1, gap: 2 }} accessible accessibilityLabel={`${label}: ${value}`}>
      <Txt v="caption" color={c.textMuted}>
        {label}
      </Txt>
      <Txt v={small ? 'figureS' : 'figureM'} num color={color}>
        {value}
      </Txt>
    </View>
  );
}

function MonthTable({ months }: { months: ReturnType<typeof monthlyBuckets> }) {
  const { c } = useTheme();
  return (
    <View accessibilityLabel="Tabela miesięcy">
      <View style={[styles.tr, { borderBottomColor: c.hairline }]}>
        {['Miesiąc', 'Netto', 'Dystans', 'Spalanie'].map((h, i) => (
          <Txt key={h} v="caption" color={c.textMuted} style={[styles.td, i > 0 && { textAlign: 'right' }]}>
            {h}
          </Txt>
        ))}
      </View>
      {months.map((m, idx) => {
        const prevMonth = months[idx + 1];
        const d = prevMonth ? changeBp(m.stats.netGr, prevMonth.stats.netGr) : null;
        return (
          <View key={m.start} style={[styles.tr, { borderBottomColor: c.hairline }]} accessible accessibilityLabel={`${fmtMonth(m.start, { long: true })}: ${fmtZl(m.stats.netGr)}`}>
            <Txt v="caption" style={styles.td}>
              {fmtMonth(m.start)}
            </Txt>
            <View style={[styles.td, { alignItems: 'flex-end' }]}>
              <Txt v="label" num color={m.stats.netGr < 0 ? c.loss : undefined}>
                {fmtZl(m.stats.netGr, { decimals: 0 })}
              </Txt>
              {d != null ? (
                <Txt v="caption" num color={c.textMuted} style={{ fontSize: 11 }}>
                  {fmtPercent(d, 0, { sign: true })} m/m
                </Txt>
              ) : null}
            </View>
            <Txt v="caption" num style={[styles.td, { textAlign: 'right' }]}>
              {m.stats.distanceM ? fmtKm(m.stats.distanceM) : '—'}
            </Txt>
            <Txt v="caption" num style={[styles.td, { textAlign: 'right' }]}>
              {m.stats.consumptionCl100 != null ? fmtScaled(m.stats.consumptionCl100, 2, 2) : '—'}
            </Txt>
          </View>
        );
      })}
    </View>
  );
}

const styles = StyleSheet.create({
  kpis: { flexDirection: 'row', gap: space.m },
  chips: { flexDirection: 'row', flexWrap: 'wrap', gap: space.s },
  pylon: { borderRadius: radius.l, padding: 6 },
  panel: { borderRadius: radius.m, padding: space.l, gap: space.xs },
  milestone: { flexDirection: 'row', alignItems: 'center', gap: space.m, padding: space.l },
  badge: { width: 36, height: 36, borderRadius: radius.m, alignItems: 'center', justifyContent: 'center' },
  sim: { flexDirection: 'row', alignItems: 'center', gap: space.m, padding: space.l, borderRadius: radius.l },
  tr: { flexDirection: 'row', paddingVertical: space.s, borderBottomWidth: StyleSheet.hairlineWidth, alignItems: 'center' },
  td: { flex: 1 },
});
