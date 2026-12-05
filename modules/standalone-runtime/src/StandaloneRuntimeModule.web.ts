import type {
  RuntimeInfo,
  LocalServerStatus,
  AdbDiscoveryState,
  AdbStatus,
  ShellExecResult,
  McpsAndSkillsResult,
} from "./StandaloneRuntimeModule"

const unavailable = async (): Promise<never> => {
  throw new Error("StandaloneRuntime is only available on Android")
}

export default {
  getRuntimeInfo: async (): Promise<RuntimeInfo> => ({
    binaryFound: false,
    binaryPath: null,
    nativeLibDir: "",
    workspaceDir: "",
    arch: "web",
    sdkInt: 0,
  }),
  startLocalServer: unavailable as unknown as (
    port: number,
    workDir: string,
    proxyUrl: string | null,
    useAdbShell: boolean,
    serverPassword: string | null,
  ) => Promise<LocalServerStatus>,
  stopLocalServer: unavailable as unknown as () => Promise<LocalServerStatus>,
  getServerStatus: async (): Promise<LocalServerStatus> => ({
    running: false,
    port: 4096,
    pid: null,
    workDir: "",
    proxyUrl: null,
    url: null,
    startedAt: null,
    lastError: null,
  }),
  getServerLogs: async () => [],
  execCommand: unavailable as unknown as (command: string, workDir: string, useAdb: boolean) => Promise<ShellExecResult>,
  startAdbDiscovery: async () => false,
  stopAdbDiscovery: async () => false,
  startAdbPairingNotification: async () => false,
  stopAdbPairingNotification: async () => false,
  openDeveloperSettings: async () => false,
  getAdbDiscoveryState: async (): Promise<AdbDiscoveryState> => ({
    running: false,
    pairDevices: [],
    connectDevices: [],
  }),
  pairAdb: unavailable as unknown as (host: string, port: number, pairingCode: string) => Promise<boolean>,
  connectAdb: unavailable as unknown as (host: string, port: number) => Promise<AdbStatus>,
  disconnectAdb: async () => false,
  getAdbStatus: async (): Promise<AdbStatus> => ({
    connected: false,
    host: null,
    port: null,
    uid: null,
    lastError: null,
  }),
  pushFileAdb: unavailable as unknown as (localPath: string, remotePath: string) => Promise<boolean>,
  pullFileAdb: unavailable as unknown as (remotePath: string, localPath: string) => Promise<boolean>,
  getMcpsAndSkills: async (): Promise<McpsAndSkillsResult> => ({ mcps: [], skills: [] }),
  saveMcpConfig: async () => false,
  deleteMcpConfig: async () => false,
  saveSkill: async () => false,
  deleteSkill: async () => false,
  startTerminalSession: async () => "",
  sendTerminalInput: async () => false,
  stopTerminalSession: async () => false,
  addListener: () => ({ remove: () => {} }),
}
