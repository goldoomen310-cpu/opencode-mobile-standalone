import { useEffect, useMemo, useState } from "react"
import {
  View,
  Text,
  ScrollView,
  TextInput,
  TouchableOpacity,
  Switch,
  StyleSheet,
  Alert,
  ActivityIndicator,
} from "react-native"
import { Ionicons } from "@expo/vector-icons"
import { useStandalone } from "../src/stores/standalone"
import { useTheme } from "../src/stores/theme"
import type { Theme } from "../src/lib/theme"

export default function StandaloneScreen() {
  const theme = useTheme()
  const styles = useMemo(() => createStyles(theme), [theme])

  const {
    loaded,
    runtimeInfo,
    serverStatus,
    serverLogs,
    adbDiscovery,
    adbStatus,
    port,
    workDir,
    useAdbForServer,
    infiniteEnabled,
    infiniteProxyListUrl,
    infiniteCustomProxies,
    infiniteActiveProxy,
    infiniteRotationsCount,
    infiniteLastEvent,
    mcps,
    skills,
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
    loadExtensions,
    saveMcp,
    deleteMcp,
    saveSkill,
    deleteSkill,
  } = useStandalone()

  const [portInput, setPortInput] = useState(String(port))
  const [workDirInput, setWorkDirInput] = useState(workDir)
  const [adbHost, setAdbHost] = useState("127.0.0.1")
  const [adbPort, setAdbPort] = useState("")
  const [pairCode, setPairCode] = useState("")
  const [shellCmd, setShellCmd] = useState("id && ls -la /sdcard")
  const [shellOut, setShellOut] = useState("")
  const [proxyUrlInput, setProxyUrlInput] = useState(infiniteProxyListUrl)
  const [customProxiesInput, setCustomProxiesInput] = useState(infiniteCustomProxies)

  // MCP & Skill form state
  const [mcpName, setMcpName] = useState("")
  const [mcpType, setMcpType] = useState<"remote" | "local">("remote")
  const [mcpTarget, setMcpTarget] = useState("")
  const [skillName, setSkillName] = useState("")
  const [skillContent, setSkillContent] = useState("")

  useEffect(() => {
    load().then(() => loadExtensions())
  }, [])

  useEffect(() => {
    setPortInput(String(port))
    setWorkDirInput(workDir)
    setProxyUrlInput(infiniteProxyListUrl)
    setCustomProxiesInput(infiniteCustomProxies)
  }, [port, workDir, infiniteProxyListUrl, infiniteCustomProxies])

  useEffect(() => {
    if (!adbDiscovery.running) return
    const timer = setInterval(() => {
      refreshStatus()
    }, 2000)
    return () => clearInterval(timer)
  }, [adbDiscovery.running, refreshStatus])

  const handleRestartServer = async () => {
    const parsedPort = Number.parseInt(portInput, 10) || 4096
    await updatePrefs({ port: parsedPort, workDir: workDirInput.trim() })
    await stopServer()
    await startServer(infiniteActiveProxy)
  }

  const handleSetWorkspacePreset = async (dir: string) => {
    setWorkDirInput(dir)
    await updatePrefs({ workDir: dir })
  }

  const handlePair = async () => {
    const p = Number.parseInt(adbPort, 10)
    if (!p || !pairCode.trim()) {
      Alert.alert("Missing fields", "Enter the pairing port and 6-digit Wireless Debugging code.")
      return
    }
    const ok = await pairAdb(adbHost, p, pairCode.trim())
    if (ok) {
      Alert.alert("Paired", "Wireless Debugging paired. Now tap a Connect endpoint or enter the connect port.")
      setPairCode("")
    }
  }

  const handleConnect = async (host = adbHost, portVal?: number) => {
    const p = portVal ?? Number.parseInt(adbPort, 10)
    if (!p) {
      Alert.alert("Missing port", "Enter or select the Wireless Debugging connect port.")
      return
    }
    const res = await connectAdb(host, p)
    if (res.connected) {
      Alert.alert("Connected", `Device Shell connected (${res.uid ?? "uid=2000"})`)
    }
  }

  const handleRunShell = async () => {
    if (!shellCmd.trim()) return
    try {
      const res = await execShell(shellCmd.trim(), adbStatus.connected)
      const combined = [res.stdout, res.stderr].filter(Boolean).join("\n")
      setShellOut(`[exit ${res.exitCode}]\n${combined}`)
    } catch (e) {
      setShellOut(e instanceof Error ? e.message : String(e))
    }
  }

  const handleAddMcp = async () => {
    if (!mcpName.trim() || !mcpTarget.trim()) {
      Alert.alert("Missing fields", "Enter an MCP server name and URL or command.")
      return
    }
    await saveMcp(mcpName.trim(), mcpType, mcpTarget.trim(), true)
    setMcpName("")
    setMcpTarget("")
    Alert.alert("Saved", "MCP server saved to opencode.json.", [
      { text: "Later", style: "cancel" },
      { text: "Restart Server Now", onPress: () => void handleRestartServer() },
    ])
  }

  const handleAddSkill = async () => {
    if (!skillName.trim() || !skillContent.trim()) {
      Alert.alert("Missing fields", "Enter a skill name and SKILL.md content.")
      return
    }
    await saveSkill(skillName.trim(), skillContent)
    setSkillName("")
    setSkillContent("")
    Alert.alert("Saved", "Skill saved to ~/.config/opencode/skills/.")
  }

  if (!loaded) {
    return (
      <View style={styles.center}>
        <ActivityIndicator size="large" color={theme.interactive} />
      </View>
    )
  }

  return (
    <ScrollView style={styles.container} contentContainerStyle={styles.content}>
      {error ? (
        <View style={styles.errorBox}>
          <Text style={styles.errorText}>{error}</Text>
        </View>
      ) : null}

      <View style={styles.card}>
        <View style={styles.rowBetween}>
          <Text style={styles.cardTitle}>On-Device OpenCode Server</Text>
          <View style={[styles.badge, serverStatus?.running ? styles.badgeOk : styles.badgeOff]}>
            <Text style={[styles.badgeText, serverStatus?.running ? styles.badgeOkText : styles.badgeOffText]}>
              {serverStatus?.running ? `Running :${serverStatus.port}` : "Stopped"}
            </Text>
          </View>
        </View>
        <Text style={styles.meta}>
          Binary: {runtimeInfo?.binaryFound ? `Bundled (${runtimeInfo.arch})` : "Missing libopencode.so"}
        </Text>

        <Text style={styles.label}>Port</Text>
        <TextInput
          style={styles.input}
          value={portInput}
          onChangeText={setPortInput}
          keyboardType="numeric"
          placeholder="4096"
          placeholderTextColor={theme.textWeaker}
        />

        <Text style={styles.label}>Workspace Directory</Text>
        <TextInput
          style={styles.input}
          value={workDirInput}
          onChangeText={setWorkDirInput}
          placeholder={runtimeInfo?.workspaceDir || "App workspace"}
          placeholderTextColor={theme.textWeaker}
        />
        <View style={styles.rowGap}>
          <TouchableOpacity
            style={styles.chipBtn}
            onPress={() => handleSetWorkspacePreset(runtimeInfo?.workspaceDir ?? "")}
          >
            <Text style={styles.chipBtnText}>App Workspace</Text>
          </TouchableOpacity>
          <TouchableOpacity style={styles.chipBtn} onPress={() => handleSetWorkspacePreset("/sdcard/OpenCode")}>
            <Text style={styles.chipBtnText}>/sdcard/OpenCode</Text>
          </TouchableOpacity>
        </View>

        <View style={styles.rowGap}>
          <TouchableOpacity style={[styles.btn, styles.btnPrimary]} onPress={handleRestartServer} disabled={busy}>
            <Text style={styles.btnPrimaryText}>{serverStatus?.running ? "Restart Server" : "Start Server"}</Text>
          </TouchableOpacity>
          {serverStatus?.running ? (
            <TouchableOpacity style={[styles.btn, styles.btnSecondary]} onPress={stopServer} disabled={busy}>
              <Text style={styles.btnSecondaryText}>Stop</Text>
            </TouchableOpacity>
          ) : null}
        </View>
      </View>

      <View style={styles.card}>
        <View style={styles.rowBetween}>
          <Text style={styles.cardTitle}>Device Shell (Wireless ADB · uid 2000)</Text>
          <View style={[styles.badge, adbStatus.connected ? styles.badgeOk : styles.badgeOff]}>
            <Text style={[styles.badgeText, adbStatus.connected ? styles.badgeOkText : styles.badgeOffText]}>
              {adbStatus.connected ? "Connected" : "Disconnected"}
            </Text>
          </View>
        </View>
        {adbStatus.uid ? <Text style={styles.meta}>{adbStatus.uid}</Text> : null}

        <TouchableOpacity style={[styles.btn, styles.btnPrimary]} onPress={() => void startShizukuNotificationSetup()}>
          <Ionicons name="notifications-outline" size={16} color={theme.buttonPrimaryText} />
          <Text style={styles.btnPrimaryText}>
            {adbStatus.connected ? "Re-pair via Notification + Developer Settings" : "Pair via Notification + Developer Settings"}
          </Text>
        </TouchableOpacity>

        <View style={styles.rowGap}>
          <TouchableOpacity
            style={[styles.btn, styles.btnSecondary]}
            onPress={adbDiscovery.running ? stopAdbDiscovery : startAdbDiscovery}
          >
            <Text style={styles.btnSecondaryText}>{adbDiscovery.running ? "Stop mDNS" : "Scan mDNS"}</Text>
          </TouchableOpacity>
          {adbStatus.connected ? (
            <TouchableOpacity style={[styles.btn, styles.btnSecondary]} onPress={disconnectAdb}>
              <Text style={styles.btnSecondaryText}>Disconnect</Text>
            </TouchableOpacity>
          ) : null}
        </View>

        {adbDiscovery.pairDevices.map((d) => (
          <TouchableOpacity
            key={`pair-${d.name}-${d.port}`}
            style={styles.endpointRow}
            onPress={() => {
              setAdbHost(d.host)
              setAdbPort(String(d.port))
            }}
          >
            <Text style={styles.endpointText}>Pair: {d.host}:{d.port}</Text>
          </TouchableOpacity>
        ))}

        {adbDiscovery.connectDevices.map((d) => (
          <TouchableOpacity
            key={`conn-${d.name}-${d.port}`}
            style={styles.endpointRow}
            onPress={() => handleConnect(d.host, d.port)}
          >
            <Text style={styles.endpointText}>Tap to Connect: {d.host}:{d.port}</Text>
          </TouchableOpacity>
        ))}

        <View style={styles.rowGap}>
          <TextInput
            style={[styles.input, { flex: 1 }]}
            value={adbHost}
            onChangeText={setAdbHost}
            placeholder="127.0.0.1"
            placeholderTextColor={theme.textWeaker}
          />
          <TextInput
            style={[styles.input, { width: 92 }]}
            value={adbPort}
            onChangeText={setAdbPort}
            keyboardType="numeric"
            placeholder="Port"
            placeholderTextColor={theme.textWeaker}
          />
        </View>

        <View style={styles.rowGap}>
          <TextInput
            style={[styles.input, { flex: 1 }]}
            value={pairCode}
            onChangeText={setPairCode}
            keyboardType="numeric"
            placeholder="6-digit pairing PIN"
            placeholderTextColor={theme.textWeaker}
          />
          <TouchableOpacity style={[styles.btn, styles.btnSecondary]} onPress={handlePair}>
            <Text style={styles.btnSecondaryText}>Pair</Text>
          </TouchableOpacity>
          <TouchableOpacity style={[styles.btn, styles.btnSecondary]} onPress={() => handleConnect()}>
            <Text style={styles.btnSecondaryText}>Connect</Text>
          </TouchableOpacity>
        </View>

        <Text style={styles.label}>Quick Shell ({adbStatus.connected ? "uid=2000 ADB" : "App Sandbox"})</Text>
        <View style={styles.rowGap}>
          <TextInput
            style={[styles.input, { flex: 1 }]}
            value={shellCmd}
            onChangeText={setShellCmd}
            placeholder="id && ls -la /sdcard"
            placeholderTextColor={theme.textWeaker}
          />
          <TouchableOpacity style={[styles.btn, styles.btnPrimary]} onPress={handleRunShell}>
            <Text style={styles.btnPrimaryText}>Run</Text>
          </TouchableOpacity>
        </View>
        {shellOut ? (
          <View style={styles.logBox}>
            <Text style={styles.logText}>{shellOut}</Text>
          </View>
        ) : null}
      </View>

      <View style={styles.card}>
        <View style={styles.rowBetween}>
          <Text style={styles.cardTitle}>MCP Servers (~/.config/opencode/opencode.json)</Text>
          <TouchableOpacity style={styles.chipBtn} onPress={() => void handleRestartServer()}>
            <Text style={styles.chipBtnText}>Apply & Restart</Text>
          </TouchableOpacity>
        </View>
        {mcps.map((m) => (
          <View key={m.name} style={styles.itemRow}>
            <View style={{ flex: 1 }}>
              <Text style={styles.itemTitle}>{m.name} ({m.type})</Text>
              <Text style={styles.meta} numberOfLines={1}>{m.target}</Text>
            </View>
            <Switch
              value={m.enabled}
              onValueChange={(v) => void saveMcp(m.name, m.type, m.target, v)}
            />
            {m.name !== "android_device" ? (
              <TouchableOpacity onPress={() => void deleteMcp(m.name)}>
                <Ionicons name="trash-outline" size={18} color={theme.error} />
              </TouchableOpacity>
            ) : null}
          </View>
        ))}
        <View style={styles.rowGap}>
          <TextInput
            style={[styles.input, { flex: 1 }]}
            value={mcpName}
            onChangeText={setMcpName}
            placeholder="MCP name"
            placeholderTextColor={theme.textWeaker}
          />
          <TouchableOpacity
            style={styles.chipBtn}
            onPress={() => setMcpType(mcpType === "remote" ? "local" : "remote")}
          >
            <Text style={styles.chipBtnText}>{mcpType}</Text>
          </TouchableOpacity>
        </View>
        <View style={styles.rowGap}>
          <TextInput
            style={[styles.input, { flex: 1 }]}
            value={mcpTarget}
            onChangeText={setMcpTarget}
            placeholder={mcpType === "remote" ? "http://127.0.0.1:4097/mcp" : "npx -y @modelcontextprotocol/..."}
            placeholderTextColor={theme.textWeaker}
          />
          <TouchableOpacity style={[styles.btn, styles.btnSecondary]} onPress={handleAddMcp}>
            <Text style={styles.btnSecondaryText}>Add</Text>
          </TouchableOpacity>
        </View>
      </View>

      <View style={styles.card}>
        <Text style={styles.cardTitle}>Agent Skills (~/.config/opencode/skills/)</Text>
        {skills.map((s) => (
          <View key={s.name} style={styles.itemRow}>
            <View style={{ flex: 1 }}>
              <Text style={styles.itemTitle}>{s.name}</Text>
              <Text style={styles.meta} numberOfLines={2}>{s.content.replace(/\s+/g, " ").slice(0, 90)}</Text>
            </View>
            <TouchableOpacity onPress={() => void deleteSkill(s.name)}>
              <Ionicons name="trash-outline" size={18} color={theme.error} />
            </TouchableOpacity>
          </View>
        ))}
        <TextInput
          style={styles.input}
          value={skillName}
          onChangeText={setSkillName}
          placeholder="Skill folder name (e.g. my-workflow)"
          placeholderTextColor={theme.textWeaker}
        />
        <TextInput
          style={[styles.input, { minHeight: 72, textAlignVertical: "top" }]}
          value={skillContent}
          onChangeText={setSkillContent}
          multiline
          placeholder="SKILL.md instructions..."
          placeholderTextColor={theme.textWeaker}
        />
        <TouchableOpacity style={[styles.btn, styles.btnSecondary]} onPress={handleAddSkill}>
          <Text style={styles.btnSecondaryText}>Save Skill</Text>
        </TouchableOpacity>
      </View>

      <View style={styles.card}>
        <View style={styles.rowBetween}>
          <Text style={styles.cardTitle}>OpenCode Infinite Mode</Text>
          <Switch
            value={infiniteEnabled}
            onValueChange={(v) => void updatePrefs({ infiniteEnabled: v })}
          />
        </View>
        <Text style={styles.meta}>
          Rotations: {infiniteRotationsCount} · Active Proxy: {infiniteActiveProxy ?? "Direct"}
        </Text>
        {infiniteLastEvent ? <Text style={styles.meta}>{infiniteLastEvent}</Text> : null}
        <TextInput
          style={styles.input}
          value={proxyUrlInput}
          onChangeText={setProxyUrlInput}
          placeholder="Proxy list URL"
          placeholderTextColor={theme.textWeaker}
        />
        <TextInput
          style={styles.input}
          value={customProxiesInput}
          onChangeText={setCustomProxiesInput}
          placeholder="Custom proxies (comma or newline separated)"
          placeholderTextColor={theme.textWeaker}
        />
        <View style={styles.rowGap}>
          <TouchableOpacity
            style={[styles.btn, styles.btnSecondary]}
            onPress={() =>
              void updatePrefs({
                infiniteProxyListUrl: proxyUrlInput.trim(),
                infiniteCustomProxies: customProxiesInput,
              })
            }
          >
            <Text style={styles.btnSecondaryText}>Save Proxies</Text>
          </TouchableOpacity>
          <TouchableOpacity style={[styles.btn, styles.btnPrimary]} onPress={() => void rotateProxyAndRestart()}>
            <Text style={styles.btnPrimaryText}>Rotate Now</Text>
          </TouchableOpacity>
        </View>
      </View>

      <View style={styles.card}>
        <View style={styles.rowBetween}>
          <Text style={styles.cardTitle}>Server Logs</Text>
          <TouchableOpacity onPress={() => void refreshStatus()}>
            <Ionicons name="refresh" size={18} color={theme.interactive} />
          </TouchableOpacity>
        </View>
        <View style={styles.logBox}>
          <Text style={styles.logText}>
            {serverLogs.length > 0 ? serverLogs.slice(-40).join("\n") : "No logs yet."}
          </Text>
        </View>
      </View>
    </ScrollView>
  )
}

function createStyles(theme: Theme) {
  return StyleSheet.create({
    container: { flex: 1, backgroundColor: theme.background },
    content: { padding: 16, gap: 14, paddingBottom: 40 },
    center: { flex: 1, justifyContent: "center", alignItems: "center", backgroundColor: theme.background },
    errorBox: { backgroundColor: theme.surfaceCritical, padding: 12, borderRadius: 10 },
    errorText: { color: theme.error, fontSize: 13 },
    card: {
      backgroundColor: theme.surface,
      borderRadius: 14,
      padding: 14,
      borderWidth: 1,
      borderColor: theme.borderWeak,
      gap: 10,
    },
    rowBetween: { flexDirection: "row", alignItems: "center", justifyContent: "space-between", gap: 8 },
    rowGap: { flexDirection: "row", alignItems: "center", gap: 8 },
    cardTitle: { fontSize: 15, fontWeight: "600", color: theme.textStrong, flex: 1 },
    label: { fontSize: 12, fontWeight: "600", color: theme.textWeak, marginTop: 2 },
    meta: { fontSize: 12, color: theme.textWeak },
    badge: { paddingHorizontal: 8, paddingVertical: 3, borderRadius: 999 },
    badgeOk: { backgroundColor: theme.surfaceSuccess },
    badgeOff: { backgroundColor: theme.surfaceRaised },
    badgeText: { fontSize: 12, fontWeight: "600" },
    badgeOkText: { color: theme.success },
    badgeOffText: { color: theme.textWeak },
    input: {
      backgroundColor: theme.surfaceRaised,
      borderWidth: 1,
      borderColor: theme.borderWeak,
      borderRadius: 8,
      paddingHorizontal: 10,
      paddingVertical: 8,
      fontSize: 13,
      color: theme.textStrong,
    },
    btn: {
      flexDirection: "row",
      alignItems: "center",
      justifyContent: "center",
      gap: 6,
      paddingHorizontal: 14,
      paddingVertical: 10,
      borderRadius: 9,
    },
    btnPrimary: { backgroundColor: theme.buttonPrimary, flex: 1 },
    btnPrimaryText: { color: theme.buttonPrimaryText, fontSize: 13, fontWeight: "600" },
    btnSecondary: {
      backgroundColor: theme.surfaceRaised,
      borderWidth: 1,
      borderColor: theme.borderWeak,
    },
    btnSecondaryText: { color: theme.textStrong, fontSize: 13, fontWeight: "600" },
    chipBtn: {
      backgroundColor: theme.surfaceRaised,
      borderWidth: 1,
      borderColor: theme.borderWeak,
      paddingHorizontal: 10,
      paddingVertical: 6,
      borderRadius: 999,
    },
    chipBtnText: { color: theme.textBase, fontSize: 12, fontWeight: "500" },
    endpointRow: {
      backgroundColor: theme.surfaceRaised,
      padding: 10,
      borderRadius: 8,
      borderWidth: 1,
      borderColor: theme.borderWeak,
    },
    endpointText: { color: theme.interactive, fontSize: 13, fontWeight: "500" },
    itemRow: {
      flexDirection: "row",
      alignItems: "center",
      gap: 10,
      paddingVertical: 6,
      borderBottomWidth: StyleSheet.hairlineWidth,
      borderBottomColor: theme.borderWeak,
    },
    itemTitle: { fontSize: 13, fontWeight: "600", color: theme.textStrong },
    logBox: {
      backgroundColor: theme.markdownCodeBg,
      padding: 10,
      borderRadius: 8,
    },
    logText: { fontFamily: "monospace", fontSize: 11, color: theme.textBase },
  })
}
