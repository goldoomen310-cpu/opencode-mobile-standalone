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

export interface SandboxStatus {
  package: string
  dumpDir: string | null
  hasManifest: boolean
  workDir: string
  adb: AdbStatus
}

export interface SandboxFileEntry {
  path: string
  size: number
  modified: number
  isDir: boolean
}

export interface SandboxFileList {
  package: string
  dumpDir: string
  root: string
  files: SandboxFileEntry[]
  truncated: boolean
}

export interface SandboxFileContent {
  package: string
  path: string
  size: number
  truncated: boolean
  encoding: "text" | "base64"
  content: string | null
  contentBase64: string | null
}

export interface SandboxExecResult {
  package: string
  workDir: string
  exitCode: number
  timedOut: boolean
  stdout: string
  stderr: string
  stdoutTruncated: boolean
  stderrTruncated: boolean
}

export interface SandboxAppResult {
  package: string
  exitCode: number
  stdout: string
  stderr: string
}

export interface SandboxScreenshot {
  package: string
  path: string
  bytes: number
  width: number | null
  height: number | null
}

export interface SandboxClearResult {
  package: string
  workDir: string
  freedBytes: number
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
  getSandboxStatus(packageName: string): Promise<SandboxStatus>
  listSandboxFiles(packageName: string, subpath: string, limit: number): Promise<SandboxFileList>
  readSandboxFile(packageName: string, subpath: string, maxBytes: number): Promise<SandboxFileContent>
  execSandboxCommand(packageName: string, command: string, timeoutSec: number): Promise<SandboxExecResult>
  launchSandboxApp(packageName: string): Promise<SandboxAppResult>
  stopSandboxApp(packageName: string): Promise<SandboxAppResult>
  captureSandboxScreenshot(packageName: string): Promise<SandboxScreenshot>
  clearSandboxData(packageName: string): Promise<SandboxClearResult>
}

const native = requireOptionalNativeModule<StandaloneRuntimeNative>("StandaloneRuntime")

export default native
