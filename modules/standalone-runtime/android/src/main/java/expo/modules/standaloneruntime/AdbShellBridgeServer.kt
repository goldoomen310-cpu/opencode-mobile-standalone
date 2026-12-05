package expo.modules.standaloneruntime

import android.content.Context
import org.json.JSONObject
import java.io.BufferedInputStream
import java.io.ByteArrayOutputStream
import java.net.InetAddress
import java.net.ServerSocket
import java.net.Socket
import java.net.URLDecoder
import java.util.concurrent.Executors

object AdbShellBridgeServer {
  const val BRIDGE_PORT = 4097

  @Volatile private var serverSocket: ServerSocket? = null
  @Volatile private var running = false
  @Volatile private var appContext: Context? = null
  private val pool = Executors.newCachedThreadPool()

  fun start(context: Context? = null) {
    if (context != null) appContext = context.applicationContext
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
      val query = mutableMapOf<String, String>()
      parts.getOrNull(1)?.substringAfter("?", "")?.split("&")?.forEach { kv ->
        val eq = kv.indexOf('=')
        if (eq > 0) {
          val key = URLDecoder.decode(kv.substring(0, eq), "UTF-8")
          val value = URLDecoder.decode(kv.substring(eq + 1), "UTF-8")
          query[key] = value
        }
      }

      var contentLength = 0
      for (line in lines.drop(1)) {
        val idx = line.indexOf(":")
        if (idx > 0 && line.substring(0, idx).trim().equals("Content-Length", ignoreCase = true)) {
          contentLength = line.substring(idx + 1).trim().toIntOrNull() ?: 0
        }
      }

      val bodyBytes = if (contentLength > 0 && contentLength <= 1_048_576) {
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
        method == "GET" && path == "/vm/status" -> vmJson {
          SandboxControl.status(vmContext(), query["package"].orEmpty())
        }
        method == "GET" && path == "/vm/files" -> vmJson {
          SandboxControl.listFiles(
            vmContext(),
            query["package"].orEmpty(),
            query["path"].orEmpty(),
            query["limit"]?.toIntOrNull() ?: 200,
          )
        }
        method == "GET" && path == "/vm/file" -> vmJson {
          SandboxControl.readFile(
            vmContext(),
            query["package"].orEmpty(),
            query["path"].orEmpty(),
            query["maxBytes"]?.toIntOrNull() ?: 262_144,
          )
        }
        method == "POST" && path == "/vm/exec" -> vmJson {
          val req = bodyJson(bodyBytes)
          SandboxControl.exec(
            vmContext(),
            req.optString("package", query["package"].orEmpty()),
            req.optString("command", req.optString("cmd", "")),
            req.optInt("timeoutSec", 20).coerceIn(1, 25),
          )
        }
        method == "POST" && path == "/vm/launch" -> vmJson {
          val req = bodyJson(bodyBytes)
          SandboxControl.launchApp(req.optString("package", query["package"].orEmpty()))
        }
        method == "POST" && path == "/vm/stop" -> vmJson {
          val req = bodyJson(bodyBytes)
          SandboxControl.stopApp(req.optString("package", query["package"].orEmpty()))
        }
        method == "POST" && path == "/vm/screenshot" -> vmJson {
          val req = bodyJson(bodyBytes)
          SandboxControl.screenshot(vmContext(), req.optString("package", query["package"].orEmpty()))
        }
        method == "POST" && path == "/vm/clear" -> vmJson {
          val req = bodyJson(bodyBytes)
          SandboxControl.clearWorkDir(vmContext(), req.optString("package", query["package"].orEmpty()))
        }
        method == "POST" && (path == "/exec" || path == "/exec-raw") -> {
          val isRaw = path == "/exec-raw"
          if (isRaw) contentType = "text/plain; charset=utf-8"
          val cmd = parseCommand(bodyBytes)
          if (cmd.isBlank()) {
            val err = if (isRaw) "Missing command\n" else JSONObject().put("error", "Missing command").toString()
            400 to err
          } else if (!AdbShellManager.ensureConnected()) {
            val msg = "Shizuku/ADB shell is not connected. Pair Wireless Debugging in Settings -> Standalone & Shizuku."
            val err = if (isRaw) "$msg\n" else JSONObject().put("error", msg).toString()
            503 to err
          } else {
            try {
              val res = AdbShellManager.execShell(cmd)
              if (isRaw) {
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
                200 to sb.toString()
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

  private fun vmContext(): Context =
    appContext ?: throw IllegalStateException("Bridge context unavailable (start the local server once)")

  private fun vmJson(block: () -> Map<String, Any?>): Pair<Int, String> = try {
    200 to JSONObject(block()).toString()
  } catch (t: IllegalArgumentException) {
    400 to JSONObject().put("error", t.message ?: "Bad VM request").toString()
  } catch (t: Throwable) {
    500 to JSONObject().put("error", t.message ?: "VM request failed").toString()
  }

  private fun bodyJson(body: String): JSONObject =
    runCatching { JSONObject(body.trim()) }.getOrElse { JSONObject() }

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
