import { router, useLocalSearchParams } from 'expo-router';
import { ScrollView, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { useStore } from '@/data/store';
import { fmtDateTime, fmtLitres, fmtPricePrecise, fmtZl } from '@/domain/format';
import { Button, FuelTab, Hairline, IconButton, Note, Row, Section, Txt } from '@/ui/primitives';
import { ScreenHeader } from '@/ui/ScreenHeader';
import { gutter, radius, space, useTheme } from '@/ui/theme';

export default function PetrolDetail() {
  const { id } = useLocalSearchParams<{ id: string }>();
  const { ledger, totals } = useStore();
  const { c } = useTheme();
  const insets = useSafeAreaInsets();
  const idx = ledger.petrol.findIndex((p) => p.id === id);
  const p = ledger.petrol[idx];

  if (!p) {
    return (
      <View style={{ flex: 1, backgroundColor: c.ground }}>
        <ScreenHeader title="Zakup benzyny" />
        <View style={{ padding: gutter }}>
          <Txt v="body">Tego wpisu już nie ma. Mógł zostać usunięty.</Txt>
        </View>
      </View>
    );
  }

  const window = ledger.intervals.find((i) => p.at > i.startAt && p.at <= i.closingAt);
  const edit = () => router.push({ pathname: '/entry', params: { id: p.id } });
  const share = totals.petrolGr > 0 ? Math.round((p.costGr * 1000) / totals.petrolGr) / 10 : 0;

  return (
    <View style={{ flex: 1, backgroundColor: c.ground }}>
      <ScreenHeader title={`PB ${String(idx + 1).padStart(4, '0')}`} right={<IconButton name="edit" label="Edytuj" onPress={edit} />} />
      <ScrollView contentContainerStyle={{ paddingHorizontal: gutter, paddingBottom: insets.bottom + space.xxl, gap: space.xl }}>
        <View style={{ backgroundColor: c.pylon, borderRadius: radius.l, padding: 6 }}>
          <View style={{ backgroundColor: c.pylonPanel, borderRadius: radius.m, padding: space.l, gap: space.xs }}>
            <View style={{ flexDirection: 'row', justifyContent: 'space-between', alignItems: 'center' }}>
              <FuelTab fuel="pb" />
              <Txt v="caption" color={c.onPylonMuted} num>
                {fmtDateTime(p.at)}
              </Txt>
            </View>
            <Txt v="label" color={c.onPylonMuted} style={{ marginTop: space.m }}>
              Odjęte od oszczędności
            </Txt>
            <Txt v="display" color={c.lossOnPylon} num>
              −{fmtZl(p.costGr)}
            </Txt>
            <Txt v="caption" color={c.onPylonMuted}>
              {share > 0 ? `${String(share).replace('.', ',')}% całej dokupionej benzyny` : ''}
            </Txt>
          </View>
        </View>
        <Section title="Dane zakupu">
          <Row label="Litry" value={p.volumeMl ? fmtLitres(p.volumeMl) : 'nie podano'} />
          <Hairline inset={space.l} />
          <Row label="Cena za litr" value={p.priceMilli ? fmtPricePrecise(p.priceMilli) : 'nie podano'} />
          {p.note ? (
            <>
              <Hairline inset={space.l} />
              <View style={{ padding: space.l, gap: space.xs }}>
                <Txt v="caption" color={c.textMuted}>
                  Notatka
                </Txt>
                <Txt v="body">{p.note}</Txt>
              </View>
            </>
          ) : null}
        </Section>
        <Note>
          Model kasowy: cała kwota pomniejsza oszczędności w dniu zakupu. Benzyna nie dostaje kilometrów ani spalania.
          {window ? ` W statystykach odcinków trafia do pomiaru zakończonego ${fmtDateTime(window.closingAt)}.` : ''}
        </Note>
        <Button kind="outlined" icon="edit" label="Edytuj wpis" onPress={edit} />
      </ScrollView>
    </View>
  );
}
