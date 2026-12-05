package expo.modules.standaloneruntime

import android.util.Base64
import org.json.JSONArray
import org.json.JSONObject
import java.io.BufferedInputStream
import java.io.ByteArrayOutputStream
import java.net.InetAddress
import java.net.ServerSocket
import java.net.Socket
import java.util.concurrent.Executors

object AdbShellBridgeServer {
  const val BRIDGE_PORT = 4097

  @Volatile private var serverSocket: ServerSocket? = null
  @Volatile private var running = false
  private val pool = Executors.newCachedThreadPool()

  fun start() {
    if (running) return
    running = true
    pool.execute {
      try {
        val ss = ServerSocket(BRIDGE_PORT, 32, InetAddress.getByName("127.0.0.1"))
        serverSocket = ss
        while (running && !ss.isClosed) {
          val client = try {
            ss.accept()
          } catch (_: Throwable) {
            break
          }
          pool.execute { handleClient(client) }
        }
      } catch (_: Throwable) {
        running = false
      }
    }
  }

  fun stop() {
    running = false
    runCatching { serverSocket?.close() }
    serverSocket = null
  }

  private fun handleClient(socket: Socket) {
    socket.use { s ->
      s.tcpNoDelay = true
      s.soTimeout = 30_000
      val input = BufferedInputStream(s.getInputStream())
      val headerBytes = ByteArrayOutputStream()
      var prev = 0
      var curr: Int
      var crlfCount = 0
      while (input.read().also { curr = it } != -1) {
        headerBytes.write(curr)
        if (prev == '\r'.code && curr == '\n'.code) {
          crlfCount++
          if (crlfCount == 2) break
        } else if (curr != '\r'.code) {
          crlfCount = 0
        }
        prev = curr
        if (headerBytes.size() > 32_768) break
      }

      val headerStr = headerBytes.toString("UTF-8")
      val lines = headerStr.split("\r\n")
      val requestLine = lines.firstOrNull() ?: return
      val parts = requestLine.split(" ")
      val method = parts.getOrNull(0)?.uppercase() ?: "GET"
      val path = parts.getOrNull(1)?.substringBefore("?") ?: "/"

      var contentLength = 0
      for (line in lines.drop(1)) {
        val idx = line.indexOf(":")
        if (idx > 0 && line.substring(0, idx).trim().equals("Content-Length", ignoreCase = true)) {
          contentLength = line.substring(idx + 1).trim().toIntOrNull() ?: 0
        }
      }

      val bodyStr = if (contentLength > 0 && contentLength <= 2_097_152) {
        val buf = ByteArray(contentLength)
        var read = 0
        while (read < contentLength) {
          val n = input.read(buf, read, contentLength - read)
          if (n <= 0) break
          read += n
        }
        String(buf, 0, read, Charsets.UTF_8)
      } else ""

      var contentType = "application/json; charset=utf-8"
      val (status, respStr) = when {
        method == "GET" && path == "/status" -> {
          val st = AdbShellManager.getStatus()
          val obj = JSONObject()
          obj.put("connected", st["connected"] == true)
          obj.put("host", st["host"] ?: JSONObject.NULL)
          obj.put("port", st["port"] ?: JSONObject.NULL)
          obj.put("uid", st["uid"] ?: JSONObject.NULL)
          obj.put("lastError", st["lastError"] ?: JSONObject.NULL)
          200 to obj.toString()
        }
        method == "POST" && path == "/mcp" -> {
          handleMcpRequest(bodyStr)
        }
        method == "POST" && (path == "/exec" || path == "/exec-raw") -> {
          val isRaw = path == "/exec-raw"
          if (isRaw) contentType = "text/plain; charset=utf-8"
          val cmd = parseCommand(bodyStr)
          if (cmd.isBlank()) {
            val err = if (isRaw) "Missing command\n" else JSONObject().put("error", "Missing command").toString()
            400 to err
          } else if (!AdbShellManager.ensureConnected()) {
            val msg = "Device Shell (Wireless ADB) is not connected. Pair it in Settings -> Standalone & Device Shell."
            val err = if (isRaw) "$msg\n" else JSONObject().put("error", msg).toString()
            503 to err
          } else {
            try {
              val res = AdbShellManager.execShell(cmd)
              if (isRaw) {
                200 to formatRaw(res)
              } else {
                val obj = JSONObject()
                obj.put("exitCode", res["exitCode"] ?: -1)
                obj.put("stdout", res["stdout"] ?: "")
                obj.put("stderr", res["stderr"] ?: "")
                200 to obj.toString()
              }
            } catch (t: Throwable) {
              val msg = t.message ?: "exec failed"
              val err = if (isRaw) "Error: $msg\n" else JSONObject().put("error", msg).toString()
              500 to err
            }
          }
        }
        else -> 404 to JSONObject().put("error", "Not found").toString()
      }

      val respBytes = respStr.toByteArray(Charsets.UTF_8)
      val statusText = when (status) {
        200 -> "OK"
        202 -> "Accepted"
        400 -> "Bad Request"
        404 -> "Not Found"
        503 -> "Service Unavailable"
        else -> "Internal Server Error"
      }
      val headers = "HTTP/1.1 $status $statusText\r\n" +
        "Content-Type: $contentType\r\n" +
        "Content-Length: ${respBytes.size}\r\n" +
        "Connection: close\r\n\r\n"
      val out = s.getOutputStream()
      out.write(headers.toByteArray(Charsets.US_ASCII))
      out.write(respBytes)
      out.flush()
    }
  }

  private fun formatRaw(res: Map<String, Any>): String {
    val out = res["stdout"]?.toString().orEmpty()
    val err = res["stderr"]?.toString().orEmpty()
    val code = (res["exitCode"] as? Number)?.toInt() ?: 0
    val sb = StringBuilder()
    if (out.isNotEmpty()) sb.append(out)
    if (err.isNotEmpty()) {
      if (sb.isNotEmpty() && !sb.endsWith("\n")) sb.append("\n")
      sb.append(err)
    }
    if (code != 0) {
      if (sb.isNotEmpty() && !sb.endsWith("\n")) sb.append("\n")
      sb.append("[exit:").append(code).append("]\n")
    }
    return sb.toString()
  }

  private fun handleMcpRequest(body: String): Pair<Int, String> {
    val req = runCatching { JSONObject(body) }.getOrNull()
      ?: return 400 to JSONObject().put("error", "Invalid JSON-RPC payload").toString()

    val id = req.opt("id")
    val method = req.optString("method", "")

    if (method.startsWith("notifications/")) {
      return 202 to ""
    }

    val result = when (method) {
      "initialize" -> {
        JSONObject()
          .put("protocolVersion", "2024-11-05")
          .put("capabilities", JSONObject().put("tools", JSONObject()))
          .put("serverInfo", JSONObject().put("name", "android-device").put("version", "1.0.0"))
      }
      "ping" -> JSONObject()
      "tools/list" -> {
        JSONObject().put("tools", buildMcpToolsArray())
      }
      "tools/call" -> {
        val params = req.optJSONObject("params") ?: JSONObject()
        val toolName = params.optString("name", "")
        val args = params.optJSONObject("arguments") ?: JSONObject()
        executeMcpTool(toolName, args)
      }
      else -> {
        val errResp = JSONObject()
          .put("jsonrpc", "2.0")
          .put("id", id ?: JSONObject.NULL)
          .put("error", JSONObject().put("code", -32601).put("message", "Method not found: $method"))
        return 200 to errResp.toString()
      }
    }

    val resp = JSONObject()
      .put("jsonrpc", "2.0")
      .put("id", id ?: JSONObject.NULL)
      .put("result", result)
    return 200 to resp.toString()
  }

  private fun mcpTextResult(text: String, isError: Boolean = false): JSONObject {
    return JSONObject()
      .put("content", JSONArray().put(JSONObject().put("type", "text").put("text", text)))
      .put("isError", isError)
  }

  private fun shellQuote(s: String): String = "'" + s.replace("'", "'\"'\"'") + "'"

  private fun executeMcpTool(name: String, args: JSONObject): JSONObject {
    if (name == "device_status") {
      val connected = AdbShellManager.ensureConnected()
      val st = AdbShellManager.getStatus()
      val obj = JSONObject()
        .put("connected", connected)
        .put("uid", st["uid"] ?: JSONObject.NULL)
        .put("host", st["host"] ?: JSONObject.NULL)
        .put("port", st["port"] ?: JSONObject.NULL)
        .put("lastError", st["lastError"] ?: JSONObject.NULL)
      return mcpTextResult(obj.toString(2))
    }

    if (!AdbShellManager.ensureConnected()) {
      return mcpTextResult(
        "Device Shell (Wireless ADB) is not connected. Ask the user to tap 'Pair Wireless Debugging (Notification)' in Settings.",
        isError = true
      )
    }

    return try {
      when (name) {
        "device_shell" -> {
          val cmd = args.optString("command", "").trim()
          if (cmd.isBlank()) return mcpTextResult("Missing 'command' argument", isError = true)
          val res = AdbShellManager.execShell(cmd)
          val text = formatRaw(res).ifEmpty { "(no output, exit 0)" }
          val code = (res["exitCode"] as? Number)?.toInt() ?: 0
          mcpTextResult(text, isError = code != 0)
        }
        "device_list_dir" -> {
          val p = args.optString("path", "/sdcard").ifBlank { "/sdcard" }
          val res = AdbShellManager.execShell("ls -la ${shellQuote(p)}")
          val code = (res["exitCode"] as? Number)?.toInt() ?: 0
          mcpTextResult(formatRaw(res).ifEmpty { "(empty)" }, isError = code != 0)
        }
        "device_read_file" -> {
          val p = args.optString("path", "").trim()
          if (p.isBlank()) return mcpTextResult("Missing 'path' argument", isError = true)
          val maxLines = args.optInt("max_lines", 400).coerceIn(1, 2000)
          val res = AdbShellManager.execShell("sed -n '1,${maxLines}p' ${shellQuote(p)}")
          val code = (res["exitCode"] as? Number)?.toInt() ?: 0
          mcpTextResult(formatRaw(res), isError = code != 0)
        }
        "device_write_file" -> {
          val p = args.optString("path", "").trim()
          val content = args.optString("content", "")
          if (p.isBlank()) return mcpTextResult("Missing 'path' argument", isError = true)
          val b64 = Base64.encodeToString(content.toByteArray(Charsets.UTF_8), Base64.NO_WRAP)
          val parent = p.substringBeforeLast('/', "")
          val mkdirCmd = if (parent.isNotBlank()) "mkdir -p ${shellQuote(parent)} && " else ""
          val cmd = "${mkdirCmd}printf '%s' ${shellQuote(b64)} | base64 -d > ${shellQuote(p)}"
          val res = AdbShellManager.execShell(cmd)
          val code = (res["exitCode"] as? Number)?.toInt() ?: 0
          if (code == 0) mcpTextResult("Wrote ${content.length} chars to $p")
          else mcpTextResult(formatRaw(res), isError = true)
        }
        else -> mcpTextResult("Unknown tool: $name", isError = true)
      }
    } catch (t: Throwable) {
      mcpTextResult("Tool execution failed: ${t.message}", isError = true)
    }
  }

  private fun buildMcpToolsArray(): JSONArray {
    fun tool(name: String, desc: String, props: JSONObject, required: List<String>): JSONObject {
      return JSONObject()
        .put("name", name)
        .put("description", desc)
        .put(
          "inputSchema",
          JSONObject()
            .put("type", "object")
            .put("properties", props)
            .put("required", JSONArray(required))
        )
    }

    return JSONArray()
      .put(tool("device_status", "Check whether the on-device Wireless ADB shell (uid 2000) is connected.", JSONObject(), emptyList()))
      .put(
        tool(
          "device_shell",
          "Execute a shell command on the Android device as uid=2000 (shell) with access to /sdcard, /sdcard/Android/data, pm, am, dumpsys, settings, and logcat.",
          JSONObject().put("command", JSONObject().put("type", "string").put("description", "Shell command to run")),
          listOf("command")
        )
      )
      .put(
        tool(
          "device_list_dir",
          "List files and permissions in an Android device directory as uid=2000.",
          JSONObject().put("path", JSONObject().put("type", "string").put("description", "Directory path, e.g. /sdcard/Android/data")),
          listOf("path")
        )
      )
      .put(
        tool(
          "device_read_file",
          "Read lines from a text file on the Android device as uid=2000.",
          JSONObject()
            .put("path", JSONObject().put("type", "string").put("description", "Absolute file path"))
            .put("max_lines", JSONObject().put("type", "integer").put("description", "Maximum lines to read (default 400)")),
          listOf("path")
        )
      )
      .put(
        tool(
          "device_write_file",
          "Write or overwrite a text file on the Android device as uid=2000 (safe for quotes and newlines).",
          JSONObject()
            .put("path", JSONObject().put("type", "string").put("description", "Absolute file path"))
            .put("content", JSONObject().put("type", "string").put("description", "UTF-8 file content")),
          listOf("path", "content")
        )
      )
  }

  private fun parseCommand(body: String): String {
    val trimmed = body.trim()
    if (trimmed.startsWith("{")) {
      runCatching {
        val json = JSONObject(trimmed)
        return json.optString("command", json.optString("cmd", "")).trim()
      }
    }
    return trimmed
  }
}
