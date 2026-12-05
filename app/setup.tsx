import type { Theme } from "../src/lib/theme"
import { useTheme } from "../src/stores/theme"
import { useMemo, useEffect, useState } from "react"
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
import { Ionicons } from "@expo/vector-icons"
import { useStandalone } from "../src/stores/standalone"

export default function SetupScreen() {
  const theme = useTheme()
  const styles = useMemo(() => createStyles(theme), [theme])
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
  }

  return (
    <SafeAreaView style={[styles.container, ]}>
      <ScrollView contentContainerStyle={styles.content}>
        <View style={styles.hero}>
          <View style={[styles.iconCircle, ]}>
            <Ionicons name="terminal" size={34} color={theme.interactive} />
          </View>
          <Text style={[styles.title, ]}>OpenCode Standalone</Text>
          <Text style={[styles.subtitle, ]}>
            Your built-in AI coding engine runs directly on this phone—no PC or external Termux required.
          </Text>
        </View>

        <View style={[styles.card, ]}>
          <View style={styles.rowBetween}>
            <Text style={[styles.cardTitle, ]}>1. Built-in OpenCode Engine</Text>
            {booting ? (
              <ActivityIndicator size="small" color="#1456F7" />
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
          <Text style={[styles.cardBody, ]}>
            {serverStatus?.running
              ? `Running locally on 127.0.0.1:${serverStatus.port} with automatic credentials.`
              : "Starting the embedded Bionic ARM64 OpenCode server..."}
          </Text>
          {error ? <Text style={styles.errorText}>{error}</Text> : null}
        </View>

        <View style={[styles.card, ]}>
          <View style={styles.rowBetween}>
            <Text style={[styles.cardTitle, ]}>2. Shizuku-style ADB Shell (Optional)</Text>
            {adbStatus.connected ? (
              <View style={styles.badgeOk}>
                <Text style={styles.badgeOkText}>uid 2000</Text>
              </View>
            ) : null}
          </View>
          <Text style={[styles.cardBody, ]}>
            Want elevated shell & full device file access (like Shizuku) without root? Tap below to open Developer
            Options—we'll keep a notification in your shade so you can enter your 6-digit Wireless Debugging pairing
            code right from there.
          </Text>

          {adbStatus.connected ? (
            <View style={styles.connectedBox}>
              <Ionicons name="checkmark-circle" size={18} color="#089B00" />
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
            <Text style={[styles.hintText, ]}>
              In Developer Options: enable Wireless Debugging → tap "Pair device with pairing code" → pull down your
              notification shade and tap "Enter Pairing Code" on the OpenCode notification.
            </Text>
          ) : null}
        </View>

        <TouchableOpacity
          style={[styles.continueBtn, ]}
          onPress={handleFinish}
        >
          <Text style={[styles.continueBtnText, ]}>
            {adbStatus.connected ? "Continue to Sessions" : "Skip & Continue to Sessions"}
          </Text>
        </TouchableOpacity>
      </ScrollView>
    </SafeAreaView>
  )
}

const createStyles = (t: Theme) => StyleSheet.create({
container: { flex: 1, backgroundColor: t.background },
content: { padding: 20, gap: 16, flexGrow: 1, justifyContent: "center" },
hero: { alignItems: "center", marginBottom: 8 },
iconCircle: {
    width: 68,
    height: 68,
    borderRadius: 34,
    backgroundColor: t.surfaceInteractiveWeak,
    alignItems: "center",
    justifyContent: "center",
    marginBottom: 14,
  },
title: { fontSize: 24, fontWeight: "700", color: t.textStrong },
subtitle: { fontSize: 14, color: t.textBase, textAlign: "center", marginTop: 6, lineHeight: 20 },
card: {
    backgroundColor: t.surfaceRaised,
    borderRadius: 14,
    padding: 16,
    borderWidth: 1,
    borderColor: t.borderWeak,
    gap: 10,
  },
rowBetween: { flexDirection: "row", alignItems: "center", justifyContent: "space-between", gap: 8 },
cardTitle: { fontSize: 16, fontWeight: "600", color: t.textStrong, flex: 1 },
cardBody: { fontSize: 13, color: t.textBase, lineHeight: 19 },
badgeOk: { backgroundColor: t.surfaceSuccess, paddingHorizontal: 8, paddingVertical: 3, borderRadius: 999 },
badgeOkText: { color: t.success, fontSize: 12, fontWeight: "600" },
badgeWarn: { backgroundColor: t.markdownCodeBg, paddingHorizontal: 8, paddingVertical: 3, borderRadius: 999 },
badgeWarnText: { color: t.warning, fontSize: 12, fontWeight: "600" },
errorText: { color: t.error, fontSize: 12 },
primaryBtn: {
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "center",
    gap: 8,
    backgroundColor: t.interactive,
    paddingVertical: 12,
    borderRadius: 10,
  },
primaryBtnText: { color: t.buttonPrimaryText, fontSize: 14, fontWeight: "600" },
hintText: { fontSize: 12, color: t.textBase, lineHeight: 18 },
connectedBox: {
    flexDirection: "row",
    alignItems: "center",
    gap: 8,
    backgroundColor: t.surfaceSuccess,
    padding: 10,
    borderRadius: 8,
  },
connectedText: { color: t.success, fontSize: 13, fontWeight: "600", flex: 1 },
continueBtn: {
    backgroundColor: t.buttonPrimary,
    paddingVertical: 14,
    borderRadius: 12,
    alignItems: "center",
    marginTop: 4,
  },
continueBtnText: { color: t.buttonPrimaryText, fontSize: 15, fontWeight: "600" },
})
