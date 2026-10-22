import { router } from 'expo-router';
import { useMemo } from 'react';
import { Pressable, ScrollView, StyleSheet, View } from 'react-native';
import Animated, { FadeIn } from 'react-native-reanimated';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { useStore } from '@/data/store';
import { fmtConsumption, fmtDate, fmtKm, fmtLitres, fmtPercent, fmtPrice, fmtZl, fmtZlBare } from '@/domain/format';
import { cumulativeSeries, milestones } from '@/domain/periods';
import { Fab } from '@/ui/Fab';
import { confidenceLabel, kmEstimate, monthsEstimate, serial } from '@/ui/labels';
import { PaybackTrack } from '@/ui/PaybackTrack';
import { FuelTab, Hairline, Icon, Row, Section, Txt } from '@/ui/primitives';
import { RollingNumber } from '@/ui/RollingNumber';
import { gutter, radius, space, useTheme } from '@/ui/theme';

export default function Dashboard() {
  const { data, ledger, totals, forecast } = useStore();
  const { c } = useTheme();
  const insets = useSafeAreaInsets();
  const s = data.settings;
  const hidden = new Set(s.dashboardHidden);

  const lastInterval = ledger.intervals[ledger.intervals.length - 1] ?? null;
  const lastFill = ledger.fills[ledger.fills.length - 1] ?? null;
  const lastFillInfo = lastFill ? ledger.fillInfo.get(lastFill.id) : null;
  const series = useMemo(() => cumulativeSeries(ledger), [ledger]);
  const nextMilestone = useMemo(() => milestones(series, s.installCostGr).find((m) => m.reachedAt == null) ?? null, [series, s.installCostGr]);

  const negative = totals.netGr < 0;
  const paidBack = forecast.paidBack;
  const heroColor = negative ? c.lossOnPylon : c.onPylon;
  const heroLabel = paidBack ? 'Instalacja spłacona. Zaoszczędziłeś' : negative ? 'Na razie jesteś na minusie' : 'Zaoszczędziłeś na paliwie';
  const lastPetrolPrice = s.lastPetrolPriceMilli;
  const lastLpgPrice = s.lastLpgPriceMilli;

  const paidTotal = totals.lpgCountedGr + totals.petrolGr;
  const compareMax = Math.max(totals.hypoGr, paidTotal, 1);

  return (
    <View style={{ flex: 1, backgroundColor: c.ground }}>
      <ScrollView contentContainerStyle={{ paddingTop: insets.top + space.m, paddingHorizontal: gutter, paddingBottom: 112, gap: space.xl }}>
        <View style={styles.header}>
          <View style={{ flex: 1 }}>
            <Txt v="headline" accessibilityRole="header">
              {s.carName}
            </Txt>
            <Txt v="caption" color={c.textMuted}>
              Instalacja LPG {fmtZl(s.installCostGr, { decimals: 0 })}
              {s.installDate ? ` · od ${fmtDate(s.installDate)}` : ''}
            </Txt>
          </View>
        </View>

        {/* The totem */}
        <View style={[styles.pylon, { backgroundColor: c.pylon }]}>
          <View style={[styles.panel, { backgroundColor: c.pylonPanel }]}>
            <Txt v="label" color={c.onPylonMuted}>
              {heroLabel}
            </Txt>
            <View style={styles.heroRow}>
              <RollingNumber
                value={(negative ? '−' : '') + fmtZlBare(Math.abs(totals.netGr))}
                color={heroColor}
                accessibilityLabel={`${heroLabel}: ${fmtZl(totals.netGr)}`}
              />
              <Txt v="figureL" color={c.onPylonMuted} style={{ marginBottom: 6 }}>
                zł
              </Txt>
            </View>
            {lastInterval && !hidden.has('delta') ? (
              <Txt v="label" color={lastInterval.grossGr >= 0 ? c.lpg : c.lossOnPylon} num>
                {fmtZl(lastInterval.grossGr, { sign: true })} z ostatniego pomiaru ({fmtKm(lastInterval.distanceM)})
              </Txt>
            ) : null}
            <View style={{ marginTop: space.l }}>
              <PaybackTrack netGr={totals.netGr} installCostGr={s.installCostGr} />
            </View>
            <View style={styles.spread}>
              <Txt v="figureS" color={c.onPylon} num>
                {fmtPercent(totals.progressBp)} zwrotu
              </Txt>
              <Txt v="caption" color={c.onPylonMuted} num>
                {paidBack ? `${fmtZl(totals.balanceGr, { sign: true })} ponad koszt` : `z ${fmtZl(s.installCostGr, { decimals: 0 })}`}
              </Txt>
            </View>
          </View>

          <View style={styles.pair}>
            <View style={[styles.panel, styles.half, { backgroundColor: c.pylonPanel }]} accessible accessibilityLabel={`Do zwrotu: ${fmtZl(totals.remainingGr)}`}>
              <Txt v="label" color={c.onPylonMuted}>
                Do zwrotu
              </Txt>
              <RollingNumber value={fmtZlBare(totals.remainingGr, 0)} v="display" color={c.onPylon} />
              <Txt v="caption" color={c.onPylonMuted}>
                złotych
              </Txt>
            </View>
            <Pressable
              accessibilityRole="button"
              accessibilityLabel={`Szacunkowo ${kmEstimate(forecast.base?.remainingKm ?? null)} kilometrów do zwrotu, ${confidenceLabel[forecast.confidence]}`}
              onPress={() => router.push('/stats')}
              style={[styles.panel, styles.half, { backgroundColor: c.pylonPanel }]}
            >
              <Txt v="label" color={c.onPylonMuted}>
                Km do zwrotu
              </Txt>
              {paidBack ? (
                <Txt v="display" color={c.lpg}>0</Txt>
              ) : forecast.base?.remainingKm != null ? (
                <RollingNumber value={kmEstimate(forecast.base.remainingKm)} v="display" color={c.onPylon} />
              ) : (
                <Txt v="display" color={c.onPylonMuted}>—</Txt>
              )}
              <View style={styles.confidence}>
                <View style={[styles.dot, { backgroundColor: forecast.confidence === 'high' ? c.gainOnPylon : forecast.confidence === 'medium' ? c.lpg : c.onPylonMuted }]} />
                <Txt v="caption" color={c.onPylonMuted}>
                  {forecast.base && forecast.base.remainingKm == null && !paidBack ? 'przy tym tempie brak zwrotu' : `szacunek, ${confidenceLabel[forecast.confidence]}`}
                </Txt>
              </View>
            </Pressable>
          </View>

          <View style={styles.pair}>
            <View style={[styles.panel, styles.half, { backgroundColor: c.pylonPanel }]} accessible accessibilityLabel={`LPG: wydane ${fmtZl(totals.lpgCashGr)}`}>
              <View style={styles.spread}>
                <FuelTab fuel="lpg" />
                <Txt v="figureS" color={c.onPylon} num>
                  {lastLpgPrice ? fmtPrice(lastLpgPrice).replace(' zł/l', '') : '—'}
                </Txt>
              </View>
              <Txt v="figureM" color={c.onPylon} num style={{ marginTop: space.s }}>
                {fmtZl(totals.lpgCashGr, { decimals: 0 })}
              </Txt>
              <Txt v="caption" color={c.onPylonMuted}>
                wydane na LPG
              </Txt>
            </View>
            <View style={[styles.panel, styles.half, { backgroundColor: c.pylonPanel }]} accessible accessibilityLabel={`Benzyna: dokupione ${fmtZl(totals.petrolGr)}`}>
              <View style={styles.spread}>
                <FuelTab fuel="pb" />
                <Txt v="figureS" color={c.onPylon} num>
                  {lastPetrolPrice ? fmtPrice(lastPetrolPrice).replace(' zł/l', '') : '—'}
                </Txt>
              </View>
              <Txt v="figureM" color={c.onPylon} num style={{ marginTop: space.s }}>
                {fmtZl(totals.petrolGr, { decimals: 0 })}
              </Txt>
              <Txt v="caption" color={c.onPylonMuted}>
                dokupiona benzyna
              </Txt>
            </View>
          </View>
        </View>

        {ledger.fills.length === 0 ? <FirstSteps /> : null}
        {ledger.fills.length > 0 && ledger.intervals.length === 0 ? <MeasuringNote /> : null}

        {lastFill && lastFillInfo ? (
          <Section title="Ostatnie tankowanie">
            <Pressable
              accessibilityRole="button"
              accessibilityLabel={`Ostatnie tankowanie ${fmtDate(lastFill.at)}, ${fmtLitres(lastFill.volumeMl)}, ${fmtZl(lastFill.costGr)}`}
              onPress={() => router.push({ pathname: '/lpg/[id]', params: { id: lastFill.id } })}
              android_ripple={{ color: c.surfacePressed }}
              style={{ padding: space.l, gap: space.s }}
            >
              <View style={styles.spread}>
                <Txt v="figureS" color={c.lpgInk}>
                  {serial('lpg', lastFillInfo.serial)}
                </Txt>
                <Txt v="caption" color={c.textMuted}>
                  {fmtDate(lastFill.at)}
                </Txt>
              </View>
              <View style={styles.stats3}>
                <Stat label="Dystans" value={lastFill.tripM != null ? fmtKm(lastFill.tripM) : '—'} />
                <Stat label="LPG" value={fmtLitres(lastFill.volumeMl)} />
                <Stat label="Zapłacono" value={fmtZl(lastFill.costGr)} />
              </View>
              {lastFillInfo.role === 'closing' && lastInterval?.id === lastFill.id ? (
                <>
                  <Hairline />
                  <View style={styles.stats3}>
                    <Stat label="Spalanie" value={fmtConsumption(lastInterval.consumptionCl100)} />
                    <Stat label="Na benzynie" value={fmtZl(lastInterval.hypoGr)} />
                    <Stat label="Oszczędność" value={fmtZl(lastInterval.grossGr, { sign: true })} color={lastInterval.grossGr >= 0 ? c.gain : c.loss} />
                  </View>
                </>
              ) : (
                <Txt v="caption" color={c.textMuted}>
                  {lastFillInfo.role === 'anchor' ? 'Start pomiaru: wynik przy następnym pełnym tankowaniu.' : 'Tankowanie częściowe: wynik doliczy się przy pełnym baku.'}
                </Txt>
              )}
            </Pressable>
          </Section>
        ) : null}

        {totals.intervalCount > 0 && !hidden.has('comparison') ? (
          <Section title="Benzyna kontra rzeczywistość">
            <View style={{ padding: space.l, gap: space.m }}>
              <CompareBar label="Gdybyś jeździł tylko na benzynie" valueGr={totals.hypoGr} max={compareMax} color={c.textMuted} />
              <CompareBar label="Zapłaciłeś (LPG + dokupiona benzyna)" valueGr={paidTotal} max={compareMax} color={c.lpg} split={{ first: totals.lpgCountedGr, second: totals.petrolGr, secondColor: c.petrol }} />
              <Txt v="caption" color={c.textMuted}>
                Na zmierzonym dystansie {fmtKm(totals.measuredDistanceM)}. Benzyna liczona przy {fmtConsumption(Math.round(s.refConsumptionMl100 / 10))} i cenach z dni tankowań.
              </Txt>
            </View>
          </Section>
        ) : null}

        {totals.intervalCount > 0 && !hidden.has('balance') ? (
          <Section title="Bilans">
            <Row label="Zmierzony dystans" value={fmtKm(totals.measuredDistanceM)} sub={`${totals.intervalCount} ${totals.intervalCount === 1 ? 'pełny pomiar' : 'pełnych pomiarów'}`} />
            <Hairline inset={space.l} />
            <Row label="Oszczędność na 100 km" value={totals.netPer100Gr != null ? fmtZl(totals.netPer100Gr) : '—'} sub="po odjęciu dokupionej benzyny" />
            <Hairline inset={space.l} />
            <Row label="Średnie spalanie LPG" value={totals.consumptionCl100 != null ? fmtConsumption(totals.consumptionCl100) : '—'} sub="ważone: litry / kilometry" />
            <Hairline inset={space.l} />
            <Row label="Oszczędność przed benzyną" value={fmtZl(totals.grossGr)} sub="tylko LPG kontra jazda na benzynie" />
            <Hairline inset={space.l} />
            <Row
              label="Bilans inwestycji"
              value={fmtZl(totals.balanceGr, { sign: true })}
              valueColor={totals.balanceGr >= 0 ? c.gain : c.loss}
              sub="oszczędności minus koszt instalacji"
            />
          </Section>
        ) : null}

        {forecast.base && !hidden.has('forecast') && !paidBack ? (
          <Section title="Prognoza zwrotu" right={<Txt v="caption" color={c.textMuted}>{confidenceLabel[forecast.confidence]}</Txt>}>
            <View style={{ padding: space.l, gap: space.m }}>
              {forecast.base.remainingKm == null ? (
                <Txt v="body">Przy obecnym tempie (z dokupioną benzyną) instalacja się nie zwraca. Prognoza wróci, gdy oszczędność na kilometr będzie dodatnia.</Txt>
              ) : (
                <>
                  <Txt v="body">
                    Przy średniej {fmtZl(Math.round(forecast.base.grPerKm * 100))} na 100 km zostało około{' '}
                    <Txt v="bodyStrong">{kmEstimate(forecast.base.remainingKm)} km</Txt>
                    {forecast.roughMonths != null ? `, czyli przy Twoim tempie jazdy ${monthsEstimate(forecast.roughMonths)}` : ''}.
                  </Txt>
                  {forecast.optimistic && forecast.pessimistic ? (
                    <View style={styles.stats3}>
                      <Stat label="Gorszy scenariusz" value={`${kmEstimate(forecast.pessimistic.remainingKm)} km`} />
                      <Stat label="Bazowy" value={`${kmEstimate(forecast.base.remainingKm)} km`} />
                      <Stat label="Lepszy" value={`${kmEstimate(forecast.optimistic.remainingKm)} km`} />
                    </View>
                  ) : null}
                </>
              )}
              {forecast.confidence === 'low' ? (
                <Txt v="caption" color={c.textMuted}>
                  To dopiero początek pomiarów, szacunek może się mocno zmienić. Pewność rośnie po kilku pełnych tankowaniach.
                </Txt>
              ) : null}
            </View>
          </Section>
        ) : null}

        {nextMilestone && totals.intervalCount > 0 && !hidden.has('milestones') ? (
          <Animated.View entering={FadeIn.duration(300)} style={[styles.milestone, { backgroundColor: c.surface }]}>
            <Icon name="trophy" size={22} color={c.lpgInk} />
            <View style={{ flex: 1 }}>
              <Txt v="bodyStrong">Następny próg: {nextMilestone.label}</Txt>
              <Txt v="caption" color={c.textMuted} num>
                brakuje {fmtZl(Math.max(0, nextMilestone.thresholdGr - totals.netGr))}
              </Txt>
            </View>
          </Animated.View>
        ) : null}
      </ScrollView>
      <Fab />
    </View>
  );
}

function Stat({ label, value, color }: { label: string; value: string; color?: string }) {
  const { c } = useTheme();
  return (
    <View style={{ flex: 1, gap: 2 }} accessible accessibilityLabel={`${label}: ${value}`}>
      <Txt v="caption" color={c.textMuted}>
        {label}
      </Txt>
      <Txt v="figureS" num color={color}>
        {value}
      </Txt>
    </View>
  );
}

function CompareBar({ label, valueGr, max, color, split }: { label: string; valueGr: number; max: number; color: string; split?: { first: number; second: number; secondColor: string } }) {
  const { c } = useTheme();
  const w = Math.max(0, valueGr) / max;
  return (
    <View style={{ gap: space.xs }} accessible accessibilityLabel={`${label}: ${fmtZl(valueGr)}`}>
      <View style={styles.spread}>
        <Txt v="caption" color={c.textMuted} style={{ flex: 1 }}>
          {label}
        </Txt>
        <Txt v="figureS" num>
          {fmtZl(valueGr)}
        </Txt>
      </View>
      <View style={[styles.barTrack, { backgroundColor: c.surfaceAlt }]}>
        {split ? (
          <View style={{ flexDirection: 'row', width: `${w * 100}%`, height: '100%' }}>
            <View style={{ flex: Math.max(0, split.first), backgroundColor: color }} />
            <View style={{ flex: Math.max(0, split.second), backgroundColor: split.secondColor }} />
          </View>
        ) : (
          <View style={{ width: `${w * 100}%`, height: '100%', backgroundColor: color }} />
        )}
      </View>
    </View>
  );
}

function FirstSteps() {
  const { c } = useTheme();
  const steps = [
    'Zatankuj LPG do pełna.',
    'Wyzeruj licznik podróży.',
    'Dodaj to tankowanie. Ono tylko rozpoczyna pomiar.',
    'Przy następnym pełnym baku wpisz dystans z licznika i litry. Wtedy zobaczysz pierwsze spalanie i oszczędność.',
  ];
  return (
    <Section title="Jak zacząć">
      <View style={{ padding: space.l, gap: space.m }}>
        {steps.map((t, i) => (
          <View key={i} style={{ flexDirection: 'row', gap: space.m }}>
            <View style={[styles.stepNo, { backgroundColor: c.pylon }]}>
              <Txt v="figureS" color={c.lpg}>
                {i + 1}
              </Txt>
            </View>
            <Txt v="body" style={{ flex: 1 }}>
              {t}
            </Txt>
          </View>
        ))}
      </View>
    </Section>
  );
}

function MeasuringNote() {
  const { c } = useTheme();
  return (
    <View style={[styles.milestone, { backgroundColor: c.surface }]}>
      <Icon name="route" size={22} color={c.lpgInk} />
      <Txt v="body" style={{ flex: 1 }}>
        Pomiar trwa. Przy następnym pełnym tankowaniu wpisz dystans z licznika podróży, a zobaczysz pierwsze spalanie i oszczędność.
      </Txt>
    </View>
  );
}

const styles = StyleSheet.create({
  header: { flexDirection: 'row', alignItems: 'center', minHeight: 48 },
  pylon: { borderRadius: radius.l, padding: 6, gap: 6 },
  panel: { borderRadius: radius.m, padding: space.l, gap: space.xxs },
  heroRow: { flexDirection: 'row', alignItems: 'flex-end', gap: space.s, flexWrap: 'wrap' },
  spread: { flexDirection: 'row', justifyContent: 'space-between', alignItems: 'center', gap: space.s },
  pair: { flexDirection: 'row', gap: 6 },
  half: { flex: 1 },
  confidence: { flexDirection: 'row', alignItems: 'center', gap: 6, marginTop: 2 },
  dot: { width: 8, height: 8, borderRadius: 4 },
  stats3: { flexDirection: 'row', gap: space.m },
  barTrack: { height: 12, borderRadius: 3, overflow: 'hidden' },
  milestone: { flexDirection: 'row', alignItems: 'center', gap: space.m, padding: space.l, borderRadius: radius.l },
  stepNo: { width: 28, height: 28, borderRadius: 6, alignItems: 'center', justifyContent: 'center' },
});
