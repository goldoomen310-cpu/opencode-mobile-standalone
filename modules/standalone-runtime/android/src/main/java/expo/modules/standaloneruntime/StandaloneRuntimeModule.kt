package expo.modules.standaloneruntime

import android.content.Intent
import android.os.Build
import android.provider.Settings
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import java.io.File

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
      Thread.sleep(600)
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
        val stdout = proc.inputStream.bufferedReader().readText()
        val stderr = proc.errorStream.bufferedReader().readText()
        val exitCode = proc.waitFor()
        mapOf(
          "exitCode" to exitCode,
          "stdout" to stdout,
          "stderr" to stderr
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
  }
}
