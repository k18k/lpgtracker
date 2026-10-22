import { useState } from 'react';
import { KeyboardAvoidingView, Platform, ScrollView, StyleSheet, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { useStore } from '@/data/store';
import { fmtConsumption, fmtZl, toInputDecimal } from '@/domain/format';
import { simulate } from '@/domain/forecast';
import { parseDecimal } from '@/domain/money';
import { NumberField } from '@/ui/fields';
import { kmEstimate } from '@/ui/labels';
import { Note, Txt } from '@/ui/primitives';
import { ScreenHeader } from '@/ui/ScreenHeader';
import { gutter, radius, space, useTheme } from '@/ui/theme';

/** What-if: the owner's measured consumption and petrol habit at other fuel prices. */
export default function Simulator() {
  const { data, totals } = useStore();
  const { c } = useTheme();
  const insets = useSafeAreaInsets();
  const s = data.settings;
  const measured = totals.consumptionCl100;

  const [lpg, setLpg] = useState(toInputDecimal(s.lastLpgPriceMilli ?? 3200, 3, 2));
  const [pb, setPb] = useState(toInputDecimal(s.lastPetrolPriceMilli ?? 6500, 3, 2));
  const [cons, setCons] = useState(toInputDecimal(measured ?? Math.round((s.refConsumptionMl100 * 1.18) / 10), 2, 2));
  const [ref, setRef] = useState(toInputDecimal(s.refConsumptionMl100, 3, 1));

  const lpgMilli = parseDecimal(lpg, 3);
  const pbMilli = parseDecimal(pb, 3);
  const consCl = parseDecimal(cons, 2);
  const refMl = parseDecimal(ref, 3);
  const petrolPer100Gr = totals.measuredDistanceM > 0 ? (totals.petrolGr * 100_000) / totals.measuredDistanceM : 0;

  const r =
    lpgMilli && pbMilli && consCl && refMl
      ? simulate({ lpgPriceMilli: lpgMilli, petrolPriceMilli: pbMilli, lpgConsumptionCl100: consCl, refConsumptionMl100: refMl, petrolPer100Gr, remainingGr: totals.remainingGr })
      : null;

  return (
    <KeyboardAvoidingView behavior={Platform.OS === 'ios' ? 'padding' : undefined} style={{ flex: 1, backgroundColor: c.ground }}>
      <ScreenHeader title="Symulator cen" />
      <ScrollView keyboardShouldPersistTaps="handled" contentContainerStyle={{ paddingHorizontal: gutter, paddingBottom: insets.bottom + space.xxl, gap: space.l }}>
        <Txt v="body" color={c.textMuted}>
          Sprawdź, ile dawałoby LPG przy innych cenach. Biorę Twoje zmierzone spalanie i dotychczasowe dokupowanie benzyny ({fmtZl(Math.round(petrolPer100Gr))} na 100 km).
        </Txt>
        <View style={styles.pair}>
          <View style={{ flex: 1 }}>
            <NumberField label="Cena LPG" unit="zł/l" value={lpg} onChangeText={setLpg} />
          </View>
          <View style={{ flex: 1 }}>
            <NumberField label="Cena benzyny" unit="zł/l" value={pb} onChangeText={setPb} />
          </View>
        </View>
        <View style={styles.pair}>
          <View style={{ flex: 1 }}>
            <NumberField label="Spalanie LPG" unit="l/100" value={cons} onChangeText={setCons} hint={measured ? `zmierzone: ${fmtConsumption(measured)}` : 'jeszcze nie zmierzone'} />
          </View>
          <View style={{ flex: 1 }}>
            <NumberField label="Spalanie benzyny" unit="l/100" value={ref} onChangeText={setRef} />
          </View>
        </View>

        {r ? (
          <View style={[styles.pylon, { backgroundColor: c.pylon }]}>
            <View style={[styles.panel, { backgroundColor: c.pylonPanel }]}>
              <Txt v="label" color={c.onPylonMuted}>
                Oszczędność na 100 km
              </Txt>
              <Txt v="display" color={r.netPer100Gr >= 0 ? c.lpg : c.lossOnPylon} num>
                {fmtZl(Math.round(r.netPer100Gr), { sign: true })}
              </Txt>
              <Txt v="caption" color={c.onPylonMuted} num>
                benzyna {fmtZl(Math.round(r.petrolOnlyPer100Gr))} − LPG {fmtZl(Math.round(r.lpgPer100Gr))} − dokupiona benzyna {fmtZl(Math.round(petrolPer100Gr))}
              </Txt>
            </View>
            <View style={[styles.panel, { backgroundColor: c.pylonPanel, flexDirection: 'row', gap: space.l }]}>
              {[1000, 10_000].map((km) => (
                <View key={km} style={{ flex: 1 }}>
                  <Txt v="caption" color={c.onPylonMuted}>
                    Po {km === 1000 ? '1000' : '10 000'} km
                  </Txt>
                  <Txt v="figureM" color={c.onPylon} num>
                    {fmtZl(Math.round((r.netPer100Gr * km) / 100), { sign: true, decimals: 0 })}
                  </Txt>
                </View>
              ))}
              <View style={{ flex: 1 }}>
                <Txt v="caption" color={c.onPylonMuted}>
                  Do zwrotu
                </Txt>
                <Txt v="figureM" color={c.onPylon} num>
                  {r.remainingKm == null ? 'brak' : `${kmEstimate(r.remainingKm)} km`}
                </Txt>
              </View>
            </View>
          </View>
        ) : (
          <Note>Uzupełnij wszystkie cztery pola.</Note>
        )}
        <Note>To symulacja, nie prognoza. Nie zmienia żadnych zapisanych danych.</Note>
      </ScrollView>
    </KeyboardAvoidingView>
  );
}

const styles = StyleSheet.create({
  pair: { flexDirection: 'row', gap: space.m, alignItems: 'flex-start' },
  pylon: { borderRadius: radius.l, padding: 6, gap: 6 },
  panel: { borderRadius: radius.m, padding: space.l, gap: space.xs },
});
