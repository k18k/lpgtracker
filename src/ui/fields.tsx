import DateTimePicker, { DateTimePickerAndroid, type DateTimePickerEvent } from '@react-native-community/datetimepicker';
import { forwardRef, useState } from 'react';
import { Platform, Pressable, StyleSheet, TextInput, View, type TextInputInstance, type TextInputProps } from 'react-native';

import { fmtDate, fmtTime } from '@/domain/format';
import { haptic, Icon, Txt } from './primitives';
import { fonts, radius, space, tabular, useTheme } from './theme';

export type FieldIssue = { message: string; level: 'error' | 'warning' } | null;

type NumberFieldProps = {
  label: string;
  value: string;
  onChangeText: (t: string) => void;
  unit?: string;
  hint?: string;
  issue?: FieldIssue;
  derived?: boolean;
  large?: boolean;
  integer?: boolean;
} & Pick<TextInputProps, 'returnKeyType' | 'onSubmitEditing' | 'autoFocus' | 'onFocus' | 'placeholder'>;

/** Keeps only digits and one decimal comma; a typed dot becomes a comma. */
export function sanitizeDecimal(t: string, integer = false): string {
  let s = t.replace(/\./g, ',').replace(/[^\d,]/g, '');
  if (integer) return s.replace(/,/g, '');
  const i = s.indexOf(',');
  if (i >= 0) s = s.slice(0, i + 1) + s.slice(i + 1).replace(/,/g, '');
  return s;
}

export const NumberField = forwardRef<TextInputInstance, NumberFieldProps>(function NumberField(
  { label, value, onChangeText, unit, hint, issue, derived, large, integer, ...rest },
  ref,
) {
  const { c } = useTheme();
  const [focused, setFocused] = useState(false);
  const border = issue?.level === 'error' ? c.loss : focused ? c.focus : c.hairline;
  return (
    <View style={{ gap: space.xs }}>
      <Txt v="label" color={c.textMuted}>
        {label}
      </Txt>
      <View style={[styles.box, { borderColor: border, borderWidth: focused || issue?.level === 'error' ? 2 : 1, backgroundColor: c.surface }]}>
        <TextInput
          ref={ref}
          value={value}
          onChangeText={(t) => onChangeText(sanitizeDecimal(t, integer))}
          keyboardType={integer ? 'number-pad' : 'decimal-pad'}
          inputMode={integer ? 'numeric' : 'decimal'}
          accessibilityLabel={label}
          accessibilityHint={[hint, derived ? 'wyliczone automatycznie, możesz nadpisać' : null].filter(Boolean).join(', ') || undefined}
          placeholderTextColor={c.textMuted}
          selectionColor={c.lpg}
          cursorColor={c.text}
          maxFontSizeMultiplier={1.5}
          onFocus={(e) => {
            setFocused(true);
            rest.onFocus?.(e);
          }}
          onBlur={() => setFocused(false)}
          style={[
            styles.input,
            tabular,
            { color: derived && !focused ? c.textMuted : c.text, fontSize: large ? 30 : 22, fontFamily: fonts.figure },
          ]}
          {...rest}
        />
        {unit ? (
          <Txt v="label" color={c.textMuted} style={{ paddingRight: space.l }}>
            {unit}
          </Txt>
        ) : null}
      </View>
      {issue ? (
        <Txt v="caption" color={issue.level === 'error' ? c.loss : c.lpgInk} accessibilityLiveRegion="polite">
          {issue.message}
        </Txt>
      ) : hint ? (
        <Txt v="caption" color={c.textMuted}>
          {hint}
        </Txt>
      ) : null}
    </View>
  );
});

export function TextField({ label, value, onChangeText, placeholder, multiline }: { label: string; value: string; onChangeText: (t: string) => void; placeholder?: string; multiline?: boolean }) {
  const { c } = useTheme();
  const [focused, setFocused] = useState(false);
  return (
    <View style={{ gap: space.xs }}>
      <Txt v="label" color={c.textMuted}>
        {label}
      </Txt>
      <TextInput
        value={value}
        onChangeText={onChangeText}
        placeholder={placeholder}
        placeholderTextColor={c.textMuted}
        multiline={multiline}
        accessibilityLabel={label}
        selectionColor={c.lpg}
        cursorColor={c.text}
        maxFontSizeMultiplier={1.6}
        onFocus={() => setFocused(true)}
        onBlur={() => setFocused(false)}
        style={[
          styles.text,
          {
            color: c.text,
            backgroundColor: c.surface,
            borderColor: focused ? c.focus : c.hairline,
            borderWidth: focused ? 2 : 1,
            minHeight: multiline ? 80 : 52,
            textAlignVertical: multiline ? 'top' : 'center',
          },
        ]}
      />
    </View>
  );
}

export function DateTimeField({ label, value, onChange, dateOnly }: { label: string; value: number; onChange: (ms: number) => void; dateOnly?: boolean }) {
  const { c } = useTheme();
  const [iosMode, setIosMode] = useState<'date' | 'time' | null>(null);

  const open = (mode: 'date' | 'time') => {
    haptic.tap();
    if (Platform.OS === 'android') {
      DateTimePickerAndroid.open({
        value: new Date(value),
        mode,
        is24Hour: true,
        onChange: (e: DateTimePickerEvent, d?: Date) => {
          if (e.type === 'set' && d) onChange(merge(value, d, mode));
        },
      });
    } else {
      setIosMode(iosMode === mode ? null : mode);
    }
  };

  return (
    <View style={{ gap: space.xs }}>
      <Txt v="label" color={c.textMuted}>
        {label}
      </Txt>
      <View style={{ flexDirection: 'row', gap: space.s }}>
        <Pressable
          accessibilityRole="button"
          accessibilityLabel={`${label}: ${fmtDate(value)}. Zmień datę`}
          onPress={() => open('date')}
          android_ripple={{ color: c.surfacePressed }}
          style={[styles.pick, { flex: 1.4, borderColor: c.hairline, backgroundColor: c.surface }]}
        >
          <Icon name="calendar" size={20} color={c.textMuted} />
          <Txt v="bodyStrong" num>
            {fmtDate(value)}
          </Txt>
        </Pressable>
        {!dateOnly ? (
          <Pressable
            accessibilityRole="button"
            accessibilityLabel={`Godzina ${fmtTime(value)}. Zmień godzinę`}
            onPress={() => open('time')}
            android_ripple={{ color: c.surfacePressed }}
            style={[styles.pick, { flex: 1, borderColor: c.hairline, backgroundColor: c.surface }]}
          >
            <Icon name="time" size={20} color={c.textMuted} />
            <Txt v="bodyStrong" num>
              {fmtTime(value)}
            </Txt>
          </Pressable>
        ) : null}
      </View>
      {Platform.OS === 'ios' && iosMode ? (
        <DateTimePicker
          value={new Date(value)}
          mode={iosMode}
          display={iosMode === 'date' ? 'inline' : 'spinner'}
          locale="pl-PL"
          onChange={(_e, d) => d && onChange(merge(value, d, iosMode))}
        />
      ) : null}
    </View>
  );
}

function merge(current: number, picked: Date, mode: 'date' | 'time'): number {
  const cur = new Date(current);
  if (mode === 'date') {
    return new Date(picked.getFullYear(), picked.getMonth(), picked.getDate(), cur.getHours(), cur.getMinutes()).getTime();
  }
  return new Date(cur.getFullYear(), cur.getMonth(), cur.getDate(), picked.getHours(), picked.getMinutes()).getTime();
}

export function Toggle({ label, sub, value, onChange }: { label: string; sub?: string; value: boolean; onChange: (v: boolean) => void }) {
  const { c } = useTheme();
  return (
    <Pressable
      accessibilityRole="switch"
      accessibilityState={{ checked: value }}
      accessibilityLabel={label}
      accessibilityHint={sub}
      onPress={() => {
        haptic.tap();
        onChange(!value);
      }}
      android_ripple={{ color: c.surfacePressed }}
      style={styles.toggleRow}
    >
      <View style={{ flex: 1, gap: 2 }}>
        <Txt v="bodyStrong">{label}</Txt>
        {sub ? (
          <Txt v="caption" color={c.textMuted}>
            {sub}
          </Txt>
        ) : null}
      </View>
      <View style={[styles.switchTrack, { backgroundColor: value ? c.text : c.surfaceAlt, borderColor: value ? c.text : c.hairline }]}>
        <View style={[styles.switchThumb, { backgroundColor: value ? c.lpg : c.textMuted, alignSelf: value ? 'flex-end' : 'flex-start', width: value ? 24 : 16, height: value ? 24 : 16 }]} />
      </View>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  box: { flexDirection: 'row', alignItems: 'center', borderRadius: radius.m, minHeight: 56 },
  input: { flex: 1, paddingHorizontal: space.l, paddingVertical: space.s, minHeight: 54 },
  text: { borderRadius: radius.m, paddingHorizontal: space.l, paddingVertical: space.m, fontFamily: fonts.ui, fontSize: 16 },
  pick: { minHeight: 52, borderRadius: radius.m, borderWidth: 1, flexDirection: 'row', alignItems: 'center', gap: space.s, paddingHorizontal: space.l, overflow: 'hidden' },
  toggleRow: { flexDirection: 'row', alignItems: 'center', gap: space.m, minHeight: 64, paddingVertical: space.s },
  switchTrack: { width: 52, height: 32, borderRadius: 16, borderWidth: 2, justifyContent: 'center', paddingHorizontal: 4 },
  switchThumb: { borderRadius: 12 },
});
