import { requireOptionalNativeModule } from "expo-modules-core"

export interface VirtualInfo {
  /** Phase-1 in-process sandbox loader is available on this build. */
  supported: boolean
  /** Full activity virtualization (VirtualApp-style stub activities) is not shipped yet. */
  activityVirtualization: boolean
  sdkInt: number
  arch: string
  dumpsDir: string
  assetsDir: string
}

export interface TargetFingerprint {
  dexFiles: string[]
  dexCount: number
  nativeLibs: string[]
  nativeLibCount: number
  hasGlobalMetadata: boolean
  luaLikeAssetCount: number
  /** Heuristic only: "unity-il2cpp" | "unity" | "cocos2d-x" | "godot" | "roblox-luau" | "java" | "native" | "mixed" */
  engineGuess: string
}

export interface TargetInfo {
  installed: boolean
  packageName: string
  versionName: string | null
  versionCode: number
  targetSdk: number
  debuggable: boolean
  sourceDir: string | null
  splitSourceDirs: string[]
  fingerprint: TargetFingerprint | null
  error: string | null
}

export interface LiveDumpResult {
  success: boolean
  packageName: string
  dumpDir: string
  manifestPath: string
  dexCount: number
  libCount: number
  nativeBytes: number
  durationMs: number
  /** Soft failures per stage; a partial dump still produces a manifest. */
  errors: string[]
}

export interface DecompileAssetsStatus {
  installed: boolean
  version: string | null
  assetsDir: string
  hasGadget: boolean
  hasFridaServer: boolean
  hasDumpScript: boolean
  zipSha256: string | null
}

export interface DecompileAssetsResult {
  installed: boolean
  version: string | null
  assetsDir: string
  bytesDownloaded: number
  zipSha256: string
}

interface VirtualRuntimeNative {
  getVirtualInfo(): Promise<VirtualInfo>
  detectTarget(packageName: string): Promise<TargetInfo>
  startLiveDump(
    packageName: string,
    runApplication: boolean,
    nativeDump: boolean,
    settleMs: number,
  ): Promise<LiveDumpResult>
  getDecompileAssetsStatus(): Promise<DecompileAssetsStatus>
  downloadDecompileAssets(token: string | null, force: boolean): Promise<DecompileAssetsResult>
  removeDecompileAssets(): Promise<DecompileAssetsStatus>
}

const native = requireOptionalNativeModule<VirtualRuntimeNative>("VirtualRuntime")

export default native
