package expo.modules.standaloneruntime

import android.content.Intent
import android.os.Build
import android.provider.Settings
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import java.io.File
import java.io.InputStream
import java.util.concurrent.TimeUnit

class StandaloneRuntimeModule : Module() {
  override fun definition() = ModuleDefinition {
    Name("StandaloneRuntime")

    AsyncFunction("getRuntimeInfo") {
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      val binary = OpenCodeServerService.findBinary(context)
      mapOf(
        "binaryFound" to (binary != null),
        "binaryPath" to binary?.absolutePath,
        "nativeLibDir" to context.applicationInfo.nativeLibraryDir,
        "workspaceDir" to OpenCodeServerService.defaultWorkDir(context),
        "arch" to (Build.SUPPORTED_ABIS.firstOrNull() ?: "unknown"),
        "sdkInt" to Build.VERSION.SDK_INT
      )
    }

    AsyncFunction("startLocalServer") { port: Int, workDir: String, proxyUrl: String?, useAdbShell: Boolean, serverPassword: String? ->
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      val intent = Intent(context, OpenCodeServerService::class.java).apply {
        action = OpenCodeServerService.ACTION_START
        putExtra(OpenCodeServerService.EXTRA_PORT, port)
        putExtra(OpenCodeServerService.EXTRA_WORKDIR, workDir)
        putExtra(OpenCodeServerService.EXTRA_PROXY, proxyUrl)
        putExtra(OpenCodeServerService.EXTRA_USE_ADB, useAdbShell)
        putExtra(OpenCodeServerService.EXTRA_SERVER_PASSWORD, serverPassword)
      }
      try {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
          context.startForegroundService(intent)
        } else {
          context.startService(intent)
        }
      } catch (t: Throwable) {
        OpenCodeServerService.appendLog("[error] startForegroundService failed: ${t.message}")
      }
      OpenCodeServerService.getStatus()
    }

    AsyncFunction("stopLocalServer") {
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      OpenCodeServerService.stopServer(context)
      OpenCodeServerService.getStatus()
    }

    AsyncFunction("getServerStatus") {
      OpenCodeServerService.getStatus()
    }

    AsyncFunction("getServerLogs") { limit: Int ->
      OpenCodeServerService.getLogs(limit)
    }

    AsyncFunction("execCommand") { command: String, workDir: String, useAdb: Boolean ->
      runBlocking(Dispatchers.IO) {
        if (useAdb) {
          val cmd = if (workDir.isNotBlank()) "cd '${workDir.replace("'", "")}' && $command" else command
          return@runBlocking AdbShellManager.execShell(cmd)
        }
        val context = appContext.reactContext
          ?: throw IllegalStateException("React context unavailable")
        val dir = File(workDir.ifBlank { OpenCodeServerService.defaultWorkDir(context) }).apply {
          if (!exists()) mkdirs()
        }
        val pb = ProcessBuilder("/system/bin/sh", "-c", command)
        pb.directory(dir)
        val env = pb.environment()
        env["HOME"] = File(context.filesDir, "home").apply { mkdirs() }.absolutePath
        env["PATH"] = "${context.applicationInfo.nativeLibraryDir}:/system/bin:/system/xbin"
        val proc = pb.start()
        // Optimized local exec: drain both pipes concurrently (the previous
        // sequential readText() could deadlock once a pipe buffer filled),
        // cap retained output, and enforce a hard timeout instead of
        // hanging forever on a stuck command.
        val outBuilder = StringBuilder()
        val errBuilder = StringBuilder()
        fun drain(input: InputStream, builder: StringBuilder): Thread {
          val thread = Thread {
            try {
              input.bufferedReader().forEachLine { line ->
                synchronized(builder) {
                  if (builder.length < 512 * 1024) builder.append(line, 0, minOf(512 * 1024 - builder.length, line.length)).append('\n')
                }
              }
            } catch (_: Throwable) {
              // Stream closed when the process exits/is killed.
            }
          }
          thread.isDaemon = true
          thread.start()
          return thread
        }
        val outThread = drain(proc.inputStream, outBuilder)
        val errThread = drain(proc.errorStream, errBuilder)
        val finished = proc.waitFor(120, TimeUnit.SECONDS)
        if (!finished) {
          proc.destroyForcibly()
          proc.waitFor(2, TimeUnit.SECONDS)
        }
        outThread.join(2_000)
        errThread.join(2_000)
        if (!finished) {
          synchronized(errBuilder) { errBuilder.append("[timed out after 120s; process killed]\n") }
        }
        mapOf(
          "exitCode" to if (finished) proc.exitValue() else -1,
          "stdout" to synchronized(outBuilder) { outBuilder.toString() },
          "stderr" to synchronized(errBuilder) { errBuilder.toString() }
        )
      }
    }

    AsyncFunction("startAdbDiscovery") {
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      AdbShellManager.startDiscovery(context, withNotification = false)
    }

    AsyncFunction("startAdbPairingNotification") {
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      AdbShellManager.startDiscovery(context, withNotification = true)
    }

    AsyncFunction("stopAdbPairingNotification") {
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      AdbPairingNotification.cancel(context)
      AdbShellManager.stopDiscovery()
    }

    AsyncFunction("openDeveloperSettings") {
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      val devIntent = Intent(Settings.ACTION_APPLICATION_DEVELOPMENT_SETTINGS).apply {
        addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
      }
      try {
        context.startActivity(devIntent)
        true
      } catch (_: Throwable) {
        val fallback = Intent(Settings.ACTION_SETTINGS).apply {
          addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        context.startActivity(fallback)
        false
      }
    }

    AsyncFunction("stopAdbDiscovery") {
      AdbShellManager.stopDiscovery()
    }

    AsyncFunction("getAdbDiscoveryState") {
      AdbShellManager.getDiscoveryState()
    }

    AsyncFunction("pairAdb") { host: String, port: Int, pairingCode: String ->
      runBlocking(Dispatchers.IO) {
        AdbShellManager.pair(host, port, pairingCode)
      }
    }

    AsyncFunction("connectAdb") { host: String, port: Int ->
      runBlocking(Dispatchers.IO) {
        AdbShellManager.connect(host, port)
      }
    }

    AsyncFunction("disconnectAdb") {
      AdbShellManager.disconnect()
    }

    AsyncFunction("getAdbStatus") {
      AdbShellManager.getStatus()
    }

    AsyncFunction("pushFileAdb") { localPath: String, remotePath: String ->
      runBlocking(Dispatchers.IO) {
        AdbShellManager.pushFile(localPath, remotePath)
      }
    }

    AsyncFunction("pullFileAdb") { remotePath: String, localPath: String ->
      runBlocking(Dispatchers.IO) {
        AdbShellManager.pullFile(remotePath, localPath)
      }
    }

    AsyncFunction("getSandboxStatus") { packageName: String ->
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      runBlocking(Dispatchers.IO) {
        SandboxControl.status(context, packageName.trim())
      }
    }

    AsyncFunction("listSandboxFiles") { packageName: String, subpath: String, limit: Int ->
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      runBlocking(Dispatchers.IO) {
        SandboxControl.listFiles(context, packageName.trim(), subpath, limit)
      }
    }

    AsyncFunction("readSandboxFile") { packageName: String, subpath: String, maxBytes: Int ->
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      runBlocking(Dispatchers.IO) {
        SandboxControl.readFile(context, packageName.trim(), subpath, maxBytes)
      }
    }

    AsyncFunction("execSandboxCommand") { packageName: String, command: String, timeoutSec: Int ->
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      runBlocking(Dispatchers.IO) {
        SandboxControl.exec(context, packageName.trim(), command, timeoutSec)
      }
    }

    AsyncFunction("launchSandboxApp") { packageName: String ->
      runBlocking(Dispatchers.IO) {
        SandboxControl.launchApp(packageName.trim())
      }
    }

    AsyncFunction("stopSandboxApp") { packageName: String ->
      runBlocking(Dispatchers.IO) {
        SandboxControl.stopApp(packageName.trim())
      }
    }

    AsyncFunction("captureSandboxScreenshot") { packageName: String ->
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      runBlocking(Dispatchers.IO) {
        SandboxControl.screenshot(context, packageName.trim())
      }
    }

    AsyncFunction("clearSandboxData") { packageName: String ->
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      runBlocking(Dispatchers.IO) {
        SandboxControl.clearWorkDir(context, packageName.trim())
      }
    }
  }
}
