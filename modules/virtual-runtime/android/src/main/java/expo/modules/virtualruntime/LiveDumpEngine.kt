package expo.modules.virtualruntime

import android.app.Application
import android.content.Context
import android.content.ContextWrapper
import android.content.SharedPreferences
import android.content.pm.ApplicationInfo
import android.content.pm.PackageManager
import android.os.Build
import dalvik.system.DexClassLoader
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.io.FileInputStream
import java.io.FileOutputStream
import java.io.IOException
import java.io.InputStream
import java.io.RandomAccessFile
import java.lang.reflect.InvocationTargetException
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.zip.ZipFile

/**
 * Phase-1 live dump: an in-process sandbox loader.
 *
 * The target APK is loaded with a [DexClassLoader] inside this app's own
 * process under a virtual [Context] (redirected files/cache/data dirs), its
 * `Application` is attached and created, decrypted DEX dropped into the
 * virtual dirs is harvested, and already-loaded native modules are copied
 * from `/proc/self/maps` + `/proc/self/mem` (same process, so no ptrace is
 * needed — unlike attaching to the *installed* game from the shell, which
 * Android blocks for non-debuggable apps).
 *
 * Everything is streamed with a fixed 256 KiB buffer, serialized on a single
 * lock, and capped (see constants) so a hostile/huge target cannot OOM or
 * fill the disk. Stage failures are soft: they land in `errors` and the dump
 * still produces a `manifest.json`.
 *
 * Pure logic (fingerprinting, maps range selection, caps, manifest schema)
 * is canonical in `rust/liveDump-rs/src/port.rs`; this file is the Android
 * framework glue (DexClassLoader, PackageManager, /proc reads) mirroring it,
 * pending a JNI bridge to the Rust cdylib.
 *
 * Known phase-1 limits (documented in scripts/live-dump/README.md):
 *  - Activities are not virtualized yet (no stub-activity engine), so games
 *    that only initialize in an Activity yield static APK contents + whatever
 *    `Application.onCreate` unpacks, not a running game world.
 *  - Loading target native libraries only works if the target loads them via
 *    the virtual native-lib dir; W^X rules may reject `.so` loads from app
 *    data. The extracted `.so` files are always copied for offline analysis.
 *  - `getAssets()` still delegates to the host (AssetManager is a final class
 *    and addAssetPath is hidden API), so SDKs that load config via assets in
 *    `Application.onCreate` may soft-fail there (verified on-device with
 *    DungeonShooter's SDK); all APK assets are extracted into the dump
 *    bundle for offline use regardless.
 *  - A crashing target `Application` can crash this host process. Run with
 *    `runApplication=false` for untrusted targets.
 */
object LiveDumpEngine {
  private const val BUFFER = 256 * 1024
  private const val MAX_SAMPLE = 64
  private const val MAX_ASSET_FILES = 20_000
  private const val MAX_RUNTIME_DEX_FILES = 200
  private const val MAX_RUNTIME_DEX_BYTES = 512L * 1024 * 1024
  private const val MAX_NATIVE_BYTES = 256L * 1024 * 1024
  private const val MAX_TOTAL_BYTES = 2L * 1024 * 1024 * 1024
  private val lock = Any()
  private val dexNameRegex = Regex("""^classes\d*\.dex$""")

  // ---------------------------------------------------------------- info

  fun virtualInfo(context: Context): Map<String, Any?> = mapOf(
    "supported" to true,
    "activityVirtualization" to false,
    "sdkInt" to Build.VERSION.SDK_INT,
    "arch" to (Build.SUPPORTED_ABIS.firstOrNull() ?: "unknown"),
    "dumpsDir" to AssetStore.dumpsRoot(context).absolutePath,
    "assetsDir" to AssetStore.assetsDir(context).absolutePath,
  )

  fun detect(context: Context, packageName: String): Map<String, Any?> {
    val pm = context.packageManager
    val appInfo = try {
      pm.getApplicationInfo(packageName, 0)
    } catch (t: Throwable) {
      return mapOf(
        "installed" to false,
        "packageName" to packageName,
        "versionName" to null,
        "versionCode" to 0L,
        "targetSdk" to 0,
        "debuggable" to false,
        "sourceDir" to null,
        "splitSourceDirs" to emptyList<String>(),
        "fingerprint" to null,
        "error" to (t.message ?: t.javaClass.simpleName),
      )
    }
    val pkgInfo = runCatching { pm.getPackageInfo(packageName, 0) }.getOrNull()
    val apks = apkFiles(appInfo)
    val fingerprint = fingerprint(apks)
    return mapOf(
      "installed" to true,
      "packageName" to packageName,
      "versionName" to pkgInfo?.versionName,
      "versionCode" to (pkgInfo?.longVersionCode ?: 0L),
      "targetSdk" to appInfo.targetSdkVersion,
      "debuggable" to ((appInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE) != 0),
      "sourceDir" to appInfo.sourceDir,
      "splitSourceDirs" to (appInfo.splitSourceDirs?.toList() ?: emptyList<String>()),
      "fingerprint" to fingerprint.toMap(),
      "error" to null,
    )
  }

  // ---------------------------------------------------------------- dump

  fun startLiveDump(
    context: Context,
    packageName: String,
    runApplication: Boolean,
    nativeDump: Boolean,
    settleMs: Int,
  ): Map<String, Any?> = synchronized(lock) {
    val startedAt = System.nanoTime()
    val errors = mutableListOf<String>()
    val stamp = SimpleDateFormat("yyyyMMdd-HHmmss", Locale.US).format(Date())
    val dumpDir = uniqueDir(File(AssetStore.dumpsRoot(context), "${sanitize(packageName)}-$stamp"))
    val apkOut = File(dumpDir, "apk").apply { mkdirs() }
    val dexOut = File(dumpDir, "dex").apply { mkdirs() }
    val libsOut = File(dumpDir, "libs").apply { mkdirs() }
    val assetsOut = File(dumpDir, "assets").apply { mkdirs() }
    val nativeOut = File(dumpDir, "native").apply { mkdirs() }
    val virtualData = File(dumpDir, "virtual-data").apply { mkdirs() }

    var dexCount = 0
    var libCount = 0
    var luaCount = 0
    var assetCount = 0
    var totalBytes = 0L
    val libNames = linkedSetOf<String>()

    val pm = context.packageManager
    val appInfo = try {
      pm.getApplicationInfo(packageName, 0)
    } catch (t: Throwable) {
      errors.add("package: ${shortError(t)}")
      null
    }

    if (appInfo != null) {
      val apks = apkFiles(appInfo)
      // Stage 1: copy APKs + extract dex / libs / metadata / lua-like assets.
      for (apk in apks) {
        try {
          totalBytes += copyFileIfNeeded(apk, File(apkOut, apk.name))
          ZipFile(apk).use { zip ->
            val prefix = sanitize(apk.nameWithoutExtension)
            val entries = zip.entries()
            while (entries.hasMoreElements()) {
              val entry = entries.nextElement()
              val name = entry.name
              val base = name.substringAfterLast('/')
              when {
                dexNameRegex.matches(base) -> {
                  val size = entry.size.coerceAtLeast(0)
                  if (totalBytes + size <= MAX_TOTAL_BYTES) {
                    totalBytes += copyEntryIfNeeded(zip, entry, File(dexOut, "$prefix-$base"))
                    dexCount++
                  }
                }
                isNativeLibEntry(name) -> {
                  libNames.add(base)
                  val size = entry.size.coerceAtLeast(0)
                  if (totalBytes + size <= MAX_TOTAL_BYTES) {
                    val abi = name.split('/').getOrNull(1) ?: "unknown"
                    val dest = File(File(libsOut, abi), base).apply { parentFile?.mkdirs() }
                    totalBytes += copyEntryIfNeeded(zip, entry, dest)
                    libCount++
                  }
                }
                name.startsWith("assets/") && !entry.isDirectory -> {
                  // Extract every asset (capped): global-metadata.dat,
                  // Lua/Luau sources, SDK configs. getAssets() still delegates
                  // to the host in phase 1, so this is for the offline bundle
                  // and file-based consumers in the virtual dirs.
                  if (assetCount < MAX_ASSET_FILES &&
                    totalBytes + entry.size.coerceAtLeast(0) <= MAX_TOTAL_BYTES
                  ) {
                    totalBytes += copyEntryIfNeeded(zip, entry, File(assetsOut, entry.name))
                    assetCount++
                    if (name.endsWith(".lua") || name.endsWith(".luau")) luaCount++
                  }
                }
              }
            }
          }
        } catch (t: Throwable) {
          errors.add("apk ${apk.name}: ${shortError(t)}")
        }
      }

      // Stage 2 (optional): run the target Application inside the sandbox.
      if (runApplication) {
        try {
          runTargetApplication(context, appInfo, apks, virtualData, libsOut)
          Thread.sleep(settleMs.coerceIn(0, 10_000).toLong())
          val runtimeDex = harvestRuntimeDex(virtualData, File(dexOut, "runtime"))
          dexCount += runtimeDex.first
          totalBytes += runtimeDex.second
        } catch (t: Throwable) {
          errors.add("application: ${shortError(t)}")
        }
      }

      // Stage 3 (optional): copy readable ranges of target native modules
      // already loaded in this process from /proc/self/mem.
      var nativeBytes = 0L
      if (nativeDump) {
        try {
          nativeBytes = dumpNativeModules(libNames, nativeOut)
        } catch (t: Throwable) {
          errors.add("native: ${shortError(t)}")
        }
      }
      run {
        val manifest = buildManifest(
          packageName = packageName,
          appInfo = appInfo,
          pm = pm,
          fingerprint = fingerprint(apks),
          dexCount = dexCount,
          libCount = libCount,
          luaCount = luaCount,
          nativeBytes = nativeBytes,
          totalBytes = totalBytes,
          errors = errors,
          durationMs = (System.nanoTime() - startedAt) / 1_000_000,
        )
        val manifestFile = File(dumpDir, "manifest.json")
        manifestFile.writeText(manifest.toString(2))
        return mapOf(
          "success" to (dexCount > 0 || libCount > 0),
          "packageName" to packageName,
          "dumpDir" to dumpDir.absolutePath,
          "manifestPath" to manifestFile.absolutePath,
          "dexCount" to dexCount,
          "libCount" to libCount,
          "nativeBytes" to nativeBytes,
          "durationMs" to (System.nanoTime() - startedAt) / 1_000_000,
          "errors" to errors.toList(),
        )
      }
    }

    val manifestFile = File(dumpDir, "manifest.json")
    runCatching {
      manifestFile.writeText(
        JSONObject()
          .put("packageName", packageName)
          .put("createdAt", System.currentTimeMillis())
          .put("errors", JSONArray(errors))
          .toString(2),
      )
    }
    mapOf(
      "success" to false,
      "packageName" to packageName,
      "dumpDir" to dumpDir.absolutePath,
      "manifestPath" to manifestFile.absolutePath,
      "dexCount" to dexCount,
      "libCount" to libCount,
      "nativeBytes" to 0L,
      "durationMs" to (System.nanoTime() - startedAt) / 1_000_000,
      "errors" to errors.toList(),
    )
  }

  // ------------------------------------------------------------- sandbox

  private fun runTargetApplication(
    context: Context,
    appInfo: ApplicationInfo,
    apks: List<File>,
    virtualData: File,
    libsOut: File,
  ) {
    val primaryAbi = Build.SUPPORTED_ABIS.firstOrNull() ?: "arm64-v8a"
    val nativeDir = File(libsOut, primaryAbi).takeIf { it.isDirectory } ?: libsOut
    val loader = DexClassLoader(
      apks.joinToString(File.pathSeparator) { it.absolutePath },
      File(virtualData, "code_cache").apply { mkdirs() }.absolutePath,
      nativeDir.absolutePath,
      context.classLoader,
    )
    val fakeInfo = ApplicationInfo().apply {
      packageName = appInfo.packageName
      sourceDir = appInfo.sourceDir
      publicSourceDir = appInfo.publicSourceDir
      splitSourceDirs = appInfo.splitSourceDirs
      splitPublicSourceDirs = appInfo.splitPublicSourceDirs
      nativeLibraryDir = nativeDir.absolutePath
      dataDir = virtualData.absolutePath
      deviceProtectedDataDir = virtualData.absolutePath
      targetSdkVersion = appInfo.targetSdkVersion
      minSdkVersion = appInfo.minSdkVersion
      flags = appInfo.flags
    }
    val virtualContext = VirtualContext(context, fakeInfo, virtualData, loader)
    val appInstance: Application = run {
      val className = appInfo.className
      if (className.isNullOrEmpty()) {
        Application()
      } else {
        val ctor = loader.loadClass(className).getDeclaredConstructor().apply { isAccessible = true }
        ctor.newInstance() as? Application
          ?: throw IllegalStateException("$className is not an Application subclass")
      }
    }
    ContextWrapper::class.java
      .getDeclaredMethod("attachBaseContext", Context::class.java)
      .apply { isAccessible = true }
      .invoke(appInstance, virtualContext)
    appInstance.onCreate()
  }

  /** Copies DEX-like files the target dropped into its virtual dirs while running. */
  private fun harvestRuntimeDex(root: File, outDir: File): Pair<Int, Long> {
    if (!root.isDirectory) return 0 to 0L
    outDir.mkdirs()
    var count = 0
    var bytes = 0L
    root.walkTopDown().forEach { file ->
      if (count >= MAX_RUNTIME_DEX_FILES || bytes >= MAX_RUNTIME_DEX_BYTES) return@forEach
      if (!file.isFile) return@forEach
      val ext = file.extension.lowercase(Locale.US)
      if (ext != "dex" && ext != "jar" && ext != "apk" && ext != "vdex") return@forEach
      val rel = file.relativeTo(root).path.replace(File.separatorChar, '_')
      bytes += copyFileIfNeeded(file, File(outDir, rel))
      count++
    }
    return count to bytes
  }

  // -------------------------------------------------------------- native

  /** Copies readable ranges belonging to [libNames] from `/proc/self/mem`. */
  private fun dumpNativeModules(libNames: Set<String>, outDir: File): Long {
    if (libNames.isEmpty()) return 0L
    val maps = try {
      File("/proc/self/maps").readLines()
    } catch (t: Throwable) {
      throw IOException("/proc/self/maps unreadable: ${t.message}")
    }
    var total = 0L
    RandomAccessFile("/proc/self/mem", "r").use { mem ->
      for (line in maps) {
        if (total >= MAX_NATIVE_BYTES) break
        val parts = line.split(Regex("\\s+"))
        if (parts.size < 6) continue
        val pathname = parts.drop(5).joinToString(" ")
        val base = pathname.substringAfterLast('/')
        if (base !in libNames) continue
        if (!parts[1].contains('r')) continue
        val range = parts[0].split('-')
        if (range.size != 2) continue
        val start = range[0].toLongOrNull(16) ?: continue
        val end = range[1].toLongOrNull(16) ?: continue
        val length = (end - start).coerceAtMost(MAX_NATIVE_BYTES - total)
        if (length <= 0) continue
        val dest = File(outDir, "${sanitize(base)}.${start.toString(16)}.bin")
        mem.seek(start)
        FileOutputStream(dest).use { out ->
          val buffer = ByteArray(BUFFER)
          var remaining = length
          while (remaining > 0) {
            val toRead = minOf(remaining, buffer.size.toLong()).toInt()
            val read = mem.read(buffer, 0, toRead)
            if (read < 0) break
            if (read == 0) continue
            out.write(buffer, 0, read)
            remaining -= read
            total += read
          }
        }
      }
    }
    return total
  }

  // ----------------------------------------------------------- fingerprint

  private data class Fingerprint(
    val dexFiles: List<String>,
    val nativeLibs: List<String>,
    val hasGlobalMetadata: Boolean,
    val luaLikeAssetCount: Int,
    val engineGuess: String,
  ) {
    fun toMap(): Map<String, Any?> = mapOf(
      "dexFiles" to dexFiles,
      "dexCount" to dexFiles.size,
      "nativeLibs" to nativeLibs,
      "nativeLibCount" to nativeLibs.size,
      "hasGlobalMetadata" to hasGlobalMetadata,
      "luaLikeAssetCount" to luaLikeAssetCount,
      "engineGuess" to engineGuess,
    )
  }

  private fun fingerprint(apks: List<File>): Fingerprint {
    val dex = mutableListOf<String>()
    val libs = linkedSetOf<String>()
    var hasMeta = false
    var luaCount = 0
    for (apk in apks) {
      runCatching {
        ZipFile(apk).use { zip ->
          val entries = zip.entries()
          while (entries.hasMoreElements()) {
            val name = entries.nextElement().name
            val base = name.substringAfterLast('/')
            when {
              dexNameRegex.matches(base) -> if (dex.size < MAX_SAMPLE) dex.add(base)
              isNativeLibEntry(name) -> libs.add(base)
              base == "global-metadata.dat" -> hasMeta = true
              name.startsWith("assets/") && (name.endsWith(".lua") || name.endsWith(".luau")) -> luaCount++
            }
          }
        }
      }
    }
    val engine = when {
      "libil2cpp.so" in libs -> "unity-il2cpp"
      "libroblox.so" in libs -> "roblox-luau"
      "libcocos2dcpp.so" in libs -> "cocos2d-x"
      "libgodot.so" in libs -> "godot"
      "libunity.so" in libs -> "unity"
      libs.isNotEmpty() && dex.isNotEmpty() -> "mixed"
      libs.isNotEmpty() -> "native"
      else -> "java"
    }
    return Fingerprint(dex, libs.take(MAX_SAMPLE), hasMeta, luaCount, engine)
  }

  private fun buildManifest(
    packageName: String,
    appInfo: ApplicationInfo,
    pm: PackageManager,
    fingerprint: Fingerprint,
    dexCount: Int,
    libCount: Int,
    luaCount: Int,
    nativeBytes: Long,
    totalBytes: Long,
    errors: List<String>,
    durationMs: Long,
  ): JSONObject {
    val pkgInfo = runCatching { pm.getPackageInfo(packageName, 0) }.getOrNull()
    return JSONObject()
      .put("packageName", packageName)
      .put("versionName", pkgInfo?.versionName ?: "")
      .put("versionCode", pkgInfo?.longVersionCode ?: 0L)
      .put("targetSdk", appInfo.targetSdkVersion)
      .put("debuggable", (appInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE) != 0)
      .put("createdAt", System.currentTimeMillis())
      .put("durationMs", durationMs)
      .put("dexCount", dexCount)
      .put("libCount", libCount)
      .put("luaLikeAssetCount", luaCount)
      .put("nativeBytes", nativeBytes)
      .put("totalBytes", totalBytes)
      .put("fingerprint", JSONObject(fingerprint.toMap()))
      .put("errors", JSONArray(errors))
  }

  // --------------------------------------------------------------- helpers

  private fun apkFiles(appInfo: ApplicationInfo): List<File> {
    val paths = mutableListOf<String>()
    appInfo.sourceDir?.let { paths.add(it) }
    appInfo.splitSourceDirs?.let { paths.addAll(it) }
    return paths.map { File(it) }.filter { it.isFile }
  }

  private fun isNativeLibEntry(name: String): Boolean =
    name.startsWith("lib/") && name.endsWith(".so") && name.count { it == '/' } >= 2

  private fun uniqueDir(base: File): File {
    var dir = base
    var n = 1
    while (dir.exists()) {
      dir = File("${base.absolutePath}-${n++}")
    }
    dir.mkdirs()
    return dir
  }

  private fun sanitize(value: String): String = value.replace(Regex("[^A-Za-z0-9._-]"), "_")

  private fun shortError(t: Throwable): String {
    var cause: Throwable = t
    while (cause is InvocationTargetException && cause.targetException != null) {
      cause = cause.targetException
    }
    val msg = cause.message ?: cause.javaClass.simpleName
    return "${cause.javaClass.simpleName}: $msg".take(300)
  }

  /** Returns bytes actually written (0 when the destination already matches). */
  private fun copyFileIfNeeded(src: File, dest: File): Long {
    if (dest.isFile && dest.length() == src.length() && src.length() > 0) return 0L
    dest.parentFile?.mkdirs()
    return FileInputStream(src).use { input -> copyStreamTo(input, dest) }
  }

  private fun copyEntryIfNeeded(zip: ZipFile, entry: java.util.zip.ZipEntry, dest: File): Long {
    if (dest.isFile && entry.size > 0 && dest.length() == entry.size) return 0L
    dest.parentFile?.mkdirs()
    return zip.getInputStream(entry).use { input -> copyStreamTo(input, dest) }
  }

  private fun copyStreamTo(input: InputStream, dest: File): Long {
    var total = 0L
    FileOutputStream(dest).use { out ->
      val buffer = ByteArray(BUFFER)
      while (true) {
        val read = input.read(buffer)
        if (read < 0) break
        if (read == 0) continue
        out.write(buffer, 0, read)
        total += read
      }
    }
    return total
  }
}

/**
 * Host context presented to the sandboxed target: identity and storage are
 * the target's, rooted under a private virtual data dir, while services,
 * package manager and class loading for framework code delegate to the host.
 */
private class VirtualContext(
  base: Context,
  private val fakeInfo: ApplicationInfo,
  private val dataRoot: File,
  private val targetLoader: ClassLoader?,
) : ContextWrapper(base) {

  override fun getPackageName(): String = fakeInfo.packageName

  override fun getOpPackageName(): String = fakeInfo.packageName

  // Verified on-device via the app_process harness (2026-12-05): targets
  // open their own APK via getPackageCodePath() inside attachBaseContext
  // (DungeonShooter SDK does). Present the target's code path, not the
  // host's. (getProcessName() is final in Context and returns the host
  // process name in-app — non-null, unlike in a shell app_process.)
  override fun getPackageCodePath(): String =
    fakeInfo.sourceDir ?: super.getPackageCodePath()

  override fun getPackageResourcePath(): String =
    fakeInfo.publicSourceDir ?: fakeInfo.sourceDir ?: super.getPackageResourcePath()

  override fun getApplicationContext(): Context = this

  override fun getApplicationInfo(): ApplicationInfo = fakeInfo

  override fun getClassLoader(): ClassLoader = targetLoader ?: super.getClassLoader()

  override fun getFilesDir(): File = File(dataRoot, "files").apply { mkdirs() }

  override fun getCacheDir(): File = File(dataRoot, "cache").apply { mkdirs() }

  override fun getCodeCacheDir(): File = File(dataRoot, "code_cache").apply { mkdirs() }

  override fun getDataDir(): File = dataRoot.apply { mkdirs() }

  override fun getDir(name: String, mode: Int): File = File(filesDir, name).apply { mkdirs() }

  override fun getDatabasePath(name: String): File =
    File(dataRoot, "databases/$name").apply { parentFile?.mkdirs() }

  override fun getExternalFilesDir(type: String?): File =
    File(dataRoot, "external/${type ?: "files"}").apply { mkdirs() }

  override fun getExternalCacheDir(): File = File(dataRoot, "external/cache").apply { mkdirs() }

  override fun getSharedPreferences(name: String, mode: Int): SharedPreferences =
    super.getSharedPreferences("${fakeInfo.packageName}/$name", mode)
}
