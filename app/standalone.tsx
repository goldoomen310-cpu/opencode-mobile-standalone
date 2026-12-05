import type { Theme } from "../src/lib/theme"
import { useTheme } from "../src/stores/theme"
import { useMemo, useEffect, useState } from "react"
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
import VirtualRuntime from "../modules/virtual-runtime"
import StandaloneRuntime from "../modules/standalone-runtime"

export default function StandaloneScreen() {
  const theme = useTheme()
  const styles = useMemo(() => createStyles(theme), [theme])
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
  const [dumpPkg, setDumpPkg] = useState("com.robtopx.geometryjump")
  const [dumpOut, setDumpOut] = useState("")
  const [dumpBusy, setDumpBusy] = useState(false)
  const [assetInfo, setAssetInfo] = useState("")
  const [assetToken, setAssetToken] = useState("")

  const refreshAssetInfo = async () => {
    try {
      const s = await VirtualRuntime?.getDecompileAssetsStatus()
      setAssetInfo(
        s?.installed
          ? `Decompile assets installed (version ${s.version ?? "unknown"}) — gadget: ${s.hasGadget ? "yes" : "no"}, frida-server: ${s.hasFridaServer ? "yes" : "no"}`
          : "Decompile assets not downloaded yet (optional; sandbox dump works without them).",
      )
    } catch (e) {
      setAssetInfo(`Asset status failed: ${e instanceof Error ? e.message : String(e)}`)
    }
  }

  useEffect(() => {
    void refreshAssetInfo()
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  const handleDetect = async () => {
    const pkg = dumpPkg.trim()
    if (!pkg) return
    setDumpBusy(true)
    try {
      const info = await VirtualRuntime?.detectTarget(pkg)
      setDumpOut(info ? JSON.stringify(info, null, 2) : "VirtualRuntime module not available in this build")
    } catch (e) {
      setDumpOut(`Detect failed: ${e instanceof Error ? e.message : String(e)}`)
    } finally {
      setDumpBusy(false)
    }
  }

  const handleLiveDump = async () => {
    const pkg = dumpPkg.trim()
    if (!pkg) return
    setDumpBusy(true)
    try {
      const res = await VirtualRuntime?.startLiveDump(pkg, true, true, 1500)
      setDumpOut(
        res
          ? [
              res.success ? "Live dump complete." : "Live dump finished with errors (partial bundle kept).",
              `Dump: ${res.dumpDir}`,
              `DEX: ${res.dexCount}  libs: ${res.libCount}  native bytes: ${res.nativeBytes}  (${res.durationMs} ms)`,
              res.errors.length > 0 ? `Errors:\n${res.errors.join("\n")}` : "Errors: none",
              "Decompile dex/runtime first (decrypted), then static dex/.",
            ].join("\n")
          : "VirtualRuntime module not available in this build",
      )
    } catch (e) {
      setDumpOut(`Live dump failed: ${e instanceof Error ? e.message : String(e)}`)
    } finally {
      setDumpBusy(false)
    }
  }

  const handleDownloadAssets = async () => {
    setDumpBusy(true)
    try {
      const res = await VirtualRuntime?.downloadDecompileAssets(assetToken.trim() || null, false)
      setAssetToken("")
      setDumpOut(
        res
          ? `Decompile assets installed (version ${res.version ?? "unknown"}, ${(res.bytesDownloaded / 1024 / 1024).toFixed(1)} MB downloaded).\n${res.assetsDir}`
          : "VirtualRuntime module not available in this build",
      )
    } catch (e) {
      setDumpOut(
        `Asset download failed: ${e instanceof Error ? e.message : String(e)}\nThis repo is private — paste a GitHub token above, or make the live-dump-assets release public.`,
      )
    } finally {
      setDumpBusy(false)
      void refreshAssetInfo()
    }
  }

  const handleVmLaunch = async () => {
    const pkg = dumpPkg.trim()
    if (!pkg) return
    setDumpBusy(true)
    try {
      const res = await StandaloneRuntime?.launchSandboxApp(pkg)
      setDumpOut(res ? `Launched ${res.package} (exit ${res.exitCode}). Tap Screenshot once it is in the foreground.` : "StandaloneRuntime module not available in this build")
    } catch (e) {
      setDumpOut(`Launch failed: ${e instanceof Error ? e.message : String(e)}\nRequires the Shizuku/ADB bridge (connect above) — the app alone cannot launch other apps.`)
    } finally {
      setDumpBusy(false)
    }
  }

  const handleVmScreenshot = async () => {
    const pkg = dumpPkg.trim()
    if (!pkg) return
    setDumpBusy(true)
    try {
      const res = await StandaloneRuntime?.captureSandboxScreenshot(pkg)
      setDumpOut(
        res
          ? `Screenshot saved (${res.width ?? "?"}x${res.height ?? "?"}, ${res.bytes} bytes):\n${res.path}\nThe agent can inspect this image file directly.`
          : "StandaloneRuntime module not available in this build",
      )
    } catch (e) {
      setDumpOut(`Screenshot failed: ${e instanceof Error ? e.message : String(e)}\nRequires the Shizuku/ADB bridge (connect above).`)
    } finally {
      setDumpBusy(false)
    }
  }

  const handleRemoveAssets = async () => {
    setDumpBusy(true)
    try {
      await VirtualRuntime?.removeDecompileAssets()
      setDumpOut("Decompile assets removed.")
    } catch (e) {
      setDumpOut(`Remove failed: ${e instanceof Error ? e.message : String(e)}`)
    } finally {
      setDumpBusy(false)
      void refreshAssetInfo()
    }
  }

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
    <ScrollView style={[styles.container, ]} contentContainerStyle={styles.content}>
      {error ? (
        <View style={styles.errorBanner}>
          <Text style={styles.errorText}>{error}</Text>
        </View>
      ) : null}

      {/* Section 1: Local OpenCode Server */}
      <View style={[styles.card, ]}>
        <View style={styles.cardHeader}>
          <Ionicons name="terminal-outline" size={20} color={theme.textStrong} />
          <Text style={[styles.cardTitle, ]}>On-Device OpenCode Server</Text>
          <View style={[styles.badge, serverStatus?.running ? styles.badgeGreen : styles.badgeGray]}>
            <Text style={styles.badgeText}>{serverStatus?.running ? "RUNNING" : "STOPPED"}</Text>
          </View>
        </View>

        <Text style={[styles.meta, ]}>
          Binary: {runtimeInfo?.binaryFound ? `Found (${runtimeInfo.arch})` : "Missing libopencode.so (build via CI)"}
        </Text>
        {serverStatus?.url ? (
          <Text style={[styles.meta, ]}>
            URL: {serverStatus.url} {serverStatus.pid ? `(PID ${serverStatus.pid})` : ""}
          </Text>
        ) : null}

        <Text style={[styles.label, ]}>Port</Text>
        <TextInput
          style={[styles.input, ]}
          value={portInput}
          onChangeText={setPortInput}
          keyboardType="numeric"
          placeholder="4096"
          placeholderTextColor="#8F8F8F"
        />

        <Text style={[styles.label, ]}>Workspace Directory</Text>
        <TextInput
          style={[styles.input, ]}
          value={workDirInput}
          onChangeText={setWorkDirInput}
          placeholder="/data/user/0/cc.agentlabs.opencode/files/workspace"
          placeholderTextColor="#8F8F8F"
        />

        <View style={styles.switchRow}>
          <Text style={[styles.switchLabel, ]}>Run server via Shizuku (uid 2000)</Text>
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
      <View style={[styles.card, ]}>
        <View style={styles.cardHeader}>
          <Ionicons name="shield-checkmark-outline" size={20} color={theme.textStrong} />
          <Text style={[styles.cardTitle, ]}>Built-in Shizuku (Wireless ADB)</Text>
          <View style={[styles.badge, adbStatus.connected ? styles.badgeGreen : styles.badgeGray]}>
            <Text style={styles.badgeText}>{adbStatus.connected ? "UID 2000" : "OFFLINE"}</Text>
          </View>
        </View>

        <Text style={[styles.meta, ]}>
          Enable Developer Options → Wireless debugging, then scan or enter the pairing/connect ports.
        </Text>

        <View style={styles.buttonRow}>
          <TouchableOpacity
            style={styles.secondaryBtn}
            onPress={() => void (adbDiscovery.running ? stopAdbDiscovery() : startAdbDiscovery())}
          >
            <Text style={[styles.secondaryBtnText, ]}>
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
            style={[styles.endpointChip, ]}
            onPress={() => {
              setAdbHost(d.host)
              setPairPort(String(d.port))
            }}
          >
            <Text style={[styles.meta, ]}>
              Pair endpoint: {d.host}:{d.port} (tap to fill)
            </Text>
          </TouchableOpacity>
        ))}

        {adbDiscovery.connectDevices.map((d) => (
          <TouchableOpacity
            key={`conn-${d.host}-${d.port}`}
            style={[styles.endpointChip, ]}
            onPress={() => {
              setAdbHost(d.host)
              setConnectPort(String(d.port))
              void handleConnectAdb(d.host, d.port)
            }}
          >
            <Text style={[styles.meta, ]}>
              Connect endpoint: {d.host}:{d.port} (tap to connect)
            </Text>
          </TouchableOpacity>
        ))}

        <Text style={[styles.label, ]}>Host</Text>
        <TextInput
          style={[styles.input, ]}
          value={adbHost}
          onChangeText={setAdbHost}
          placeholder="127.0.0.1"
          placeholderTextColor="#8F8F8F"
        />

        <View style={styles.rowGap}>
          <View style={styles.flex1}>
            <Text style={[styles.label, ]}>Pair Port</Text>
            <TextInput
              style={[styles.input, ]}
              value={pairPort}
              onChangeText={setPairPort}
              keyboardType="numeric"
              placeholder="37755"
              placeholderTextColor="#8F8F8F"
            />
          </View>
          <View style={styles.flex1}>
            <Text style={[styles.label, ]}>6-Digit Code</Text>
            <TextInput
              style={[styles.input, ]}
              value={pairCode}
              onChangeText={setPairCode}
              keyboardType="numeric"
              placeholder="123456"
              placeholderTextColor="#8F8F8F"
            />
          </View>
        </View>
        <TouchableOpacity style={styles.secondaryBtn} onPress={handlePair} disabled={busy}>
          <Text style={[styles.secondaryBtnText, ]}>Pair Device</Text>
        </TouchableOpacity>

        <Text style={[styles.label, ]}>Connect Port</Text>
        <View style={styles.rowGap}>
          <TextInput
            style={[styles.input, styles.flex1, ]}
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

        <Text style={[styles.label, ]}>Quick Shell (Shizuku / Sandbox)</Text>
        <TextInput
          style={[styles.input, ]}
          value={shellCmd}
          onChangeText={setShellCmd}
          placeholder="id && ls -la /sdcard"
          placeholderTextColor="#8F8F8F"
        />
        <View style={styles.switchRow}>
          <Text style={[styles.switchLabel, ]}>Execute as Shizuku (uid 2000)</Text>
          <Switch value={shellUseAdb} onValueChange={setShellUseAdb} />
        </View>
        <TouchableOpacity style={styles.secondaryBtn} onPress={handleRunShell}>
          <Text style={[styles.secondaryBtnText, ]}>Run Shell Command</Text>
        </TouchableOpacity>
        {shellOutput ? (
          <View style={[styles.logBox, ]}>
            <Text style={styles.logText}>{shellOutput}</Text>
          </View>
        ) : null}
      </View>

      {/* Section 3: OpenCode Infinite */}
      <View style={[styles.card, ]}>
        <View style={styles.cardHeader}>
          <Ionicons name="infinite-outline" size={20} color={theme.textStrong} />
          <Text style={[styles.cardTitle, ]}>OpenCode Infinite Recovery</Text>
        </View>

        <View style={styles.switchRow}>
          <Text style={[styles.switchLabel, ]}>Auto-rotate proxy on quota/429</Text>
          <Switch
            value={infiniteEnabled}
            onValueChange={(v) => void updatePrefs({ infiniteEnabled: v })}
          />
        </View>

        <Text style={[styles.meta, ]}>
          Active Proxy: {infiniteActiveProxy || "Direct"} | Rotations: {infiniteRotationsCount}
        </Text>
        {infiniteLastEvent ? (
          <Text style={[styles.meta, ]}>{infiniteLastEvent}</Text>
        ) : null}

        <Text style={[styles.label, ]}>Proxy List URL</Text>
        <TextInput
          style={[styles.input, ]}
          value={proxyUrlInput}
          onChangeText={setProxyUrlInput}
          onEndEditing={() => void updatePrefs({ infiniteProxyListUrl: proxyUrlInput })}
          placeholder="https://..."
          placeholderTextColor="#8F8F8F"
        />

        <Text style={[styles.label, ]}>Custom Proxies (one ip:port per line)</Text>
        <TextInput
          style={[styles.input, styles.multiline, ]}
          value={customProxiesInput}
          onChangeText={setCustomProxiesInput}
          onEndEditing={() => void updatePrefs({ infiniteCustomProxies: customProxiesInput })}
          multiline
          placeholder="http://127.0.0.1:8080"
          placeholderTextColor="#8F8F8F"
        />

        <TouchableOpacity style={styles.secondaryBtn} onPress={() => void rotateProxyAndRestart()} disabled={busy}>
          <Text style={[styles.secondaryBtnText, ]}>Rotate Exit Proxy Now</Text>
        </TouchableOpacity>
      </View>

      {/* Section 4: Live Dump (Virtual Sandbox) */}
      <View style={[styles.card, ]}>
        <View style={styles.cardHeader}>
          <Ionicons name="bug-outline" size={20} color={theme.textStrong} />
          <Text style={[styles.cardTitle, ]}>Live Dump (Virtual Sandbox)</Text>
        </View>

        <Text style={[styles.meta, ]}>
          Loads a target app in-process, runs its Application, and dumps DEX/libs/native while it initializes. Frida decompile assets are an optional download from GitHub — never embedded in the APK.
        </Text>

        <Text style={[styles.label, ]}>Target Package</Text>
        <TextInput
          style={[styles.input, ]}
          value={dumpPkg}
          onChangeText={setDumpPkg}
          placeholder="com.example.game"
          placeholderTextColor="#8F8F8F"
          autoCapitalize="none"
          autoCorrect={false}
        />

        <View style={styles.buttonRow}>
          <TouchableOpacity style={styles.secondaryBtn} onPress={() => void handleDetect()} disabled={dumpBusy}>
            <Text style={styles.secondaryBtnText}>Detect Target</Text>
          </TouchableOpacity>
          <TouchableOpacity style={styles.primaryBtn} onPress={() => void handleLiveDump()} disabled={dumpBusy}>
            {dumpBusy ? (
              <ActivityIndicator color="#fff" size="small" />
            ) : (
              <Text style={styles.primaryBtnText}>Run Live Dump</Text>
            )}
          </TouchableOpacity>
        </View>

        {assetInfo ? <Text style={[styles.meta, ]}>{assetInfo}</Text> : null}

        <Text style={[styles.label, ]}>GitHub Token (optional, private repo — session only)</Text>
        <TextInput
          style={[styles.input, ]}
          value={assetToken}
          onChangeText={setAssetToken}
          placeholder="ghp_... (only if asset download fails with 404)"
          placeholderTextColor="#8F8F8F"
          secureTextEntry
          autoCapitalize="none"
          autoCorrect={false}
        />

        <View style={styles.buttonRow}>
          <TouchableOpacity style={styles.secondaryBtn} onPress={() => void handleVmLaunch()} disabled={dumpBusy}>
            <Text style={styles.secondaryBtnText}>Launch Target</Text>
          </TouchableOpacity>
          <TouchableOpacity style={styles.secondaryBtn} onPress={() => void handleVmScreenshot()} disabled={dumpBusy}>
            <Text style={styles.secondaryBtnText}>Screenshot</Text>
          </TouchableOpacity>
        </View>

        <View style={styles.buttonRow}>
          <TouchableOpacity style={styles.secondaryBtn} onPress={() => void handleDownloadAssets()} disabled={dumpBusy}>
            <Text style={styles.secondaryBtnText}>Download Decompile Assets</Text>
          </TouchableOpacity>
          <TouchableOpacity style={styles.secondaryBtn} onPress={() => void handleRemoveAssets()} disabled={dumpBusy}>
            <Text style={styles.secondaryBtnText}>Remove Assets</Text>
          </TouchableOpacity>
        </View>

        {dumpOut ? (
          <View style={[styles.logBox, ]}>
            <Text style={styles.logText}>{dumpOut}</Text>
          </View>
        ) : null}
      </View>

      {/* Section 5: Server Logs */}
      <View style={[styles.card, ]}>
        <View style={styles.cardHeader}>
          <Ionicons name="document-text-outline" size={20} color={theme.textStrong} />
          <Text style={[styles.cardTitle, ]}>Local Server Logs</Text>
          <TouchableOpacity onPress={() => void refreshStatus()}>
            <Ionicons name="refresh" size={18} color={theme.textStrong} />
          </TouchableOpacity>
        </View>
        <View style={[styles.logBox, ]}>
          <Text style={styles.logText}>
            {serverLogs.length > 0 ? serverLogs.join("\n") : "No logs yet."}
          </Text>
        </View>
      </View>
    </ScrollView>
  )
}

const createStyles = (t: Theme) => StyleSheet.create({
container: { flex: 1, backgroundColor: t.borderWeaker },
content: { padding: 16, gap: 16, paddingBottom: 40 },
errorBanner: { backgroundColor: t.error, padding: 12, borderRadius: 10 },
errorText: { color: "#fff", fontSize: 13 },
card: { backgroundColor: t.surfaceRaised, borderRadius: 12, padding: 16, borderWidth: 1, borderColor: t.borderWeak, gap: 10 },
cardHeader: { flexDirection: "row", alignItems: "center", gap: 8 },
cardTitle: { fontSize: 16, fontWeight: "600", color: t.textStrong, flex: 1 },
meta: { fontSize: 12, color: t.textBase },
label: { fontSize: 12, fontWeight: "600", color: t.textBase, marginTop: 4 },
input: {
    borderWidth: 1,
    borderColor: t.borderWeak,
    borderRadius: 8,
    paddingHorizontal: 12,
    paddingVertical: 8,
    fontSize: 14,
    color: t.textStrong,
    backgroundColor: t.background,
  },
multiline: { minHeight: 68, textAlignVertical: "top" },
switchRow: { flexDirection: "row", alignItems: "center", justifyContent: "space-between", paddingVertical: 4 },
switchLabel: { fontSize: 14, color: t.textStrong, flex: 1 },
buttonRow: { flexDirection: "row", gap: 10, marginTop: 4 },
rowGap: { flexDirection: "row", gap: 10, alignItems: "center" },
flex1: { flex: 1 },
primaryBtn: { backgroundColor: t.interactive, paddingVertical: 10, paddingHorizontal: 16, borderRadius: 8, alignItems: "center", flex: 1 },
dangerBtn: { backgroundColor: t.error, paddingVertical: 10, paddingHorizontal: 16, borderRadius: 8, alignItems: "center" },
primaryBtnText: { color: "#fff", fontWeight: "600", fontSize: 14 },
secondaryBtn: { borderWidth: 1, borderColor: t.borderWeak, paddingVertical: 9, paddingHorizontal: 14, borderRadius: 8, alignItems: "center" },
secondaryBtnText: { color: t.textStrong, fontWeight: "600", fontSize: 13 },
badge: { paddingHorizontal: 8, paddingVertical: 3, borderRadius: 999 },
badgeGreen: { backgroundColor: t.success },
badgeGray: { backgroundColor: "#525252" },
badgeText: { color: "#fff", fontSize: 10, fontWeight: "700" },
endpointChip: { backgroundColor: t.surfaceInteractiveWeak, padding: 8, borderRadius: 8, borderWidth: 1, borderColor: t.surfaceInteractiveWeak },
logBox: { backgroundColor: "#111827", borderRadius: 8, padding: 10, maxHeight: 200 },
logText: { color: t.borderWeak, fontFamily: "monospace", fontSize: 11 },
})
