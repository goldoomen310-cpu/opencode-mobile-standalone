import { useEffect, useMemo, useState } from "react"
import {
  View,
  Text,
  TouchableOpacity,
  StyleSheet,
  ActivityIndicator,
  AppState,
  ScrollView,
} from "react-native"
import { SafeAreaView } from "react-native-safe-area-context"
import { Ionicons } from "@expo/vector-icons"
import { useStandalone } from "../src/stores/standalone"
import { useTheme } from "../src/stores/theme"
import type { Theme } from "../src/lib/theme"

export default function SetupScreen() {
  const theme = useTheme()
  const styles = useMemo(() => createStyles(theme), [theme])
  const {
    booting,
    serverStatus,
    adbStatus,
    error,
    ensureBuiltInServerRunning,
    startShizukuNotificationSetup,
    stopShizukuNotificationSetup,
    refreshStatus,
    markSetupCompleted,
  } = useStandalone()

  const [pairingStarted, setPairingStarted] = useState(false)

  useEffect(() => {
    ensureBuiltInServerRunning()
  }, [])

  useEffect(() => {
    const sub = AppState.addEventListener("change", (state) => {
      if (state === "active") {
        refreshStatus()
      }
    })
    return () => sub.remove()
  }, [refreshStatus])

  const handleEnableAdb = async () => {
    setPairingStarted(true)
    await startShizukuNotificationSetup()
  }

  const handleFinish = async () => {
    if (pairingStarted) {
      await stopShizukuNotificationSetup().catch(() => {})
    }
    await markSetupCompleted()
  }

  return (
    <SafeAreaView style={styles.container}>
      <ScrollView contentContainerStyle={styles.content}>
        <View style={styles.hero}>
          <View style={styles.iconCircle}>
            <Ionicons name="terminal" size={32} color={theme.interactive} />
          </View>
          <Text style={styles.title}>OpenCode Standalone</Text>
          <Text style={styles.subtitle}>
            Your built-in AI coding engine runs directly on this device—no PC or external terminal app required.
          </Text>
        </View>

        <View style={styles.card}>
          <View style={styles.rowBetween}>
            <Text style={styles.cardTitle}>1. Built-in OpenCode Engine</Text>
            {booting ? (
              <ActivityIndicator size="small" color={theme.interactive} />
            ) : serverStatus?.running ? (
              <View style={styles.badgeOk}>
                <Text style={styles.badgeOkText}>Ready</Text>
              </View>
            ) : (
              <View style={styles.badgeWarn}>
                <Text style={styles.badgeWarnText}>Starting</Text>
              </View>
            )}
          </View>
          <Text style={styles.cardBody}>
            {serverStatus?.running
              ? `Running locally on 127.0.0.1:${serverStatus.port} with android_device MCP tools enabled.`
              : "Starting the embedded Bionic ARM64 OpenCode server..."}
          </Text>
          {error ? <Text style={styles.errorText}>{error}</Text> : null}
        </View>

        <View style={styles.card}>
          <View style={styles.rowBetween}>
            <Text style={styles.cardTitle}>2. Device Shell · Wireless ADB (Optional)</Text>
            {adbStatus.connected ? (
              <View style={styles.badgeOk}>
                <Text style={styles.badgeOkText}>uid 2000</Text>
              </View>
            ) : null}
          </View>
          <Text style={styles.cardBody}>
            Grant elevated shell and device-wide storage access (such as /sdcard and Android/data) without root.
            We'll post a pairing notification so you can enter the 6-digit Wireless Debugging PIN right from
            Developer Options.
          </Text>

          {adbStatus.connected ? (
            <View style={styles.connectedBox}>
              <Ionicons name="checkmark-circle" size={18} color={theme.success} />
              <Text style={styles.connectedText}>
                Connected ({adbStatus.uid ?? "uid=2000"}) at {adbStatus.host}:{adbStatus.port}
              </Text>
            </View>
          ) : (
            <TouchableOpacity style={styles.primaryBtn} onPress={handleEnableAdb}>
              <Ionicons name="notifications-outline" size={18} color={theme.buttonPrimaryText} />
              <Text style={styles.primaryBtnText}>
                {pairingStarted ? "Re-open Developer Settings" : "Set Up via Wireless Debugging"}
              </Text>
            </TouchableOpacity>
          )}

          {pairingStarted && !adbStatus.connected ? (
            <Text style={styles.hintText}>
              In Developer Options: enable Wireless Debugging → tap "Pair device with pairing code" → pull down your
              notification shade and tap "Enter Pairing Code".
            </Text>
          ) : null}
        </View>

        <TouchableOpacity style={styles.continueBtn} onPress={handleFinish}>
          <Text style={styles.continueBtnText}>
            {adbStatus.connected ? "Continue to Sessions" : "Skip & Continue to Sessions"}
          </Text>
        </TouchableOpacity>
      </ScrollView>
    </SafeAreaView>
  )
}

function createStyles(theme: Theme) {
  return StyleSheet.create({
    container: { flex: 1, backgroundColor: theme.background },
    content: { padding: 20, gap: 16, flexGrow: 1, justifyContent: "center" },
    hero: { alignItems: "center", marginBottom: 8 },
    iconCircle: {
      width: 68,
      height: 68,
      borderRadius: 34,
      backgroundColor: theme.surfaceRaised,
      borderWidth: 1,
      borderColor: theme.borderWeak,
      alignItems: "center",
      justifyContent: "center",
      marginBottom: 14,
    },
    title: { fontSize: 24, fontWeight: "700", color: theme.textStrong },
    subtitle: { fontSize: 14, color: theme.textWeak, textAlign: "center", marginTop: 6, lineHeight: 20 },
    card: {
      backgroundColor: theme.surface,
      borderRadius: 14,
      padding: 16,
      borderWidth: 1,
      borderColor: theme.borderWeak,
      gap: 10,
    },
    rowBetween: { flexDirection: "row", alignItems: "center", justifyContent: "space-between", gap: 8 },
    cardTitle: { fontSize: 16, fontWeight: "600", color: theme.textStrong, flex: 1 },
    cardBody: { fontSize: 13, color: theme.textWeak, lineHeight: 19 },
    badgeOk: { backgroundColor: theme.surfaceSuccess, paddingHorizontal: 8, paddingVertical: 3, borderRadius: 999 },
    badgeOkText: { color: theme.success, fontSize: 12, fontWeight: "600" },
    badgeWarn: { backgroundColor: theme.surfaceRaised, paddingHorizontal: 8, paddingVertical: 3, borderRadius: 999 },
    badgeWarnText: { color: theme.warning, fontSize: 12, fontWeight: "600" },
    errorText: { color: theme.error, fontSize: 12 },
    primaryBtn: {
      flexDirection: "row",
      alignItems: "center",
      justifyContent: "center",
      gap: 8,
      backgroundColor: theme.buttonPrimary,
      paddingVertical: 12,
      borderRadius: 10,
    },
    primaryBtnText: { color: theme.buttonPrimaryText, fontSize: 14, fontWeight: "600" },
    hintText: { fontSize: 12, color: theme.textWeak, lineHeight: 18 },
    connectedBox: {
      flexDirection: "row",
      alignItems: "center",
      gap: 8,
      backgroundColor: theme.surfaceSuccess,
      padding: 10,
      borderRadius: 8,
    },
    connectedText: { color: theme.success, fontSize: 13, fontWeight: "600", flex: 1 },
    continueBtn: {
      backgroundColor: theme.surfaceRaised,
      borderWidth: 1,
      borderColor: theme.borderWeak,
      paddingVertical: 14,
      borderRadius: 12,
      alignItems: "center",
      marginTop: 4,
    },
    continueBtnText: { color: theme.textStrong, fontSize: 15, fontWeight: "600" },
  })
}
