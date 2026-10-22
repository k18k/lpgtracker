import { router } from 'expo-router';
import type { ReactNode } from 'react';
import { StyleSheet, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { IconButton, Txt } from './primitives';
import { space, useTheme } from './theme';

/** Material top app bar for pushed screens; back follows the system Back behaviour. */
export function ScreenHeader({ title, right }: { title: string; right?: ReactNode }) {
  const insets = useSafeAreaInsets();
  const { c } = useTheme();
  return (
    <View style={[styles.bar, { paddingTop: insets.top + space.xs, backgroundColor: c.ground }]}>
      <IconButton name="back" label="Wstecz" onPress={() => (router.canGoBack() ? router.back() : router.replace('/'))} />
      <Txt v="title" accessibilityRole="header" numberOfLines={1} style={{ flex: 1 }}>
        {title}
      </Txt>
      {right}
    </View>
  );
}

const styles = StyleSheet.create({
  bar: { flexDirection: 'row', alignItems: 'center', paddingHorizontal: space.xs, paddingBottom: space.xs, gap: space.xs },
});
