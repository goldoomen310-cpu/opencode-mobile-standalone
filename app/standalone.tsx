import { useEffect, useState } from "react"
import {
  View,
  Text,
  ScrollView,
  TouchableOpacity,
  TextInput,
  Switch,
  StyleSheet,
  useColorScheme,
  Alert,
  ActivityIndicator,
} from "react-native"
import { Ionicons } from "@expo/vector-icons"
import { router } from "expo-router"
import { useStandalone } from "../src/stores/standalone"

export default function StandaloneScreen() {
  const isDark = useColorScheme() === "dark"
  const {
    port,
    workDir,
    useAdbForServer,
    infiniteEnabled,
    infiniteProxyListUrl,
    infiniteCustomProxies,
    infiniteActiveProxy,
    infiniteRotationsCount,
    infiniteLastEvent,
    runtimeInfo,
    serverStatus,
    serverLogs,
    adbDiscovery,
    adbStatus,
    busy,
    error,
    load,
    refreshStatus,
    updatePrefs,
    startServer,
    stopServer,
    rotateProxyAndRestart,
    startShizukuNotificationSetup,
    startAdbDiscovery,
    stopAdbDiscovery,
    pairAdb,
    connectAdb,
    disconnectAdb,
    execShell,
  } = useStandalone()


  const [portInput, setPortInput] = useState(String(port))
  const [workDirInput, setWorkDirInput] = useState(workDir)
  const [adbHost, setAdbHost] = useState("127.0.0.1")
  const [pairPort, setPairPort] = useState("")
  const [pairCode, setPairCode] = useState("")
  const [connectPort, setConnectPort] = useState("")
  const [shellCmd, setShellCmd] = useState("id && ls -la /sdcard")
  const [shellUseAdb, setShellUseAdb] = useState(true)
  const [shellOutput, setShellOutput] = useState("")
  const [proxyUrlInput, setProxyUrlInput] = useState(infiniteProxyListUrl)
  const [customProxiesInput, setCustomProxiesInput] = useState(infiniteCustomProxies)

  useEffect(() => {
    void load()
  }, [load])

  useEffect(() => {
    setPortInput(String(port))
    if (workDir) setWorkDirInput(workDir)
    setProxyUrlInput(infiniteProxyListUrl)
    setCustomProxiesInput(infiniteCustomProxies)
  }, [port, workDir, infiniteProxyListUrl, infiniteCustomProxies])

  useEffect(() => {
    if (!adbDiscovery.running) return
    const timer = setInterval(() => {
      void refreshStatus()
    }, 2000)
    return () => clearInterval(timer)
  }, [adbDiscovery.running, refreshStatus])

  const handleStartAndConnect = async () => {
    const parsedPort = Math.max(1024, Math.min(65535, Number(portInput) || 4096))
    await updatePrefs({ port: parsedPort, workDir: workDirInput.trim() })
    const status = await startServer()
    if (!status?.running && !useStandalone.getState().serverStatus?.running) {
      Alert.alert("Server failed to start", useStandalone.getState().serverStatus?.lastError || "Check logs below")
      return
    }

    router.replace("/(tabs)")
  }

  const handlePair = async () => {
    const p = Number(pairPort)
    if (!p || !pairCode.trim()) {
      Alert.alert("Missing fields", "Enter the Wireless Debugging pairing port and 6-digit code.")
      return
    }
    const ok = await pairAdb(adbHost.trim() || "127.0.0.1", p, pairCode.trim())
    if (ok) {
      Alert.alert("Paired", "Wireless Debugging paired! Now tap Connect with the main debugging port.")
    } else {
      Alert.alert("Pairing failed", useStandalone.getState().error || "Verify host, port, and 6-digit code.")
    }
  }

  const handleConnectAdb = async (hostOverride?: string, portOverride?: number) => {
    const h = hostOverride || adbHost.trim() || "127.0.0.1"
    const p = portOverride || Number(connectPort)
    if (!p) {
      Alert.alert("Missing port", "Enter or select the Wireless Debugging connect port.")
      return
    }
    const res = await connectAdb(h, p)
    if (!res.connected) {
      Alert.alert("ADB Connect failed", res.lastError || "Ensure Wireless Debugging is enabled and paired.")
    }
  }

  const handleRunShell = async () => {
    if (!shellCmd.trim()) return
    try {
      const res = await execShell(shellCmd.trim(), shellUseAdb && adbStatus.connected)
      const combined = [
        res.stdout?.trim(),
        res.stderr?.trim() ? `[stderr]\n${res.stderr.trim()}` : "",
        `[exit ${res.exitCode}]`,
      ]
        .filter(Boolean)
        .join("\n")
      setShellOutput(combined)
    } catch (e) {
      setShellOutput(`Error: ${e instanceof Error ? e.message : String(e)}`)
    }
  }

  return (
    <ScrollView style={[styles.container, isDark && styles.containerDark]} contentContainerStyle={styles.content}>
      {error ? (
        <View style={styles.errorBanner}>
          <Text style={styles.errorText}>{error}</Text>
        </View>
      ) : null}

      {/* Section 1: Local OpenCode Server */}
      <View style={[styles.card, isDark && styles.cardDark]}>
        <View style={styles.cardHeader}>
          <Ionicons name="terminal-outline" size={20} color={isDark ? "#EDEDED" : "#171717"} />
          <Text style={[styles.cardTitle, isDark && styles.textDark]}>On-Device OpenCode Server</Text>
          <View style={[styles.badge, serverStatus?.running ? styles.badgeGreen : styles.badgeGray]}>
            <Text style={styles.badgeText}>{serverStatus?.running ? "RUNNING" : "STOPPED"}</Text>
          </View>
        </View>

        <Text style={[styles.meta, isDark && styles.metaDark]}>
          Binary: {runtimeInfo?.binaryFound ? `Found (${runtimeInfo.arch})` : "Missing libopencode.so (build via CI)"}
        </Text>
        {serverStatus?.url ? (
          <Text style={[styles.meta, isDark && styles.metaDark]}>
            URL: {serverStatus.url} {serverStatus.pid ? `(PID ${serverStatus.pid})` : ""}
          </Text>
        ) : null}

        <Text style={[styles.label, isDark && styles.metaDark]}>Port</Text>
        <TextInput
          style={[styles.input, isDark && styles.inputDark]}
          value={portInput}
          onChangeText={setPortInput}
          keyboardType="numeric"
          placeholder="4096"
          placeholderTextColor="#8F8F8F"
        />

        <Text style={[styles.label, isDark && styles.metaDark]}>Workspace Directory</Text>
        <TextInput
          style={[styles.input, isDark && styles.inputDark]}
          value={workDirInput}
          onChangeText={setWorkDirInput}
          placeholder="/data/user/0/cc.agentlabs.opencode/files/workspace"
          placeholderTextColor="#8F8F8F"
        />

        <View style={styles.switchRow}>
          <Text style={[styles.switchLabel, isDark && styles.textDark]}>Run server via Shizuku (uid 2000)</Text>
          <Switch
            value={useAdbForServer}
            onValueChange={(v) => void updatePrefs({ useAdbForServer: v })}
          />
        </View>

        <View style={styles.buttonRow}>
          <TouchableOpacity style={styles.primaryBtn} onPress={handleStartAndConnect} disabled={busy}>
            {busy ? (
              <ActivityIndicator color="#fff" size="small" />
            ) : (
              <Text style={styles.primaryBtnText}>
                {serverStatus?.running ? "Restart & Connect" : "Start & Connect"}
              </Text>
            )}
          </TouchableOpacity>
          {serverStatus?.running ? (
            <TouchableOpacity style={styles.dangerBtn} onPress={() => void stopServer()} disabled={busy}>
              <Text style={styles.primaryBtnText}>Stop</Text>
            </TouchableOpacity>
          ) : null}
        </View>
      </View>

      {/* Section 2: Built-in Shizuku (Wireless ADB) */}
      <View style={[styles.card, isDark && styles.cardDark]}>
        <View style={styles.cardHeader}>
          <Ionicons name="shield-checkmark-outline" size={20} color={isDark ? "#EDEDED" : "#171717"} />
          <Text style={[styles.cardTitle, isDark && styles.textDark]}>Built-in Shizuku (Wireless ADB)</Text>
          <View style={[styles.badge, adbStatus.connected ? styles.badgeGreen : styles.badgeGray]}>
            <Text style={styles.badgeText}>{adbStatus.connected ? "UID 2000" : "OFFLINE"}</Text>
          </View>
        </View>

        <Text style={[styles.meta, isDark && styles.metaDark]}>
          Enable Developer Options → Wireless debugging, then scan or enter the pairing/connect ports.
        </Text>

        <View style={styles.buttonRow}>
          <TouchableOpacity
            style={styles.secondaryBtn}
            onPress={() => void (adbDiscovery.running ? stopAdbDiscovery() : startAdbDiscovery())}
          >
            <Text style={[styles.secondaryBtnText, isDark && styles.textDark]}>
              {adbDiscovery.running ? "Stop mDNS Scan" : "Scan Wireless Debugging"}
            </Text>
          </TouchableOpacity>
          {adbStatus.connected ? (
            <TouchableOpacity style={styles.dangerBtn} onPress={() => void disconnectAdb()}>
              <Text style={styles.primaryBtnText}>Disconnect</Text>
            </TouchableOpacity>
          ) : null}
        </View>

        {adbDiscovery.pairDevices.map((d) => (
          <TouchableOpacity
            key={`pair-${d.host}-${d.port}`}
            style={[styles.endpointChip, isDark && styles.endpointChipDark]}
            onPress={() => {
              setAdbHost(d.host)
              setPairPort(String(d.port))
            }}
          >
            <Text style={[styles.meta, isDark && styles.textDark]}>
              Pair endpoint: {d.host}:{d.port} (tap to fill)
            </Text>
          </TouchableOpacity>
        ))}

        {adbDiscovery.connectDevices.map((d) => (
          <TouchableOpacity
            key={`conn-${d.host}-${d.port}`}
            style={[styles.endpointChip, isDark && styles.endpointChipDark]}
            onPress={() => {
              setAdbHost(d.host)
              setConnectPort(String(d.port))
              void handleConnectAdb(d.host, d.port)
            }}
          >
            <Text style={[styles.meta, isDark && styles.textDark]}>
              Connect endpoint: {d.host}:{d.port} (tap to connect)
            </Text>
          </TouchableOpacity>
        ))}

        <Text style={[styles.label, isDark && styles.metaDark]}>Host</Text>
        <TextInput
          style={[styles.input, isDark && styles.inputDark]}
          value={adbHost}
          onChangeText={setAdbHost}
          placeholder="127.0.0.1"
          placeholderTextColor="#8F8F8F"
        />

        <View style={styles.rowGap}>
          <View style={styles.flex1}>
            <Text style={[styles.label, isDark && styles.metaDark]}>Pair Port</Text>
            <TextInput
              style={[styles.input, isDark && styles.inputDark]}
              value={pairPort}
              onChangeText={setPairPort}
              keyboardType="numeric"
              placeholder="37755"
              placeholderTextColor="#8F8F8F"
            />
          </View>
          <View style={styles.flex1}>
            <Text style={[styles.label, isDark && styles.metaDark]}>6-Digit Code</Text>
            <TextInput
              style={[styles.input, isDark && styles.inputDark]}
              value={pairCode}
              onChangeText={setPairCode}
              keyboardType="numeric"
              placeholder="123456"
              placeholderTextColor="#8F8F8F"
            />
          </View>
        </View>
        <TouchableOpacity style={styles.secondaryBtn} onPress={handlePair} disabled={busy}>
          <Text style={[styles.secondaryBtnText, isDark && styles.textDark]}>Pair Device</Text>
        </TouchableOpacity>

        <Text style={[styles.label, isDark && styles.metaDark]}>Connect Port</Text>
        <View style={styles.rowGap}>
          <TextInput
            style={[styles.input, styles.flex1, isDark && styles.inputDark]}
            value={connectPort}
            onChangeText={setConnectPort}
            keyboardType="numeric"
            placeholder="41234"
            placeholderTextColor="#8F8F8F"
          />
          <TouchableOpacity style={styles.primaryBtn} onPress={() => void handleConnectAdb()} disabled={busy}>
            <Text style={styles.primaryBtnText}>Connect</Text>
          </TouchableOpacity>
        </View>

        <Text style={[styles.label, isDark && styles.metaDark]}>Quick Shell (Shizuku / Sandbox)</Text>
        <TextInput
          style={[styles.input, isDark && styles.inputDark]}
          value={shellCmd}
          onChangeText={setShellCmd}
          placeholder="id && ls -la /sdcard"
          placeholderTextColor="#8F8F8F"
        />
        <View style={styles.switchRow}>
          <Text style={[styles.switchLabel, isDark && styles.textDark]}>Execute as Shizuku (uid 2000)</Text>
          <Switch value={shellUseAdb} onValueChange={setShellUseAdb} />
        </View>
        <TouchableOpacity style={styles.secondaryBtn} onPress={handleRunShell}>
          <Text style={[styles.secondaryBtnText, isDark && styles.textDark]}>Run Shell Command</Text>
        </TouchableOpacity>
        {shellOutput ? (
          <View style={[styles.logBox, isDark && styles.logBoxDark]}>
            <Text style={styles.logText}>{shellOutput}</Text>
          </View>
        ) : null}
      </View>

      {/* Section 3: OpenCode Infinite */}
      <View style={[styles.card, isDark && styles.cardDark]}>
        <View style={styles.cardHeader}>
          <Ionicons name="infinite-outline" size={20} color={isDark ? "#EDEDED" : "#171717"} />
          <Text style={[styles.cardTitle, isDark && styles.textDark]}>OpenCode Infinite Recovery</Text>
        </View>

        <View style={styles.switchRow}>
          <Text style={[styles.switchLabel, isDark && styles.textDark]}>Auto-rotate proxy on quota/429</Text>
          <Switch
            value={infiniteEnabled}
            onValueChange={(v) => void updatePrefs({ infiniteEnabled: v })}
          />
        </View>

        <Text style={[styles.meta, isDark && styles.metaDark]}>
          Active Proxy: {infiniteActiveProxy || "Direct"} | Rotations: {infiniteRotationsCount}
        </Text>
        {infiniteLastEvent ? (
          <Text style={[styles.meta, isDark && styles.metaDark]}>{infiniteLastEvent}</Text>
        ) : null}

        <Text style={[styles.label, isDark && styles.metaDark]}>Proxy List URL</Text>
        <TextInput
          style={[styles.input, isDark && styles.inputDark]}
          value={proxyUrlInput}
          onChangeText={setProxyUrlInput}
          onEndEditing={() => void updatePrefs({ infiniteProxyListUrl: proxyUrlInput })}
          placeholder="https://..."
          placeholderTextColor="#8F8F8F"
        />

        <Text style={[styles.label, isDark && styles.metaDark]}>Custom Proxies (one ip:port per line)</Text>
        <TextInput
          style={[styles.input, styles.multiline, isDark && styles.inputDark]}
          value={customProxiesInput}
          onChangeText={setCustomProxiesInput}
          onEndEditing={() => void updatePrefs({ infiniteCustomProxies: customProxiesInput })}
          multiline
          placeholder="http://127.0.0.1:8080"
          placeholderTextColor="#8F8F8F"
        />

        <TouchableOpacity style={styles.secondaryBtn} onPress={() => void rotateProxyAndRestart()} disabled={busy}>
          <Text style={[styles.secondaryBtnText, isDark && styles.textDark]}>Rotate Exit Proxy Now</Text>
        </TouchableOpacity>
      </View>

      {/* Section 4: Server Logs */}
      <View style={[styles.card, isDark && styles.cardDark]}>
        <View style={styles.cardHeader}>
          <Ionicons name="document-text-outline" size={20} color={isDark ? "#EDEDED" : "#171717"} />
          <Text style={[styles.cardTitle, isDark && styles.textDark]}>Local Server Logs</Text>
          <TouchableOpacity onPress={() => void refreshStatus()}>
            <Ionicons name="refresh" size={18} color={isDark ? "#EDEDED" : "#171717"} />
          </TouchableOpacity>
        </View>
        <View style={[styles.logBox, isDark && styles.logBoxDark]}>
          <Text style={styles.logText}>
            {serverLogs.length > 0 ? serverLogs.join("\n") : "No logs yet."}
          </Text>
        </View>
      </View>
    </ScrollView>
  )
}

const styles = StyleSheet.create({
  container: { flex: 1, backgroundColor: "#F0F0F0" },
  containerDark: { backgroundColor: "#121212" },
  content: { padding: 16, gap: 16, paddingBottom: 40 },
  errorBanner: { backgroundColor: "#CB321C", padding: 12, borderRadius: 10 },
  errorText: { color: "#fff", fontSize: 13 },
  card: { backgroundColor: "#fff", borderRadius: 12, padding: 16, borderWidth: 1, borderColor: "#e5e5e5", gap: 10 },
  cardDark: { backgroundColor: "#141414", borderColor: "#282828" },
  cardHeader: { flexDirection: "row", alignItems: "center", gap: 8 },
  cardTitle: { fontSize: 16, fontWeight: "600", color: "#171717", flex: 1 },
  textDark: { color: "#EDEDED" },
  meta: { fontSize: 12, color: "#6F6F6F" },
  metaDark: { color: "#A0A0A0" },
  label: { fontSize: 12, fontWeight: "600", color: "#444", marginTop: 4 },
  input: {
    borderWidth: 1,
    borderColor: "#d4d4d4",
    borderRadius: 8,
    paddingHorizontal: 12,
    paddingVertical: 8,
    fontSize: 14,
    color: "#171717",
    backgroundColor: "#F8F8F8",
  },
  inputDark: { borderColor: "#333", backgroundColor: "#1C1C1C", color: "#EDEDED" },
  multiline: { minHeight: 68, textAlignVertical: "top" },
  switchRow: { flexDirection: "row", alignItems: "center", justifyContent: "space-between", paddingVertical: 4 },
  switchLabel: { fontSize: 14, color: "#171717", flex: 1 },
  buttonRow: { flexDirection: "row", gap: 10, marginTop: 4 },
  rowGap: { flexDirection: "row", gap: 10, alignItems: "center" },
  flex1: { flex: 1 },
  primaryBtn: { backgroundColor: "#2563eb", paddingVertical: 10, paddingHorizontal: 16, borderRadius: 8, alignItems: "center", flex: 1 },
  dangerBtn: { backgroundColor: "#CB321C", paddingVertical: 10, paddingHorizontal: 16, borderRadius: 8, alignItems: "center" },
  primaryBtnText: { color: "#fff", fontWeight: "600", fontSize: 14 },
  secondaryBtn: { borderWidth: 1, borderColor: "#d4d4d4", paddingVertical: 9, paddingHorizontal: 14, borderRadius: 8, alignItems: "center" },
  secondaryBtnText: { color: "#171717", fontWeight: "600", fontSize: 13 },
  badge: { paddingHorizontal: 8, paddingVertical: 3, borderRadius: 999 },
  badgeGreen: { backgroundColor: "#089B00" },
  badgeGray: { backgroundColor: "#525252" },
  badgeText: { color: "#fff", fontSize: 10, fontWeight: "700" },
  endpointChip: { backgroundColor: "#E8EEFF", padding: 8, borderRadius: 8, borderWidth: 1, borderColor: "#E8EEFF" },
  endpointChipDark: { backgroundColor: "#1C1C1C", borderColor: "#334155" },
  logBox: { backgroundColor: "#111827", borderRadius: 8, padding: 10, maxHeight: 200 },
  logBoxDark: { backgroundColor: "#000000" },
  logText: { color: "#E5E5E5", fontFamily: "monospace", fontSize: 11 },
})
