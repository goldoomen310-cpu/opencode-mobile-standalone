import { create } from "zustand"
import * as SecureStore from "expo-secure-store"
import StandaloneRuntime, {
  type AdbDiscoveryState,
  type AdbStatus,
  type LocalServerStatus,
  type RuntimeInfo,
} from "../../modules/standalone-runtime"
import { DEFAULT_PROXY_LIST_URL, fetchProxyCandidates } from "../lib/infinite"

const STANDALONE_PREFS_KEY = "opencode_standalone_prefs"
export const STANDALONE_CONNECTION_URL = "http://127.0.0.1:4096"

interface StandalonePrefs {
  port: number
  workDir: string
  useAdbForServer: boolean
  infiniteEnabled: boolean
  infiniteProxyListUrl: string
  infiniteCustomProxies: string
}

const DEFAULT_PREFS: StandalonePrefs = {
  port: 4096,
  workDir: "",
  useAdbForServer: false,
  infiniteEnabled: false,
  infiniteProxyListUrl: DEFAULT_PROXY_LIST_URL,
  infiniteCustomProxies: "",
}

interface StandaloneState extends StandalonePrefs {
  loaded: boolean
  runtimeInfo: RuntimeInfo | null
  serverStatus: LocalServerStatus | null
  serverLogs: string[]
  adbDiscovery: AdbDiscoveryState
  adbStatus: AdbStatus
  infiniteActiveProxy: string | null
  infiniteRotationsCount: number
  infiniteLastEvent: string | null
  busy: boolean
  error: string | null

  load: () => Promise<void>
  refreshStatus: () => Promise<void>
  updatePrefs: (patch: Partial<StandalonePrefs>) => Promise<void>
  startServer: (proxyUrl?: string | null) => Promise<LocalServerStatus | null>
  stopServer: () => Promise<void>
  rotateProxyAndRestart: () => Promise<string | null>
  startAdbDiscovery: () => Promise<void>
  stopAdbDiscovery: () => Promise<void>
  pairAdb: (host: string, port: number, code: string) => Promise<boolean>
  connectAdb: (host: string, port: number) => Promise<AdbStatus>
  disconnectAdb: () => Promise<void>
  execShell: (command: string, useAdb: boolean) => Promise<{ exitCode: number; stdout: string; stderr: string }>
}

async function waitForHealth(port: number, timeoutMs = 15000): Promise<boolean> {
  const deadline = Date.now() + timeoutMs
  while (Date.now() < deadline) {
    try {
      const res = await fetch(`http://127.0.0.1:${port}/global/health`)
      if (res.ok) return true
    } catch {
      // Server still booting
    }
    await new Promise((r) => setTimeout(r, 500))
  }
  return false
}

export const useStandalone = create<StandaloneState>((set, get) => ({
  ...DEFAULT_PREFS,
  loaded: false,
  runtimeInfo: null,
  serverStatus: null,
  serverLogs: [],
  adbDiscovery: { running: false, pairDevices: [], connectDevices: [] },
  adbStatus: { connected: false, host: null, port: null, uid: null, lastError: null },
  infiniteActiveProxy: null,
  infiniteRotationsCount: 0,
  infiniteLastEvent: null,
  busy: false,
  error: null,

  load: async () => {
    try {
      const raw = await SecureStore.getItemAsync(STANDALONE_PREFS_KEY)
      if (raw) {
        const parsed = JSON.parse(raw) as Partial<StandalonePrefs>
        set({ ...DEFAULT_PREFS, ...parsed })
      }
    } catch {
      // Use defaults
    }
    set({ loaded: true })
    await get().refreshStatus()
  },

  updatePrefs: async (patch) => {
    const next: StandalonePrefs = {
      port: patch.port ?? get().port,
      workDir: patch.workDir ?? get().workDir,
      useAdbForServer: patch.useAdbForServer ?? get().useAdbForServer,
      infiniteEnabled: patch.infiniteEnabled ?? get().infiniteEnabled,
      infiniteProxyListUrl: patch.infiniteProxyListUrl ?? get().infiniteProxyListUrl,
      infiniteCustomProxies: patch.infiniteCustomProxies ?? get().infiniteCustomProxies,
    }
    set(next)
    await SecureStore.setItemAsync(STANDALONE_PREFS_KEY, JSON.stringify(next))
  },

  refreshStatus: async () => {
    if (!StandaloneRuntime) return
    try {
      const [runtimeInfo, serverStatus, serverLogs, adbStatus, adbDiscovery] = await Promise.all([
        StandaloneRuntime.getRuntimeInfo(),
        StandaloneRuntime.getServerStatus(),
        StandaloneRuntime.getServerLogs(150),
        StandaloneRuntime.getAdbStatus(),
        StandaloneRuntime.getAdbDiscoveryState(),
      ])
      set({
        runtimeInfo,
        serverStatus,
        serverLogs,
        adbStatus,
        adbDiscovery,
        workDir: get().workDir || runtimeInfo.workspaceDir,
      })
    } catch (e) {
      set({ error: e instanceof Error ? e.message : String(e) })
    }
  },

  startServer: async (proxyUrl = null) => {
    if (!StandaloneRuntime) return null
    set({ busy: true, error: null })
    try {
      const info = get().runtimeInfo ?? (await StandaloneRuntime.getRuntimeInfo())
      const workDir = get().workDir || info.workspaceDir
      const status = await StandaloneRuntime.startLocalServer(
        get().port,
        workDir,
        proxyUrl ?? get().infiniteActiveProxy,
        get().useAdbForServer,
      )
      await waitForHealth(get().port, 12000)
      await get().refreshStatus()
      return status
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e)
      set({ error: msg })
      return null
    } finally {
      set({ busy: false })
    }
  },

  stopServer: async () => {
    if (!StandaloneRuntime) return
    set({ busy: true, error: null })
    try {
      await StandaloneRuntime.stopLocalServer()
      await get().refreshStatus()
    } catch (e) {
      set({ error: e instanceof Error ? e.message : String(e) })
    } finally {
      set({ busy: false })
    }
  },

  rotateProxyAndRestart: async () => {
    const { infiniteProxyListUrl, infiniteCustomProxies, infiniteActiveProxy, infiniteRotationsCount } = get()
    set({ busy: true, infiniteLastEvent: "Fetching exit-IP proxies..." })
    try {
      const candidates = await fetchProxyCandidates(infiniteProxyListUrl, infiniteCustomProxies)
      const nextProxy = candidates.find((p) => p !== infiniteActiveProxy) ?? candidates[0] ?? null
      if (!nextProxy) {
        set({ infiniteLastEvent: "No working proxy candidates found" })
        return null
      }
      set({
        infiniteActiveProxy: nextProxy,
        infiniteRotationsCount: infiniteRotationsCount + 1,
        infiniteLastEvent: `Rotated exit proxy to ${nextProxy}`,
      })
      await get().stopServer()
      await get().startServer(nextProxy)
      return nextProxy
    } catch (e) {
      set({ infiniteLastEvent: `Rotation failed: ${e instanceof Error ? e.message : String(e)}` })
      return null
    } finally {
      set({ busy: false })
    }
  },

  startAdbDiscovery: async () => {
    if (!StandaloneRuntime) return
    await StandaloneRuntime.startAdbDiscovery()
    const adbDiscovery = await StandaloneRuntime.getAdbDiscoveryState()
    set({ adbDiscovery })
  },

  stopAdbDiscovery: async () => {
    if (!StandaloneRuntime) return
    await StandaloneRuntime.stopAdbDiscovery()
    const adbDiscovery = await StandaloneRuntime.getAdbDiscoveryState()
    set({ adbDiscovery })
  },

  pairAdb: async (host, port, code) => {
    if (!StandaloneRuntime) return false
    set({ busy: true, error: null })
    try {
      return await StandaloneRuntime.pairAdb(host, port, code)
    } catch (e) {
      set({ error: e instanceof Error ? e.message : String(e) })
      return false
    } finally {
      set({ busy: false })
    }
  },

  connectAdb: async (host, port) => {
    if (!StandaloneRuntime) {
      return { connected: false, host: null, port: null, uid: null, lastError: "Android only" }
    }
    set({ busy: true, error: null })
    try {
      const status = await StandaloneRuntime.connectAdb(host, port)
      set({ adbStatus: status, error: status.lastError })
      return status
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e)
      set({ error: msg })
      return { connected: false, host: null, port: null, uid: null, lastError: msg }
    } finally {
      set({ busy: false })
    }
  },

  disconnectAdb: async () => {
    if (!StandaloneRuntime) return
    await StandaloneRuntime.disconnectAdb()
    await get().refreshStatus()
  },

  execShell: async (command, useAdb) => {
    if (!StandaloneRuntime) throw new Error("Android only")
    const workDir = get().workDir || get().runtimeInfo?.workspaceDir || ""
    return StandaloneRuntime.execCommand(command, workDir, useAdb)
  },
}))
