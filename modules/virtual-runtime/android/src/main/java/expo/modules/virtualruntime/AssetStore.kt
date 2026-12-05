package expo.modules.virtualruntime

import android.content.Context
import org.json.JSONObject
import java.io.File
import java.io.FileInputStream
import java.io.FileOutputStream
import java.io.IOException
import java.io.InputStream
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest
import java.util.zip.ZipInputStream

/**
 * Optional decompilation assets, downloaded on demand — never embedded in the APK.
 *
 * Assets are published by `.github/workflows/live-dump-assets.yml` as a GitHub
 * release (tag [RELEASE_TAG]) containing `live-dump-assets.zip` plus a
 * `live-dump-assets.zip.sha256` sidecar. The zip is verified against the
 * sidecar/API digest *while streaming* (fail-closed if no expected digest is
 * available), every entry in its internal `SHA256SUMS` is re-verified after
 * extraction, and installation is atomic: extract to staging, verify, then
 * swap directories. The previous install is only replaced after the new one
 * is fully verified.
 *
 * Install location is the app external files dir
 * (`/sdcard/Android/data/cc.agentlabs.opencode/files/live-dump-assets`) so the
 * uid-2000 bridge / re-tools guest can read the assets the agent needs
 * (frida-gadget for repacks, frida-server for debuggable/root targets).
 *
 * This repo is private, so an unauthenticated download only works if the
 * release/repo is public. When [token] is supplied it is sent as a Bearer
 * token to the GitHub API only for that download and is never persisted.
 */
object AssetStore {
  private const val REPO = "goldoomen310-cpu/opencode-mobile-standalone"
  private const val RELEASE_TAG = "live-dump-assets"
  private const val ZIP_NAME = "live-dump-assets.zip"
  private const val SHA_NAME = "live-dump-assets.zip.sha256"
  private const val BUFFER = 256 * 1024
  private val lock = Any()

  fun assetsDir(context: Context): File {
    val base = context.getExternalFilesDir(null) ?: context.filesDir
    return File(base, "live-dump-assets")
  }

  fun dumpsRoot(context: Context): File {
    val base = context.getExternalFilesDir(null) ?: context.filesDir
    return File(base, "live-dumps")
  }

  fun status(context: Context): Map<String, Any?> {
    val dir = assetsDir(context)
    val installedJson = File(dir, "installed.json").takeIf { it.isFile }
    var version: String? = null
    var zipSha256: String? = null
    if (installedJson != null) {
      runCatching {
        val parsed = JSONObject(installedJson.readText())
        version = parsed.optString("assetVersion").ifBlank { null }
        zipSha256 = parsed.optString("zipSha256").ifBlank { null }
      }
    }
    return mapOf(
      "installed" to (dir.isDirectory && File(dir, "manifest.json").isFile),
      "version" to version,
      "assetsDir" to dir.absolutePath,
      "hasGadget" to File(dir, "tools/libfrida-gadget.so").isFile,
      "hasFridaServer" to File(dir, "tools/frida-server").isFile,
      "hasDumpScript" to File(dir, "scripts/dump-all.js").isFile,
      "zipSha256" to zipSha256,
    )
  }

  fun remove(context: Context): Map<String, Any?> {
    synchronized(lock) {
      assetsDir(context).deleteRecursively()
      File(context.getExternalFilesDir(null) ?: context.filesDir, ".live-dump-assets.zip.tmp").delete()
    }
    return status(context)
  }

  fun download(context: Context, token: String?, force: Boolean): Map<String, Any?> {
    synchronized(lock) {
      val baseDir = context.getExternalFilesDir(null) ?: context.filesDir
      baseDir.mkdirs()
      val destDir = assetsDir(context)
      val existing = status(context)
      if (!force && existing["installed"] == true) {
        return mapOf(
          "installed" to true,
          "version" to existing["version"],
          "assetsDir" to destDir.absolutePath,
          "bytesDownloaded" to 0L,
          "zipSha256" to existing["zipSha256"],
        )
      }

      val release = fetchReleaseJson(token)
      val assets = release.optJSONArray("assets") ?: throw IOException("GitHub release has no assets array")
      val zipAsset = findAsset(assets, ZIP_NAME)
        ?: throw IOException("$ZIP_NAME not found on release $RELEASE_TAG; run the live-dump-assets workflow first")
      val expectedSha = expectedDigest(findAsset(assets, SHA_NAME), zipAsset, token)

      val tmpZip = File(baseDir, ".live-dump-assets.zip.tmp")
      tmpZip.delete()
      val (bytes, actualSha) = downloadToFile(zipAsset, token, tmpZip)
      if (!actualSha.equals(expectedSha, ignoreCase = true)) {
        tmpZip.delete()
        throw IOException("SHA-256 mismatch for $ZIP_NAME (expected $expectedSha, got $actualSha); refusing to install")
      }

      val staging = File(baseDir, ".live-dump-assets-staging")
      staging.deleteRecursively()
      staging.mkdirs()
      try {
        extractZip(tmpZip, staging)
        verifyStaging(staging)
      } catch (t: Throwable) {
        staging.deleteRecursively()
        throw IOException("Asset verification failed: ${t.message}", t)
      } finally {
        tmpZip.delete()
      }

      val version = runCatching {
        JSONObject(File(staging, "manifest.json").readText()).optString("assetVersion")
      }.getOrNull().orEmpty()

      val backup = File(baseDir, ".live-dump-assets-old")
      backup.deleteRecursively()
      if (destDir.exists()) check(destDir.renameTo(backup)) { "Failed to rotate existing assets dir" }
      if (!staging.renameTo(destDir)) {
        // Same-filesystem rename should not fail; restore previous install if it does.
        if (backup.exists()) backup.renameTo(destDir)
        staging.deleteRecursively()
        throw IOException("Failed to install assets dir")
      }
      backup.deleteRecursively()
      File(destDir, "installed.json").writeText(
        JSONObject()
          .put("assetVersion", version)
          .put("zipSha256", actualSha)
          .put("installedAt", System.currentTimeMillis())
          .toString(),
      )
      return mapOf(
        "installed" to true,
        "version" to version.ifBlank { null },
        "assetsDir" to destDir.absolutePath,
        "bytesDownloaded" to bytes,
        "zipSha256" to actualSha,
      )
    }
  }

  private fun fetchReleaseJson(token: String?): JSONObject {
    val url = URL("https://api.github.com/repos/$REPO/releases/tags/$RELEASE_TAG")
    val conn = (url.openConnection() as HttpURLConnection).apply {
      connectTimeout = 15_000
      readTimeout = 30_000
      setRequestProperty("Accept", "application/vnd.github+json")
      setRequestProperty("User-Agent", "OpenCodeStandalone-VirtualRuntime")
      if (!token.isNullOrBlank()) setRequestProperty("Authorization", "Bearer $token")
    }
    val code = conn.responseCode
    val body = (if (code in 200..299) conn.inputStream else conn.errorStream)?.bufferedReader()?.use { it.readText() }.orEmpty()
    conn.disconnect()
    if (code !in 200..299) {
      throw IOException(
        "GitHub release lookup failed (HTTP $code). This repo is private: pass a token or make the release public. ${body.take(200)}",
      )
    }
    return JSONObject(body)
  }

  private fun findAsset(assets: org.json.JSONArray, name: String): JSONObject? {
    for (i in 0 until assets.length()) {
      val obj = assets.optJSONObject(i) ?: continue
      if (obj.optString("name") == name) return obj
    }
    return null
  }

  /** Sidecar digest wins; falls back to the API asset digest. Fail-closed. */
  private fun expectedDigest(sidecar: JSONObject?, zipAsset: JSONObject, token: String?): String {
    if (sidecar != null) {
      val text = downloadText(sidecar, token).trim().lowercase()
      val hex = Regex("[0-9a-f]{64}").find(text)?.value
      if (hex != null) return hex
    }
    val digest = zipAsset.optString("digest").removePrefix("sha256:").trim().lowercase()
    if (Regex("[0-9a-f]{64}").matches(digest)) return digest
    throw IOException("No SHA-256 digest available for $ZIP_NAME (sidecar + API digest missing); refusing untrusted download")
  }

  private fun openAssetConnection(asset: JSONObject, token: String?): HttpURLConnection {
    // With a token use the API asset URL (works for private repos); the
    // redirect target is a signed URL and HttpURLConnection does not forward
    // the Authorization header across hosts by default.
    val urlString = if (!token.isNullOrBlank() && asset.optString("url").isNotBlank()) {
      asset.optString("url")
    } else {
      asset.optString("browser_download_url")
    }
    if (urlString.isBlank()) throw IOException("Asset has no download URL")
    val conn = (URL(urlString).openConnection() as HttpURLConnection).apply {
      connectTimeout = 15_000
      readTimeout = 120_000
      instanceFollowRedirects = true
      setRequestProperty("User-Agent", "OpenCodeStandalone-VirtualRuntime")
      if (!token.isNullOrBlank()) {
        setRequestProperty("Authorization", "Bearer $token")
        setRequestProperty("Accept", "application/octet-stream")
      }
    }
    val code = conn.responseCode
    if (code !in 200..299) {
      conn.disconnect()
      throw IOException("Asset download failed (HTTP $code)")
    }
    return conn
  }

  private fun downloadText(asset: JSONObject, token: String?): String {
    val conn = openAssetConnection(asset, token)
    return try {
      conn.inputStream.bufferedReader().use { it.readText() }
    } finally {
      conn.disconnect()
    }
  }

  /** Streams to disk computing SHA-256 in the same pass. Returns bytes+hex. */
  private fun downloadToFile(asset: JSONObject, token: String?, dest: File): Pair<Long, String> {
    val conn = openAssetConnection(asset, token)
    val digest = MessageDigest.getInstance("SHA-256")
    var bytes = 0L
    try {
      conn.inputStream.use { input ->
        FileOutputStream(dest).use { out ->
          val buffer = ByteArray(BUFFER)
          while (true) {
            val read = input.read(buffer)
            if (read < 0) break
            if (read == 0) continue
            digest.update(buffer, 0, read)
            out.write(buffer, 0, read)
            bytes += read
          }
        }
      }
    } finally {
      conn.disconnect()
    }
    return bytes to digest.digest().joinToString("") { "%02x".format(it) }
  }

  private fun extractZip(zipFile: File, destDir: File) {
    val destCanonical = destDir.canonicalPath
    ZipInputStream(FileInputStream(zipFile).buffered(BUFFER)).use { zip ->
      while (true) {
        val entry = zip.nextEntry ?: break
        val outFile = File(destDir, entry.name)
        // Zip-slip guard: every entry must stay inside the staging dir.
        if (!outFile.canonicalPath.startsWith(destCanonical + File.separator)) {
          throw IOException("Unsafe zip entry: ${entry.name}")
        }
        if (entry.isDirectory) {
          outFile.mkdirs()
        } else {
          outFile.parentFile?.mkdirs()
          FileOutputStream(outFile).use { out -> copyStream(zip, out) }
        }
        zip.closeEntry()
      }
    }
  }

  private fun verifyStaging(staging: File) {
    for (required in listOf("manifest.json", "tools/libfrida-gadget.so", "tools/frida-server", "scripts/dump-all.js")) {
      if (!File(staging, required).isFile) throw IOException("Missing required asset: $required")
    }
    val sums = File(staging, "SHA256SUMS")
    if (!sums.isFile) return
    for (rawLine in sums.readLines()) {
      val line = rawLine.trim()
      if (line.isEmpty() || line.startsWith("#")) continue
      val parts = line.split(Regex("\\s+"), limit = 2)
      if (parts.size != 2) continue
      val expected = parts[0].lowercase()
      val rel = parts[1].removePrefix("*")
      val file = File(staging, rel)
      if (!file.isFile) throw IOException("SHA256SUMS entry missing on disk: $rel")
      val actual = sha256Hex(file)
      if (!actual.equals(expected, ignoreCase = true)) {
        throw IOException("SHA-256 mismatch for $rel (expected $expected, got $actual)")
      }
    }
  }

  private fun sha256Hex(file: File): String {
    val digest = MessageDigest.getInstance("SHA-256")
    FileInputStream(file).use { input ->
      val buffer = ByteArray(BUFFER)
      while (true) {
        val read = input.read(buffer)
        if (read <= 0) break
        digest.update(buffer, 0, read)
      }
    }
    return digest.digest().joinToString("") { "%02x".format(it) }
  }

  private fun copyStream(input: InputStream, out: FileOutputStream) {
    val buffer = ByteArray(BUFFER)
    while (true) {
      val read = input.read(buffer)
      if (read < 0) break
      if (read == 0) continue
      out.write(buffer, 0, read)
    }
  }
}
