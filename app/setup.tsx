import { useEffect, useState } from "react"
import {
  View,
  Text,
  TouchableOpacity,
  StyleSheet,
  useColorScheme,
  ActivityIndicator,
  AppState,
  ScrollView,
} from "react-native"
import { SafeAreaView } from "react-native-safe-area-context"
import { router } from "expo-router"
import { Ionicons } from "@expo/vector-icons"
import { useStandalone } from "../src/stores/standalone"

export default function SetupScreen() {
  const isDark = useColorScheme() === "dark"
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

  const handleEnableShizuku = async () => {
    setPairingStarted(true)
    await startShizukuNotificationSetup()
  }

  const handleFinish = async () => {
    if (pairingStarted) {
      await stopShizukuNotificationSetup().catch(() => {})
    }
    await markSetupCompleted()
    router.replace("/")
  }

  return (
    <SafeAreaView style={[styles.container, isDark && styles.containerDark]}>
      <ScrollView contentContainerStyle={styles.content}>
        <View style={styles.hero}>
          <View style={[styles.iconCircle, isDark && styles.iconCircleDark]}>
            <Ionicons name="terminal" size={34} color={isDark ? "#60a5fa" : "#2563eb"} />
          </View>
          <Text style={[styles.title, isDark && styles.textDark]}>OpenCode Standalone</Text>
          <Text style={[styles.subtitle, isDark && styles.metaDark]}>
            Your built-in AI coding engine runs directly on this phone—no PC or external Termux required.
          </Text>
        </View>

        <View style={[styles.card, isDark && styles.cardDark]}>
          <View style={styles.rowBetween}>
            <Text style={[styles.cardTitle, isDark && styles.textDark]}>1. Built-in OpenCode Engine</Text>
            {booting ? (
              <ActivityIndicator size="small" color="#3b82f6" />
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
          <Text style={[styles.cardBody, isDark && styles.metaDark]}>
            {serverStatus?.running
              ? `Running locally on 127.0.0.1:${serverStatus.port} with automatic credentials.`
              : "Starting the embedded Bionic ARM64 OpenCode server..."}
          </Text>
          {error ? <Text style={styles.errorText}>{error}</Text> : null}
        </View>

        <View style={[styles.card, isDark && styles.cardDark]}>
          <View style={styles.rowBetween}>
            <Text style={[styles.cardTitle, isDark && styles.textDark]}>2. Shizuku-style ADB Shell (Optional)</Text>
            {adbStatus.connected ? (
              <View style={styles.badgeOk}>
                <Text style={styles.badgeOkText}>uid 2000</Text>
              </View>
            ) : null}
          </View>
          <Text style={[styles.cardBody, isDark && styles.metaDark]}>
            Want elevated shell & full device file access (like Shizuku) without root? Tap below to open Developer
            Options—we'll keep a notification in your shade so you can enter your 6-digit Wireless Debugging pairing
            code right from there.
          </Text>

          {adbStatus.connected ? (
            <View style={styles.connectedBox}>
              <Ionicons name="checkmark-circle" size={18} color="#16a34a" />
              <Text style={styles.connectedText}>
                Connected ({adbStatus.uid ?? "uid=2000"}) at {adbStatus.host}:{adbStatus.port}
              </Text>
            </View>
          ) : (
            <TouchableOpacity style={styles.primaryBtn} onPress={handleEnableShizuku}>
              <Ionicons name="notifications-outline" size={18} color="#ffffff" />
              <Text style={styles.primaryBtnText}>
                {pairingStarted ? "Re-open Developer Settings" : "Set Up via Wireless Debugging"}
              </Text>
            </TouchableOpacity>
          )}

          {pairingStarted && !adbStatus.connected ? (
            <Text style={[styles.hintText, isDark && styles.metaDark]}>
              In Developer Options: enable Wireless Debugging → tap "Pair device with pairing code" → pull down your
              notification shade and tap "Enter Pairing Code" on the OpenCode notification.
            </Text>
          ) : null}
        </View>

        <TouchableOpacity
          style={[styles.continueBtn, isDark && styles.continueBtnDark]}
          onPress={handleFinish}
        >
          <Text style={[styles.continueBtnText, isDark && styles.continueBtnTextDark]}>
            {adbStatus.connected ? "Continue to Sessions" : "Skip & Continue to Sessions"}
          </Text>
        </TouchableOpacity>
      </ScrollView>
    </SafeAreaView>
  )
}

const styles = StyleSheet.create({
  container: { flex: 1, backgroundColor: "#f8fafc" },
  containerDark: { backgroundColor: "#0a0a0a" },
  content: { padding: 20, gap: 16, flexGrow: 1, justifyContent: "center" },
  hero: { alignItems: "center", marginBottom: 8 },
  iconCircle: {
    width: 68,
    height: 68,
    borderRadius: 34,
    backgroundColor: "#dbeafe",
    alignItems: "center",
    justifyContent: "center",
    marginBottom: 14,
  },
  iconCircleDark: { backgroundColor: "#172554" },
  title: { fontSize: 24, fontWeight: "700", color: "#0f172a" },
  subtitle: { fontSize: 14, color: "#475569", textAlign: "center", marginTop: 6, lineHeight: 20 },
  textDark: { color: "#ffffff" },
  metaDark: { color: "#94a3b8" },
  card: {
    backgroundColor: "#ffffff",
    borderRadius: 14,
    padding: 16,
    borderWidth: 1,
    borderColor: "#e2e8f0",
    gap: 10,
  },
  cardDark: { backgroundColor: "#141414", borderColor: "#262626" },
  rowBetween: { flexDirection: "row", alignItems: "center", justifyContent: "space-between", gap: 8 },
  cardTitle: { fontSize: 16, fontWeight: "600", color: "#0f172a", flex: 1 },
  cardBody: { fontSize: 13, color: "#475569", lineHeight: 19 },
  badgeOk: { backgroundColor: "#dcfce7", paddingHorizontal: 8, paddingVertical: 3, borderRadius: 999 },
  badgeOkText: { color: "#15803d", fontSize: 12, fontWeight: "600" },
  badgeWarn: { backgroundColor: "#fef3c7", paddingHorizontal: 8, paddingVertical: 3, borderRadius: 999 },
  badgeWarnText: { color: "#b45309", fontSize: 12, fontWeight: "600" },
  errorText: { color: "#ef4444", fontSize: 12 },
  primaryBtn: {
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "center",
    gap: 8,
    backgroundColor: "#2563eb",
    paddingVertical: 12,
    borderRadius: 10,
  },
  primaryBtnText: { color: "#ffffff", fontSize: 14, fontWeight: "600" },
  hintText: { fontSize: 12, color: "#475569", lineHeight: 18 },
  connectedBox: {
    flexDirection: "row",
    alignItems: "center",
    gap: 8,
    backgroundColor: "#f0fdf4",
    padding: 10,
    borderRadius: 8,
  },
  connectedText: { color: "#15803d", fontSize: 13, fontWeight: "600", flex: 1 },
  continueBtn: {
    backgroundColor: "#0f172a",
    paddingVertical: 14,
    borderRadius: 12,
    alignItems: "center",
    marginTop: 4,
  },
  continueBtnDark: { backgroundColor: "#ffffff" },
  continueBtnText: { color: "#ffffff", fontSize: 15, fontWeight: "600" },
  continueBtnTextDark: { color: "#0a0a0a" },
})
