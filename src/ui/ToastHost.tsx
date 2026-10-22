import { useEffect } from 'react';
import { AccessibilityInfo, Pressable, StyleSheet, View } from 'react-native';
import Animated, { FadeInDown, FadeOutDown } from 'react-native-reanimated';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { useStore } from '@/data/store';
import { haptic, Txt } from './primitives';
import { fonts, radius, space, useTheme } from './theme';

/** Material snackbar with an undo action; sits above the navigation bar. */
export function ToastHost() {
  const { toast, dismissToast } = useStore();
  const { c } = useTheme();
  const insets = useSafeAreaInsets();

  useEffect(() => {
    if (!toast) return;
    AccessibilityInfo.announceForAccessibility(toast.message);
    const t = setTimeout(dismissToast, toast.undo ? 6000 : 3500);
    return () => clearTimeout(t);
  }, [toast, dismissToast]);

  return (
    <View pointerEvents="box-none" style={[StyleSheet.absoluteFill, { justifyContent: 'flex-end' }]}>
      {toast ? (
        <Animated.View
          key={toast.id}
          entering={FadeInDown.duration(220)}
          exiting={FadeOutDown.duration(160)}
          accessibilityLiveRegion="polite"
          style={[styles.bar, { backgroundColor: c.pylon, marginBottom: insets.bottom + 92 }]}
        >
          <Txt v="body" color={c.onPylon} style={{ flex: 1 }}>
            {toast.message}
          </Txt>
          {toast.undo ? (
            <Pressable
              accessibilityRole="button"
              accessibilityLabel="Cofnij"
              hitSlop={8}
              onPress={async () => {
                haptic.tap();
                const undo = toast.undo;
                dismissToast();
                await undo?.();
              }}
              style={styles.action}
            >
              <Txt v="label" color={c.lpg} style={{ fontFamily: fonts.uiSemi, fontSize: 15 }}>
                Cofnij
              </Txt>
            </Pressable>
          ) : null}
        </Animated.View>
      ) : null}
    </View>
  );
}

const styles = StyleSheet.create({
  bar: {
    marginHorizontal: space.l,
    minHeight: 52,
    borderRadius: radius.m,
    paddingLeft: space.l,
    paddingRight: space.xs,
    flexDirection: 'row',
    alignItems: 'center',
    gap: space.s,
    shadowColor: '#000',
    shadowOpacity: 0.25,
    shadowRadius: 10,
    shadowOffset: { width: 0, height: 4 },
    elevation: 6,
  },
  action: { minHeight: 48, minWidth: 64, alignItems: 'center', justifyContent: 'center', paddingHorizontal: space.m },
});
