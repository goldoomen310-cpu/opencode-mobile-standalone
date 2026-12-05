package expo.modules.standaloneruntime

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.RemoteInput
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.os.Build
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

object AdbPairingNotification {
  const val CHANNEL_ID = "opencode_adb_pairing"
  const val NOTIFICATION_ID = 40962
  const val ACTION_PAIR_INPUT = "expo.modules.standaloneruntime.ACTION_PAIR_INPUT"
  const val ACTION_DISMISS = "expo.modules.standaloneruntime.ACTION_PAIR_DISMISS"
  const val KEY_PAIR_CODE = "key_pair_code"

  fun ensureChannel(context: Context) {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      val mgr = context.getSystemService(NotificationManager::class.java)
      val channel = NotificationChannel(
        CHANNEL_ID,
        "Wireless Debugging Pairing",
        NotificationManager.IMPORTANCE_HIGH
      ).apply {
        description = "Enter Wireless Debugging pairing code (Wireless ADB)"
      }
      mgr.createNotificationChannel(channel)
    }
  }

  fun showPrompt(context: Context, statusText: String? = null) {
    ensureChannel(context)
    val mgr = context.getSystemService(NotificationManager::class.java)

    val discovery = AdbShellManager.getDiscoveryState()
    @Suppress("UNCHECKED_CAST")
    val pairDevices = discovery["pairDevices"] as? List<Map<String, Any>> ?: emptyList()
    val detected = pairDevices.firstOrNull()
    val title = if (detected != null) {
      "Pairing service found (${detected["host"]}:${detected["port"]})"
    } else {
      "Wireless Debugging Pairing"
    }
    val body = statusText ?: if (detected != null) {
      "Tap Reply and enter the 6-digit pairing code."
    } else {
      "Enable Wireless Debugging → Pair device with pairing code. Tap Reply to enter code (or code:port)."
    }

    val remoteInput = RemoteInput.Builder(KEY_PAIR_CODE)
      .setLabel("6-digit code (or code:port)")
      .build()

    val replyIntent = Intent(context, AdbPairingReceiver::class.java).apply {
      action = ACTION_PAIR_INPUT
    }
    val replyFlags = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
      PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_MUTABLE
    } else {
      PendingIntent.FLAG_UPDATE_CURRENT
    }
    val replyPendingIntent = PendingIntent.getBroadcast(context, 101, replyIntent, replyFlags)

    val replyAction = Notification.Action.Builder(
      android.R.drawable.ic_menu_send,
      "Enter Pairing Code",
      replyPendingIntent
    ).addRemoteInput(remoteInput).build()

    val dismissIntent = Intent(context, AdbPairingReceiver::class.java).apply {
      action = ACTION_DISMISS
    }
    val dismissFlags = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
      PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
    } else {
      PendingIntent.FLAG_UPDATE_CURRENT
    }
    val dismissPendingIntent = PendingIntent.getBroadcast(context, 102, dismissIntent, dismissFlags)
    val dismissAction = Notification.Action.Builder(
      android.R.drawable.ic_menu_close_clear_cancel,
      "Cancel",
      dismissPendingIntent
    ).build()

    val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      Notification.Builder(context, CHANNEL_ID)
    } else {
      @Suppress("DEPRECATION")
      Notification.Builder(context)
    }

    val notification = builder
      .setSmallIcon(android.R.drawable.stat_sys_data_bluetooth)
      .setContentTitle(title)
      .setContentText(body)
      .setStyle(Notification.BigTextStyle().bigText(body))
      .setOngoing(true)
      .addAction(replyAction)
      .addAction(dismissAction)
      .build()

    mgr.notify(NOTIFICATION_ID, notification)
  }

  fun showResult(context: Context, success: Boolean, message: String) {
    ensureChannel(context)
    val mgr = context.getSystemService(NotificationManager::class.java)

    val launchIntent = context.packageManager.getLaunchIntentForPackage(context.packageName)
    val contentPending = if (launchIntent != null) {
      val flags = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
        PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
      } else {
        PendingIntent.FLAG_UPDATE_CURRENT
      }
      PendingIntent.getActivity(context, 103, launchIntent, flags)
    } else null

    val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      Notification.Builder(context, CHANNEL_ID)
    } else {
      @Suppress("DEPRECATION")
      Notification.Builder(context)
    }

    builder
      .setSmallIcon(if (success) android.R.drawable.stat_sys_download_done else android.R.drawable.stat_notify_error)
      .setContentTitle(if (success) "Wireless ADB Shell Connected" else "ADB Pairing Failed")
      .setContentText(message)
      .setAutoCancel(true)
      .setOngoing(false)

    if (contentPending != null) {
      builder.setContentIntent(contentPending)
    }

    mgr.notify(NOTIFICATION_ID, builder.build())
  }

  fun cancel(context: Context) {
    val mgr = context.getSystemService(NotificationManager::class.java)
    mgr.cancel(NOTIFICATION_ID)
  }
}

class AdbPairingReceiver : BroadcastReceiver() {
  override fun onReceive(context: Context, intent: Intent) {
    when (intent.action) {
      AdbPairingNotification.ACTION_DISMISS -> {
        AdbShellManager.stopDiscovery()
        AdbPairingNotification.cancel(context)
      }
      AdbPairingNotification.ACTION_PAIR_INPUT -> {
        val bundle = RemoteInput.getResultsFromIntent(intent) ?: return
        val raw = bundle.getCharSequence(AdbPairingNotification.KEY_PAIR_CODE)?.toString()?.trim() ?: return
        if (raw.isEmpty()) return

        AdbShellManager.ensureCertLoaded(context)
        val pendingResult = goAsync()
        CoroutineScope(Dispatchers.IO).launch {
          try {
            AdbPairingNotification.showPrompt(context, "Pairing with $raw...")
            val parsed = parseInput(raw)
            val discovery = AdbShellManager.getDiscoveryState()
            @Suppress("UNCHECKED_CAST")
            val pairDevices = discovery["pairDevices"] as? List<Map<String, Any>> ?: emptyList()
            val discoveredPair = pairDevices.firstOrNull()

            val host = parsed.host ?: (discoveredPair?.get("host") as? String) ?: "127.0.0.1"
            val port = parsed.port ?: (discoveredPair?.get("port") as? Int)
              ?: throw IllegalStateException("Pairing port not found. Enter code:port (e.g. 123456:37890)")

            AdbShellManager.pair(host, port, parsed.code)

            // Wait briefly for mDNS to pick up _adb-tls-connect._tcp.
            var connectHost: String? = null
            var connectPort: Int? = null
            repeat(10) {
              val st = AdbShellManager.getDiscoveryState()
              @Suppress("UNCHECKED_CAST")
              val cDevs = st["connectDevices"] as? List<Map<String, Any>> ?: emptyList()
              val first = cDevs.firstOrNull()
              if (first != null) {
                connectHost = first["host"] as? String
                connectPort = first["port"] as? Int
                return@repeat
              }
              delay(400)
            }

            if (connectHost != null && connectPort != null) {
              val status = AdbShellManager.connect(connectHost!!, connectPort!!)
              if (status["connected"] == true) {
                AdbPairingNotification.showResult(
                  context,
                  true,
                  "Connected (${status["uid"] ?: "uid=2000"}) — tap to return to OpenCode"
                )
                return@launch
              }
            }

            AdbPairingNotification.showResult(
              context,
              true,
              "Paired! Open OpenCode → Settings → Standalone to finish connecting."
            )
          } catch (t: Throwable) {
            AdbPairingNotification.showPrompt(
              context,
              "Failed: ${t.message ?: "unknown error"}. Try code:port and tap Reply again."
            )
          } finally {
            pendingResult.finish()
          }
        }
      }
    }
  }

  private data class ParsedPairInput(val code: String, val host: String?, val port: Int?)

  private fun parseInput(raw: String): ParsedPairInput {
    // Supports: "123456", "123456:37890", "127.0.0.1:37890 123456", "123456 37890"
    val parts = raw.split(Regex("\\s+"))
    if (parts.size == 2) {
      val first = parts[0]
      val second = parts[1]
      if (first.contains(":")) {
        val hp = first.split(":")
        return ParsedPairInput(second, hp[0], hp.getOrNull(1)?.toIntOrNull())
      }
      if (second.toIntOrNull() != null && first.length == 6) {
        return ParsedPairInput(first, null, second.toInt())
      }
    }
    if (raw.contains(":")) {
      val segs = raw.split(":")
      if (segs.size == 2 && segs[0].length == 6) {
        return ParsedPairInput(segs[0], null, segs[1].toIntOrNull())
      }
    }
    return ParsedPairInput(raw, null, null)
  }
}
