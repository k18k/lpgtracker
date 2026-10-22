import { Barlow_400Regular } from '@expo-google-fonts/barlow/400Regular';
import { Barlow_500Medium } from '@expo-google-fonts/barlow/500Medium';
import { Barlow_600SemiBold } from '@expo-google-fonts/barlow/600SemiBold';
import { BarlowCondensed_600SemiBold } from '@expo-google-fonts/barlow-condensed/600SemiBold';
import { BarlowCondensed_700Bold } from '@expo-google-fonts/barlow-condensed/700Bold';
import { DarkTheme, DefaultTheme, Stack, ThemeProvider, type ErrorBoundaryProps } from 'expo-router';
import { useFonts } from 'expo-font';
import * as SplashScreen from 'expo-splash-screen';
import { StatusBar } from 'expo-status-bar';
import { useEffect, useMemo, type ReactNode } from 'react';
import { useColorScheme, View } from 'react-native';
import { GestureHandlerRootView } from 'react-native-gesture-handler';

import { StoreProvider, useStore } from '@/data/store';
import { RecoveryScreen } from '@/ui/RecoveryScreen';
import { palettes, ThemeContext } from '@/ui/theme';
import { ToastHost } from '@/ui/ToastHost';

SplashScreen.preventAutoHideAsync().catch(() => {});

export function ErrorBoundary({ error, retry }: ErrorBoundaryProps) {
  return <RecoveryScreen error={error} retry={retry} />;
}

export default function RootLayout() {
  const [loaded, fontError] = useFonts({
    Barlow_400Regular,
    Barlow_500Medium,
    Barlow_600SemiBold,
    BarlowCondensed_600SemiBold,
    BarlowCondensed_700Bold,
  });
  const ready = loaded || !!fontError;

  useEffect(() => {
    if (ready) SplashScreen.hideAsync().catch(() => {});
  }, [ready]);

  if (!ready) return null;

  return (
    <GestureHandlerRootView style={{ flex: 1 }}>
      <StoreProvider fallback={<Blank />} renderError={(e) => <RecoveryScreen error={e} />}>
        <Themed>
          <Stack screenOptions={{ headerShown: false, animation: 'fade_from_bottom' }}>
            <Stack.Screen name="(tabs)" />
            <Stack.Screen name="onboarding" options={{ animation: 'fade' }} />
            <Stack.Screen name="entry" options={{ presentation: 'modal', animation: 'slide_from_bottom' }} />
            <Stack.Screen name="lpg/[id]" options={{ animation: 'slide_from_right' }} />
            <Stack.Screen name="petrol/[id]" options={{ animation: 'slide_from_right' }} />
            <Stack.Screen name="import" options={{ animation: 'slide_from_right' }} />
            <Stack.Screen name="simulator" options={{ animation: 'slide_from_right' }} />
          </Stack>
          <ToastHost />
        </Themed>
      </StoreProvider>
    </GestureHandlerRootView>
  );
}

function Blank() {
  const scheme = useColorScheme();
  return <View style={{ flex: 1, backgroundColor: scheme === 'dark' ? palettes.dark.ground : palettes.light.ground }} />;
}

function Themed({ children }: { children: ReactNode }) {
  const system = useColorScheme();
  const { data } = useStore();
  const pref = data.settings.theme;
  const dark = pref === 'dark' || (pref === 'system' && system === 'dark');
  const c = dark ? palettes.dark : palettes.light;
  const navTheme = useMemo(() => {
    const base = dark ? DarkTheme : DefaultTheme;
    return {
      ...base,
      colors: { ...base.colors, background: c.ground, card: c.surface, text: c.text, border: c.hairline, primary: c.lpg },
    };
  }, [dark, c]);
  const value = useMemo(() => ({ c, dark }), [c, dark]);

  return (
    <ThemeContext.Provider value={value}>
      <ThemeProvider value={navTheme}>
        <StatusBar style={dark ? 'light' : 'dark'} />
        <View style={{ flex: 1, backgroundColor: c.ground }}>{children}</View>
      </ThemeProvider>
    </ThemeContext.Provider>
  );
}
