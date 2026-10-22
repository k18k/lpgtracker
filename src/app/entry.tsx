import { router, useLocalSearchParams } from 'expo-router';
import { useMemo, useRef, useState } from 'react';
import { Alert, KeyboardAvoidingView, Platform, Pressable, ScrollView, StyleSheet, View, type TextInputInstance } from 'react-native';
import Animated, { FadeIn, FadeOut, LinearTransition } from 'react-native-reanimated';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { useStore } from '@/data/store';
import { fmtConsumption, fmtDateTime, fmtPercent, fmtZl, toInputDecimal } from '@/domain/format';
import { buildLedger } from '@/domain/ledger';
import { costFromPrice, divRound, parseDecimal, priceFromCost } from '@/domain/money';
import type { LpgFill, PetrolPurchase } from '@/domain/types';
import { newId, validateLpg, validatePetrol, type Issue } from '@/domain/validate';
import { DateTimeField, NumberField, TextField, Toggle, type FieldIssue } from '@/ui/fields';
import { Button, FuelTab, haptic, Icon, IconButton, Segmented, Txt } from '@/ui/primitives';
import { gutter, radius, space, useTheme } from '@/ui/theme';

type Kind = 'lpg' | 'pb';

export default function EntryScreen() {
  const params = useLocalSearchParams<{ kind?: Kind; id?: string }>();
  const { data } = useStore();
  const editingFill = params.id ? data.fills.find((f) => f.id === params.id) : undefined;
  const editingPetrol = params.id ? data.petrol.find((p) => p.id === params.id) : undefined;
  const editing = !!(editingFill || editingPetrol);
  const [kind, setKind] = useState<Kind>(editingPetrol ? 'pb' : editingFill ? 'lpg' : params.kind === 'pb' ? 'pb' : 'lpg');
  const { c } = useTheme();
  const insets = useSafeAreaInsets();

  return (
    <KeyboardAvoidingView behavior={Platform.OS === 'ios' ? 'padding' : 'height'} style={{ flex: 1, backgroundColor: c.ground }}>
      <View style={[styles.top, { paddingTop: insets.top + space.xs }]}>
        <IconButton name="close" label="Zamknij bez zapisu" onPress={() => router.back()} />
        <Txt v="title" accessibilityRole="header" style={{ flex: 1 }}>
          {editing ? 'Edycja wpisu' : 'Nowy wpis'}
        </Txt>
      </View>
      {!editing ? (
        <View style={{ paddingHorizontal: gutter, paddingBottom: space.m }}>
          <Segmented<Kind>
            value={kind}
            onChange={setKind}
            options={[
              { value: 'lpg', label: 'Tankowanie LPG', render: () => <FuelTab fuel="lpg" small /> },
              { value: 'pb', label: 'Zakup benzyny', render: () => <FuelTab fuel="pb" small /> },
            ]}
          />
        </View>
      ) : null}
      {kind === 'lpg' ? <LpgForm existing={editingFill} /> : <PetrolForm existing={editingPetrol} />}
    </KeyboardAvoidingView>
  );
}

const issueFor = (issues: Issue[], field: string, showErrors: boolean): FieldIssue => {
  const err = issues.find((i) => i.field === field && i.level === 'error');
  if (err && showErrors) return err;
  return issues.find((i) => i.field === field && i.level === 'warning') ?? null;
};

function LpgForm({ existing }: { existing?: LpgFill }) {
  const { data, saveFill, deleteFill } = useStore();
  const { c } = useTheme();
  const insets = useSafeAreaInsets();
  const s = data.settings;
  const others = useMemo(() => data.fills.filter((f) => f.id !== existing?.id), [data.fills, existing?.id]);

  const [at, setAt] = useState(() => existing?.at ?? Date.now());
  const [volume, setVolume] = useState(existing ? toInputDecimal(existing.volumeMl, 3) : '');
  const [price, setPrice] = useState(toInputDecimal(existing?.priceMilli ?? s.lastLpgPriceMilli, 3, 2));
  const [cost, setCost] = useState(existing ? toInputDecimal(existing.costGr, 2, 2) : '');
  const [source, setSource] = useState<'price' | 'cost'>('price');
  const [trip, setTrip] = useState(existing?.tripM != null ? toInputDecimal(existing.tripM, 3) : '');
  const [petrolPrice, setPetrolPrice] = useState(toInputDecimal(existing?.petrolPriceMilli ?? s.lastPetrolPriceMilli, 3, 2));
  const [full, setFull] = useState(existing?.full ?? true);
  const [restart, setRestart] = useState(existing?.restart ?? false);
  const [odo, setOdo] = useState(existing?.odometerKm != null ? String(existing.odometerKm) : '');
  const [note, setNote] = useState(existing?.note ?? '');
  const [more, setMore] = useState(!!(existing && (existing.odometerKm != null || existing.note || existing.restart || !existing.full)));
  const [showErrors, setShowErrors] = useState(false);
  const [saving, setSaving] = useState(false);
  const priceRef = useRef<TextInputInstance>(null);
  const tripRef = useRef<TextInputInstance>(null);

  const isFirst = others.filter((f) => f.at < at).length === 0;
  const volumeMl = parseDecimal(volume, 3);
  const priceMilli = parseDecimal(price, 3);
  const costIn = parseDecimal(cost, 2);
  const tripM = trip === '' ? null : parseDecimal(trip, 3);
  const petrolMilli = parseDecimal(petrolPrice, 3);

  // Price × litres -> amount, or amount ÷ litres -> price; the last edited one wins.
  const derivedCost = source === 'price' && volumeMl != null && priceMilli != null ? costFromPrice(volumeMl, priceMilli) : null;
  const derivedPrice = source === 'cost' && volumeMl && costIn != null ? priceFromCost(costIn, volumeMl) : null;
  const costGr = source === 'price' ? derivedCost : costIn;
  const unitPrice = source === 'price' ? priceMilli : derivedPrice;

  const issues = validateLpg({ at, tripM, volumeMl, costGr, priceMilli: unitPrice, petrolPriceMilli: petrolMilli, full, restart, isFirst }, s);
  const hasErrors = issues.some((i) => i.level === 'error');

  const draft: LpgFill | null =
    volumeMl != null && costGr != null && petrolMilli != null
      ? {
          id: existing?.id ?? '__draft__',
          at,
          tripM,
          volumeMl,
          costGr,
          priceMilli: unitPrice ?? 0,
          petrolPriceMilli: petrolMilli,
          full,
          restart,
          odometerKm: odo === '' ? null : Number(odo),
          note: note.trim(),
          // real timestamps are set on save
          createdAt: existing?.createdAt ?? 0,
          updatedAt: 0,
        }
      : null;

  const preview = useMemo(() => {
    if (!draft) return null;
    const ledger = buildLedger({ settings: s, fills: [...others, draft], petrol: data.petrol });
    const info = ledger.fillInfo.get(draft.id);
    const interval = info?.intervalId ? ledger.intervals.find((i) => i.id === info.intervalId) ?? null : null;
    const avg = ledger.intervals.filter((i) => i.id !== interval?.id);
    const d = avg.reduce((a, i) => a + i.distanceM, 0);
    const avgCons = d > 0 ? Number(divRound(BigInt(avg.reduce((a, i) => a + i.volumeMl, 0)) * 10_000n, BigInt(d))) : null;
    return { role: info?.role ?? null, interval, avgCons };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [draft?.at, draft?.tripM, draft?.volumeMl, draft?.costGr, draft?.petrolPriceMilli, draft?.full, draft?.restart, others, data.petrol, s]);

  const save = async () => {
    if (hasErrors || !draft) {
      setShowErrors(true);
      haptic.warn();
      return;
    }
    setSaving(true);
    try {
      const now = Date.now();
      const fill: LpgFill = { ...draft, id: existing?.id ?? newId('lpg'), createdAt: existing?.createdAt ?? now, updatedAt: now };
      await saveFill(fill, { undoLabel: existing ? 'Zapisano zmiany' : 'Dodano tankowanie LPG' });
      haptic.success();
      router.back();
    } finally {
      setSaving(false);
    }
  };

  const remove = () => {
    if (!existing) return;
    Alert.alert('Usunąć tankowanie?', 'Wyniki zostaną przeliczone. Możesz cofnąć tę operację zaraz po usunięciu.', [
      { text: 'Anuluj', style: 'cancel' },
      {
        text: 'Usuń',
        style: 'destructive',
        onPress: async () => {
          await deleteFill(existing.id);
          router.dismissTo('/history');
        },
      },
    ]);
  };

  const iv = preview?.interval;

  return (
    <>
      <ScrollView keyboardShouldPersistTaps="handled" contentContainerStyle={{ paddingHorizontal: gutter, paddingBottom: space.xl, gap: space.l }}>
        <NumberField
          label="Zatankowano LPG"
          unit="l"
          large
          autoFocus={!existing}
          value={volume}
          onChangeText={setVolume}
          returnKeyType="next"
          onSubmitEditing={() => (isFirst ? priceRef.current?.focus() : tripRef.current?.focus())}
          issue={issueFor(issues, 'volume', showErrors)}
        />
        {!isFirst || existing?.tripM != null ? (
          <NumberField
            ref={tripRef}
            label={full ? 'Dystans z licznika od poprzedniego tankowania' : 'Dystans od poprzedniego tankowania'}
            unit="km"
            large
            value={trip}
            onChangeText={setTrip}
            returnKeyType="next"
            onSubmitEditing={() => priceRef.current?.focus()}
            issue={issueFor(issues, 'trip', showErrors)}
          />
        ) : (
          <View style={[styles.info, { backgroundColor: c.surfaceAlt }]}>
            <Icon name="info" size={18} color={c.textMuted} />
            <Txt v="caption" style={{ flex: 1 }}>
              To pierwsze tankowanie: tylko rozpoczyna pomiar, więc dystans nie jest potrzebny. Wyzeruj licznik podróży po tankowaniu.
            </Txt>
          </View>
        )}
        <View style={styles.pair}>
          <View style={{ flex: 1 }}>
            <NumberField
              ref={priceRef}
              label="Cena LPG"
              unit="zł/l"
              value={source === 'cost' ? toInputDecimal(derivedPrice, 3, 2) : price}
              derived={source === 'cost'}
              onFocus={() => {
                if (source === 'cost' && derivedPrice != null) setPrice(toInputDecimal(derivedPrice, 3, 2));
              }}
              onChangeText={(t) => {
                setSource('price');
                setPrice(t);
              }}
              issue={issueFor(issues, 'price', showErrors)}
            />
          </View>
          <View style={{ flex: 1 }}>
            <NumberField
              label="Kwota"
              unit="zł"
              value={source === 'price' ? toInputDecimal(derivedCost, 2, 2) : cost}
              derived={source === 'price'}
              onFocus={() => {
                if (source === 'price' && derivedCost != null) setCost(toInputDecimal(derivedCost, 2, 2));
              }}
              onChangeText={(t) => {
                setSource('cost');
                setCost(t);
              }}
              issue={issueFor(issues, 'cost', showErrors)}
            />
          </View>
        </View>
        <NumberField
          label="Aktualna cena benzyny"
          unit="zł/l"
          value={petrolPrice}
          onChangeText={setPetrolPrice}
          hint="Do porównania: tyle kosztowałaby jazda na benzynie."
          issue={issueFor(issues, 'petrolPrice', showErrors)}
        />

        {preview && draft ? (
          <Animated.View entering={FadeIn.duration(200)} layout={LinearTransition.duration(200)} style={[styles.preview, { backgroundColor: c.pylon }]}>
            {iv ? (
              <>
                <View style={styles.previewRow}>
                  <PreviewStat label="Spalanie LPG" value={fmtConsumption(iv.consumptionCl100)} sub={preview.avgCons ? `średnio ${fmtConsumption(preview.avgCons)}` : undefined} />
                  <PreviewStat label="Koszt 100 km" value={fmtZl(iv.lpgCostPer100Gr)} />
                </View>
                <View style={[styles.seam, { backgroundColor: c.pylonSeam }]} />
                <View style={styles.previewRow}>
                  <PreviewStat label="Na benzynie byłoby" value={fmtZl(iv.hypoGr)} />
                  <PreviewStat
                    label="Oszczędność"
                    value={fmtZl(iv.grossGr, { sign: true })}
                    color={iv.grossGr >= 0 ? c.lpg : c.lossOnPylon}
                    sub={`${fmtPercent(iv.savingPctBp, 0)} taniej, przed dokupioną benzyną`}
                  />
                </View>
              </>
            ) : (
              <Txt v="body" color={c.onPylon}>
                {preview.role === 'anchor'
                  ? 'Ten pełny bak rozpocznie pomiar. Spalanie i oszczędność zobaczysz przy następnym pełnym tankowaniu.'
                  : preview.role === 'open'
                    ? 'Tankowanie częściowe: doliczę je do najbliższego pełnego baku.'
                    : preview.role === 'discarded'
                      ? 'Ten odcinek nie wejdzie do pomiarów (pomiar od nowa albo brak dystansu).'
                      : 'Wynik pojawi się po pełnym tankowaniu.'}
              </Txt>
            )}
          </Animated.View>
        ) : null}

        <DateTimeField label="Data i godzina" value={at} onChange={setAt} />

        <Pressable
          accessibilityRole="button"
          accessibilityState={{ expanded: more }}
          onPress={() => setMore(!more)}
          style={styles.moreToggle}
        >
          <Txt v="bodyStrong">Więcej: pełny bak, przebieg, notatka</Txt>
          <Icon name="expand" size={22} color={c.textMuted} style={{ transform: [{ rotate: more ? '180deg' : '0deg' }] }} />
        </Pressable>
        {more ? (
          <Animated.View entering={FadeIn.duration(180)} exiting={FadeOut.duration(120)} style={{ gap: space.m }}>
            <Toggle label="Zatankowane do pełna" sub="Tylko pełne baki zamykają pomiar spalania." value={full} onChange={setFull} />
            <Toggle
              label="Pomiar od nowa"
              sub="Zaznacz, gdy pominąłeś wpis albo nie wyzerowałeś licznika. Odcinek kończący się tutaj nie będzie liczony."
              value={restart}
              onChange={setRestart}
            />
            <NumberField label="Przebieg całkowity (opcjonalnie)" unit="km" value={odo} onChangeText={setOdo} integer />
            <TextField label="Notatka" value={note} onChangeText={setNote} placeholder="np. trasa, stacja, zimno" multiline />
          </Animated.View>
        ) : null}

        {existing ? <Button kind="outlined" icon="delete" label="Usuń tankowanie" onPress={remove} /> : null}
      </ScrollView>
      <View style={[styles.bottom, { paddingBottom: insets.bottom + space.m, backgroundColor: c.ground, borderTopColor: c.hairline }]}>
        <Txt v="caption" color={c.textMuted} style={{ flex: 1 }} num>
          {fmtDateTime(at)}
        </Txt>
        <Button kind="lpg" label={existing ? 'Zapisz zmiany' : 'Zapisz'} icon="check" onPress={save} loading={saving} />
      </View>
    </>
  );
}

function PreviewStat({ label, value, sub, color }: { label: string; value: string; sub?: string; color?: string }) {
  const { c } = useTheme();
  return (
    <View style={{ flex: 1, gap: 2 }} accessible accessibilityLabel={`${label}: ${value}${sub ? `, ${sub}` : ''}`}>
      <Txt v="caption" color={c.onPylonMuted}>
        {label}
      </Txt>
      <Txt v="figureM" color={color ?? c.onPylon} num>
        {value}
      </Txt>
      {sub ? (
        <Txt v="caption" color={c.onPylonMuted}>
          {sub}
        </Txt>
      ) : null}
    </View>
  );
}

function PetrolForm({ existing }: { existing?: PetrolPurchase }) {
  const { data, savePetrol, deletePetrol } = useStore();
  const { c } = useTheme();
  const insets = useSafeAreaInsets();
  const [at, setAt] = useState(() => existing?.at ?? Date.now());
  const [cost, setCost] = useState(existing ? toInputDecimal(existing.costGr, 2, 2) : '');
  const [volume, setVolume] = useState(existing?.volumeMl != null ? toInputDecimal(existing.volumeMl, 3) : '');
  const [price, setPrice] = useState(toInputDecimal(existing?.priceMilli ?? data.settings.lastPetrolPriceMilli, 3, 2));
  const [note, setNote] = useState(existing?.note ?? '');
  const [showErrors, setShowErrors] = useState(false);
  const [saving, setSaving] = useState(false);

  const costGr = parseDecimal(cost, 2);
  const volumeMl = volume === '' ? null : parseDecimal(volume, 3);
  const priceMilli = price === '' ? null : parseDecimal(price, 3);
  // Amount is what counts. Litres are optional; with a price they are estimated.
  const estVolume = volumeMl == null && costGr && priceMilli ? Number(divRound(BigInt(costGr) * 10_000n, BigInt(priceMilli))) : null;
  const issues = validatePetrol({ at, costGr, volumeMl, priceMilli });
  const hasErrors = issues.some((i) => i.level === 'error');

  const save = async () => {
    if (hasErrors || costGr == null) {
      setShowErrors(true);
      haptic.warn();
      return;
    }
    setSaving(true);
    try {
      const now = Date.now();
      await savePetrol(
        {
          id: existing?.id ?? newId('pb'),
          at,
          costGr,
          volumeMl: volumeMl && volumeMl > 0 ? volumeMl : null,
          priceMilli: volumeMl && volumeMl > 0 ? priceFromCost(costGr, volumeMl) : priceMilli && priceMilli > 0 ? priceMilli : null,
          note: note.trim(),
          createdAt: existing?.createdAt ?? now,
          updatedAt: now,
        },
        { undoLabel: existing ? 'Zapisano zmiany' : 'Dodano zakup benzyny' },
      );
      haptic.success();
      router.back();
    } finally {
      setSaving(false);
    }
  };

  const remove = () => {
    if (!existing) return;
    Alert.alert('Usunąć zakup benzyny?', 'Oszczędności zostaną przeliczone. Możesz cofnąć tę operację zaraz po usunięciu.', [
      { text: 'Anuluj', style: 'cancel' },
      {
        text: 'Usuń',
        style: 'destructive',
        onPress: async () => {
          await deletePetrol(existing.id);
          router.dismissTo('/history');
        },
      },
    ]);
  };

  return (
    <>
      <ScrollView keyboardShouldPersistTaps="handled" contentContainerStyle={{ paddingHorizontal: gutter, paddingBottom: space.xl, gap: space.l }}>
        <NumberField label="Kwota zakupu" unit="zł" large autoFocus={!existing} value={cost} onChangeText={setCost} issue={issueFor(issues, 'cost', showErrors)} />
        <View style={styles.pair}>
          <View style={{ flex: 1 }}>
            <NumberField label="Litry (opcjonalnie)" unit="l" value={volume} onChangeText={setVolume} placeholder={estVolume ? toInputDecimal(estVolume, 3, 2) : undefined} />
          </View>
          <View style={{ flex: 1 }}>
            <NumberField label="Cena za litr" unit="zł/l" value={volumeMl && costGr ? toInputDecimal(priceFromCost(costGr, volumeMl), 3, 2) : price} derived={!!(volumeMl && costGr)} onChangeText={setPrice} issue={issueFor(issues, 'price', showErrors)} />
          </View>
        </View>
        <View style={[styles.info, { backgroundColor: c.surfaceAlt }]}>
          <Icon name="info" size={18} color={c.textMuted} />
          <Txt v="caption" style={{ flex: 1 }}>
            Cała kwota zmniejsza Twoje oszczędności w dniu zakupu. Benzyny nie łączę z kilometrami ani z konkretnym tankowaniem LPG.
          </Txt>
        </View>
        <DateTimeField label="Data zakupu" value={at} onChange={setAt} />
        <TextField label="Notatka" value={note} onChangeText={setNote} placeholder="np. zimny start, trasa" multiline />
        {existing ? <Button kind="outlined" icon="delete" label="Usuń zakup" onPress={remove} /> : null}
      </ScrollView>
      <View style={[styles.bottom, { paddingBottom: insets.bottom + space.m, backgroundColor: c.ground, borderTopColor: c.hairline }]}>
        <Txt v="caption" color={c.textMuted} style={{ flex: 1 }} num>
          {costGr ? `−${fmtZl(costGr)} z oszczędności` : fmtDateTime(at)}
        </Txt>
        <Button kind="filled" label={existing ? 'Zapisz zmiany' : 'Zapisz'} icon="check" onPress={save} loading={saving} />
      </View>
    </>
  );
}

const styles = StyleSheet.create({
  top: { flexDirection: 'row', alignItems: 'center', paddingHorizontal: space.xs, paddingBottom: space.s, gap: space.xs },
  pair: { flexDirection: 'row', gap: space.m, alignItems: 'flex-start' },
  info: { flexDirection: 'row', gap: space.s, padding: space.m, borderRadius: radius.m, alignItems: 'flex-start' },
  preview: { borderRadius: radius.l, padding: space.l, gap: space.m },
  previewRow: { flexDirection: 'row', gap: space.l },
  seam: { height: StyleSheet.hairlineWidth },
  moreToggle: { flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', minHeight: 48 },
  bottom: { flexDirection: 'row', alignItems: 'center', gap: space.m, paddingHorizontal: gutter, paddingTop: space.m, borderTopWidth: StyleSheet.hairlineWidth },
});
