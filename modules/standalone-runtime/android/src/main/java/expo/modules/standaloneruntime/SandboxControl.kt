package expo.modules.standaloneruntime

import android.content.Context
import android.util.Base64
import java.io.File
import java.io.FileInputStream
import java.io.IOException
import java.util.Locale
import java.util.concurrent.TimeUnit

/**
 * Agent control plane for the virtual-runtime sandbox («the VM»): inspect
 * its files, run bounded commands inside its workdir, launch/stop the real
 * target app, and screenshot the device screen — all through the existing
 * localhost bridge (port 4097) and the StandaloneRuntime TS API.
 *
 * Efficiency rules baked in here:
 *  - every walk/read/exec is capped (entries, bytes, chars, seconds) and
 *    streams drain concurrently so a chatty command cannot deadlock on a
 *    full pipe buffer (the old local exec read stdout *then* stderr);
 *  - sandbox execs are serialized on one lock; listing stops at the cap
 *    instead of walking a whole tree;
 *  - screenshots go through the already-connected Kadb shell (app-uid
 *    `screencap` is denied by Android) and PNG dimensions are parsed from
 *    the IHDR header instead of decoding the bitmap.
 *
 * Phase-1 note: the sandbox loader runs the target `Application` in-process
 * and has no window of its own yet, so a "VM screenshot" is the device
 * screen with the real target brought to the foreground via [launchApp].
 * Directory naming (`<sanitized-pkg>-<stamp>`) must stay in sync with
 * modules/virtual-runtime LiveDumpEngine. Pure logic (caps, path guards,
 * package validation) is canonical in `rust/liveDump-rs/src/port.rs`;
 * this file is the Android glue (ProcessBuilder, Kadb shell, Base64).
 */
object SandboxControl {
  private const val MAX_LIST_ENTRIES = 2_000
  private const val MAX_READ_BYTES = 1_000_000
  private const val MAX_OUTPUT_CHARS = 64 * 1024
  private const val MAX_COMMAND_CHARS = 8_192
  private val execLock = Any()
  private val packageRegex = Regex("""^[A-Za-z0-9._-]+$""")
  private val binaryExtensions = setOf(
    "png", "jpg", "jpeg", "gif", "webp", "so", "dex", "apk", "jar", "zip", "oat", "vdex",
    "mp3", "mp4", "ogg", "wav", "gz", "xz", "dat", "bin", "ttf", "otf", "woff", "woff2",
  )

  fun dumpsRoot(context: Context): File {
    val base = context.getExternalFilesDir(null) ?: context.filesDir
    return File(base, "live-dumps")
  }

  fun sanitizePackage(packageName: String): String =
    packageName.replace(Regex("[^A-Za-z0-9._-]"), "_")

  fun requireValidPackage(packageName: String): String {
    val pkg = packageName.trim()
    require(packageRegex.matches(pkg)) { "Invalid package name: $packageName" }
    return pkg
  }

  /** Latest dump bundle dir for a package, by modification time. */
  fun latestDumpDir(context: Context, packageName: String): File? {
    val root = dumpsRoot(context)
    val prefix = sanitizePackage(packageName.trim()) + "-"
    return root.listFiles()
      ?.filter { it.isDirectory && it.name.startsWith(prefix) }
      ?.maxByOrNull { it.lastModified() }
  }

  /** Sandbox workdir: the latest dump's virtual-data, else a stable default. */
  fun sandboxWorkDir(context: Context, packageName: String): File {
    latestDumpDir(context, packageName)?.let { dump ->
      val virtual = File(dump, "virtual-data")
      if (virtual.isDirectory) return virtual
    }
    return File(dumpsRoot(context), "vm-work/${sanitizePackage(packageName.trim())}/virtual-data")
      .apply { mkdirs() }
  }

  fun status(context: Context, packageName: String): Map<String, Any?> {
    val pkg = packageName.trim()
    val dump = latestDumpDir(context, pkg)
    return mapOf(
      "package" to pkg,
      "dumpDir" to dump?.absolutePath,
      "hasManifest" to (dump != null && File(dump, "manifest.json").isFile),
      "workDir" to sandboxWorkDir(context, pkg).absolutePath,
      "adb" to AdbShellManager.getStatus(),
    )
  }

  fun listFiles(context: Context, packageName: String, subpath: String, limitRaw: Int): Map<String, Any?> {
    val pkg = packageName.trim()
    val dump = latestDumpDir(context, pkg)
      ?: throw IllegalStateException("No live dump for $pkg yet; run a live dump first")
    val root = resolveInside(dump, subpath)
    val limit = limitRaw.coerceIn(1, MAX_LIST_ENTRIES)
    val files = mutableListOf<Map<String, Any?>>()
    val base: List<File> = root.takeIf { it.isFile }?.let { listOf(it) }
      ?: root.walkTopDown().asSequence().take(limit).toList()
    for (file in base) {
      if (files.size >= limit) break
      files.add(
        mapOf(
          "path" to file.relativeTo(dump).path.replace(File.separatorChar, '/'),
          "size" to file.length(),
          "modified" to file.lastModified(),
          "isDir" to file.isDirectory,
        ),
      )
    }
    return mapOf(
      "package" to pkg,
      "dumpDir" to dump.absolutePath,
      "root" to subpath.ifBlank { "." },
      "files" to files,
      "truncated" to (files.size >= limit),
    )
  }

  fun readFile(context: Context, packageName: String, subpath: String, maxBytesRaw: Int): Map<String, Any?> {
    val pkg = packageName.trim()
    val dump = latestDumpDir(context, pkg)
      ?: throw IllegalStateException("No live dump for $pkg yet; run a live dump first")
    val file = resolveInside(dump, subpath)
    require(file.isFile) { "Not a file: $subpath" }
    val cap = maxBytesRaw.coerceIn(1, MAX_READ_BYTES)
    val wanted = minOf(file.length(), (cap + 1).toLong())
    val bytes = ByteArray(wanted.toInt())
    var readTotal = 0
    FileInputStream(file).use { input ->
      while (readTotal < bytes.size) {
        val read = input.read(bytes, readTotal, bytes.size - readTotal)
        if (read < 0) break
        if (read == 0) continue
        readTotal += read
      }
    }
    val truncated = file.length() > cap
    val slice = if (readTotal > cap) bytes.copyOf(cap) else bytes.copyOf(readTotal)
    val ext = file.extension.lowercase(Locale.US)
    val isText = ext !in binaryExtensions && slice.none { it == 0.toByte() }
    return mapOf(
      "package" to pkg,
      "path" to file.relativeTo(dump).path.replace(File.separatorChar, '/'),
      "size" to file.length(),
      "truncated" to truncated,
      "encoding" to if (isText) "text" else "base64",
      "content" to if (isText) String(slice, Charsets.UTF_8) else null,
      "contentBase64" to if (isText) null else Base64.encodeToString(slice, Base64.NO_WRAP),
    )
  }

  /**
   * Runs a shell command with cwd pinned to the sandbox workdir, a cleared
   * environment, concurrent capped draining, and a hard timeout.
   */
  fun exec(context: Context, packageName: String, command: String, timeoutSecRaw: Int): Map<String, Any?> {
    val pkg = packageName.trim()
    require(command.isNotBlank()) { "Empty command" }
    require(command.length <= MAX_COMMAND_CHARS) { "Command too long (max $MAX_COMMAND_CHARS chars)" }
    val timeoutSec = timeoutSecRaw.coerceIn(1, 120)
    synchronized(execLock) {
      val workDir = sandboxWorkDir(context, pkg)
      val tmpDir = File(workDir, "tmp").apply { mkdirs() }
      val pb = ProcessBuilder("/system/bin/sh", "-c", command)
      pb.directory(workDir)
      pb.redirectErrorStream(false)
      val env = pb.environment()
      env.clear()
      env["HOME"] = workDir.absolutePath
      env["TMPDIR"] = tmpDir.absolutePath
      env["PATH"] = "/system/bin:/system/xbin"
      env["SHELL"] = "/system/bin/sh"
      val proc = pb.start()
      val stdout = Drain(proc.inputStream.bufferedReader())
      val stderr = Drain(proc.errorStream.bufferedReader())
      val outThread = Thread(stdout, "sandbox-exec-stdout").apply { isDaemon = true; start() }
      val errThread = Thread(stderr, "sandbox-exec-stderr").apply { isDaemon = true; start() }
      val finished = proc.waitFor(timeoutSec.toLong(), TimeUnit.SECONDS)
      if (!finished) {
        proc.destroyForcibly()
        proc.waitFor(2, TimeUnit.SECONDS)
      }
      outThread.join(2_000)
      errThread.join(2_000)
      return mapOf(
        "package" to pkg,
        "workDir" to workDir.absolutePath,
        "exitCode" to if (finished) proc.exitValue() else -1,
        "timedOut" to !finished,
        "stdout" to stdout.text(),
        "stderr" to stderr.text(),
        "stdoutTruncated" to stdout.overflowed,
        "stderrTruncated" to stderr.overflowed,
      )
    }
  }

  fun launchApp(packageName: String): Map<String, Any?> {
    val pkg = requireValidPackage(packageName)
    val res = shellOrThrow("monkey -p '$pkg' -c android.intent.category.LAUNCHER 1 >/dev/null 2>&1; echo launched")
    return mapOf(
      "package" to pkg,
      "exitCode" to res["exitCode"],
      "stdout" to (res["stdout"]?.toString()?.trim() ?: ""),
      "stderr" to (res["stderr"]?.toString()?.trim() ?: ""),
    )
  }

  fun stopApp(packageName: String): Map<String, Any?> {
    val pkg = requireValidPackage(packageName)
    val res = shellOrThrow("am force-stop '$pkg'")
    return mapOf(
      "package" to pkg,
      "exitCode" to res["exitCode"],
      "stdout" to (res["stdout"]?.toString()?.trim() ?: ""),
      "stderr" to (res["stderr"]?.toString()?.trim() ?: ""),
    )
  }

  fun screenshot(context: Context, packageName: String): Map<String, Any?> {
    val pkg = packageName.trim()
    val stamp = System.currentTimeMillis()
    val safePkg = sanitizePackage(pkg)
    val remote = "/data/local/tmp/vm-$safePkg-$stamp.png"
    val res = shellOrThrow("screencap -p $remote")
    if ((res["exitCode"] as? Number)?.toInt() != 0) {
      throw IOException("screencap failed: ${res["stderr"]?.toString()?.trim() ?: res["stdout"]}")
    }
    val outDir = File(dumpsRoot(context), "$safePkg-screenshots").apply { mkdirs() }
    val local = File(outDir, "vm-$stamp.png")
    try {
      AdbShellManager.pullFile(remote, local.absolutePath)
    } finally {
      runCatching { shellOrThrow("rm -f $remote") }
    }
    check(local.isFile && local.length() > 0) { "Screenshot pull produced no file" }
    val (width, height) = pngDimensions(local)
    return mapOf(
      "package" to pkg,
      "path" to local.absolutePath,
      "bytes" to local.length(),
      "width" to width,
      "height" to height,
    )
  }

  fun clearWorkDir(context: Context, packageName: String): Map<String, Any?> {
    val pkg = packageName.trim()
    val workDir = sandboxWorkDir(context, pkg)
    var freed = 0L
    workDir.walkTopDown().forEach { if (it.isFile) freed += it.length() }
    workDir.listFiles()?.forEach { it.deleteRecursively() }
    workDir.mkdirs()
    return mapOf("package" to pkg, "workDir" to workDir.absolutePath, "freedBytes" to freed)
  }

  // --------------------------------------------------------------- helpers

  private fun shellOrThrow(command: String): Map<String, Any> {
    if (!AdbShellManager.ensureConnected()) {
      throw IllegalStateException(
        "Shizuku/ADB shell is not connected. Pair Wireless Debugging in Settings -> Standalone & Shizuku.",
      )
    }
    return AdbShellManager.execShell(command)
  }

  /** Resolves [subpath] under [root], rejecting traversal outside it. */
  private fun resolveInside(root: File, subpath: String): File {
    val target = File(root, subpath).canonicalFile
    val rootCanonical = root.canonicalFile
    require(target.path == rootCanonical.path || target.path.startsWith(rootCanonical.path + File.separator)) {
      "Path escapes the sandbox: $subpath"
    }
    return target
  }

  private fun pngDimensions(file: File): Pair<Int?, Int?> {
    return try {
      FileInputStream(file).use { input ->
        val header = ByteArray(24)
        if (input.read(header) < 24) return null to null
        val signature = byteArrayOf(0x89.toByte(), 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A)
        if (!header.copyOfRange(0, 8).contentEquals(signature)) return null to null
        fun be32(offset: Int): Int =
          ((header[offset].toInt() and 0xFF) shl 24) or
            ((header[offset + 1].toInt() and 0xFF) shl 16) or
            ((header[offset + 2].toInt() and 0xFF) shl 8) or
            (header[offset + 3].toInt() and 0xFF)
        be32(16) to be32(20)
      }
    } catch (_: Throwable) {
      null to null
    }
  }

  /** Drains a stream to a capped buffer; keeps reading past the cap. */
  private class Drain(private val reader: java.io.BufferedReader) : Runnable {
    private val sb = StringBuilder()
    @Volatile var overflowed = false
      private set

    fun text(): String = synchronized(sb) { sb.toString() }

    override fun run() {
      try {
        while (true) {
          val line = reader.readLine() ?: break
          synchronized(sb) {
            if (sb.length < MAX_OUTPUT_CHARS) {
              val room = MAX_OUTPUT_CHARS - sb.length
              sb.append(line, 0, minOf(room, line.length))
              if (line.length > room) overflowed = true
              sb.append('\n')
            } else {
              overflowed = true
            }
          }
        }
      } catch (_: Throwable) {
        // Stream closed on process destroy; buffered text stands.
      }
    }
  }
}
