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
    AdbShellBridgeServer.start(this)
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
    val shizukuScript = File(homeDir, "shizuku.sh")
    val shinitFile = File(homeDir, ".shinit")
    val d = '$'
    shinitFile.writeText(
      """export PATH="${localBinDir.absolutePath}:/data/local/tmp/re-tools/bin:${d}PATH"
export PAGER=cat
export GIT_PAGER=cat
export GIT_TERMINAL_PROMPT=0
alias ll='ls -la'
shizuku() { /system/bin/sh "${shizukuScript.absolutePath}" "${d}*"; }
""".trimIndent()
    )
    runCatching {
      val sdcardLink = File(homeDir, "sdcard")
      if (!sdcardLink.exists()) {
        Runtime.getRuntime().exec(arrayOf("ln", "-s", "/sdcard", sdcardLink.absolutePath)).waitFor()
      }
    }
    shizukuScript.writeText(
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

    val agentsMd = """# OpenCode Standalone Android Environment

You are running directly on an Android device inside **OpenCode Standalone**.

## Built-in Shizuku-style ADB Shell (uid 2000)
This app includes a built-in privileged ADB shell bridge at `http://127.0.0.1:4097` (running as `uid=2000(shell)` when Wireless Debugging is paired).
- **Check status:** `/system/bin/sh ${shizukuScript.absolutePath}` or `curl -s http://127.0.0.1:4097/status` (or `printf 'GET /status HTTP/1.1\r\nHost: 127.0.0.1:4097\r\nConnection: close\r\n\r\n' | toybox nc 127.0.0.1 4097`)
- **Run privileged commands (uid 2000):**
  `/system/bin/sh ${shizukuScript.absolutePath} "ls -la /sdcard/Android/data"`
  or
  `curl -s -X POST http://127.0.0.1:4097/exec -H "Content-Type: text/plain" --data-binary "ls -la /sdcard/Android/data"`

Efficiency: `/system/bin/sh ${shizukuScript.absolutePath}` returns clean raw stdout/stderr directly from `/exec-raw` with auto-reconnect. Batch related checks into a single shell command (e.g. `id; ls -la /sdcard/Android/data`) instead of multiple round-trips.

Use this bridge whenever you need to access `/sdcard`, `/sdcard/Android/data`, `/storage/emulated/0/Android/data`, `/data/local/tmp`, or run `pm`, `am`, `dumpsys`, `settings`, or `logcat`. Always check `/status` or run the bridge before saying you lack access.

## Built-in Reverse-Engineering Tools (JADX / apktool / Python / gh)
This APK bundles `assets/re-tools.tar.gz`: a lean Alpine ARM64 PRoot guest (OpenJDK 17 headless, JADX, apktool, Python 3, git, GitHub CLI, curl, ripgrep, jq) built by GitHub Actions. Android allows executing tools from `/data/local/tmp` (via the uid=2000 bridge), not from app data or `/sdcard`, so install once with:
- `/system/bin/sh ${shizukuScript.absolutePath} "unzip -p ${d}(pm path cc.agentlabs.opencode | head -n 1 | sed 's/^package://') assets/re-tools-install.sh > /data/local/tmp/install-re-tools.sh && chmod +x /data/local/tmp/install-re-tools.sh && /data/local/tmp/install-re-tools.sh"`
Then run tools as uid 2000: `/data/local/tmp/re-tools/bin/jadx -d <outdir> <apk>` (copy APKs to `/data/local/tmp` first; the guest sees it at `/host_tmp` and `/sdcard` at `/host_sdcard`), `/data/local/tmp/re-tools/bin/apktool d <apk> -o <dir>`, `/data/local/tmp/re-tools/bin/python3 ...`, `/data/local/tmp/re-tools/bin/gh ...`, and `/data/local/tmp/re-tools/bin/re-guest '<guest command>'` for guest commands such as `apk add --no-cache <pkg>` or `pip3 install <pkg>`.
Efficiency: installation is one-time and idempotent (exits immediately if already installed; `RE_FORCE=1` reinstalls). For long decompiles, run detached via the bridge (`setsid <cmd> > /data/local/tmp/<tool>.log 2>&1 < /dev/null &`) and poll the log instead of blocking a tool call, and page large outputs with `sed -n '<a>,<b>p'` rather than dumping whole files.

## Live Dump (Virtual Sandbox) + Downloadable Decompile Assets
This APK embeds **no** Frida binaries. Optional decompile assets (Frida Gadget, frida-server, dump scripts) are downloaded on demand from this repo's `live-dump-assets` GitHub release (Settings -> Standalone & Shizuku -> Live Dump -> Download Decompile Assets; the repo is private, so a session-only GitHub token may be required) and installed, SHA-256-verified, at `/sdcard/Android/data/cc.agentlabs.opencode/files/live-dump-assets/` (guest: `/host_sdcard/Android/data/cc.agentlabs.opencode/files/live-dump-assets/`).
Live dumps (in-process sandbox loader: target Application runs under a virtual Context; decrypted DEX + extracted libs + loaded native ranges are harvested) land at `/sdcard/Android/data/cc.agentlabs.opencode/files/live-dumps/<package>-<stamp>/` with a `manifest.json`. Prefer `dex/runtime/` DEX over static `classes*.dex`, then decompile with the re-tools JADX above (bridge `cp` the dump dir to `/data/local/tmp` first if the guest must read it). Do **not** try Frida/JDWP/ptrace attach from the shell against a non-debuggable installed game: Android blocks it (verified: maps/mem read, `run-as`, and `am dumpheap` all deny). Frida Gadget repack (`scripts/live-dump/repack-gadget.sh`) is the fallback for offline targets; it needs ARM64 `aapt2` for `apktool b`. See `scripts/live-dump/README.md` in the repo for limits (no activity virtualization yet, repack signature caveats).

## VM Control + Efficient Command Execution (agent)
Control the sandbox/target through the bridge HTTP control plane on `http://127.0.0.1:4097` (JSON bodies; `package` = target package):
- `GET /vm/status?package=<pkg>` — latest dump dir + workdir + ADB state
- `GET /vm/files?package=<pkg>&path=virtual-data&limit=200` — capped recursive listing (path-traversal guarded)
- `GET /vm/file?package=<pkg>&path=virtual-data/<file>&maxBytes=262144` — capped read (text, or base64 for binary)
- `POST /vm/exec` `{"package":"<pkg>","command":"ls -la","timeoutSec":20}` — runs inside the sandbox workdir with cleared env, concurrent capped output, hard timeout (max 25s over HTTP). For longer work, redirect to a file in the sandbox and page it with `/vm/file`.
- `POST /vm/launch` / `POST /vm/stop` `{"package":"<pkg>"}` — bring the real target to the foreground / force-stop it via the shell bridge.
- `POST /vm/screenshot` `{"package":"<pkg>"}` — screencaps the current screen via the shell (app-uid screencap is denied by Android) and pulls the PNG into `live-dumps/<pkg>-screenshots/`; read that image path with your file tools to see the VM/target.
- `POST /vm/clear` `{"package":"<pkg>"}` — wipes the sandbox workdir contents.
Efficiency on this host: every bridge exec opens a fresh ADB shell channel, so **batch** related checks into ONE compound command (`cd <dir>; cmd1; cmd2`) per step, keep output small (redirect to a file and page it), put an internal `timeout <n>` on anything that can hang, and run anything over ~25s detached (`setsid <cmd> > /data/local/tmp/x.log 2>&1 < /dev/null &`, then poll the log) — the bridge socket times out at 30s. Never run pagers/interactive prompts (`PAGER=cat` is preset). The same rules apply to `shizuku.sh "..."` calls.

## Desktop-like Shell Ergonomics
- `ENV` (`~/.shinit`), `PAGER=cat`, `GIT_TERMINAL_PROMPT=0`, and `PATH` (`~/.local/bin:/data/local/tmp/re-tools/bin:...`) are preconfigured so tools never hang on interactive pagers or prompts.
- Use `shizuku "<cmd>"` (or `/system/bin/sh ${shizukuScript.absolutePath} "<cmd>"`) for uid-2000 commands, and `~/sdcard` for shared storage.

Known limit: `apktool b` (rebuild) needs an ARM64 `aapt2`, which upstream apktool does not bundle for Linux ARM64; on-device decode with JADX/apktool works fully, rebuild in CI/desktop.
""".trimIndent()

    val globalOpenCodeDir = File(configDir, "opencode").apply { mkdirs() }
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
