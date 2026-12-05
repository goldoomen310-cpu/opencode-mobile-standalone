package expo.modules.standaloneruntime

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import org.json.JSONObject
import java.io.BufferedReader
import java.io.File
import java.io.InputStreamReader
import java.util.ArrayDeque
import java.util.concurrent.Executors

class OpenCodeServerService : Service() {

  companion object {
    const val ACTION_START = "expo.modules.standaloneruntime.START"
    const val ACTION_STOP = "expo.modules.standaloneruntime.STOP"
    const val EXTRA_PORT = "port"
    const val EXTRA_WORKDIR = "workDir"
    const val EXTRA_PROXY = "proxyUrl"
    const val EXTRA_USE_ADB = "useAdbShell"
    const val EXTRA_SERVER_PASSWORD = "serverPassword"

    private const val CHANNEL_ID = "opencode_local_server"
    private const val NOTIFICATION_ID = 40961
    private const val MAX_LOG_LINES = 500

    private val lock = Any()
    private val logs = ArrayDeque<String>(MAX_LOG_LINES)
    private val executor = Executors.newCachedThreadPool()

    @Volatile private var process: Process? = null
    @Volatile private var running = false
    @Volatile private var currentPort = 4096
    @Volatile private var currentWorkDir = ""
    @Volatile private var currentProxy: String? = null
    @Volatile private var currentPid: Int? = null
    @Volatile private var startedAt: Long? = null
    @Volatile private var lastError: String? = null
    @Volatile private var runningViaAdb = false

    fun findBinary(context: Context): File? {
      val nativeBinary = File(context.applicationInfo.nativeLibraryDir, "libopencode.so")
      if (nativeBinary.exists() && nativeBinary.canExecute()) {
        return nativeBinary
      }
      if (nativeBinary.exists()) {
        nativeBinary.setExecutable(true, false)
        if (nativeBinary.canExecute()) return nativeBinary
      }
      val localBinary = File(context.filesDir, "bin/opencode")
      if (localBinary.exists()) {
        localBinary.setExecutable(true, false)
        if (localBinary.canExecute()) return localBinary
      }
      return null
    }

    fun defaultWorkDir(context: Context): String {
      val dir = File(context.filesDir, "workspace")
      if (!dir.exists()) dir.mkdirs()
      return dir.absolutePath
    }

    fun appendLog(line: String) {
      synchronized(logs) {
        if (logs.size >= MAX_LOG_LINES) {
          logs.removeFirst()
        }
        logs.addLast(line)
      }
    }

    fun getLogs(limit: Int): List<String> {
      synchronized(logs) {
        val count = limit.coerceIn(1, MAX_LOG_LINES)
        return logs.toList().takeLast(count)
      }
    }

    fun getStatus(): Map<String, Any?> {
      val alive = if (runningViaAdb) {
        running && AdbShellManager.isConnected()
      } else {
        val p = process
        running && p != null && p.isAlive
      }
      if (!alive && running) {
        running = false
        currentPid = null
      }
      return mapOf(
        "running" to alive,
        "port" to currentPort,
        "pid" to currentPid,
        "workDir" to currentWorkDir,
        "proxyUrl" to currentProxy,
        "url" to if (alive) "http://127.0.0.1:$currentPort" else null,
        "startedAt" to startedAt,
        "lastError" to lastError
      )
    }

    fun stopServer(context: Context) {
      synchronized(lock) {
        if (runningViaAdb && AdbShellManager.isConnected()) {
          runCatching {
            AdbShellManager.execShell("pkill -f 'libopencode.so serve' || true")
          }
        }
        runCatching { process?.destroy() }
        runCatching { process?.destroyForcibly() }
        process = null
        running = false
        runningViaAdb = false
        currentPid = null
        startedAt = null
      }
      runCatching {
        context.stopService(Intent(context, OpenCodeServerService::class.java))
      }
    }
  }

  override fun onBind(intent: Intent?): IBinder? = null

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    if (intent?.action == ACTION_STOP) {
      stopSelf()
      return START_NOT_STICKY
    }

    ensureNotificationChannel()
    AdbShellBridgeServer.start()
    val notification = buildNotification(intent?.getIntExtra(EXTRA_PORT, 4096) ?: 4096)
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
      startForeground(NOTIFICATION_ID, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)
    } else {
      startForeground(NOTIFICATION_ID, notification)
    }

    val port = intent?.getIntExtra(EXTRA_PORT, 4096) ?: 4096
    val workDir = intent?.getStringExtra(EXTRA_WORKDIR)?.takeIf { it.isNotBlank() }
      ?: defaultWorkDir(this)
    val proxyUrl = intent?.getStringExtra(EXTRA_PROXY)?.takeIf { it.isNotBlank() }
    val useAdb = intent?.getBooleanExtra(EXTRA_USE_ADB, false) ?: false
    val serverPassword = intent?.getStringExtra(EXTRA_SERVER_PASSWORD)?.takeIf { it.isNotBlank() }

    executor.execute {
      launchProcess(port, workDir, proxyUrl, useAdb, serverPassword)
    }

    return START_STICKY
  }


  private fun writeAgentInstructions(homeDir: File, configDir: File, workFile: File) {
    val localBinDir = File(homeDir, ".local/bin").apply { mkdirs() }
    val adbScript = File(homeDir, "adb-shell.sh")
    val shinitFile = File(homeDir, ".shinit")
    val d = '$'
    shinitFile.writeText(
      """export PATH="${localBinDir.absolutePath}:/data/local/tmp/re-tools/bin:${d}PATH"
export PAGER=cat
export GIT_PAGER=cat
export GIT_TERMINAL_PROMPT=0
alias ll='ls -la'
adbsh() { /system/bin/sh "${adbScript.absolutePath}" "${d}*"; }
""".trimIndent()
    )
    runCatching {
      val sdcardLink = File(homeDir, "sdcard")
      if (!sdcardLink.exists()) {
        Runtime.getRuntime().exec(arrayOf("ln", "-s", "/sdcard", sdcardLink.absolutePath)).waitFor()
      }
    }
    adbScript.writeText(
      """#!/system/bin/sh
CMD="${d}*"
if command -v curl >/dev/null 2>&1; then
  curl -s -X POST http://127.0.0.1:4097/exec-raw -H "Content-Type: text/plain" --data-binary "${d}CMD"
else
  LEN=${d}(printf '%s' "${d}CMD" | wc -c)
  printf 'POST /exec-raw HTTP/1.1\r\nHost: 127.0.0.1:4097\r\nContent-Type: text/plain\r\nContent-Length: %s\r\nConnection: close\r\n\r\n%s' "${d}LEN" "${d}CMD" | toybox nc 127.0.0.1 4097 | sed '1,/^\r$/d'
fi
""".trimIndent()
    )

    val globalOpenCodeDir = File(configDir, "opencode").apply { mkdirs() }

    // Register android_device MCP server in ~/.config/opencode/opencode.json
    val configFile = File(globalOpenCodeDir, "opencode.json")
    val rootJson = runCatching {
      if (configFile.exists()) JSONObject(configFile.readText()) else JSONObject()
    }.getOrDefault(JSONObject())
    val mcpObj = rootJson.optJSONObject("mcp") ?: JSONObject()
    if (!mcpObj.has("android_device")) {
      mcpObj.put(
        "android_device",
        JSONObject()
          .put("type", "remote")
          .put("url", "http://127.0.0.1:4097/mcp")
          .put("enabled", true)
      )
      rootJson.put("mcp", mcpObj)
      configFile.writeText(rootJson.toString(2))
    }

    // Seed built-in Skill for Android Device Shell & Workspace workflows
    val skillDir = File(globalOpenCodeDir, "skills/android-device-shell").apply { mkdirs() }
    val skillFile = File(skillDir, "SKILL.md")
    if (!skillFile.exists()) {
      skillFile.writeText(
        """---
name: android-device-shell
description: Access Android /sdcard, /sdcard/Android/data, package manager, and device-wide files via the built-in Device Shell MCP tools (uid 2000).
---
# Android Device Shell (uid 2000)
- Prefer the `android_device` MCP tools (`device_status`, `device_shell`, `device_list_dir`, `device_read_file`, `device_write_file`) whenever available.
- Fallback via bash: `adbsh "<command>"` or `/system/bin/sh ${adbScript.absolutePath} "<command>"`.
- For normal project files and git repos, work directly inside `${workFile.absolutePath}` (`files/workspace`).
""".trimIndent()
      )
    }

    val agentsMd = """# OpenCode Standalone Android Environment

You are running directly on an Android device inside **OpenCode Standalone**.

## Built-in Device Shell (Wireless ADB · uid 2000)
This app provides a built-in privileged **Device Shell** via the `android_device` MCP server (`http://127.0.0.1:4097/mcp`) and `/exec-raw` bridge:
- **MCP tools (preferred):** `device_status`, `device_shell`, `device_list_dir`, `device_read_file`, `device_write_file`.
- **Shell fallback:** `adbsh "<cmd>"` or `/system/bin/sh ${adbScript.absolutePath} "<cmd>"` (or `curl -s http://127.0.0.1:4097/status`).

Always check `device_status` or `127.0.0.1:4097/status` before saying you lack access to `/sdcard`, `/sdcard/Android/data`, `/storage/emulated/0/Android/data`, `/data/local/tmp`, `pm`, `am`, `dumpsys`, `settings`, or `logcat`.

## Desktop-like Workspace & Shell Ergonomics
- Project workspace: `${workFile.absolutePath}` (full read/write/edit/git access).
- `ENV` (`~/.shinit`), `PAGER=cat`, `GIT_PAGER=cat`, `GIT_TERMINAL_PROMPT=0`, and `PATH` (`~/.local/bin:/data/local/tmp/re-tools/bin:...`) are preconfigured so tools never hang on interactive pagers or prompts.
- Batch related checks into one shell command instead of multiple round-trips.
""".trimIndent()

    File(globalOpenCodeDir, "AGENTS.md").writeText(agentsMd)
    File(workFile, "AGENTS.md").writeText(agentsMd)
  }

  private fun launchProcess(port: Int, workDir: String, proxyUrl: String?, useAdb: Boolean, serverPassword: String?) {
    synchronized(lock) {
      runCatching { process?.destroyForcibly() }
      process = null
      running = false
      lastError = null

      val binary = findBinary(this)
      if (binary == null) {
        lastError = "Embedded opencode binary (libopencode.so) not found in ${applicationInfo.nativeLibraryDir}"
        appendLog("[error] $lastError")
        stopSelf()
        return
      }

      val workFile = File(workDir)
      if (!workFile.exists()) workFile.mkdirs()

      val homeDir = File(filesDir, "home").apply { mkdirs() }
      val configDir = File(homeDir, ".config").apply { mkdirs() }
      val dataDir = File(homeDir, ".local/share").apply { mkdirs() }
      val tmpDir = File(cacheDir, "tmp").apply { mkdirs() }
      writeAgentInstructions(homeDir, configDir, workFile)

      currentPort = port
      currentWorkDir = workDir
      currentProxy = proxyUrl

      if (useAdb && AdbShellManager.isConnected()) {
        try {
          val proxyPrefix = if (!proxyUrl.isNullOrBlank()) {
            "HTTP_PROXY='${proxyUrl.replace("'", "")}' HTTPS_PROXY='${proxyUrl.replace("'", "")}' "
          } else ""
          val shellCmd = "cd '${workDir.replace("'", "")}' && " +
            "HOME='${homeDir.absolutePath}' XDG_CONFIG_HOME='${configDir.absolutePath}' " +
            "XDG_DATA_HOME='${dataDir.absolutePath}' TMPDIR='${tmpDir.absolutePath}' " +
            proxyPrefix +
            (if (!serverPassword.isNullOrBlank()) "OPENCODE_SERVER_USERNAME=opencode OPENCODE_SERVER_PASSWORD='${serverPassword.replace("'", "")}' " else "") +
            "nohup '${binary.absolutePath}' serve --hostname 127.0.0.1 --port $port >/data/local/tmp/opencode-serve.log 2>&1 </dev/null & echo \$!"
          val res = AdbShellManager.execShell(shellCmd)
          val pidVal = res["stdout"]?.toString()?.trim()?.toIntOrNull()
          runningViaAdb = true
          running = true
          currentPid = pidVal
          startedAt = System.currentTimeMillis()
          appendLog("[adb-shell] Started opencode serve on 127.0.0.1:$port (pid=$pidVal, uid=2000)")
          return
        } catch (t: Throwable) {
          lastError = "ADB shell launch failed, falling back to app sandbox: ${t.message}"
          appendLog("[warn] $lastError")
        }
      }

      try {
        val pb = ProcessBuilder(
          binary.absolutePath,
          "serve",
          "--hostname",
          "127.0.0.1",
          "--port",
          port.toString()
        )
        pb.directory(workFile)
        pb.redirectErrorStream(true)
        val env = pb.environment()
        val localBinDir = File(homeDir, ".local/bin").apply { mkdirs() }
        val shinitFile = File(homeDir, ".shinit")
        env["HOME"] = homeDir.absolutePath
        env["XDG_CONFIG_HOME"] = configDir.absolutePath
        env["XDG_DATA_HOME"] = dataDir.absolutePath
        env["TMPDIR"] = tmpDir.absolutePath
        env["ENV"] = shinitFile.absolutePath
        env["PAGER"] = "cat"
        env["GIT_PAGER"] = "cat"
        env["GIT_TERMINAL_PROMPT"] = "0"
        env["PATH"] = "${localBinDir.absolutePath}:/data/local/tmp/re-tools/bin:${applicationInfo.nativeLibraryDir}:/system/bin:/system/xbin"
        env["TERM"] = "xterm-256color"
        if (!serverPassword.isNullOrBlank()) {
          env["OPENCODE_SERVER_USERNAME"] = "opencode"
          env["OPENCODE_SERVER_PASSWORD"] = serverPassword
        }
        if (!proxyUrl.isNullOrBlank()) {
          env["HTTP_PROXY"] = proxyUrl
          env["HTTPS_PROXY"] = proxyUrl
          env["http_proxy"] = proxyUrl
          env["https_proxy"] = proxyUrl
        }

        val proc = pb.start()
        process = proc
        runningViaAdb = false
        running = true
        startedAt = System.currentTimeMillis()
        currentPid = runCatching {
          val f = proc.javaClass.getDeclaredField("pid")
          f.isAccessible = true
          f.getInt(proc)
        }.getOrNull()

        appendLog("[local] Started opencode serve on 127.0.0.1:$port (workDir=$workDir)")

        executor.execute {
          try {
            BufferedReader(InputStreamReader(proc.inputStream)).use { reader ->
              var line: String?
              while (reader.readLine().also { line = it } != null) {
                line?.let { appendLog(it) }
              }
            }
          } catch (_: Throwable) {
          } finally {
            val code = runCatching { proc.waitFor() }.getOrNull()
            appendLog("[local] opencode serve exited (code=$code)")
            if (process === proc) {
              running = false
              currentPid = null
            }
          }
        }
      } catch (t: Throwable) {
        lastError = t.message ?: t.javaClass.simpleName
        running = false
        appendLog("[error] Failed to start opencode serve: $lastError")
        stopSelf()
      }
    }
  }

  override fun onDestroy() {
    super.onDestroy()
    AdbShellBridgeServer.stop()
    runCatching { process?.destroyForcibly() }
    process = null
    running = false
    currentPid = null
  }

  private fun ensureNotificationChannel() {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      val manager = getSystemService(NotificationManager::class.java)
      val channel = NotificationChannel(
        CHANNEL_ID,
        "OpenCode Local Server",
        NotificationManager.IMPORTANCE_LOW
      )
      manager.createNotificationChannel(channel)
    }
  }

  private fun buildNotification(port: Int): Notification {
    val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      Notification.Builder(this, CHANNEL_ID)
    } else {
      @Suppress("DEPRECATION")
      Notification.Builder(this)
    }
    return builder
      .setContentTitle("OpenCode Standalone Server")
      .setContentText("Running locally on 127.0.0.1:$port")
      .setSmallIcon(android.R.drawable.stat_notify_sync)
      .setOngoing(true)
      .build()
  }
}
