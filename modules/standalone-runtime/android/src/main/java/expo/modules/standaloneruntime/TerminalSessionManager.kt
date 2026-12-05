package expo.modules.standaloneruntime

import android.content.Context
import com.flyfishxu.kadb.shell.AdbShellPacket
import com.flyfishxu.kadb.shell.AdbShellStream
import java.io.File
import java.io.OutputStream
import java.util.UUID
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.Executors

object TerminalSessionManager {
  private interface SessionHandle {
    fun writeInput(data: String)
    fun close()
  }

  private val sessions = ConcurrentHashMap<String, SessionHandle>()
  private val pool = Executors.newCachedThreadPool()

  fun startSession(
    context: Context,
    useAdb: Boolean,
    workDir: String,
    onOutput: (sessionId: String, stream: String, data: String) -> Unit,
    onExit: (sessionId: String, exitCode: Int) -> Unit,
  ): String {
    val sessionId = UUID.randomUUID().toString().take(12)

    if (useAdb) {
      val stream: AdbShellStream = AdbShellManager.openShellStream()
      val handle = object : SessionHandle {
        override fun writeInput(data: String) {
          pool.execute {
            runCatching { stream.write(data) }
          }
        }
        override fun close() {
          runCatching { stream.close() }
        }
      }
      sessions[sessionId] = handle

      pool.execute {
        var exitCode = 0
        try {
          val initCmd = if (workDir.isNotBlank()) "cd '${workDir.replace("'", "")}' 2>/dev/null; id\n" else "id\n"
          stream.write(initCmd)
          while (true) {
            when (val pkt = stream.read()) {
              is AdbShellPacket.StdOut -> {
                val txt = String(pkt.payload, Charsets.UTF_8)
                if (txt.isNotEmpty()) onOutput(sessionId, "stdout", txt)
              }
              is AdbShellPacket.StdError -> {
                val txt = String(pkt.payload, Charsets.UTF_8)
                if (txt.isNotEmpty()) onOutput(sessionId, "stderr", txt)
              }
              is AdbShellPacket.Exit -> {
                exitCode = pkt.payload.firstOrNull()?.toInt() ?: 0
                break
              }
              else -> break
            }
          }
        } catch (t: Throwable) {
          onOutput(sessionId, "stderr", "\n[ADB stream closed: ${t.message ?: "disconnected"}]\n")
          exitCode = -1
        } finally {
          sessions.remove(sessionId)
          runCatching { stream.close() }
          onExit(sessionId, exitCode)
        }
      }
      return sessionId
    }

    // App Sandbox interactive /system/bin/sh session
    val dir = File(workDir.ifBlank { OpenCodeServerService.defaultWorkDir(context) }).apply {
      if (!exists()) mkdirs()
    }
    val homeDir = File(context.filesDir, "home").apply { mkdirs() }
    val localBinDir = File(homeDir, ".local/bin").apply { mkdirs() }
    val shinitFile = File(homeDir, ".shinit")

    val pb = ProcessBuilder("/system/bin/sh", "-i")
    pb.directory(dir)
    val env = pb.environment()
    env["HOME"] = homeDir.absolutePath
    env["ENV"] = shinitFile.absolutePath
    env["PAGER"] = "cat"
    env["GIT_PAGER"] = "cat"
    env["GIT_TERMINAL_PROMPT"] = "0"
    env["TERM"] = "dumb"
    env["PATH"] = "${localBinDir.absolutePath}:/data/local/tmp/re-tools/bin:${context.applicationInfo.nativeLibraryDir}:/system/bin:/system/xbin"

    val proc = pb.start()
    val stdin: OutputStream = proc.outputStream

    val handle = object : SessionHandle {
      override fun writeInput(data: String) {
        pool.execute {
          runCatching {
            stdin.write(data.toByteArray(Charsets.UTF_8))
            stdin.flush()
          }
        }
      }
      override fun close() {
        runCatching { stdin.close() }
        runCatching { proc.destroyForcibly() }
      }
    }
    sessions[sessionId] = handle

    pool.execute {
      val buf = ByteArray(4096)
      try {
        while (true) {
          val n = proc.inputStream.read(buf)
          if (n <= 0) break
          onOutput(sessionId, "stdout", String(buf, 0, n, Charsets.UTF_8))
        }
      } catch (_: Throwable) {}
    }

    pool.execute {
      val buf = ByteArray(4096)
      try {
        while (true) {
          val n = proc.errorStream.read(buf)
          if (n <= 0) break
          onOutput(sessionId, "stderr", String(buf, 0, n, Charsets.UTF_8))
        }
      } catch (_: Throwable) {}
    }

    pool.execute {
      val code = runCatching { proc.waitFor() }.getOrDefault(-1)
      sessions.remove(sessionId)
      onExit(sessionId, code)
    }

    return sessionId
  }

  fun sendInput(sessionId: String, data: String): Boolean {
    val h = sessions[sessionId] ?: return false
    h.writeInput(data)
    return true
  }

  fun stopSession(sessionId: String): Boolean {
    val h = sessions.remove(sessionId) ?: return false
    h.close()
    return true
  }
}
