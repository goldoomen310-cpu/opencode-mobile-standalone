package expo.modules.standaloneruntime

import android.content.Intent
import android.os.Build
import android.provider.Settings
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import java.io.File
import org.json.JSONArray
import org.json.JSONObject

class StandaloneRuntimeModule : Module() {
  override fun definition() = ModuleDefinition {
    Name("StandaloneRuntime")

    Events("onTerminalOutput", "onTerminalExit")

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
      appContext.reactContext?.let { AdbShellManager.ensureCertLoaded(it) }
      runBlocking(Dispatchers.IO) {
        AdbShellManager.pair(host, port, pairingCode)
      }
    }

    AsyncFunction("connectAdb") { host: String, port: Int ->
      appContext.reactContext?.let { AdbShellManager.ensureCertLoaded(it) }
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


    AsyncFunction("getMcpsAndSkills") {
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      val configDir = File(context.filesDir, "home/.config/opencode").apply { mkdirs() }
      val configFile = File(configDir, "opencode.json")
      val mcpsList = mutableListOf<Map<String, Any?>>()
      if (configFile.exists()) {
        runCatching {
          val root = JSONObject(configFile.readText())
          val mcp = root.optJSONObject("mcp")
          if (mcp != null) {
            val keys = mcp.keys()
            while (keys.hasNext()) {
              val name = keys.next()
              val entry = mcp.optJSONObject(name) ?: continue
              val type = entry.optString("type", "remote")
              val target = if (type == "remote") {
                entry.optString("url", "")
              } else {
                val arr = entry.optJSONArray("command")
                if (arr != null) (0 until arr.length()).joinToString(" ") { arr.optString(it) } else ""
              }
              mcpsList.add(
                mapOf(
                  "name" to name,
                  "type" to type,
                  "target" to target,
                  "enabled" to entry.optBoolean("enabled", true)
                )
              )
            }
          }
        }
      }

      val skillsDir = File(configDir, "skills").apply { mkdirs() }
      val skillsList = mutableListOf<Map<String, Any>>()
      skillsDir.listFiles()?.filter { it.isDirectory }?.sortedBy { it.name }?.forEach { dir ->
        val skillFile = File(dir, "SKILL.md")
        if (skillFile.exists()) {
          skillsList.add(
            mapOf(
              "name" to dir.name,
              "content" to skillFile.readText()
            )
          )
        }
      }

      mapOf("mcps" to mcpsList, "skills" to skillsList)
    }

    AsyncFunction("saveMcpConfig") { name: String, type: String, target: String, enabled: Boolean ->
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      val cleanName = name.trim()
      require(cleanName.isNotEmpty()) { "MCP name cannot be empty" }
      val configDir = File(context.filesDir, "home/.config/opencode").apply { mkdirs() }
      val configFile = File(configDir, "opencode.json")
      val root = runCatching {
        if (configFile.exists()) JSONObject(configFile.readText()) else JSONObject()
      }.getOrDefault(JSONObject())
      val mcp = root.optJSONObject("mcp") ?: JSONObject()
      val entry = JSONObject().put("type", type).put("enabled", enabled)
      if (type == "remote") {
        entry.put("url", target.trim())
      } else {
        val parts = target.trim().split(Regex("\\s+")).filter { it.isNotEmpty() }
        entry.put("command", JSONArray(parts))
      }
      mcp.put(cleanName, entry)
      root.put("mcp", mcp)
      configFile.writeText(root.toString(2))
      true
    }

    AsyncFunction("deleteMcpConfig") { name: String ->
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      val configFile = File(context.filesDir, "home/.config/opencode/opencode.json")
      if (configFile.exists()) {
        val root = JSONObject(configFile.readText())
        val mcp = root.optJSONObject("mcp")
        mcp?.remove(name.trim())
        configFile.writeText(root.toString(2))
      }
      true
    }

    AsyncFunction("saveSkill") { name: String, content: String ->
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      val safeName = name.trim().replace(Regex("[^a-zA-Z0-9._-]"), "-")
      require(safeName.isNotEmpty()) { "Skill name cannot be empty" }
      val skillDir = File(context.filesDir, "home/.config/opencode/skills/$safeName").apply { mkdirs() }
      File(skillDir, "SKILL.md").writeText(content)
      true
    }

    AsyncFunction("deleteSkill") { name: String ->
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      val safeName = name.trim().replace(Regex("[^a-zA-Z0-9._-]"), "-")
      val skillDir = File(context.filesDir, "home/.config/opencode/skills/$safeName")
      skillDir.deleteRecursively()
      true
    }


    AsyncFunction("startTerminalSession") { useAdb: Boolean, workDir: String ->
      val context = appContext.reactContext
        ?: throw IllegalStateException("React context unavailable")
      runBlocking(Dispatchers.IO) {
        TerminalSessionManager.startSession(
          context = context,
          useAdb = useAdb,
          workDir = workDir,
          onOutput = { sessionId, stream, data ->
            sendEvent("onTerminalOutput", mapOf("sessionId" to sessionId, "stream" to stream, "data" to data))
          },
          onExit = { sessionId, exitCode ->
            sendEvent("onTerminalExit", mapOf("sessionId" to sessionId, "exitCode" to exitCode))
          }
        )
      }
    }

    AsyncFunction("sendTerminalInput") { sessionId: String, data: String ->
      TerminalSessionManager.sendInput(sessionId, data)
    }

    AsyncFunction("stopTerminalSession") { sessionId: String ->
      TerminalSessionManager.stopSession(sessionId)
    }

    AsyncFunction("pullFileAdb") { remotePath: String, localPath: String ->
      runBlocking(Dispatchers.IO) {
        AdbShellManager.pullFile(remotePath, localPath)
      }
    }
  }
}
