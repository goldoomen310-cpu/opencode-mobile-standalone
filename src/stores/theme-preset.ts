import { create } from "zustand"

import { DEFAULT_PRESET, isPresetId, type PresetId } from "../lib/theme.ts"

// Preset selection state, kept free of expo/native imports so theme hooks
// stay loadable in node --test component tests. Persistence is owned by
// stores/settings (SecureStore); this store is the live mirror it syncs.
interface ThemePresetState {
  presetId: PresetId
  setPresetId: (preset: PresetId) => void
}

export const useThemePreset = create<ThemePresetState>((set) => ({
  presetId: DEFAULT_PRESET,
  setPresetId: (presetId) => {
    if (isPresetId(presetId)) set({ presetId })
  },
}))
