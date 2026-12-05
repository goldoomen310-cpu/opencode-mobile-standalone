import type {
  VirtualInfo,
  TargetInfo,
  LiveDumpResult,
  DecompileAssetsStatus,
  DecompileAssetsResult,
} from "./VirtualRuntimeModule"

const unavailable = async (): Promise<never> => {
  throw new Error("VirtualRuntime is only available on Android")
}

const emptyAssets = async (): Promise<DecompileAssetsStatus> => ({
  installed: false,
  version: null,
  assetsDir: "",
  hasGadget: false,
  hasFridaServer: false,
  hasDumpScript: false,
  zipSha256: null,
})

export default {
  getVirtualInfo: async (): Promise<VirtualInfo> => ({
    supported: false,
    activityVirtualization: false,
    sdkInt: 0,
    arch: "web",
    dumpsDir: "",
    assetsDir: "",
  }),
  detectTarget: unavailable as unknown as (packageName: string) => Promise<TargetInfo>,
  startLiveDump: unavailable as unknown as (
    packageName: string,
    runApplication: boolean,
    nativeDump: boolean,
    settleMs: number,
  ) => Promise<LiveDumpResult>,
  getDecompileAssetsStatus: emptyAssets,
  downloadDecompileAssets: unavailable as unknown as (
    token: string | null,
    force: boolean,
  ) => Promise<DecompileAssetsResult>,
  removeDecompileAssets: emptyAssets,
}
