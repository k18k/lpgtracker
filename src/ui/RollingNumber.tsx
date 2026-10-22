import { useEffect, useState } from 'react';
import { StyleSheet, Text, View, type TextStyle } from 'react-native';
import Animated, { Easing, useAnimatedStyle, useReducedMotion, useSharedValue, withDelay, withTiming } from 'react-native-reanimated';

import { tabular, type, useTheme } from './theme';

const DIGITS = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'];

/**
 * Signature move: figures update like a station price totem. Each digit sits in a
 * fixed tabular cell and rolls vertically to its new value, right to left.
 * With reduce-motion enabled the value swaps instantly.
 */
export function RollingNumber({
  value,
  v = 'hero',
  color,
  style,
  accessibilityLabel,
}: {
  value: string;
  v?: keyof typeof type;
  color?: string;
  style?: TextStyle;
  accessibilityLabel?: string;
}) {
  const { c } = useTheme();
  const [lineH, setLineH] = useState(0);
  const textStyle = [type[v], tabular, { color: color ?? c.text }, style];
  const chars = value.split('');
  const maxScale = v === 'hero' || v === 'display' ? 1.25 : 1.6;

  return (
    <View
      accessible
      accessibilityRole="text"
      accessibilityLabel={accessibilityLabel ?? value}
      style={styles.row}
    >
      {/* measures the real line height after font scaling */}
      <Text
        maxFontSizeMultiplier={maxScale}
        style={[textStyle, styles.measure]}
        onLayout={(e) => setLineH(e.nativeEvent.layout.height)}
        importantForAccessibility="no"
      >
        0
      </Text>
      {chars.map((ch, i) => {
        const fromRight = chars.length - 1 - i;
        const isDigit = ch >= '0' && ch <= '9';
        if (!isDigit || lineH === 0) {
          return (
            <Text key={`s${fromRight}-${ch}`} maxFontSizeMultiplier={maxScale} style={textStyle} importantForAccessibility="no">
              {ch}
            </Text>
          );
        }
        return <Digit key={`d${fromRight}`} digit={Number(ch)} order={fromRight} lineH={lineH} textStyle={textStyle} maxScale={maxScale} />;
      })}
    </View>
  );
}

function Digit({ digit, order, lineH, textStyle, maxScale }: { digit: number; order: number; lineH: number; textStyle: TextStyle[] | object; maxScale: number }) {
  const reduced = useReducedMotion();
  const y = useSharedValue(reduced ? -digit * lineH : 0);

  useEffect(() => {
    const target = -digit * lineH;
    y.value = reduced ? target : withDelay(order * 45, withTiming(target, { duration: 560, easing: Easing.out(Easing.exp) }));
  }, [digit, lineH, order, reduced, y]);

  const anim = useAnimatedStyle(() => ({ transform: [{ translateY: y.value }] }));

  return (
    <View style={{ height: lineH, overflow: 'hidden' }} importantForAccessibility="no-hide-descendants">
      {/* sizes the cell to one tabular digit */}
      <Text maxFontSizeMultiplier={maxScale} style={[textStyle, { opacity: 0 }]}>
        0
      </Text>
      <Animated.View style={[StyleSheet.absoluteFill, anim]}>
        {DIGITS.map((d) => (
          <Text key={d} maxFontSizeMultiplier={maxScale} style={[textStyle, { height: lineH }]}>
            {d}
          </Text>
        ))}
      </Animated.View>
    </View>
  );
}

const styles = StyleSheet.create({
  row: { flexDirection: 'row', alignItems: 'flex-end' },
  measure: { position: 'absolute', opacity: 0 },
});
