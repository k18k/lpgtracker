import * as Haptics from 'expo-haptics';
import { SymbolView } from 'expo-symbols';
import type { ComponentProps, ReactNode } from 'react';
import { ActivityIndicator, Platform, Pressable, StyleSheet, Text, View, type StyleProp, type TextProps, type TextStyle, type ViewStyle } from 'react-native';

import { fonts, radius, space, tabular, type, useTheme } from './theme';

export const haptic = {
  tap: () => Platform.OS !== 'web' && Haptics.selectionAsync().catch(() => {}),
  success: () => Platform.OS !== 'web' && Haptics.notificationAsync(Haptics.NotificationFeedbackType.Success).catch(() => {}),
  warn: () => Platform.OS !== 'web' && Haptics.notificationAsync(Haptics.NotificationFeedbackType.Warning).catch(() => {}),
};

type SymbolName = ComponentProps<typeof SymbolView>['name'];

/** One icon system: Material Symbols on Android, SF Symbols on iOS. */
export const ICONS = {
  fuel: { ios: 'fuelpump.fill', android: 'local_gas_station' },
  propane: { ios: 'flame.fill', android: 'propane_tank' },
  add: { ios: 'plus', android: 'add' },
  close: { ios: 'xmark', android: 'close' },
  back: { ios: 'chevron.left', android: 'arrow_back' },
  check: { ios: 'checkmark', android: 'check' },
  edit: { ios: 'pencil', android: 'edit' },
  delete: { ios: 'trash', android: 'delete' },
  calendar: { ios: 'calendar', android: 'calendar_today' },
  time: { ios: 'clock', android: 'schedule' },
  share: { ios: 'square.and.arrow.up', android: 'share' },
  download: { ios: 'square.and.arrow.down', android: 'download' },
  upload: { ios: 'square.and.arrow.up', android: 'upload' },
  folder: { ios: 'folder', android: 'folder' },
  warning: { ios: 'exclamationmark.triangle', android: 'warning' },
  info: { ios: 'info.circle', android: 'info' },
  up: { ios: 'arrow.up.right', android: 'trending_up' },
  down: { ios: 'arrow.down.right', android: 'trending_down' },
  chevron: { ios: 'chevron.right', android: 'chevron_right' },
  expand: { ios: 'chevron.down', android: 'expand_more' },
  tune: { ios: 'slider.horizontal.3', android: 'tune' },
  sort: { ios: 'arrow.up.arrow.down', android: 'sort' },
  savings: { ios: 'banknote', android: 'savings' },
  route: { ios: 'road.lanes', android: 'route' },
  trophy: { ios: 'trophy', android: 'emoji_events' },
  science: { ios: 'testtube.2', android: 'science' },
  drop: { ios: 'drop', android: 'water_drop' },
  undo: { ios: 'arrow.uturn.backward', android: 'undo' },
} as const satisfies Record<string, SymbolName>;

export type IconName = keyof typeof ICONS;

export function Icon({ name, size = 22, color, style }: { name: IconName; size?: number; color?: string; style?: StyleProp<ViewStyle> }) {
  const { c } = useTheme();
  return <SymbolView name={ICONS[name] as SymbolName} size={size} tintColor={color ?? c.text} style={style} />;
}

type TxtProps = TextProps & { v?: keyof typeof type; color?: string; num?: boolean; align?: TextStyle['textAlign'] };

export function Txt({ v = 'body', color, num, align, style, ...rest }: TxtProps) {
  const { c } = useTheme();
  return (
    <Text
      maxFontSizeMultiplier={v === 'hero' || v === 'display' ? 1.25 : 1.6}
      {...rest}
      style={[type[v], { color: color ?? c.text, textAlign: align }, num && tabular, style]}
    />
  );
}

type ButtonKind = 'filled' | 'lpg' | 'tonal' | 'outlined' | 'text' | 'danger';

export function Button({
  label,
  onPress,
  kind = 'filled',
  icon,
  disabled,
  loading,
  style,
  accessibilityHint,
  compact,
}: {
  label: string;
  onPress: () => void;
  kind?: ButtonKind;
  icon?: IconName;
  disabled?: boolean;
  loading?: boolean;
  style?: StyleProp<ViewStyle>;
  accessibilityHint?: string;
  compact?: boolean;
}) {
  const { c } = useTheme();
  const bg: Record<ButtonKind, string> = {
    filled: c.text,
    lpg: c.lpg,
    tonal: c.surfaceAlt,
    outlined: 'transparent',
    text: 'transparent',
    danger: c.loss,
  };
  const fg: Record<ButtonKind, string> = {
    filled: c.ground,
    lpg: c.onLpg,
    tonal: c.text,
    outlined: c.text,
    text: c.text,
    danger: '#FFFFFF',
  };
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={label}
      accessibilityHint={accessibilityHint}
      accessibilityState={{ disabled: !!disabled, busy: !!loading }}
      disabled={disabled || loading}
      onPress={() => {
        haptic.tap();
        onPress();
      }}
      android_ripple={{ color: c.surfacePressed }}
      style={({ pressed }) => [
        styles.button,
        compact && styles.buttonCompact,
        { backgroundColor: bg[kind], opacity: disabled ? 0.45 : 1 },
        kind === 'outlined' && { borderWidth: 1, borderColor: c.hairline },
        pressed && Platform.OS === 'ios' && { opacity: 0.7 },
        style,
      ]}
    >
      {loading ? <ActivityIndicator color={fg[kind]} /> : icon ? <Icon name={icon} size={20} color={fg[kind]} /> : null}
      <Text maxFontSizeMultiplier={1.4} style={[type.label, { fontFamily: fonts.uiSemi, fontSize: 15, color: fg[kind] }]}>
        {label}
      </Text>
    </Pressable>
  );
}

export function IconButton({ name, onPress, label, color, size = 24 }: { name: IconName; onPress: () => void; label: string; color?: string; size?: number }) {
  const { c } = useTheme();
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={label}
      hitSlop={8}
      onPress={() => {
        haptic.tap();
        onPress();
      }}
      android_ripple={{ color: c.surfacePressed, borderless: true, radius: 24 }}
      style={styles.iconButton}
    >
      <Icon name={name} size={size} color={color} />
    </Pressable>
  );
}

/** Fuel grade tab, as on a station totem. */
export function FuelTab({ fuel, small }: { fuel: 'lpg' | 'pb'; small?: boolean }) {
  const { c } = useTheme();
  return (
    <View
      accessible
      accessibilityLabel={fuel === 'lpg' ? 'LPG' : 'Benzyna'}
      style={[styles.fuelTab, small && styles.fuelTabSmall, { backgroundColor: fuel === 'lpg' ? c.lpg : c.petrolOnPylon }]}
    >
      <Text maxFontSizeMultiplier={1.3} style={[type.tab, small && { fontSize: 12, lineHeight: 14 }, { color: fuel === 'lpg' ? c.onLpg : '#04222A' }]}>
        {fuel === 'lpg' ? 'LPG' : 'PB95'}
      </Text>
    </View>
  );
}

export function Chip({ label, selected, onPress, icon }: { label: string; selected: boolean; onPress: () => void; icon?: IconName }) {
  const { c } = useTheme();
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityState={{ selected }}
      onPress={() => {
        haptic.tap();
        onPress();
      }}
      android_ripple={{ color: c.surfacePressed }}
      style={[
        styles.chip,
        { borderColor: selected ? c.text : c.hairline, backgroundColor: selected ? c.text : 'transparent' },
      ]}
    >
      {selected ? <Icon name="check" size={16} color={c.ground} /> : icon ? <Icon name={icon} size={16} color={c.textMuted} /> : null}
      <Text maxFontSizeMultiplier={1.4} style={[type.label, { color: selected ? c.ground : c.text }]}>
        {label}
      </Text>
    </Pressable>
  );
}

export function Segmented<T extends string>({
  options,
  value,
  onChange,
}: {
  options: { value: T; label: string; render?: (selected: boolean) => ReactNode }[];
  value: T;
  onChange: (v: T) => void;
}) {
  const { c } = useTheme();
  return (
    <View accessibilityRole="tablist" style={[styles.segmented, { borderColor: c.hairline }]}>
      {options.map((o, i) => {
        const selected = o.value === value;
        return (
          <Pressable
            key={o.value}
            accessibilityRole="tab"
            accessibilityState={{ selected }}
            accessibilityLabel={o.label}
            onPress={() => {
              if (!selected) haptic.tap();
              onChange(o.value);
            }}
            android_ripple={{ color: c.surfacePressed }}
            style={[
              styles.segment,
              i > 0 && { borderLeftWidth: 1, borderLeftColor: c.hairline },
              selected && { backgroundColor: c.surfaceAlt },
            ]}
          >
            {o.render ? o.render(selected) : null}
            <Text maxFontSizeMultiplier={1.4} style={[type.label, { color: c.text, fontFamily: selected ? fonts.uiSemi : fonts.uiMedium }]}>
              {o.label}
            </Text>
          </Pressable>
        );
      })}
    </View>
  );
}

export function Hairline({ inset = 0, color }: { inset?: number; color?: string }) {
  const { c } = useTheme();
  return <View style={{ height: StyleSheet.hairlineWidth, marginLeft: inset, backgroundColor: color ?? c.hairline }} />;
}

export function Row({ label, value, sub, valueColor, onPress, accessibilityLabel }: { label: string; value?: string; sub?: string; valueColor?: string; onPress?: () => void; accessibilityLabel?: string }) {
  const { c } = useTheme();
  const body = (
    <View style={styles.row}>
      <View style={{ flex: 1, gap: 2 }}>
        <Txt v="body">{label}</Txt>
        {sub ? <Txt v="caption" color={c.textMuted}>{sub}</Txt> : null}
      </View>
      {value != null ? (
        <Txt v="figureS" num color={valueColor} style={{ flexShrink: 0 }}>
          {value}
        </Txt>
      ) : null}
      {onPress ? <Icon name="chevron" size={20} color={c.textMuted} /> : null}
    </View>
  );
  if (!onPress) return <View accessible accessibilityLabel={accessibilityLabel ?? `${label}: ${value ?? ''}`}>{body}</View>;
  return (
    <Pressable accessibilityRole="button" accessibilityLabel={accessibilityLabel ?? label} onPress={onPress} android_ripple={{ color: c.surfacePressed }}>
      {body}
    </Pressable>
  );
}

export function Section({ title, children, right, style }: { title?: string; children: ReactNode; right?: ReactNode; style?: StyleProp<ViewStyle> }) {
  const { c } = useTheme();
  return (
    <View style={[{ gap: space.s }, style]}>
      {title ? (
        <View style={styles.sectionHead}>
          <Txt v="title" accessibilityRole="header" style={{ flex: 1 }}>
            {title}
          </Txt>
          {right}
        </View>
      ) : null}
      <View style={[styles.sectionBody, { backgroundColor: c.surface }]}>{children}</View>
    </View>
  );
}

export function Note({ tone = 'info', children }: { tone?: 'info' | 'warning' | 'error'; children: ReactNode }) {
  const { c } = useTheme();
  const map = {
    info: { bg: c.surfaceAlt, fg: c.text, icon: 'info' as const },
    warning: { bg: c.lpgSoft, fg: c.text, icon: 'warning' as const },
    error: { bg: c.lossSoft, fg: c.text, icon: 'warning' as const },
  }[tone];
  return (
    <View style={[styles.note, { backgroundColor: map.bg }]} accessibilityRole={tone === 'error' ? 'alert' : undefined}>
      <Icon name={map.icon} size={18} color={tone === 'error' ? c.loss : tone === 'warning' ? c.lpgInk : c.textMuted} />
      <Txt v="caption" color={map.fg} style={{ flex: 1 }}>
        {children}
      </Txt>
    </View>
  );
}

const styles = StyleSheet.create({
  button: {
    minHeight: 48,
    paddingHorizontal: space.xl,
    borderRadius: radius.l,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    gap: space.s,
    overflow: 'hidden',
  },
  buttonCompact: { minHeight: 40, paddingHorizontal: space.l },
  iconButton: { width: 48, height: 48, alignItems: 'center', justifyContent: 'center' },
  fuelTab: { paddingHorizontal: 8, paddingVertical: 3, borderRadius: 4, alignSelf: 'flex-start' },
  fuelTabSmall: { paddingHorizontal: 6, paddingVertical: 2 },
  chip: {
    minHeight: 36,
    paddingHorizontal: space.m,
    borderRadius: radius.m,
    borderWidth: 1,
    flexDirection: 'row',
    alignItems: 'center',
    gap: space.xs,
    overflow: 'hidden',
  },
  segmented: { flexDirection: 'row', borderWidth: 1, borderRadius: radius.l, overflow: 'hidden' },
  segment: { flex: 1, minHeight: 48, flexDirection: 'row', alignItems: 'center', justifyContent: 'center', gap: space.s, paddingHorizontal: space.s },
  row: { minHeight: 56, flexDirection: 'row', alignItems: 'center', gap: space.m, paddingHorizontal: space.l, paddingVertical: space.m },
  sectionHead: { flexDirection: 'row', alignItems: 'center', paddingHorizontal: space.xs, minHeight: 32 },
  sectionBody: { borderRadius: radius.l, overflow: 'hidden' },
  note: { flexDirection: 'row', gap: space.s, padding: space.m, borderRadius: radius.m, alignItems: 'flex-start' },
});
