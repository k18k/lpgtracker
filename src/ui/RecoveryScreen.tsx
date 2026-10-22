import { defaultDatabaseDirectory } from 'expo-sqlite';
import { File, Paths } from 'expo-file-system';
import * as Sharing from 'expo-sharing';
import { useState } from 'react';
import { Pressable, ScrollView, Text, useColorScheme, View } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';

import { DB_NAME } from '@/data/db';
import { BACKUP_NAME } from '@/data/files';
import { palettes } from './theme';

/**
 * Last line of defence. Depends on nothing but the file system, so even when the
 * store or a screen crashes the owner can still take their data out: the readable
 * CSV backup and the raw (unencrypted) SQLite file.
 */
export function RecoveryScreen({ error, retry }: { error: Error; retry?: () => void }) {
  const c = useColorScheme() === 'dark' ? palettes.dark : palettes.light;
  const [msg, setMsg] = useState<string | null>(null);

  const share = async (file: File, mimeType: string) => {
    try {
      if (!file.exists) {
        setMsg('Tego pliku jeszcze nie ma na urządzeniu.');
        return;
      }
      await Sharing.shareAsync(file.uri, { mimeType });
    } catch (e) {
      setMsg(e instanceof Error ? e.message : String(e));
    }
  };

  const csv = () => new File(Paths.document, 'backup', BACKUP_NAME);
  const db = () => new File(`${defaultDatabaseDirectory.replace(/\/$/, '')}/${DB_NAME}`);

  const btn = (label: string, onPress: () => void, primary = false) => (
    <Pressable
      accessibilityRole="button"
      onPress={onPress}
      style={{ minHeight: 48, borderRadius: 14, justifyContent: 'center', paddingHorizontal: 20, backgroundColor: primary ? c.lpg : c.surfaceAlt }}
    >
      <Text style={{ fontSize: 16, fontWeight: '600', color: primary ? c.onLpg : c.text }}>{label}</Text>
    </Pressable>
  );

  return (
    <SafeAreaView style={{ flex: 1, backgroundColor: c.ground }}>
      <ScrollView contentContainerStyle={{ padding: 24, gap: 16 }}>
        <Text accessibilityRole="header" style={{ fontSize: 26, fontWeight: '700', color: c.text }}>
          Coś się zepsuło, ale dane są bezpieczne
        </Text>
        <Text style={{ fontSize: 16, lineHeight: 22, color: c.text }}>
          Historia tankowań leży w zwykłej, nieszyfrowanej bazie SQLite, a po każdej zmianie aplikacja zapisuje też czytelną kopię CSV.
          Możesz je teraz wysłać do siebie (mail, dysk), otworzyć w arkuszu albo dać do odczytania asystentowi AI.
        </Text>
        <View style={{ gap: 10 }}>
          {btn('Udostępnij kopię CSV', () => share(csv(), 'text/csv'), true)}
          {btn('Udostępnij plik bazy SQLite', () => share(db(), 'application/vnd.sqlite3'))}
          {retry ? btn('Spróbuj ponownie', retry) : null}
        </View>
        {msg ? <Text style={{ color: c.loss, fontSize: 14 }}>{msg}</Text> : null}
        <View style={{ padding: 12, borderRadius: 8, backgroundColor: c.surfaceAlt }}>
          <Text style={{ fontSize: 12, color: c.textMuted, fontFamily: 'monospace' }} selectable>
            {error.name}: {error.message}
          </Text>
        </View>
      </ScrollView>
    </SafeAreaView>
  );
}
