import { requireOptionalNativeModule } from "expo-modules-core"

export interface RuntimeInfo {
  binaryFound: boolean
  binaryPath: string | null
  nativeLibDir: string
  workspaceDir: string
  arch: string
  sdkInt: number
}

export interface LocalServerStatus {
  running: boolean
  port: number
  pid: number | null
  workDir: string
  proxyUrl: string | null
  url: string | null
  startedAt: number | null
  lastError: string | null
}

export interface AdbEndpoint {
  name: string
  host: string
  port: number
  type: "pair" | "connect"
}

export interface AdbDiscoveryState {
  running: boolean
  pairDevices: AdbEndpoint[]
  connectDevices: AdbEndpoint[]
}

export interface AdbStatus {
  connected: boolean
  host: string | null
  port: number | null
  uid: string | null
  lastError: string | null
}

export interface ShellExecResult {
  exitCode: number
  stdout: string
  stderr: string
}

export interface McpConfigItem {
  name: string
  type: "remote" | "local"
  target: string
  enabled: boolean
}

export interface SkillItem {
  name: string
  content: string
}

export interface McpsAndSkillsResult {
  mcps: McpConfigItem[]
  skills: SkillItem[]
}

interface StandaloneRuntimeNative {
  getRuntimeInfo(): Promise<RuntimeInfo>
  startLocalServer(
    port: number,
    workDir: string,
    proxyUrl: string | null,
    useAdbShell: boolean,
    serverPassword: string | null,
  ): Promise<LocalServerStatus>
  stopLocalServer(): Promise<LocalServerStatus>
  getServerStatus(): Promise<LocalServerStatus>
  getServerLogs(limit: number): Promise<string[]>
  execCommand(command: string, workDir: string, useAdb: boolean): Promise<ShellExecResult>
  startAdbDiscovery(): Promise<boolean>
  stopAdbDiscovery(): Promise<boolean>
  startAdbPairingNotification(): Promise<boolean>
  stopAdbPairingNotification(): Promise<boolean>
  openDeveloperSettings(): Promise<boolean>
  getAdbDiscoveryState(): Promise<AdbDiscoveryState>
  pairAdb(host: string, port: number, pairingCode: string): Promise<boolean>
  connectAdb(host: string, port: number): Promise<AdbStatus>
  disconnectAdb(): Promise<boolean>
  getAdbStatus(): Promise<AdbStatus>
  pushFileAdb(localPath: string, remotePath: string): Promise<boolean>
  pullFileAdb(remotePath: string, localPath: string): Promise<boolean>
  getMcpsAndSkills(): Promise<McpsAndSkillsResult>
  saveMcpConfig(name: string, type: "remote" | "local", target: string, enabled: boolean): Promise<boolean>
  deleteMcpConfig(name: string): Promise<boolean>
  saveSkill(name: string, content: string): Promise<boolean>
  deleteSkill(name: string): Promise<boolean>
  startTerminalSession(useAdb: boolean, workDir: string): Promise<string>
  sendTerminalInput(sessionId: string, data: string): Promise<boolean>
  stopTerminalSession(sessionId: string): Promise<boolean>
  addListener?: (eventName: string, listener: (event: any) => void) => { remove: () => void }
}

const native = requireOptionalNativeModule<StandaloneRuntimeNative>("StandaloneRuntime")

export default native
