import { useColorScheme } from "react-native"

import { getTheme, type Theme } from "../lib/theme"
import { useThemePreset } from "./theme-preset"

/** Resolved theme for the current scheme + user-selected preset. */
export function useTheme(): Theme {
  const isDark = useColorScheme() === "dark"
  const presetId = useThemePreset((s) => s.presetId)
  return getTheme(isDark, presetId)
}
