import { router } from 'expo-router';
import { useMemo, useState } from 'react';
import { Alert, ScrollView, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { pickCsvText } from '@/data/files';
import { useStore } from '@/data/store';
import { dateBounds, parseCsv, planImport, type ImportMode, type ParsedCsv } from '@/domain/csv';
import { fmtDate, fmtDateTime, fmtScaled, fmtZl, plural } from '@/domain/format';
import { Button, Hairline, haptic, Note, Row, Section, Segmented, Txt } from '@/ui/primitives';
import { ScreenHeader } from '@/ui/ScreenHeader';
import { gutter, space, useTheme } from '@/ui/theme';

export default function ImportScreen() {
  const { data, applyImport } = useStore();
  const { c } = useTheme();
  const insets = useSafeAreaInsets();
  const [file, setFile] = useState<{ name: string; parsed: ParsedCsv } | null>(null);
  const [mode, setMode] = useState<ImportMode>('merge');
  const [busy, setBusy] = useState(false);
  const [readError, setReadError] = useState<string | null>(null);
  const hasData = data.fills.length + data.petrol.length > 0;
  const effectiveMode: ImportMode = hasData ? mode : 'replace';

  const plan = useMemo(() => (file?.parsed.ok ? planImport(data, file.parsed, effectiveMode) : null), [file, data, effectiveMode]);
  const bounds = file ? dateBounds(file.parsed) : null;

  const pick = async () => {
    setReadError(null);
    try {
      const res = await pickCsvText();
      if (!res) return;
      setFile({ name: res.name, parsed: parseCsv(res.text) });
    } catch (e) {
      setReadError(e instanceof Error ? e.message : String(e));
    }
  };

  const apply = async () => {
    if (!plan) return;
    setBusy(true);
    try {
      await applyImport(plan);
      haptic.success();
      router.dismissTo('/');
    } catch (e) {
      Alert.alert('Import nie powiódł się', `Baza nie została zmieniona.\n\n${e instanceof Error ? e.message : String(e)}`);
    } finally {
      setBusy(false);
    }
  };

  const confirm = () => {
    if (!plan) return;
    if (plan.mode === 'replace' && hasData) {
      Alert.alert(
        'Zastąpić wszystkie dane?',
        `Obecne ${data.fills.length + data.petrol.length} ${plural(data.fills.length + data.petrol.length, 'wpis', 'wpisy', 'wpisów')} i ustawienia zostaną zastąpione zawartością pliku. Zaraz po imporcie możesz to cofnąć.`,
        [
          { text: 'Anuluj', style: 'cancel' },
          { text: 'Zastąp', style: 'destructive', onPress: apply },
        ],
      );
    } else apply();
  };

  const p = file?.parsed;
  const st = p?.settings;

  return (
    <View style={{ flex: 1, backgroundColor: c.ground }}>
      <ScreenHeader title="Import danych" />
      <ScrollView contentContainerStyle={{ paddingHorizontal: gutter, paddingBottom: insets.bottom + space.xxl, gap: space.xl }}>
        {!file ? (
          <View style={{ gap: space.l }}>
            <Txt v="body">
              Wybierz plik CSV wyeksportowany z tej aplikacji (np. ze starego telefonu). Zanim cokolwiek zmienię, pokażę, co jest w pliku.
            </Txt>
            <Button kind="lpg" icon="download" label="Wybierz plik CSV" onPress={pick} />
            {readError ? <Note tone="error">Nie udało się odczytać pliku: {readError}</Note> : null}
          </View>
        ) : null}

        {file && p && !p.ok ? (
          <View style={{ gap: space.l }}>
            <Note tone="error">
              Plik „{file.name}” ma błędy, więc niczego nie importuję. Popraw je albo wybierz inny plik.
            </Note>
            <Section title={`Błędy (${p.errors.length})`}>
              <View style={{ padding: space.l, gap: space.s }}>
                {p.errors.slice(0, 25).map((e, i) => (
                  <Txt key={i} v="caption">
                    {e}
                  </Txt>
                ))}
                {p.errors.length > 25 ? <Txt v="caption" color={c.textMuted}>…i {p.errors.length - 25} więcej</Txt> : null}
              </View>
            </Section>
            <Button kind="filled" label="Wybierz inny plik" onPress={pick} />
          </View>
        ) : null}

        {file && p?.ok && plan ? (
          <>
            <Section title="Zawartość pliku">
              <Row label="Plik" value={file.name} />
              <Hairline inset={space.l} />
              <Row label="Tankowania LPG" value={String(p.fills.length)} />
              <Hairline inset={space.l} />
              <Row label="Zakupy benzyny" value={String(p.petrol.length)} />
              <Hairline inset={space.l} />
              <Row label="Zakres dat" value={bounds ? `${fmtDate(bounds.first)} – ${fmtDate(bounds.last)}` : '—'} />
              {p.exportedAt ? (
                <>
                  <Hairline inset={space.l} />
                  <Row label="Wyeksportowano" value={fmtDateTime(p.exportedAt)} />
                </>
              ) : null}
            </Section>

            {st && Object.keys(st).length ? (
              <Section title="Ustawienia z pliku">
                {st.carName ? <Row label="Samochód" value={st.carName} /> : null}
                {st.installCostGr != null ? (
                  <>
                    <Hairline inset={space.l} />
                    <Row label="Koszt instalacji" value={fmtZl(st.installCostGr)} />
                  </>
                ) : null}
                {st.refConsumptionMl100 != null ? (
                  <>
                    <Hairline inset={space.l} />
                    <Row label="Spalanie benzyny" value={`${fmtScaled(st.refConsumptionMl100, 3, 1)} l/100 km`} />
                  </>
                ) : null}
              </Section>
            ) : null}

            {p.warnings.length ? (
              <Note tone="warning">
                {p.warnings.slice(0, 5).join('\n')}
                {p.warnings.length > 5 ? `\n…i ${p.warnings.length - 5} więcej` : ''}
              </Note>
            ) : null}

            {hasData ? (
              <View style={{ gap: space.m }}>
                <Txt v="title">W telefonie są już dane</Txt>
                <Segmented
                  value={mode}
                  onChange={setMode}
                  options={[
                    { value: 'merge', label: 'Scal' },
                    { value: 'replace', label: 'Zastąp' },
                  ]}
                />
                <Txt v="caption" color={c.textMuted}>
                  {mode === 'merge'
                    ? 'Dodam nowe wpisy, pominę identyczne i prawdopodobne duplikaty. Przy tym samym wpisie w dwóch wersjach wygrywa nowsza edycja. Ustawienia z pliku zastąpią obecne.'
                    : 'Usunę obecne wpisy i ustawienia, a w ich miejsce wczytam plik.'}
                </Txt>
              </View>
            ) : null}

            <Section title="Co się stanie">
              <Row label="Nowe wpisy" value={String(plan.added)} />
              {plan.mode === 'merge' ? (
                <>
                  <Hairline inset={space.l} />
                  <Row label="Już są, identyczne" value={String(plan.identical)} />
                  <Hairline inset={space.l} />
                  <Row label="Zaktualizowane (nowsza edycja)" value={String(plan.updated)} />
                  <Hairline inset={space.l} />
                  <Row label="Zostawione (w telefonie nowsze)" value={String(plan.keptExisting)} />
                  <Hairline inset={space.l} />
                  <Row label="Pominięte duplikaty" sub="ta sama data, litry i kwota pod innym ID" value={String(plan.probableDuplicates)} />
                </>
              ) : (
                <>
                  <Hairline inset={space.l} />
                  <Row label="Usunięte obecne wpisy" value={String(plan.removed)} valueColor={plan.removed ? c.loss : undefined} />
                </>
              )}
            </Section>

            <Button kind="lpg" icon="check" label={plan.mode === 'replace' && hasData ? 'Zastąp dane' : 'Importuj'} onPress={confirm} loading={busy} />
            <Button kind="text" label="Wybierz inny plik" onPress={pick} />
          </>
        ) : null}
      </ScrollView>
    </View>
  );
}

