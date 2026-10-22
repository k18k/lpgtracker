import { router } from 'expo-router';
import { useState } from 'react';
import { KeyboardAvoidingView, Platform, Pressable, ScrollView, StyleSheet, View } from 'react-native';
import Animated, { FadeInRight, FadeOutLeft } from 'react-native-reanimated';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { useStore } from '@/data/store';
import { fmtZlBare, toInputDecimal } from '@/domain/format';
import { parseDecimal } from '@/domain/money';
import { newId } from '@/domain/validate';
import { DateTimeField, NumberField, TextField, Toggle } from '@/ui/fields';
import { Button, FuelTab, haptic, Icon, Txt, type IconName } from '@/ui/primitives';
import { RollingNumber } from '@/ui/RollingNumber';
import { gutter, radius, space, useTheme } from '@/ui/theme';

type Start = 'full-now' | 'next-fill' | 'import';

export default function Onboarding() {
  const { data, updateSettings, saveFill } = useStore();
  const { c } = useTheme();
  const insets = useSafeAreaInsets();
  const s = data.settings;
  const [step, setStep] = useState(0);

  const [carName, setCarName] = useState(s.carName);
  const [installCost, setInstallCost] = useState(toInputDecimal(s.installCostGr, 2));
  const [hasDate, setHasDate] = useState(s.installDate != null);
  const [installDate, setInstallDate] = useState(() => s.installDate ?? Date.now());
  const [refCons, setRefCons] = useState(toInputDecimal(s.refConsumptionMl100, 3, 1));
  const [lpgPrice, setLpgPrice] = useState(toInputDecimal(s.lastLpgPriceMilli, 3, 2));
  const [petrolPrice, setPetrolPrice] = useState(toInputDecimal(s.lastPetrolPriceMilli, 3, 2));
  const [tank, setTank] = useState(toInputDecimal(s.tankCapacityMl, 3));
  const [fillPct, setFillPct] = useState(String(s.tankFillPct));
  const [start, setStart] = useState<Start>('full-now');
  const [busy, setBusy] = useState(false);

  const installGr = parseDecimal(installCost, 2);
  const refMl = parseDecimal(refCons, 3);
  const lpgMilli = parseDecimal(lpgPrice, 3);
  const pbMilli = parseDecimal(petrolPrice, 3);
  const tankMl = parseDecimal(tank, 3);
  const pct = Number(fillPct);

  const stepValid = [
    true,
    !!carName.trim() && installGr != null && installGr > 0 && refMl != null && refMl > 0,
    pbMilli != null && pbMilli > 0 && (lpgPrice === '' || (lpgMilli != null && lpgMilli > 0)) && (tank === '' || tankMl != null) && pct > 0 && pct <= 100,
    true,
  ][step];

  const finish = async () => {
    setBusy(true);
    try {
      await updateSettings({
        carName: carName.trim(),
        installCostGr: installGr ?? s.installCostGr,
        installDate: hasDate ? installDate : null,
        refConsumptionMl100: refMl ?? s.refConsumptionMl100,
        lastLpgPriceMilli: lpgMilli,
        lastPetrolPriceMilli: pbMilli,
        tankCapacityMl: tank === '' ? null : tankMl,
        tankFillPct: pct,
        onboarded: true,
      });
      if (start === 'full-now') {
        const now = Date.now();
        await saveFill({
          id: newId('lpg'),
          at: now,
          tripM: null,
          volumeMl: 0,
          costGr: 0,
          priceMilli: lpgMilli ?? 0,
          petrolPriceMilli: pbMilli ?? 0,
          full: true,
          restart: false,
          odometerKm: null,
          note: 'Start ewidencji z pełnym zbiornikiem',
          createdAt: now,
          updatedAt: now,
        });
      }
      haptic.success();
      router.replace('/');
      if (start === 'import') router.push('/import');
    } finally {
      setBusy(false);
    }
  };

  const next = () => (step < 3 ? setStep(step + 1) : finish());

  return (
    <KeyboardAvoidingView behavior={Platform.OS === 'ios' ? 'padding' : undefined} style={{ flex: 1, backgroundColor: c.ground }}>
      <ScrollView keyboardShouldPersistTaps="handled" contentContainerStyle={{ paddingTop: insets.top + space.l, paddingHorizontal: gutter, paddingBottom: space.xl, gap: space.xl, flexGrow: 1 }}>
        <View style={styles.progress} accessibilityLabel={`Krok ${step + 1} z 4`}>
          {[0, 1, 2, 3].map((i) => (
            <View key={i} style={[styles.progressCell, { backgroundColor: i <= step ? c.lpg : c.surfaceAlt }]} />
          ))}
        </View>

        <Animated.View key={step} entering={FadeInRight.duration(240)} exiting={FadeOutLeft.duration(160)} style={{ gap: space.xl }}>
          {step === 0 ? <Welcome /> : null}

          {step === 1 ? (
            <>
              <Txt v="headline" accessibilityRole="header">
                Samochód i instalacja
              </Txt>
              <TextField label="Samochód" value={carName} onChangeText={setCarName} />
              <NumberField label="Koszt instalacji LPG" unit="zł" value={installCost} onChangeText={setInstallCost} hint="Kwota, która ma się zwrócić." />
              <NumberField
                label="Spalanie benzyny (punkt odniesienia)"
                unit="l/100 km"
                value={refCons}
                onChangeText={setRefCons}
                hint="Ile spalałby samochód na samej benzynie. Na tej podstawie liczę, ile kosztowałaby jazda bez LPG. Zmienisz to w każdej chwili, a historia się przeliczy."
              />
              <Toggle label="Znam datę montażu" value={hasDate} onChange={setHasDate} />
              {hasDate ? <DateTimeField label="Data montażu instalacji" value={installDate} onChange={setInstallDate} dateOnly /> : null}
            </>
          ) : null}

          {step === 2 ? (
            <>
              <Txt v="headline" accessibilityRole="header">
                Ceny i zbiornik
              </Txt>
              <Txt v="body" color={c.textMuted}>
                Ceny zapamiętam jako domyślne przy kolejnych tankowaniach. Zmiana ceny nigdy nie zmienia tankowań już zapisanych.
              </Txt>
              <View style={styles.pair}>
                <View style={{ flex: 1, gap: space.s }}>
                  <FuelTab fuel="lpg" small />
                  <NumberField label="Cena LPG" unit="zł/l" value={lpgPrice} onChangeText={setLpgPrice} />
                </View>
                <View style={{ flex: 1, gap: space.s }}>
                  <FuelTab fuel="pb" small />
                  <NumberField label="Cena benzyny" unit="zł/l" value={petrolPrice} onChangeText={setPetrolPrice} />
                </View>
              </View>
              <View style={styles.pair}>
                <View style={{ flex: 1.4 }}>
                  <NumberField label="Pojemność zbiornika LPG" unit="l" value={tank} onChangeText={setTank} />
                </View>
                <View style={{ flex: 1 }}>
                  <NumberField label="Napełnienie" unit="%" value={fillPct} onChangeText={setFillPct} integer />
                </View>
              </View>
              <Txt v="caption" color={c.textMuted}>
                Służy tylko do ostrzeżeń przy podejrzanych wpisach, np. gdy litrów jest więcej niż mieści zbiornik.
                {tankMl && pct > 0 ? ` Do pełna wejdzie ok. ${Math.round((tankMl * pct) / 100 / 1000)} l.` : ''}
              </Txt>
            </>
          ) : null}

          {step === 3 ? (
            <>
              <Txt v="headline" accessibilityRole="header">
                Od czego zaczynamy?
              </Txt>
              <StartOption
                icon="propane"
                title="Mam teraz pełny zbiornik LPG"
                sub="Zaczynam pomiar od teraz. Wyzeruj licznik podróży, a przy następnym pełnym tankowaniu wpiszesz dystans."
                selected={start === 'full-now'}
                onPress={() => setStart('full-now')}
              />
              <StartOption
                icon="fuel"
                title="Zacznę przy najbliższym tankowaniu"
                sub="Pierwsze pełne tankowanie rozpocznie pomiar. Nie liczy się jeszcze do spalania."
                selected={start === 'next-fill'}
                onPress={() => setStart('next-fill')}
              />
              <StartOption
                icon="download"
                title="Przenoszę dane z innego telefonu"
                sub="Wczytam plik CSV wyeksportowany z tej aplikacji."
                selected={start === 'import'}
                onPress={() => setStart('import')}
              />
            </>
          ) : null}
        </Animated.View>

        <View style={{ flex: 1 }} />
        <View style={[styles.actions, { paddingBottom: insets.bottom }]}>
          {step > 0 ? <Button kind="text" label="Wstecz" onPress={() => setStep(step - 1)} /> : <View />}
          <Button kind="lpg" label={step === 0 ? 'Zaczynamy' : step === 3 ? 'Gotowe' : 'Dalej'} onPress={next} disabled={!stepValid} loading={busy} style={{ flex: 1 }} />
        </View>
      </ScrollView>
    </KeyboardAvoidingView>
  );
}

function Welcome() {
  const { c } = useTheme();
  const [demo] = useState(() => fmtZlBare(128640));
  return (
    <View style={{ gap: space.xl }}>
      <View style={{ flexDirection: 'row', alignItems: 'center', gap: space.s }}>
        <FuelTab fuel="lpg" />
        <Txt v="display" accessibilityRole="header">
          Zwrot LPG
        </Txt>
      </View>
      <View style={[styles.pylon, { backgroundColor: c.pylon }]}>
        <View style={[styles.panel, { backgroundColor: c.pylonPanel }]}>
          <Txt v="label" color={c.onPylonMuted}>
            Tak będzie wyglądać Twoja oszczędność
          </Txt>
          <View style={{ flexDirection: 'row', alignItems: 'flex-end', gap: space.s }}>
            <RollingNumber value={demo} color={c.onPylon} accessibilityLabel="Przykład: 1286,40 zł" />
            <Txt v="figureL" color={c.onPylonMuted} style={{ marginBottom: 6 }}>
              zł
            </Txt>
          </View>
          <Txt v="caption" color={c.onPylonMuted}>
            przykład, nie Twoje dane
          </Txt>
        </View>
      </View>
      <View style={{ gap: space.m }}>
        {[
          'Ile naprawdę oszczędzasz na LPG, po odjęciu każdej dokupionej benzyny.',
          'Ile z instalacji już się zwróciło i ile kilometrów jeszcze zostało.',
          'Spalanie liczone uczciwie: od pełnego do pełnego baku.',
          'Wszystko zostaje w telefonie. Bez konta, bez internetu, z eksportem do CSV.',
        ].map((t) => (
          <View key={t} style={{ flexDirection: 'row', gap: space.m }}>
            <View style={[styles.bullet, { backgroundColor: c.lpg }]} />
            <Txt v="body" style={{ flex: 1 }}>
              {t}
            </Txt>
          </View>
        ))}
      </View>
    </View>
  );
}

function StartOption({ icon, title, sub, selected, onPress }: { icon: IconName; title: string; sub: string; selected: boolean; onPress: () => void }) {
  const { c } = useTheme();
  return (
    <Pressable
        accessibilityRole="radio"
        accessibilityState={{ checked: selected }}
        accessibilityLabel={title}
        accessibilityHint={sub}
        onPress={() => {
          haptic.tap();
          onPress();
        }}
        android_ripple={{ color: c.surfacePressed }}
        style={[styles.option, { backgroundColor: c.surface, borderColor: selected ? c.text : c.hairline, borderWidth: selected ? 2 : 1 }]}
      >
        <View style={[styles.optionIcon, { backgroundColor: selected ? c.pylon : c.surfaceAlt }]}>
          <Icon name={icon} size={22} color={selected ? c.lpg : c.textMuted} />
        </View>
        <View style={{ flex: 1, gap: 2 }}>
          <Txt v="bodyStrong">{title}</Txt>
          <Txt v="caption" color={c.textMuted}>
            {sub}
          </Txt>
        </View>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  progress: { flexDirection: 'row', gap: 4 },
  progressCell: { flex: 1, height: 4, borderRadius: 2 },
  pylon: { borderRadius: radius.l, padding: 6 },
  panel: { borderRadius: radius.m, padding: space.l, gap: space.xs },
  bullet: { width: 6, height: 18, borderRadius: 1.5, marginTop: 2 },
  pair: { flexDirection: 'row', gap: space.m, alignItems: 'flex-end' },
  actions: { flexDirection: 'row', gap: space.m, alignItems: 'center' },
  option: { flexDirection: 'row', gap: space.m, padding: space.l, borderRadius: radius.l, alignItems: 'flex-start' },
  optionIcon: { width: 40, height: 40, borderRadius: radius.m, alignItems: 'center', justifyContent: 'center' },
});
