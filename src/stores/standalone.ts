import { create } from "zustand"
import * as SecureStore from "expo-secure-store"
import * as Crypto from "expo-crypto"
import { PermissionsAndroid, Platform } from "react-native"
import StandaloneRuntime, {
  type AdbDiscoveryState,
  type AdbStatus,
  type LocalServerStatus,
  type RuntimeInfo,
  type McpConfigItem,
  type SkillItem,
} from "../../modules/standalone-runtime"
import { DEFAULT_PROXY_LIST_URL, fetchProxyCandidates } from "../lib/infinite"
import { useConnections } from "./connections"

const STANDALONE_PREFS_KEY = "opencode_standalone_prefs"
export const STANDALONE_CONNECTION_URL = "http://127.0.0.1:4096"

interface StandalonePrefs {
  port: number
  workDir: string
  useAdbForServer: boolean
  infiniteEnabled: boolean
  infiniteProxyListUrl: string
  infiniteCustomProxies: string
  setupCompleted: boolean
  serverPassword: string
}

const DEFAULT_PREFS: StandalonePrefs = {
  port: 4096,
  workDir: "",
  useAdbForServer: false,
  infiniteEnabled: false,
  infiniteProxyListUrl: DEFAULT_PROXY_LIST_URL,
  infiniteCustomProxies: "",
  setupCompleted: false,
  serverPassword: "",
}

interface StandaloneState extends StandalonePrefs {
  loaded: boolean
  booting: boolean
  runtimeInfo: RuntimeInfo | null
  serverStatus: LocalServerStatus | null
  serverLogs: string[]
  adbDiscovery: AdbDiscoveryState
  adbStatus: AdbStatus
  infiniteActiveProxy: string | null
  infiniteRotationsCount: number
  infiniteLastEvent: string | null
  mcps: McpConfigItem[]
  skills: SkillItem[]
  busy: boolean
  error: string | null

  load: (skipRefresh?: boolean) => Promise<void>
  refreshStatus: () => Promise<void>
  updatePrefs: (patch: Partial<StandalonePrefs>) => Promise<void>
  markSetupCompleted: () => Promise<void>
  ensureBuiltInServerRunning: () => Promise<boolean>
  startServer: (proxyUrl?: string | null) => Promise<LocalServerStatus | null>
  stopServer: () => Promise<void>
  rotateProxyAndRestart: () => Promise<string | null>
  startShizukuNotificationSetup: () => Promise<void>
  stopShizukuNotificationSetup: () => Promise<void>
  startAdbDiscovery: () => Promise<void>
  stopAdbDiscovery: () => Promise<void>
  pairAdb: (host: string, port: number, code: string) => Promise<boolean>
  connectAdb: (host: string, port: number) => Promise<AdbStatus>
  disconnectAdb: () => Promise<void>
  execShell: (command: string, useAdb: boolean) => Promise<{ exitCode: number; stdout: string; stderr: string }>
  loadExtensions: () => Promise<void>
  saveMcp: (name: string, type: "remote" | "local", target: string, enabled: boolean) => Promise<void>
  deleteMcp: (name: string) => Promise<void>
  saveSkill: (name: string, content: string) => Promise<void>
  deleteSkill: (name: string) => Promise<void>
}

async function waitForHealth(port: number, timeoutMs = 15000): Promise<boolean> {
  const deadline = Date.now() + timeoutMs
  let delayMs = 80
  while (Date.now() < deadline) {
    const controller = new AbortController()
    const reqTimer = setTimeout(() => controller.abort(), 1000)
    try {
      const res = await fetch(`http://127.0.0.1:${port}/global/health`, { signal: controller.signal })
      if (res.ok) return true
    } catch {
      // Server still booting
    } finally {
      clearTimeout(reqTimer)
    }
    await new Promise((r) => setTimeout(r, delayMs))
    delayMs = Math.min(250, Math.round(delayMs * 1.4))
  }
  return false
}

function generateLocalPassword(): string {
  return Crypto.randomUUID().replace(/-/g, "")
}

export const useStandalone = create<StandaloneState>((set, get) => ({
  ...DEFAULT_PREFS,
  loaded: false,
  booting: false,
  runtimeInfo: null,
  serverStatus: null,
  serverLogs: [],
  adbDiscovery: { running: false, pairDevices: [], connectDevices: [] },
  adbStatus: { connected: false, host: null, port: null, uid: null, lastError: null },
  infiniteActiveProxy: null,
  infiniteRotationsCount: 0,
  infiniteLastEvent: null,
  mcps: [],
  skills: [],
  busy: false,
  error: null,

  load: async (skipRefresh = false) => {
    let nextPrefs: StandalonePrefs = { ...DEFAULT_PREFS }
    try {
      const raw = await SecureStore.getItemAsync(STANDALONE_PREFS_KEY)
      if (raw) {
        const parsed = JSON.parse(raw) as Partial<StandalonePrefs>
        nextPrefs = { ...DEFAULT_PREFS, ...parsed }
      }
    } catch {
      // Use defaults
    }
    if (!nextPrefs.serverPassword) {
      nextPrefs.serverPassword = generateLocalPassword()
      await SecureStore.setItemAsync(STANDALONE_PREFS_KEY, JSON.stringify(nextPrefs)).catch(() => {})
    }
    set({ ...nextPrefs, loaded: true })
    if (!skipRefresh) await get().refreshStatus()
  },

  updatePrefs: async (patch) => {
    const next: StandalonePrefs = {
      port: patch.port ?? get().port,
      workDir: patch.workDir ?? get().workDir,
      useAdbForServer: patch.useAdbForServer ?? get().useAdbForServer,
      infiniteEnabled: patch.infiniteEnabled ?? get().infiniteEnabled,
      infiniteProxyListUrl: patch.infiniteProxyListUrl ?? get().infiniteProxyListUrl,
      infiniteCustomProxies: patch.infiniteCustomProxies ?? get().infiniteCustomProxies,
      setupCompleted: patch.setupCompleted ?? get().setupCompleted,
      serverPassword: patch.serverPassword ?? get().serverPassword,
    }
    set(next)
    await SecureStore.setItemAsync(STANDALONE_PREFS_KEY, JSON.stringify(next))
  },

  markSetupCompleted: async () => {
    await get().updatePrefs({ setupCompleted: true })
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
      set({ runtimeInfo, serverStatus, serverLogs, adbStatus, adbDiscovery, error: null })
    } catch (e) {
      set({ error: e instanceof Error ? e.message : String(e) })
    }
  },

  ensureBuiltInServerRunning: async () => {
    if (!StandaloneRuntime) return false
    if (get().booting) return false
    set({ booting: true, error: null })
    try {
      if (!get().loaded) {
        await get().load(true)
      }
      const { port, workDir, useAdbForServer, serverPassword, infiniteActiveProxy } = get()
      const password = serverPassword || generateLocalPassword()
      if (!serverPassword) {
        await get().updatePrefs({ serverPassword: password })
      }

      const currentStatus = await StandaloneRuntime.getServerStatus()
      if (!currentStatus.running) {
        await StandaloneRuntime.startLocalServer(port, workDir, infiniteActiveProxy, useAdbForServer, password)
      }

      const healthy = await waitForHealth(port, 15000)
      await get().refreshStatus()

      if (healthy) {
        const connState = useConnections.getState()
        const hasRemoteActive =
          connState.activeConnection && connState.activeConnection.id !== "__builtin_local__"
        if (!hasRemoteActive) {
          await connState.connectBuiltInLocal(port, password, workDir || undefined)
        }
      }
      return healthy
    } catch (e) {
      set({ error: e instanceof Error ? e.message : String(e) })
      return false
    } finally {
      set({ booting: false })
    }
  },

  startServer: async (proxyUrl = null) => {
    if (!StandaloneRuntime) return null
    set({ busy: true, error: null })
    try {
      const { port, workDir, useAdbForServer, serverPassword } = get()
      const password = serverPassword || generateLocalPassword()
      const status = await StandaloneRuntime.startLocalServer(port, workDir, proxyUrl, useAdbForServer, password)
      await waitForHealth(port, 15000)
      await get().refreshStatus()
      await useConnections.getState().connectBuiltInLocal(port, password, workDir || undefined)
      return status
    } catch (e) {
      set({ error: e instanceof Error ? e.message : String(e) })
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
      set({ infiniteLastEvent: e instanceof Error ? e.message : String(e) })
      return null
    } finally {
      set({ busy: false })
    }
  },

  startShizukuNotificationSetup: async () => {
    if (!StandaloneRuntime) return
    if (Platform.OS === "android" && Platform.Version >= 33) {
      await PermissionsAndroid.request(PermissionsAndroid.PERMISSIONS.POST_NOTIFICATIONS).catch(() => {})
    }
    await StandaloneRuntime.startAdbPairingNotification()
    await get().refreshStatus()
    await StandaloneRuntime.openDeveloperSettings()
  },

  stopShizukuNotificationSetup: async () => {
    if (!StandaloneRuntime) return
    await StandaloneRuntime.stopAdbPairingNotification()
    await get().refreshStatus()
  },

  startAdbDiscovery: async () => {
    if (!StandaloneRuntime) return
    await StandaloneRuntime.startAdbDiscovery()
    await get().refreshStatus()
  },

  stopAdbDiscovery: async () => {
    if (!StandaloneRuntime) return
    await StandaloneRuntime.stopAdbDiscovery()
    await get().refreshStatus()
  },

  pairAdb: async (host, port, code) => {
    if (!StandaloneRuntime) return false
    set({ busy: true, error: null })
    try {
      const ok = await StandaloneRuntime.pairAdb(host, port, code)
      await get().refreshStatus()
      return ok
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
      const adbStatus = await StandaloneRuntime.connectAdb(host, port)
      set({ adbStatus })
      return adbStatus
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

  loadExtensions: async () => {
    if (!StandaloneRuntime) return
    try {
      const res = await StandaloneRuntime.getMcpsAndSkills()
      set({ mcps: res.mcps, skills: res.skills })
    } catch (e) {
      set({ error: e instanceof Error ? e.message : String(e) })
    }
  },

  saveMcp: async (name, type, target, enabled) => {
    if (!StandaloneRuntime) return
    await StandaloneRuntime.saveMcpConfig(name, type, target, enabled)
    await get().loadExtensions()
  },

  deleteMcp: async (name) => {
    if (!StandaloneRuntime) return
    await StandaloneRuntime.deleteMcpConfig(name)
    await get().loadExtensions()
  },

  saveSkill: async (name, content) => {
    if (!StandaloneRuntime) return
    await StandaloneRuntime.saveSkill(name, content)
    await get().loadExtensions()
  },

  deleteSkill: async (name) => {
    if (!StandaloneRuntime) return
    await StandaloneRuntime.deleteSkill(name)
    await get().loadExtensions()
  },

  execShell: async (command, useAdb) => {
    if (!StandaloneRuntime) {
      throw new Error("StandaloneRuntime unavailable")
    }
    return StandaloneRuntime.execCommand(command, get().workDir, useAdb)
  },
}))
