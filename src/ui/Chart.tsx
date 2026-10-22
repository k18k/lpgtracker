import { Canvas, Circle, DashPathEffect, Line, Path, RoundedRect, Skia, vec } from '@shopify/react-native-skia';
import { useMemo, useState } from 'react';
import { StyleSheet, View, type GestureResponderEvent, type LayoutChangeEvent } from 'react-native';

import { haptic, Txt } from './primitives';
import { radius, space, useTheme } from './theme';

/**
 * Small, honest charts drawn with Skia. One y-axis per chart, thin marks,
 * recessive grid, direct labels for line series, a touch crosshair with a
 * tooltip, and a text summary for screen readers.
 */

export type Point = { x: number; y: number; r?: number };
export type Series = { id: string; label: string; color: string; points: Point[]; area?: boolean };

type Common = {
  height?: number;
  yFormat: (v: number) => string;
  xFormat: (v: number) => string;
  /** Spoken summary of what the chart shows. */
  summary: string;
};

const PAD = { l: 48, r: 12, t: 14, b: 24 };

function niceTicks(min: number, max: number, count = 4): number[] {
  if (min === max) {
    const d = Math.abs(min) || 1;
    min -= d / 2;
    max += d / 2;
  }
  const span = max - min;
  const raw = span / count;
  const mag = 10 ** Math.floor(Math.log10(raw));
  const step = [1, 2, 2.5, 5, 10].map((m) => m * mag).find((s) => span / s <= count) ?? 10 * mag;
  const start = Math.floor(min / step) * step;
  const ticks: number[] = [];
  for (let v = start; v <= max + step * 0.001; v += step) ticks.push(Math.round(v / step) * step);
  if (ticks[ticks.length - 1] < max) ticks.push(ticks[ticks.length - 1] + step);
  return ticks;
}

function useScrub(count: number, xs: number[]) {
  const [active, setActive] = useState<number | null>(null);
  const pick = (e: GestureResponderEvent) => {
    const lx = e.nativeEvent.locationX;
    let best = 0;
    let bd = Infinity;
    xs.forEach((x, i) => {
      const d = Math.abs(x - lx);
      if (d < bd) {
        bd = d;
        best = i;
      }
    });
    if (count > 0 && best !== active) {
      haptic.tap();
      setActive(best);
    }
  };
  const handlers = {
    onStartShouldSetResponder: () => count > 0,
    onMoveShouldSetResponder: () => count > 0,
    onResponderGrant: pick,
    onResponderMove: pick,
    onResponderRelease: () => setActive(null),
    onResponderTerminate: () => setActive(null),
    // Let the page scroll take over when the finger moves vertically.
    onResponderTerminationRequest: () => true,
  };
  return { active, handlers };
}

export function LineChart({
  series,
  height = 200,
  yFormat,
  xFormat,
  summary,
  target,
  includeZero,
  dots,
}: Common & { series: Series[]; target?: { y: number; label: string }; includeZero?: boolean; dots?: boolean }) {
  const { c } = useTheme();
  const [w, setW] = useState(0);
  const all = series.flatMap((s) => s.points);
  const xsAll = all.map((p) => p.x);
  const ysAll = all.map((p) => p.y);
  if (target) ysAll.push(target.y);
  if (includeZero) ysAll.push(0);
  const minX = Math.min(...xsAll);
  const maxX = Math.max(...xsAll);
  const ticks = all.length ? niceTicks(Math.min(...ysAll), Math.max(...ysAll)) : [0, 1];
  const minY = ticks[0];
  const maxY = ticks[ticks.length - 1];
  const iw = Math.max(1, w - PAD.l - PAD.r);
  const ih = height - PAD.t - PAD.b;
  const sx = (x: number) => PAD.l + (maxX === minX ? iw / 2 : ((x - minX) / (maxX - minX)) * iw);
  const sy = (y: number) => PAD.t + ih - ((y - minY) / (maxY - minY || 1)) * ih;

  // Crosshair snaps to the x positions of the first (primary) series.
  const primary = series[0]?.points ?? [];
  const { active, handlers } = useScrub(primary.length, primary.map((p) => sx(p.x)));

  const paths = useMemo(
    () =>
      series.map((s) => {
        const line = Skia.PathBuilder.Make();
        const area = Skia.PathBuilder.Make();
        s.points.forEach((p, i) => {
          const X = sx(p.x);
          const Y = sy(p.y);
          if (i === 0) {
            line.moveTo(X, Y);
            area.moveTo(X, sy(Math.max(minY, Math.min(0, maxY))));
            area.lineTo(X, Y);
          } else {
            line.lineTo(X, Y);
            area.lineTo(X, Y);
          }
        });
        if (s.points.length) area.lineTo(sx(s.points[s.points.length - 1].x), sy(Math.max(minY, Math.min(0, maxY))));
        area.close();
        return { line: line.build(), area: area.build() };
      }),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [series, w, height, minY, maxY, minX, maxX],
  );

  const xLabels = all.length ? [minX, maxX] : [];

  return (
    <View accessible accessibilityRole="image" accessibilityLabel={summary}>
      {series.length > 1 ? <Legend series={series} /> : null}
      <View style={{ height }} onLayout={(e: LayoutChangeEvent) => setW(e.nativeEvent.layout.width)} {...handlers}>
        {w > 0 ? (
          <Canvas style={StyleSheet.absoluteFill} pointerEvents="none">
            {ticks.map((t) => (
              <Line key={t} p1={vec(PAD.l, sy(t))} p2={vec(w - PAD.r, sy(t))} color={t === 0 ? c.textMuted : c.hairline} strokeWidth={t === 0 ? 1 : StyleSheet.hairlineWidth} />
            ))}
            {target && target.y <= maxY ? (
              <Line p1={vec(PAD.l, sy(target.y))} p2={vec(w - PAD.r, sy(target.y))} color={c.text} strokeWidth={1}>
                <DashPathEffect intervals={[4, 4]} />
              </Line>
            ) : null}
            {series.map((s, i) =>
              s.area ? <Path key={`a${s.id}`} path={paths[i].area} color={s.color} opacity={0.14} /> : null,
            )}
            {series.map((s, i) => (
              <Path key={s.id} path={paths[i].line} color={s.color} style="stroke" strokeWidth={2} strokeJoin="round" strokeCap="round" />
            ))}
            {dots
              ? series.flatMap((s) =>
                  s.points.flatMap((p, j) => [
                    <Circle key={`${s.id}${j}r`} cx={sx(p.x)} cy={sy(p.y)} r={(p.r ?? 4) + 2} color={c.surface} />,
                    <Circle key={`${s.id}${j}`} cx={sx(p.x)} cy={sy(p.y)} r={p.r ?? 4} color={s.color} />,
                  ]),
                )
              : null}
            {active != null && primary[active] ? (
              <>
                <Line p1={vec(sx(primary[active].x), PAD.t)} p2={vec(sx(primary[active].x), PAD.t + ih)} color={c.textMuted} strokeWidth={1} />
                {series.map((s) => {
                  const p = s.points.find((q) => q.x === primary[active].x);
                  return p
                    ? [
                        <Circle key={`hr${s.id}`} cx={sx(p.x)} cy={sy(p.y)} r={(p.r ?? 4) + 4} color={c.surface} />,
                        <Circle key={`h${s.id}`} cx={sx(p.x)} cy={sy(p.y)} r={(p.r ?? 4) + 2} color={s.color} />,
                      ]
                    : null;
                })}
              </>
            ) : null}
          </Canvas>
        ) : null}
        {/* axis labels as native text so they follow font scaling */}
        {w > 0
          ? ticks.map((t) => (
              <Txt key={`yl${t}`} v="caption" color={c.textMuted} num style={[styles.yLabel, { top: sy(t) - 8, width: PAD.l - 6 }]}>
                {yFormat(t)}
              </Txt>
            ))
          : null}
        {w > 0
          ? xLabels.map((x, i) => (
              <Txt key={`xl${i}`} v="caption" color={c.textMuted} num style={[styles.xLabel, i === 0 ? { left: PAD.l } : { right: PAD.r }]}>
                {xFormat(x)}
              </Txt>
            ))
          : null}
        {target && w > 0 && target.y <= maxY ? (
          <Txt v="caption" color={c.text} style={[styles.targetLabel, { top: sy(target.y) - 18, right: PAD.r }]}>
            {target.label}
          </Txt>
        ) : null}
        {active != null && primary[active] ? (
          <Tooltip x={sx(primary[active].x)} width={w} title={xFormat(primary[active].x)} rows={series.map((s) => ({ color: s.color, label: s.label, value: s.points.find((q) => q.x === primary[active].x)?.y }))} yFormat={yFormat} />
        ) : null}
      </View>
    </View>
  );
}

export function BarChart({
  bars,
  height = 180,
  yFormat,
  summary,
}: Omit<Common, 'xFormat'> & { bars: { key: string; label: string; value: number; color: string; detail?: string }[] }) {
  const { c } = useTheme();
  const [w, setW] = useState(0);
  const vals = bars.map((b) => b.value);
  const ticks = niceTicks(Math.min(0, ...vals), Math.max(0, ...vals), 3);
  const minY = ticks[0];
  const maxY = ticks[ticks.length - 1];
  const iw = Math.max(1, w - PAD.l - PAD.r);
  const ih = height - PAD.t - PAD.b;
  const sy = (y: number) => PAD.t + ih - ((y - minY) / (maxY - minY || 1)) * ih;
  const band = iw / Math.max(1, bars.length);
  const bw = Math.max(3, Math.min(28, band - 2));
  const cx = (i: number) => PAD.l + band * i + band / 2;
  const { active, handlers } = useScrub(bars.length, bars.map((_, i) => cx(i)));
  const labelEvery = Math.ceil(bars.length / 6);

  return (
    <View accessible accessibilityRole="image" accessibilityLabel={summary}>
      <View style={{ height }} onLayout={(e) => setW(e.nativeEvent.layout.width)} {...handlers}>
        {w > 0 ? (
          <Canvas style={StyleSheet.absoluteFill} pointerEvents="none">
            {ticks.map((t) => (
              <Line key={t} p1={vec(PAD.l, sy(t))} p2={vec(w - PAD.r, sy(t))} color={t === 0 ? c.textMuted : c.hairline} strokeWidth={t === 0 ? 1 : StyleSheet.hairlineWidth} />
            ))}
            {bars.map((b, i) => {
              const y0 = sy(0);
              const y1 = sy(b.value);
              const top = Math.min(y0, y1);
              const h = Math.max(b.value === 0 ? 0 : 1.5, Math.abs(y1 - y0));
              return (
                <RoundedRect
                  key={b.key}
                  x={cx(i) - bw / 2}
                  y={top}
                  width={bw}
                  height={h}
                  r={Math.min(3, bw / 2)}
                  color={b.color}
                  opacity={active == null || active === i ? 1 : 0.45}
                />
              );
            })}
          </Canvas>
        ) : null}
        {w > 0
          ? ticks.map((t) => (
              <Txt key={`yl${t}`} v="caption" color={c.textMuted} num style={[styles.yLabel, { top: sy(t) - 8, width: PAD.l - 6 }]}>
                {yFormat(t)}
              </Txt>
            ))
          : null}
        {w > 0
          ? bars.map((b, i) =>
              i % labelEvery === 0 ? (
                <Txt key={`xl${b.key}`} v="caption" color={c.textMuted} style={[styles.barLabel, { left: cx(i) - 24 }]}>
                  {b.label}
                </Txt>
              ) : null,
            )
          : null}
        {active != null && bars[active] ? (
          <Tooltip x={cx(active)} width={w} title={bars[active].detail ?? bars[active].label} rows={[{ color: bars[active].color, label: '', value: bars[active].value }]} yFormat={yFormat} />
        ) : null}
      </View>
    </View>
  );
}

function Legend({ series }: { series: Series[] }) {
  const { c } = useTheme();
  return (
    <View style={styles.legend}>
      {series.map((s) => (
        <View key={s.id} style={styles.legendItem}>
          <View style={{ width: 14, height: 3, borderRadius: 2, backgroundColor: s.color }} />
          <Txt v="caption" color={c.textMuted}>
            {s.label}
          </Txt>
        </View>
      ))}
    </View>
  );
}

function Tooltip({ x, width, title, rows, yFormat }: { x: number; width: number; title: string; rows: { color: string; label: string; value?: number }[]; yFormat: (v: number) => string }) {
  const { c } = useTheme();
  const tw = 168;
  const left = Math.max(0, Math.min(width - tw, x - tw / 2));
  return (
    <View pointerEvents="none" style={[styles.tooltip, { left, width: tw, backgroundColor: c.pylon }]}>
      <Txt v="caption" color={c.onPylonMuted} num>
        {title}
      </Txt>
      {rows.map((r, i) =>
        r.value != null ? (
          <View key={i} style={styles.tipRow}>
            <View style={{ width: 8, height: 8, borderRadius: 2, backgroundColor: r.color }} />
            {r.label ? (
              <Txt v="caption" color={c.onPylonMuted} style={{ flex: 1 }} numberOfLines={1}>
                {r.label}
              </Txt>
            ) : (
              <View style={{ flex: 1 }} />
            )}
            <Txt v="label" color={c.onPylon} num>
              {yFormat(r.value)}
            </Txt>
          </View>
        ) : null,
      )}
    </View>
  );
}

export function ChartEmpty({ text }: { text: string }) {
  const { c } = useTheme();
  return (
    <View style={[styles.empty, { borderColor: c.hairline }]}>
      <Txt v="caption" color={c.textMuted} align="center">
        {text}
      </Txt>
    </View>
  );
}

const styles = StyleSheet.create({
  yLabel: { position: 'absolute', left: 0, textAlign: 'right', fontSize: 11, lineHeight: 16 },
  xLabel: { position: 'absolute', bottom: 0, fontSize: 11, lineHeight: 16 },
  barLabel: { position: 'absolute', bottom: 0, width: 48, textAlign: 'center', fontSize: 11, lineHeight: 16 },
  targetLabel: { position: 'absolute', fontSize: 11, lineHeight: 16 },
  legend: { flexDirection: 'row', flexWrap: 'wrap', gap: space.l, marginBottom: space.s },
  legendItem: { flexDirection: 'row', alignItems: 'center', gap: 6 },
  tooltip: { position: 'absolute', top: -6, borderRadius: radius.m, padding: space.s, gap: 2, elevation: 4 },
  tipRow: { flexDirection: 'row', alignItems: 'center', gap: 6 },
  empty: { height: 120, borderRadius: radius.m, borderWidth: 1, borderStyle: 'dashed', alignItems: 'center', justifyContent: 'center', padding: space.l },
});
