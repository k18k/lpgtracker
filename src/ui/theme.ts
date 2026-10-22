import { createContext, useContext } from 'react';
import { Platform, type TextStyle } from 'react-native';

/**
 * "Totem" palette: the dashboard is a dark station price pylon standing on
 * concrete (day) or asphalt (night). Colours carry meaning only:
 * LPG = amber, petrol = teal, gain = green, loss = red.
 * Chart series pairs (chartLpg/chartPb) are validated for colour-vision
 * deficiency against each mode's surface (dataviz validate_palette.js).
 */
const shared = {
  pylon: '#0E1726',
  pylonPanel: '#16233A',
  pylonSeam: '#23324C',
  onPylon: '#F4F6F8',
  onPylonMuted: '#A3B0C2',
  lpg: '#F5B700',
  onLpg: '#1A1300',
  petrolOnPylon: '#3CB6CF',
  gainOnPylon: '#4CC56B',
  lossOnPylon: '#FF6B6F',
};

export const palettes = {
  light: {
    ...shared,
    scheme: 'light' as const,
    ground: '#E4E8EE',
    surface: '#F7F8FA',
    surfaceAlt: '#D9DEE6',
    surfacePressed: '#CBD2DC',
    text: '#0E1726',
    textMuted: '#4D5A6C',
    hairline: '#C3CAD5',
    lpgInk: '#7A5900',
    lpgSoft: '#FCEBB8',
    petrol: '#00809A',
    petrolSoft: '#CBE8EE',
    gain: '#1F7A3A',
    chartLpg: '#B07D00',
    chartPb: '#00809A',
    loss: '#C42B30',
    lossSoft: '#F8D7D8',
    focus: '#0E1726',
    scrim: 'rgba(14,23,38,0.45)',
  },
  dark: {
    ...shared,
    pylon: '#0F1A2B',
    pylonPanel: '#17253D',
    pylonSeam: '#26375A',
    scheme: 'dark' as const,
    ground: '#06090F',
    surface: '#0E151F',
    surfaceAlt: '#172131',
    surfacePressed: '#223047',
    text: '#EDF1F6',
    textMuted: '#9CA9BB',
    hairline: '#25324A',
    lpgInk: '#F5B700',
    lpgSoft: '#3A2D05',
    petrol: '#3CB6CF',
    petrolSoft: '#0E2C33',
    gain: '#4CC56B',
    chartLpg: '#C08A00',
    chartPb: '#1D9BB5',
    loss: '#FF6B6F',
    lossSoft: '#3D1517',
    focus: '#F5B700',
    scrim: 'rgba(0,0,0,0.6)',
  },
};

export type Palette = (typeof palettes)['light'] | (typeof palettes)['dark'];

export const fonts = {
  figure: 'BarlowCondensed_600SemiBold',
  figureBold: 'BarlowCondensed_700Bold',
  ui: 'Barlow_400Regular',
  uiMedium: 'Barlow_500Medium',
  uiSemi: 'Barlow_600SemiBold',
};

/** Type scale (sp). Figures use the condensed face, everything else Barlow. */
export const type = {
  hero: { fontFamily: fonts.figureBold, fontSize: 68, lineHeight: 72, letterSpacing: -0.5 },
  display: { fontFamily: fonts.figureBold, fontSize: 44, lineHeight: 48 },
  figureL: { fontFamily: fonts.figure, fontSize: 32, lineHeight: 36 },
  figureM: { fontFamily: fonts.figure, fontSize: 24, lineHeight: 28 },
  figureS: { fontFamily: fonts.figure, fontSize: 19, lineHeight: 22 },
  headline: { fontFamily: fonts.uiSemi, fontSize: 24, lineHeight: 30 },
  title: { fontFamily: fonts.uiSemi, fontSize: 19, lineHeight: 24 },
  body: { fontFamily: fonts.ui, fontSize: 16, lineHeight: 22 },
  bodyStrong: { fontFamily: fonts.uiMedium, fontSize: 16, lineHeight: 22 },
  label: { fontFamily: fonts.uiMedium, fontSize: 14, lineHeight: 18 },
  caption: { fontFamily: fonts.ui, fontSize: 13, lineHeight: 17 },
  tab: { fontFamily: fonts.figureBold, fontSize: 14, lineHeight: 16, letterSpacing: 0.6 },
} satisfies Record<string, TextStyle>;

export const space = { xxs: 2, xs: 4, s: 8, m: 12, l: 16, xl: 24, xxl: 32 };
export const radius = { s: 6, m: 8, l: 14, pill: 999 };
export const gutter = 16;

export const tabular: TextStyle = Platform.OS === 'web' ? {} : { fontVariant: ['tabular-nums'] };

export type ThemeValue = { c: Palette; dark: boolean };
export const ThemeContext = createContext<ThemeValue>({ c: palettes.light, dark: false });
export const useTheme = () => useContext(ThemeContext);
