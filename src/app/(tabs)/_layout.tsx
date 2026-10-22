import { Redirect } from 'expo-router';
import { NativeTabs } from 'expo-router/native-tabs';

import { useStore } from '@/data/store';
import { fonts, useTheme } from '@/ui/theme';

export default function TabsLayout() {
  const { data } = useStore();
  const { c } = useTheme();
  if (!data.settings.onboarded) return <Redirect href="/onboarding" />;

  return (
    <NativeTabs
      backgroundColor={c.surface}
      indicatorColor={c.lpgSoft}
      iconColor={{ default: c.textMuted, selected: c.text }}
      labelStyle={{ default: { color: c.textMuted, fontFamily: fonts.uiMedium }, selected: { color: c.text, fontFamily: fonts.uiSemi } }}
      rippleColor={c.surfacePressed}
    >
      <NativeTabs.Trigger name="index">
        <NativeTabs.Trigger.Label>Pulpit</NativeTabs.Trigger.Label>
        <NativeTabs.Trigger.Icon sf="gauge.with.needle" md="local_gas_station" />
      </NativeTabs.Trigger>
      <NativeTabs.Trigger name="history">
        <NativeTabs.Trigger.Label>Historia</NativeTabs.Trigger.Label>
        <NativeTabs.Trigger.Icon sf="list.bullet" md="receipt_long" />
      </NativeTabs.Trigger>
      <NativeTabs.Trigger name="stats">
        <NativeTabs.Trigger.Label>Statystyki</NativeTabs.Trigger.Label>
        <NativeTabs.Trigger.Icon sf="chart.bar" md="bar_chart" />
      </NativeTabs.Trigger>
      <NativeTabs.Trigger name="settings">
        <NativeTabs.Trigger.Label>Ustawienia</NativeTabs.Trigger.Label>
        <NativeTabs.Trigger.Icon sf="gearshape" md="settings" />
      </NativeTabs.Trigger>
    </NativeTabs>
  );
}
