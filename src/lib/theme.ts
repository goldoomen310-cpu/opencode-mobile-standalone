import { PRESET_IDS, THEME_PRESETS, type PresetId } from "./theme-presets.ts"

export type { PresetId } from "./theme-presets"
export { PRESET_IDS, PRESET_META } from "./theme-presets.ts"

// Token shape mirrors upstream opencode-mobile theme presets
// (theme-presets/*.json overrides, camelCased). Data lives in
// theme-presets.ts; this module resolves preset + scheme to a Theme.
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
  iconInvert: string
  borderWeak: string
  borderWeaker: string
  iconBase: string
  iconStrong: string
  buttonPrimary: string
  buttonPrimaryText: string
  interactive: string
  success: string
  warning: string
  error: string
  info: string
  diffAdd: string
  diffDelete: string
  markdownCodeBg: string
  markdownH2: string
  markdownLinkText: string
  markdownListMarker: string
  syntax: {
    comment: string
    keyword: string
    string: string
    property: string
    type: string
    constant: string
    variable: string
    operator: string
    punctuation: string
    number: string
    function: string
    attribute: string
  }
}

export const DEFAULT_PRESET: PresetId = "porcelain"

export function isPresetId(value: unknown): value is PresetId {
  return typeof value === "string" && (PRESET_IDS as string[]).includes(value)
}

export function getTheme(isDark: boolean, presetId: PresetId = DEFAULT_PRESET): Theme {
  const preset = THEME_PRESETS[presetId] ?? THEME_PRESETS[DEFAULT_PRESET]
  return isDark ? preset.dark : preset.light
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
