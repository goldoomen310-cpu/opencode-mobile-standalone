package expo.modules.virtualruntime

import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking

class VirtualRuntimeModule : Module() {
  override fun definition() = ModuleDefinition {
    Name("VirtualRuntime")

    AsyncFunction("getVirtualInfo") {
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      LiveDumpEngine.virtualInfo(context)
    }

    AsyncFunction("detectTarget") { packageName: String ->
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      runBlocking(Dispatchers.IO) {
        LiveDumpEngine.detect(context, packageName.trim())
      }
    }

    AsyncFunction("startLiveDump") { packageName: String, runApplication: Boolean, nativeDump: Boolean, settleMs: Int ->
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      runBlocking(Dispatchers.IO) {
        LiveDumpEngine.startLiveDump(context, packageName.trim(), runApplication, nativeDump, settleMs)
      }
    }

    AsyncFunction("getDecompileAssetsStatus") {
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      AssetStore.status(context)
    }

    AsyncFunction("downloadDecompileAssets") { token: String?, force: Boolean ->
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      runBlocking(Dispatchers.IO) {
        AssetStore.download(context, token?.trim()?.ifBlank { null }, force)
      }
    }

    AsyncFunction("removeDecompileAssets") {
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      AssetStore.remove(context)
    }
  }
}
