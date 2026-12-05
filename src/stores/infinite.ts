import { create } from "zustand"
import * as SecureStore from "expo-secure-store"
import StandaloneRuntime from "../../modules/standalone-runtime"
import { useStandalone } from "./standalone"
import {
  classifyOpenCodeError,
  DEFAULT_PROXY_LIST_URL,
  fetchProxyCandidates,
  parseProxyList,
} from "../lib/infinite"

const INFINITE_SETTINGS_KEY = "opencode_infinite_settings"

interface PersistedInfiniteSettings {
  enabled: boolean
  autoRotateOnRateLimit: boolean
  proxyListUrl: string
  customProxiesRaw: string
  useAdbShellForServer: boolean
  localPort: number
  localWorkDir: string
}

const DEFAULTS: PersistedInfiniteSettings = {
  enabled: false,
  autoRotateOnRateLimit: true,
  proxyListUrl: DEFAULT_PROXY_LIST_URL,
  customProxiesRaw: "",
  useAdbShellForServer: false,
  localPort: 4096,
  localWorkDir: "",
}

interface InfiniteState extends PersistedInfiniteSettings {
  loaded: boolean
  isRotating: boolean
  currentProxy: string | null
  rotationCount: number
  lastRotationAt: number | null
  lastMessage: string | null
  proxyPool: string[]

  load: () => Promise<void>
  updateConfig: (patch: Partial<PersistedInfiniteSettings>) => Promise<void>
  rotateAndRestartLocalServer: (reason?: string) => Promise<string | null>
  handleSessionError: (sessionId: string, errorMessage: string) => Promise<{ rotated: boolean; proxy: string | null }>
}

async function persist(state: PersistedInfiniteSettings) {
  await SecureStore.setItemAsync(INFINITE_SETTINGS_KEY, JSON.stringify(state))
}

function snapshot(s: InfiniteState): PersistedInfiniteSettings {
  return {
    enabled: s.enabled,
    autoRotateOnRateLimit: s.autoRotateOnRateLimit,
    proxyListUrl: s.proxyListUrl,
    customProxiesRaw: s.customProxiesRaw,
    useAdbShellForServer: s.useAdbShellForServer,
    localPort: s.localPort,
    localWorkDir: s.localWorkDir,
  }
}

export const useInfinite = create<InfiniteState>((set, get) => ({
  ...DEFAULTS,
  loaded: false,
  isRotating: false,
  currentProxy: null,
  rotationCount: 0,
  lastRotationAt: null,
  lastMessage: null,
  proxyPool: [],

  load: async () => {
    try {
      const raw = await SecureStore.getItemAsync(INFINITE_SETTINGS_KEY)
      if (raw) {
        const parsed = JSON.parse(raw) as Partial<PersistedInfiniteSettings>
        set({ ...DEFAULTS, ...parsed, loaded: true })
        return
      }
    } catch {
      // Ignore corrupt storage and fall back to defaults
    }
    set({ loaded: true })
  },

  updateConfig: async (patch) => {
    set(patch)
    await persist(snapshot(get()))
  },

  rotateAndRestartLocalServer: async (reason = "manual") => {
    if (!StandaloneRuntime) {
      set({ lastMessage: "Standalone native runtime unavailable" })
      return null
    }
    if (get().isRotating) return get().currentProxy

    set({ isRotating: true, lastMessage: `Rotating exit proxy (${reason})...` })
    try {
      let pool = get().proxyPool
      if (pool.length === 0) {
        const custom = parseProxyList(get().customProxiesRaw)
        const fetched = get().proxyListUrl.trim() ? await fetchProxyCandidates(get().proxyListUrl.trim()).catch(() => []) : []
        pool = [...custom, ...fetched]
      }

      if (pool.length === 0) {
        set({ isRotating: false, lastMessage: "No working proxies available in pool" })
        return null
      }

      const [nextProxy, ...rest] = pool
      const status = await StandaloneRuntime.getServerStatus()
      const port = status.running ? status.port : get().localPort
      const workDir = status.workDir || get().localWorkDir

      await StandaloneRuntime.stopLocalServer()
      await StandaloneRuntime.startLocalServer(port, workDir, nextProxy, get().useAdbShellForServer, useStandalone.getState().serverPassword || null)

      set((prev) => ({
        isRotating: false,
        currentProxy: nextProxy,
        proxyPool: rest,
        rotationCount: prev.rotationCount + 1,
        lastRotationAt: Date.now(),
        lastMessage: `Rotated to ${nextProxy} (${reason})`,
      }))
      return nextProxy
    } catch (err) {
      set({
        isRotating: false,
        lastMessage: err instanceof Error ? err.message : String(err),
      })
      return null
    }
  },

  handleSessionError: async (_sessionId, errorMessage) => {
    const state = get()
    if (!state.enabled) return { rotated: false, proxy: null }

    const action = classifyOpenCodeError(errorMessage)
    if (action === "noop") return { rotated: false, proxy: null }
    if (action === "ask" && !state.autoRotateOnRateLimit) {
      return { rotated: false, proxy: null }
    }

    const proxy = await state.rotateAndRestartLocalServer(action === "rotate" ? "quota limit" : "rate limit")
    return { rotated: Boolean(proxy), proxy }
  },
}))
