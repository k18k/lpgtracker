import { useEffect } from 'react';
import { StyleSheet, View } from 'react-native';
import Animated, { Easing, useAnimatedStyle, useReducedMotion, useSharedValue, withTiming, type SharedValue } from 'react-native-reanimated';

import { fmtScaled } from '@/domain/format';
import { Txt } from './primitives';
import { space, useTheme } from './theme';

/** Cell value so the track has 20–50 cells (4300 zł -> 43 cells of 100 zł). */
export function cellValueGr(installCostGr: number): number {
  for (const zl of [50, 100, 200, 250, 500, 1000, 2000, 5000]) {
    if (installCostGr / (zl * 100) <= 50) return zl * 100;
  }
  return 10_000_00;
}

/**
 * Payback as a segmented totem gauge: one lit cell per 100 zł recovered.
 * Visual progress is clamped to the track; the true figure is printed next to it.
 */
export function PaybackTrack({ netGr, installCostGr }: { netGr: number; installCostGr: number }) {
  const { c } = useTheme();
  const reduced = useReducedMotion();
  const cell = cellValueGr(installCostGr);
  const cells = Math.max(1, Math.ceil(installCostGr / cell));
  const target = Math.max(0, Math.min(cells, netGr / cell));
  const progress = useSharedValue(reduced ? target : 0);

  useEffect(() => {
    progress.value = reduced ? target : withTiming(target, { duration: 1100, easing: Easing.out(Easing.cubic) });
  }, [target, reduced, progress]);

  const ticks: number[] = [];
  const tickEvery = cells > 30 ? 10 : 5;
  for (let i = tickEvery; i < cells; i += tickEvery) ticks.push(i);

  return (
    <View
      accessible
      accessibilityRole="progressbar"
      accessibilityValue={{ min: 0, max: 100, now: Math.round((Math.max(0, Math.min(installCostGr, netGr)) / Math.max(1, installCostGr)) * 100) }}
      accessibilityLabel="Zwrot kosztu instalacji"
    >
      <View style={styles.track}>
        {Array.from({ length: cells }, (_, i) => (
          <Cell key={i} index={i} progress={progress} lit={c.lpg} unlit={c.pylonSeam} tall={(i + 1) % tickEvery === 0} />
        ))}
      </View>
      <View style={styles.ticks}>
        {ticks.map((t) => (
          <View key={t} style={[styles.tick, { left: `${(t / cells) * 100}%` }]}>
            <Txt v="caption" color={c.onPylonMuted} num style={styles.tickLabel}>
              {fmtScaled(t * cell, 2, 0)}
            </Txt>
          </View>
        ))}
      </View>
    </View>
  );
}

function Cell({ index, progress, lit, unlit, tall }: { index: number; progress: SharedValue<number>; lit: string; unlit: string; tall: boolean }) {
  const fill = useAnimatedStyle(() => {
    const f = Math.max(0, Math.min(1, progress.value - index));
    return { height: `${f * 100}%` };
  });
  return (
    <View style={[styles.cell, { backgroundColor: unlit, height: tall ? 30 : 26 }]}>
      <Animated.View style={[styles.fill, { backgroundColor: lit }, fill]} />
    </View>
  );
}

const styles = StyleSheet.create({
  track: { flexDirection: 'row', alignItems: 'flex-end', gap: 2, height: 30 },
  cell: { flex: 1, borderRadius: 1.5, overflow: 'hidden', justifyContent: 'flex-end' },
  fill: { width: '100%' },
  ticks: { height: 18, marginTop: space.xs },
  tick: { position: 'absolute', top: 0, width: 60, marginLeft: -30, alignItems: 'center' },
  tickLabel: { fontSize: 11, lineHeight: 14 },
});
