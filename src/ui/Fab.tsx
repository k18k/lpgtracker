import { router } from 'expo-router';
import { Pressable, StyleSheet, Text } from 'react-native';

import { haptic, Icon } from './primitives';
import { fonts, radius, space, useTheme } from './theme';

/** The one primary action: log a refuel. Long press goes straight to a petrol purchase. */
export function Fab() {
  const { c } = useTheme();
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel="Dodaj tankowanie"
      accessibilityHint="Przytrzymaj, aby dodać zakup benzyny"
      onPress={() => {
        haptic.tap();
        router.push('/entry');
      }}
      onLongPress={() => {
        haptic.tap();
        router.push({ pathname: '/entry', params: { kind: 'pb' } });
      }}
      android_ripple={{ color: 'rgba(0,0,0,0.12)' }}
      style={[styles.fab, { backgroundColor: c.lpg }]}
    >
      <Icon name="add" size={24} color={c.onLpg} />
      <Text maxFontSizeMultiplier={1.3} style={[styles.label, { color: c.onLpg }]}>
        Tankuj
      </Text>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  fab: {
    position: 'absolute',
    right: space.l,
    bottom: space.l,
    height: 56,
    paddingLeft: space.l,
    paddingRight: space.xl,
    borderRadius: radius.l + 2,
    flexDirection: 'row',
    alignItems: 'center',
    gap: space.s,
    overflow: 'hidden',
    elevation: 6,
    shadowColor: '#000',
    shadowOpacity: 0.22,
    shadowRadius: 8,
    shadowOffset: { width: 0, height: 3 },
  },
  label: { fontFamily: fonts.uiSemi, fontSize: 16, letterSpacing: 0.2 },
});
