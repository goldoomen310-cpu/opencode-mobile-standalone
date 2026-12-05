package expo.modules.standaloneruntime

import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.os.Build
import com.flyfishxu.kadb.Kadb
import com.flyfishxu.kadb.shell.AdbShellStream
import com.flyfishxu.kadb.cert.KadbCert
import java.io.File
import java.util.concurrent.ConcurrentHashMap

object AdbShellManager {
  private const val SERVICE_PAIR = "_adb-tls-pairing._tcp."
  private const val SERVICE_CONNECT = "_adb-tls-connect._tcp."

  @Volatile private var appContext: Context? = null
  @Volatile private var nsdManager: NsdManager? = null
  @Volatile private var discoveryRunning = false
  @Volatile private var notificationPairingActive = false
  @Volatile private var pairListener: NsdManager.DiscoveryListener? = null
  @Volatile private var connectListener: NsdManager.DiscoveryListener? = null

  private val pairEndpoints = ConcurrentHashMap<String, Map<String, Any>>()
  private val connectEndpoints = ConcurrentHashMap<String, Map<String, Any>>()

  @Volatile private var kadb: Kadb? = null
  @Volatile private var connectedHost: String? = null
  @Volatile private var connectedPort: Int? = null
  @Volatile private var lastHost: String? = null
  @Volatile private var lastPort: Int? = null
  @Volatile private var cachedUid: String? = null
  @Volatile private var lastError: String? = null

  private val lock = Any()


  fun ensureCertLoaded(context: Context) {
    synchronized(lock) {
      val dir = File(context.applicationContext.filesDir, "adb_keys").apply { mkdirs() }
      val certFile = File(dir, "adb_cert.pem")
      val keyFile = File(dir, "adb_key.pem")
      if (certFile.exists() && keyFile.exists()) {
        val loaded = runCatching {
          KadbCert.set(certFile.readBytes(), keyFile.readBytes())
          true
        }.getOrDefault(false)
        if (loaded) return
      }
      val (cert, key) = KadbCert.get()
      runCatching {
        certFile.writeBytes(cert)
        keyFile.writeBytes(key)
      }
    }
  }

  fun startDiscovery(context: Context, withNotification: Boolean = false): Boolean {
    appContext = context.applicationContext
    ensureCertLoaded(context)
    if (withNotification) {
      notificationPairingActive = true
    }
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) {
      lastError = "Wireless Debugging mDNS discovery requires Android 11+"
      return false
    }
    synchronized(lock) {
      if (discoveryRunning) {
        if (withNotification) {
          AdbPairingNotification.showPrompt(context.applicationContext)
        }
        return true
      }
      val mgr = context.applicationContext.getSystemService(NsdManager::class.java)
      nsdManager = mgr
      pairEndpoints.clear()
      connectEndpoints.clear()

      val pListener = createListener(mgr, pairEndpoints, "pair")
      val cListener = createListener(mgr, connectEndpoints, "connect")
      pairListener = pListener
      connectListener = cListener

      mgr.discoverServices(SERVICE_PAIR, NsdManager.PROTOCOL_DNS_SD, pListener)
      mgr.discoverServices(SERVICE_CONNECT, NsdManager.PROTOCOL_DNS_SD, cListener)
      discoveryRunning = true
      if (withNotification) {
        AdbPairingNotification.showPrompt(context.applicationContext)
      }
      return true
    }
  }

  private fun createListener(
    mgr: NsdManager,
    target: ConcurrentHashMap<String, Map<String, Any>>,
    type: String
  ): NsdManager.DiscoveryListener {
    return object : NsdManager.DiscoveryListener {
      override fun onDiscoveryStarted(regType: String) {}
      override fun onDiscoveryStopped(serviceType: String) {}
      override fun onStartDiscoveryFailed(serviceType: String, errorCode: Int) {
        runCatching { mgr.stopServiceDiscovery(this) }
      }
      override fun onStopDiscoveryFailed(serviceType: String, errorCode: Int) {
        runCatching { mgr.stopServiceDiscovery(this) }
      }
      override fun onServiceLost(serviceInfo: NsdServiceInfo) {
        target.remove(serviceInfo.serviceName)
      }
      @Suppress("DEPRECATION")
      override fun onServiceFound(serviceInfo: NsdServiceInfo) {
        mgr.resolveService(serviceInfo, object : NsdManager.ResolveListener {
          override fun onResolveFailed(info: NsdServiceInfo, errorCode: Int) {}
          override fun onServiceResolved(info: NsdServiceInfo) {
            val host = info.host?.hostAddress ?: return
            if (info.port <= 0) return
            target[info.serviceName] = mapOf(
              "name" to info.serviceName,
              "host" to host,
              "port" to info.port,
              "type" to type
            )
            if (type == "pair" && notificationPairingActive) {
              appContext?.let { AdbPairingNotification.showPrompt(it) }
            }
          }
        })
      }
    }
  }

  fun stopDiscovery(): Boolean {
    synchronized(lock) {
      notificationPairingActive = false
      val mgr = nsdManager
      pairListener?.let { runCatching { mgr?.stopServiceDiscovery(it) } }
      connectListener?.let { runCatching { mgr?.stopServiceDiscovery(it) } }
      pairListener = null
      connectListener = null
      discoveryRunning = false
      return true
    }
  }

  fun getDiscoveryState(): Map<String, Any> {
    return mapOf(
      "running" to discoveryRunning,
      "pairDevices" to pairEndpoints.values.toList(),
      "connectDevices" to connectEndpoints.values.toList()
    )
  }

  suspend fun pair(host: String, port: Int, pairingCode: String): Boolean {
    appContext?.let { ensureCertLoaded(it) }
    return try {
      lastError = null
      Kadb.pair(host.trim(), port, pairingCode.trim())
      true
    } catch (t: Throwable) {
      lastError = t.message ?: t.javaClass.simpleName
      throw t
    }
  }

  fun connect(host: String, port: Int): Map<String, Any?> {
    appContext?.let { ensureCertLoaded(it) }
    synchronized(lock) {
      try {
        lastError = null
        kadb?.close()
        val client = Kadb.create(host.trim(), port)
        val idRes = client.shell("id")
        if (idRes.exitCode != 0 && idRes.output.isBlank()) {
          client.close()
          throw IllegalStateException("ADB shell handshake failed: ${idRes.errorOutput}")
        }
        kadb = client
        connectedHost = host.trim()
        connectedPort = port
        lastHost = connectedHost
        lastPort = connectedPort
        cachedUid = idRes.output.trim().ifBlank { "uid=2000(shell)" }
      } catch (t: Throwable) {
        kadb = null
        connectedHost = null
        connectedPort = null
        cachedUid = null
        lastError = t.message ?: t.javaClass.simpleName
      }
      return getStatus()
    }
  }

  fun disconnect(): Boolean {
    synchronized(lock) {
      runCatching { kadb?.close() }
      kadb = null
      connectedHost = null
      connectedPort = null
      cachedUid = null
      return true
    }
  }

  fun ensureConnected(): Boolean {
    if (isConnected()) return true
    val h = lastHost
    val p = lastPort
    if (h != null && p != null) {
      val st = connect(h, p)
      if (st["connected"] == true) return true
    }
    val firstConnect = connectEndpoints.values.firstOrNull()
    val ch = firstConnect?.get("host") as? String
    val cp = firstConnect?.get("port") as? Int
    if (ch != null && cp != null) {
      val st = connect(ch, cp)
      if (st["connected"] == true) return true
    }
    return false
  }

  fun isConnected(): Boolean {
    val client = kadb ?: return false
    return runCatching { client.connectionCheck() }.getOrDefault(false)
  }

  fun getStatus(): Map<String, Any?> {
    val alive = isConnected()
    if (!alive && kadb != null) {
      synchronized(lock) {
        runCatching { kadb?.close() }
        kadb = null
        cachedUid = null
      }
    }
    return mapOf(
      "connected" to alive,
      "host" to if (alive) connectedHost else null,
      "port" to if (alive) connectedPort else null,
      "uid" to if (alive) cachedUid else null,
      "lastError" to lastError
    )
  }

  fun openShellStream(): AdbShellStream {
    if (!ensureConnected()) {
      throw IllegalStateException("Device Shell (Wireless ADB) is not connected")
    }
    val client = kadb ?: throw IllegalStateException("Device Shell (Wireless ADB) is not connected")
    return client.openShell()
  }

  fun execShell(command: String): Map<String, Any> {
    val client = kadb ?: throw IllegalStateException("Device Shell (ADB) shell is not connected")
    if (!client.connectionCheck()) {
      throw IllegalStateException("Device Shell (ADB) connection dropped; reconnect first")
    }
    val res = client.shell(command)
    return mapOf(
      "exitCode" to res.exitCode,
      "stdout" to res.output,
      "stderr" to res.errorOutput
    )
  }

  fun pushFile(localPath: String, remotePath: String): Boolean {
    val client = kadb ?: throw IllegalStateException("Device Shell (ADB) shell is not connected")
    client.push(File(localPath), remotePath)
    return true
  }

  fun pullFile(remotePath: String, localPath: String): Boolean {
    val client = kadb ?: throw IllegalStateException("Device Shell (ADB) shell is not connected")
    val outFile = File(localPath)
    outFile.parentFile?.mkdirs()
    client.pull(outFile, remotePath)
    return true
  }
}
