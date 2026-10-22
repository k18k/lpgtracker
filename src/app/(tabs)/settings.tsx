import { router } from 'expo-router';
import { useMemo, useState } from 'react';
import { KeyboardAvoidingView, Platform, ScrollView, StyleSheet, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { pickBackupDirectory, saveExportToFolder, shareExport } from '@/data/files';
import { useStore } from '@/data/store';
import { fmtDateTime, fmtZl, toInputDecimal } from '@/domain/format';
import { buildLedger, computeTotals } from '@/domain/ledger';
import { parseDecimal } from '@/domain/money';
import { DateTimeField, NumberField, TextField, Toggle } from '@/ui/fields';
import { Button, Hairline, Note, Row, Section, Segmented, Txt } from '@/ui/primitives';
import { gutter, space, useTheme } from '@/ui/theme';

const DASHBOARD_PARTS: { id: string; label: string }[] = [
  { id: 'delta', label: 'Wynik ostatniego pomiaru' },
  { id: 'comparison', label: 'Benzyna kontra rzeczywistość' },
  { id: 'balance', label: 'Bilans' },
  { id: 'forecast', label: 'Prognoza zwrotu' },
  { id: 'milestones', label: 'Następny próg oszczędności' },
];

export default function SettingsScreen() {
  const { data, updateSettings, showToast, backup, backupNow } = useStore();
  const { c } = useTheme();
  const insets = useSafeAreaInsets();
  const s = data.settings;

  const [carName, setCarName] = useState(s.carName);
  const [installCost, setInstallCost] = useState(toInputDecimal(s.installCostGr, 2));
  const [hasDate, setHasDate] = useState(s.installDate != null);
  const [installDate, setInstallDate] = useState(() => s.installDate ?? Date.now());
  const [refCons, setRefCons] = useState(toInputDecimal(s.refConsumptionMl100, 3, 1));
  const [tank, setTank] = useState(toInputDecimal(s.tankCapacityMl, 3));
  const [fillPct, setFillPct] = useState(String(s.tankFillPct));
  const [lpgPrice, setLpgPrice] = useState(toInputDecimal(s.lastLpgPriceMilli, 3, 2));
  const [petrolPrice, setPetrolPrice] = useState(toInputDecimal(s.lastPetrolPriceMilli, 3, 2));
  const [recent, setRecent] = useState(String(s.recentWindow));
  const [busy, setBusy] = useState<string | null>(null);

  const parsed = {
    carName: carName.trim(),
    installCostGr: parseDecimal(installCost, 2),
    installDate: hasDate ? installDate : null,
    refConsumptionMl100: parseDecimal(refCons, 3),
    tankCapacityMl: tank === '' ? null : parseDecimal(tank, 3),
    tankFillPct: Number(fillPct),
    lastLpgPriceMilli: lpgPrice === '' ? null : parseDecimal(lpgPrice, 3),
    lastPetrolPriceMilli: petrolPrice === '' ? null : parseDecimal(petrolPrice, 3),
    recentWindow: Number(recent),
  };
  const valid =
    !!parsed.carName &&
    parsed.installCostGr != null &&
    parsed.refConsumptionMl100 != null &&
    parsed.refConsumptionMl100 > 0 &&
    parsed.tankFillPct > 0 &&
    parsed.tankFillPct <= 100 &&
    Number.isInteger(parsed.recentWindow) &&
    parsed.recentWindow >= 2 &&
    parsed.recentWindow <= 50;
  const dirty =
    parsed.carName !== s.carName ||
    parsed.installCostGr !== s.installCostGr ||
    parsed.installDate !== s.installDate ||
    parsed.refConsumptionMl100 !== s.refConsumptionMl100 ||
    parsed.tankCapacityMl !== s.tankCapacityMl ||
    parsed.tankFillPct !== s.tankFillPct ||
    parsed.lastLpgPriceMilli !== s.lastLpgPriceMilli ||
    parsed.lastPetrolPriceMilli !== s.lastPetrolPriceMilli ||
    parsed.recentWindow !== s.recentWindow;

  // Show what a new reference consumption does to the whole history before saving.
  const refPreview = useMemo(() => {
    if (parsed.refConsumptionMl100 == null || parsed.refConsumptionMl100 === s.refConsumptionMl100 || data.fills.length === 0) return null;
    const next = { ...data, settings: { ...s, refConsumptionMl100: parsed.refConsumptionMl100 } };
    const before = computeTotals(buildLedger(data), s).netGr;
    const after = computeTotals(buildLedger(next), next.settings).netGr;
    return { before, after };
  }, [parsed.refConsumptionMl100, data, s]);

  const save = async () => {
    if (!valid) return;
    await updateSettings({
      carName: parsed.carName,
      installCostGr: parsed.installCostGr!,
      installDate: parsed.installDate,
      refConsumptionMl100: parsed.refConsumptionMl100!,
      tankCapacityMl: parsed.tankCapacityMl,
      tankFillPct: parsed.tankFillPct,
      lastLpgPriceMilli: parsed.lastLpgPriceMilli,
      lastPetrolPriceMilli: parsed.lastPetrolPriceMilli,
      recentWindow: parsed.recentWindow,
    });
    showToast({ message: 'Zapisano ustawienia. Wyniki przeliczone.' });
  };

  const run = async (key: string, fn: () => Promise<void>) => {
    setBusy(key);
    try {
      await fn();
    } catch (e) {
      showToast({ message: e instanceof Error ? e.message : 'Coś poszło nie tak.', tone: 'error' });
    } finally {
      setBusy(null);
    }
  };

  const toggleDashboard = (id: string, visible: boolean) =>
    updateSettings({ dashboardHidden: visible ? s.dashboardHidden.filter((x) => x !== id) : [...s.dashboardHidden, id] });

  return (
    <KeyboardAvoidingView behavior={Platform.OS === 'ios' ? 'padding' : undefined} style={{ flex: 1, backgroundColor: c.ground }}>
      <ScrollView keyboardShouldPersistTaps="handled" contentContainerStyle={{ paddingTop: insets.top + space.m, paddingHorizontal: gutter, paddingBottom: space.xxl * 3, gap: space.xl }}>
        <Txt v="headline" accessibilityRole="header">
          Ustawienia
        </Txt>

        <Section title="Samochód i instalacja">
          <View style={styles.form}>
            <TextField label="Samochód" value={carName} onChangeText={setCarName} />
            <NumberField label="Koszt instalacji" unit="zł" value={installCost} onChangeText={setInstallCost} />
            <Toggle label="Znam datę montażu" value={hasDate} onChange={setHasDate} />
            {hasDate ? <DateTimeField label="Data montażu" value={installDate} onChange={setInstallDate} dateOnly /> : null}
            <NumberField
              label="Spalanie benzyny (punkt odniesienia)"
              unit="l/100 km"
              value={refCons}
              onChangeText={setRefCons}
              hint="Zmiana przelicza całą historię. Ceny paliw zapisane przy tankowaniach zostają bez zmian."
            />
            {refPreview ? (
              <Note tone="warning">
                Po zapisaniu oszczędności zmienią się z {fmtZl(refPreview.before)} na {fmtZl(refPreview.after)}.
              </Note>
            ) : null}
            <View style={styles.pair}>
              <View style={{ flex: 1.4 }}>
                <NumberField label="Zbiornik LPG" unit="l" value={tank} onChangeText={setTank} />
              </View>
              <View style={{ flex: 1 }}>
                <NumberField label="Napełnienie" unit="%" value={fillPct} onChangeText={setFillPct} integer />
              </View>
            </View>
          </View>
        </Section>

        <Section title="Ceny domyślne">
          <View style={styles.form}>
            <Txt v="caption" color={c.textMuted}>
              Podpowiadane w nowym tankowaniu. Aktualizują się same po każdym wpisie. Nie zmieniają historii.
            </Txt>
            <View style={styles.pair}>
              <View style={{ flex: 1 }}>
                <NumberField label="LPG" unit="zł/l" value={lpgPrice} onChangeText={setLpgPrice} />
              </View>
              <View style={{ flex: 1 }}>
                <NumberField label="Benzyna" unit="zł/l" value={petrolPrice} onChangeText={setPetrolPrice} />
              </View>
            </View>
          </View>
        </Section>

        <Section title="Prognoza">
          <View style={styles.form}>
            <NumberField
              label="Ostatnie tankowania do prognozy"
              value={recent}
              onChangeText={setRecent}
              integer
              hint="Ile ostatnich pełnych pomiarów bierze prognoza „ostatnie tankowania” (2–50)."
            />
          </View>
        </Section>

        {dirty ? <Button kind="lpg" icon="check" label="Zapisz ustawienia" onPress={save} disabled={!valid} /> : null}

        <Section title="Dane i kopia zapasowa">
          <View style={styles.form}>
            <Txt v="body">
              Dane leżą tylko w tym telefonie, w zwykłej, nieszyfrowanej bazie. Eksport CSV przenosi całą historię i ustawienia na inny telefon.
            </Txt>
            <Button kind="filled" icon="share" label="Eksportuj CSV i udostępnij" loading={busy === 'share'} onPress={() => run('share', () => shareExport(data))} />
            <Button
              kind="tonal"
              icon="folder"
              label="Zapisz CSV w folderze"
              loading={busy === 'folder'}
              onPress={() =>
                run('folder', async () => {
                  const name = await saveExportToFolder(data);
                  if (name) showToast({ message: `Zapisano ${name}` });
                })
              }
            />
            <Button kind="tonal" icon="download" label="Importuj z pliku CSV" onPress={() => router.push('/import')} />
          </View>
          <Hairline />
          <View style={styles.form}>
            <Txt v="bodyStrong">Automatyczna kopia</Txt>
            <Txt v="caption" color={c.textMuted}>
              Po każdej zmianie zapisuję plik lpgtracker-kopia.csv we wskazanym folderze. Przetrwa nawet awarię aplikacji i da się go otworzyć w arkuszu albo pokazać asystentowi AI.
            </Txt>
            <Row
              label={s.backupDirUri ? 'Folder kopii wybrany' : 'Folder kopii nie jest wybrany'}
              sub={s.backupDirUri ? decodeURIComponent(s.backupDirUri.split('/').pop() ?? '').replace('primary:', 'Pamięć wewnętrzna/') : 'Kopia jest wtedy tylko wewnątrz aplikacji.'}
            />
            {backup.externalError ? <Note tone="error">Nie udało się zapisać kopii w folderze: {backup.externalError}. Wybierz folder ponownie.</Note> : null}
            {backup.at ? (
              <Txt v="caption" color={c.textMuted}>
                Ostatnia kopia: {fmtDateTime(backup.at)}
              </Txt>
            ) : null}
            <View style={styles.pair}>
              <Button
                kind="tonal"
                compact
                icon="folder"
                label={s.backupDirUri ? 'Zmień folder' : 'Wybierz folder'}
                style={{ flex: 1 }}
                onPress={() =>
                  run('dir', async () => {
                    const uri = await pickBackupDirectory();
                    if (uri) {
                      await updateSettings({ backupDirUri: uri });
                      showToast({ message: 'Folder kopii ustawiony' });
                    }
                  })
                }
              />
              <Button kind="outlined" compact label="Zapisz teraz" style={{ flex: 1 }} onPress={backupNow} />
            </View>
            {s.backupDirUri ? <Button kind="text" compact label="Wyłącz kopię w folderze" onPress={() => updateSettings({ backupDirUri: null })} /> : null}
          </View>
        </Section>

        <Section title="Pulpit">
          <View style={[styles.form, { gap: 0 }]}>
            {DASHBOARD_PARTS.map((p) => (
              <Toggle key={p.id} label={p.label} value={!s.dashboardHidden.includes(p.id)} onChange={(v) => toggleDashboard(p.id, v)} />
            ))}
          </View>
        </Section>

        <Section title="Wygląd">
          <View style={styles.form}>
            <Segmented
              value={s.theme}
              onChange={(theme) => updateSettings({ theme })}
              options={[
                { value: 'system', label: 'Systemowy' },
                { value: 'light', label: 'Jasny' },
                { value: 'dark', label: 'Ciemny' },
              ]}
            />
          </View>
        </Section>

        <Section title="Jak liczę oszczędności">
          <View style={styles.form}>
            <Txt v="body">
              Dla każdego pomiaru od pełnego do pełnego baku liczę, ile kosztowałaby ta sama trasa na benzynie: dystans ÷ 100 × spalanie benzyny × cena benzyny z dnia tankowania. Od tego odejmuję zapłacone LPG.
            </Txt>
            <Txt v="body">
              Każdy zakup benzyny odejmuję w całości w dniu zakupu (model kasowy). Pierwsze tankowanie i odcinki z brakującymi danymi nie wchodzą do pomiarów, żeby nie zgadywać spalania.
            </Txt>
            <Txt v="body">Zwrot instalacji = oszczędności ÷ koszt instalacji. Pieniądze liczę w groszach i zaokrąglam tylko raz, na końcu.</Txt>
            <Button kind="tonal" icon="science" label="Symulator cen" onPress={() => router.push('/simulator')} />
          </View>
        </Section>

        <Txt v="caption" color={c.textMuted} align="center">
          Zwrot LPG · działa offline · format eksportu lpgtracker-csv v1
        </Txt>
      </ScrollView>
    </KeyboardAvoidingView>
  );
}

const styles = StyleSheet.create({
  form: { padding: space.l, gap: space.m },
  pair: { flexDirection: 'row', gap: space.m, alignItems: 'flex-start' },
});
