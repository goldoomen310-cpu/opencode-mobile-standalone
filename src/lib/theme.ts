// Design tokens mirroring the upstream opencode-mobile "Porcelain" preset
// (android/app/src/main/assets/theme-presets/porcelain.json in
// opencode-mobile/opencode-mobile) and its radius scale
// (theme/Radius.kt: small 8 / medium 12 / large 18 / pill). Values are
// copied verbatim so a theme-presets sync upstream stays a diff-able change.

export interface Theme {
  background: string
  surface: string
  surfaceRaised: string
  surfaceInteractiveWeak: string
  surfaceSuccess: string
  surfaceCritical: string
  textStrong: string
  textBase: string
  textWeak: string
  textWeaker: string
  textInteractive: string
  iconBase: string
  iconStrong: string
  iconInvert: string
  borderWeak: string
  borderWeaker: string
  buttonPrimary: string
  buttonPrimaryText: string
  interactive: string
  success: string
  warning: string
  error: string
  info: string
  diffAdd: string
  diffDelete: string
}

export const lightTheme: Theme = {
  background: "#F8F8F8",
  surface: "#F8F8F8",
  surfaceRaised: "#FFFFFF",
  surfaceInteractiveWeak: "#E8EEFF",
  surfaceSuccess: "#E3F5EA",
  surfaceCritical: "#FCECEC",
  textStrong: "#171717",
  textBase: "#6F6F6F",
  textWeak: "#8F8F8F",
  textWeaker: "#C7C7C7",
  textInteractive: "#1456F7",
  iconBase: "#8F8F8F",
  iconStrong: "#171717",
  iconInvert: "#FFFFFF",
  borderWeak: "#E5E5E5",
  borderWeaker: "#F0F0F0",
  buttonPrimary: "#171717",
  buttonPrimaryText: "#FFFFFF",
  interactive: "#1456F7",
  success: "#089B00",
  warning: "#C78B05",
  error: "#CB321C",
  info: "#5A5A8A",
  diffAdd: "#089B00",
  diffDelete: "#CB321C",
}

export const darkTheme: Theme = {
  background: "#121212",
  surface: "#121212",
  surfaceRaised: "#1C1C1C",
  surfaceInteractiveWeak: "#161C2E",
  surfaceSuccess: "#12261A",
  surfaceCritical: "#2A1414",
  textStrong: "#EDEDED",
  textBase: "#A0A0A0",
  textWeak: "#707070",
  textWeaker: "#505050",
  textInteractive: "#C0D4FB",
  iconBase: "#7E7E7E",
  iconStrong: "#EDEDED",
  iconInvert: "#121212",
  borderWeak: "#282828",
  borderWeaker: "#232323",
  buttonPrimary: "#EDEDED",
  buttonPrimaryText: "#121212",
  interactive: "#8BA8FF",
  success: "#4EC97A",
  warning: "#E0B04A",
  error: "#E85A5A",
  info: "#B4A6E0",
  diffAdd: "#7AE0A0",
  diffDelete: "#E85A5A",
}

export function getTheme(isDark: boolean): Theme {
  return isDark ? darkTheme : lightTheme
}

// Upstream OpenCodeRadius (dp values identical in RN points).
export const radius = {
  small: 8,
  medium: 12,
  large: 18,
  pill: 999,
} as const

// Muted letter-tile backgrounds, as in upstream session rows (one tile
// color per project). Deterministic per seed so a project keeps its color.
const AVATAR_COLORS = ["#2E4A7A", "#7A3B3B", "#3B3B6E", "#2E5A56", "#5A3B5E", "#6E5138", "#33526B", "#5E2E3A"] as const

export function avatarColorFor(seed: string): string {
  let hash = 0
  for (let i = 0; i < seed.length; i++) hash = (hash * 31 + seed.charCodeAt(i)) | 0
  const index = Math.abs(hash) % AVATAR_COLORS.length
  return AVATAR_COLORS[index]
}

export const avatarTextColor = "#F2F2F2"
