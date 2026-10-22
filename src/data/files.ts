import * as DocumentPicker from 'expo-document-picker';
import { Directory, File, Paths } from 'expo-file-system';
import * as Sharing from 'expo-sharing';

import { exportCsv } from '@/domain/csv';
import type { Dataset } from '@/domain/types';

export const BACKUP_NAME = 'lpgtracker-kopia.csv';

const stamp = (ms = Date.now()) => {
  const d = new Date(ms);
  const p = (n: number) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}_${p(d.getHours())}${p(d.getMinutes())}`;
};

export const exportFileName = () => `lpgtracker-${stamp()}.csv`;

function writeText(file: File, text: string) {
  if (!file.exists) file.create();
  file.writeSync(text);
}

/** Internal copy, always written: <documents>/backup/lpgtracker-kopia.csv */
export function writeInternalBackup(data: Dataset) {
  const dir = new Directory(Paths.document, 'backup');
  if (!dir.exists) dir.create();
  writeText(new File(dir, BACKUP_NAME), exportCsv(data));
}

/**
 * Copy into the folder the owner picked (Android SAF), so a readable CSV survives
 * even if the app itself cannot start anymore.
 */
export function writeExternalBackup(data: Dataset, dirUri: string) {
  const dir = new Directory(dirUri);
  const existing = dir.list().find((e): e is File => e instanceof File && e.name.startsWith('lpgtracker-kopia'));
  const file = existing ?? dir.createFile(BACKUP_NAME, 'text/csv');
  file.writeSync(exportCsv(data));
}

export async function pickBackupDirectory(): Promise<string | null> {
  try {
    const dir = await Directory.pickDirectoryAsync();
    return dir?.uri ?? null;
  } catch {
    return null;
  }
}

export async function shareExport(data: Dataset): Promise<void> {
  const file = new File(Paths.cache, exportFileName());
  writeText(file, exportCsv(data));
  if (!(await Sharing.isAvailableAsync())) throw new Error('Udostępnianie jest niedostępne na tym urządzeniu.');
  await Sharing.shareAsync(file.uri, { mimeType: 'text/csv', dialogTitle: 'Eksport LPG Tracker', UTI: 'public.comma-separated-values-text' });
}

/** Save a copy into a folder chosen by the owner. Returns the file name, or null when cancelled. */
export async function saveExportToFolder(data: Dataset): Promise<string | null> {
  const uri = await pickBackupDirectory();
  if (!uri) return null;
  const name = exportFileName();
  const file = new Directory(uri).createFile(name, 'text/csv');
  file.writeSync(exportCsv(data));
  return file.name || name;
}

export async function pickCsvText(): Promise<{ name: string; text: string } | null> {
  const res = await DocumentPicker.getDocumentAsync({
    type: ['text/csv', 'text/comma-separated-values', 'text/plain', 'application/csv', 'application/vnd.ms-excel', '*/*'],
    copyToCacheDirectory: true,
    multiple: false,
  });
  if (res.canceled || !res.assets?.[0]) return null;
  const asset = res.assets[0];
  const text = await new File(asset.uri).text();
  return { name: asset.name, text };
}
