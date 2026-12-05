import type { Theme } from "../../src/lib/theme"
import { useTheme } from "../../src/stores/theme"
import { useMemo, useEffect, useState } from "react"
import {
  View,
  Text,
  TextInput,
  TouchableOpacity,
  ScrollView,
  KeyboardAvoidingView,
  Platform,
  StyleSheet,
  useColorScheme,
  ActivityIndicator,
  Alert,
} from "react-native"
import { router, useLocalSearchParams } from "expo-router"
import { Ionicons } from "@expo/vector-icons"
import { useTranslation } from "react-i18next"
import { useConnections } from "../../src/stores/connections"
import { useEvents } from "../../src/stores/events"
import type { ConnectionType } from "../../src/lib/types"
import { probeConnection, shareReport } from "../../src/lib/diagnostics"
import { captureDiagnostic } from "../../src/lib/sentry"
import { parseUrl } from "../../src/lib/diagnostics-classify"
import { buildAuth } from "../../src/lib/auth"

// labelKey (not literal text): this is a module-level constant evaluated
// before i18next is guaranteed ready, so the label is resolved with t() at
// render time — same pattern as categoryMeta in src/lib/notifications.ts.
const CONNECTION_TYPES: Array<{
  type: ConnectionType
  labelKey: string
  icon: keyof typeof Ionicons.glyphMap
}> = [
  { type: "local", labelKey: "connection.shared.types.local", icon: "wifi" },
  { type: "tunnel", labelKey: "connection.shared.types.tunnel", icon: "globe" },
  { type: "cloud", labelKey: "connection.shared.types.cloud", icon: "cloud" },
]

export default function EditConnectionScreen() {
  const theme = useTheme()
  const styles = useMemo(() => createStyles(theme), [theme])
  const { id } = useLocalSearchParams<{ id: string }>()
  const colorScheme = useColorScheme()
  const isDark = colorScheme === "dark"
  const { t } = useTranslation()

  const { connections, updateConnection, removeConnection, testConnection } = useConnections()

  const connection = connections.find((c) => c.id === id)

  const [type, setType] = useState<ConnectionType>(connection?.type || "local")
  const [name, setName] = useState(connection?.name || "")
  const [url, setUrl] = useState(connection?.url || "")
  const [directory, setDirectory] = useState(connection?.directory || "")
  const [username, setUsername] = useState(connection?.username || "")
  const [password, setPassword] = useState("")
  const [isTesting, setIsTesting] = useState(false)
  const [isSaving, setIsSaving] = useState(false)

  useEffect(() => {
    if (connection) {
      setType(connection.type)
      setName(connection.name)
      setUrl(connection.url)
      setDirectory(connection.directory || "")
      setUsername(connection.username || "")
    }
  }, [connection])

  if (!connection) {
    return (
      <View style={[styles.container,  styles.center]}>
        <Text style={[styles.errorText, ]}>{t("connection.edit.notFound")}</Text>
      </View>
    )
  }

  const handleTest = async () => {
    if (!url.trim()) {
      Alert.alert(t("common.error"), t("connection.shared.alerts.enterUrl"))
      return
    }
    if (!parseUrl(url).valid) {
      Alert.alert(t("connection.shared.alerts.invalidUrlTitle"), t("connection.shared.alerts.invalidUrlMessage"))
      return
    }

    setIsTesting(true)
    const result = await testConnection(
      {
        id: connection.id,
        name: name || "Test",
        type,
        url: url.trim(),
        directory: directory.trim() || undefined,
        username: username.trim() || undefined,
      },
      "edit_test",
      password || undefined,
    )

    if (result.ok) {
      setIsTesting(false)
      Alert.alert(t("connection.edit.alerts.successTitle"), t("connection.edit.alerts.successMessage"))
      return
    }

    // Failed: run active diagnostics, capture to Sentry, offer a shareable report.
    const report = await probeConnection(url.trim(), buildAuth(username, password))
    captureDiagnostic(report)
    setIsTesting(false)

    Alert.alert(
      t("connection.shared.alerts.connectionFailedTitle"),
      t("connection.edit.alerts.connectionFailedMessage", {
        summary: report.summary,
        detail: result.error || t("connection.edit.alerts.noDetail"),
      }),
      [
        { text: t("common.ok"), style: "cancel" },
        { text: t("common.shareReport"), onPress: () => shareReport(report) },
      ],
    )
  }

  const handleSave = async () => {
    if (!name.trim()) {
      Alert.alert(t("common.error"), t("connection.shared.alerts.enterName"))
      return
    }
    if (!url.trim()) {
      Alert.alert(t("common.error"), t("connection.shared.alerts.enterUrl"))
      return
    }
    if (!parseUrl(url).valid) {
      Alert.alert(t("connection.shared.alerts.invalidUrlTitle"), t("connection.shared.alerts.invalidUrlMessage"))
      return
    }

    setIsSaving(true)
    try {
      await updateConnection(
        connection.id,
        {
          name: name.trim(),
          type,
          url: url.trim(),
          directory: directory.trim() || undefined,
          username: username.trim() || undefined,
        },
        // Empty = keep existing password (the field loads blank); a typed value
        // rotates it in SecureStore.
        password || undefined,
      )
      // If this was the active connection, the SSE loop may have stopped
      // retrying after a prior 401 (see events.ts) — reconnect now with the
      // freshly saved credentials instead of leaving the user stuck until
      // they relaunch the app.
      if (useConnections.getState().activeConnection?.id === connection.id) {
        useEvents.getState().connect()
      }
      setIsSaving(false)
      router.back()
    } catch {
      setIsSaving(false)
      Alert.alert(
        t("connection.shared.alerts.saveFailedTitle"),
        t("connection.shared.alerts.saveFailedMessage"),
      )
    }
  }

  const handleDelete = () => {
    Alert.alert(t("connection.edit.alerts.deleteTitle"), t("connection.edit.alerts.deleteMessage", { name: connection.name }), [
      { text: t("common.cancel"), style: "cancel" },
      {
        text: t("common.delete"),
        style: "destructive",
        onPress: async () => {
          await removeConnection(connection.id)
          router.back()
        },
      },
    ])
  }

  return (
    <KeyboardAvoidingView
      style={[styles.container, ]}
      behavior="padding"
      keyboardVerticalOffset={Platform.OS === "ios" ? 90 : 0}
    >
    <ScrollView
      style={{ flex: 1 }}
      contentContainerStyle={styles.content}
      keyboardShouldPersistTaps="handled"
    >
      {/* Connection Type */}
      <Text style={[styles.label, ]}>{t("connection.shared.connectionType")}</Text>
      <View style={styles.typeContainer}>
        {CONNECTION_TYPES.map((opt) => (
          <TouchableOpacity
            key={opt.type}
            style={[
              styles.typeOption,
              
              type === opt.type && styles.typeOptionSelected,
            ]}
            onPress={() => setType(opt.type)}
          >
            <Ionicons
              name={opt.icon}
              size={20}
              color={type === opt.type ? (theme.buttonPrimaryText) : theme.textBase}
            />
            <Text
              style={[
                styles.typeLabel,
                
                type === opt.type && styles.typeLabelSelected,
              ]}
            >
              {t(opt.labelKey)}
            </Text>
          </TouchableOpacity>
        ))}
      </View>

      {/* Name */}
      <Text style={[styles.label, ]}>{t("connection.shared.name")}</Text>
      <TextInput
        style={[styles.input, ]}
        placeholder={t("connection.shared.namePlaceholder")}
        placeholderTextColor={theme.textWeak}
        value={name}
        onChangeText={setName}
      />

      {/* URL */}
      <Text style={[styles.label, ]}>{t("connection.shared.serverUrl")}</Text>
      <TextInput
        style={[styles.input, ]}
        placeholder="http://192.168.1.100:4096"
        placeholderTextColor={theme.textWeak}
        value={url}
        onChangeText={setUrl}
        autoCapitalize="none"
        autoCorrect={false}
        keyboardType="url"
      />

      {/* Directory */}
      <Text style={[styles.label, ]}>{t("connection.shared.directoryOptional")}</Text>
      <TextInput
        style={[styles.input, ]}
        placeholder="/path/to/project"
        placeholderTextColor={theme.textWeak}
        value={directory}
        onChangeText={setDirectory}
        autoCapitalize="none"
        autoCorrect={false}
      />
      <Text style={[styles.hint, ]}>{t("connection.edit.directoryHint")}</Text>

      {/* Auth */}
      <Text style={[styles.sectionTitle, ]}>{t("connection.shared.authentication")}</Text>

      <Text style={[styles.label, ]}>{t("connection.shared.username")}</Text>
      <TextInput
        style={[styles.input, ]}
        placeholder="admin"
        placeholderTextColor={theme.textWeak}
        value={username}
        onChangeText={setUsername}
        autoCapitalize="none"
        autoCorrect={false}
      />

      <Text style={[styles.label, ]}>{t("connection.edit.passwordLabel")}</Text>
      <TextInput
        style={[styles.input, ]}
        placeholder="••••••••"
        placeholderTextColor={theme.textWeak}
        value={password}
        onChangeText={setPassword}
        secureTextEntry
      />

      {/* Actions */}
      <View style={styles.actions}>
        <TouchableOpacity
          style={[styles.testButton, ]}
          onPress={handleTest}
          disabled={isTesting}
        >
          {isTesting ? (
            <ActivityIndicator size="small" color={theme.textStrong} />
          ) : (
            <>
              <Ionicons name="pulse" size={20} color={theme.textStrong} />
              <Text style={[styles.testButtonText, ]}>{t("connection.edit.testButton")}</Text>
            </>
          )}
        </TouchableOpacity>

        <TouchableOpacity
          style={[styles.saveButton, ]}
          onPress={handleSave}
          disabled={isSaving}
        >
          {isSaving ? (
            <ActivityIndicator size="small" color={theme.buttonPrimaryText} />
          ) : (
            <Text style={[styles.saveButtonText, ]}>
              {t("connection.edit.saveButton")}
            </Text>
          )}
        </TouchableOpacity>

        <TouchableOpacity style={styles.deleteButton} onPress={handleDelete}>
          <Ionicons name="trash-outline" size={20} color="#CB321C" />
          <Text style={styles.deleteButtonText}>{t("connection.edit.deleteButton")}</Text>
        </TouchableOpacity>
      </View>
    </ScrollView>
    </KeyboardAvoidingView>
  )
}

const createStyles = (t: Theme) => StyleSheet.create({
container: {
    flex: 1,
    backgroundColor: t.surfaceRaised,
  },
center: {
    justifyContent: "center",
    alignItems: "center",
  },
content: {
    padding: 16,
    paddingBottom: 32,
  },
errorText: {
    fontSize: 16,
    color: t.textBase,
  },
label: {
    fontSize: 14,
    fontWeight: "600",
    color: t.textStrong,
    marginTop: 16,
    marginBottom: 8,
  },
typeContainer: {
    flexDirection: "row",
    gap: 8,
  },
typeOption: {
    flex: 1,
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "center",
    padding: 12,
    borderRadius: 8,
    backgroundColor: t.borderWeaker,
    gap: 6,
  },
typeOptionSelected: {
    backgroundColor: t.buttonPrimary,
  },
typeLabel: {
    fontSize: 13,
    fontWeight: "500",
    color: t.textBase,
  },
typeLabelSelected: {
    color: t.buttonPrimaryText,
  },
input: {
    backgroundColor: t.borderWeaker,
    borderRadius: 8,
    paddingHorizontal: 16,
    paddingVertical: 12,
    fontSize: 16,
    color: t.textStrong,
  },
hint: {
    fontSize: 13,
    color: t.textBase,
    marginTop: 6,
  },
sectionTitle: {
    fontSize: 18,
    fontWeight: "600",
    color: t.textStrong,
    marginTop: 32,
    marginBottom: 8,
  },
actions: {
    marginTop: 32,
    gap: 12,
  },
testButton: {
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "center",
    gap: 8,
    padding: 16,
    borderRadius: 12,
    borderWidth: 1,
    borderColor: t.borderWeak,
  },
testButtonText: {
    fontSize: 16,
    fontWeight: "600",
    color: t.textStrong,
  },
saveButton: {
    alignItems: "center",
    justifyContent: "center",
    padding: 16,
    borderRadius: 12,
    backgroundColor: t.buttonPrimary,
  },
saveButtonText: {
    fontSize: 16,
    fontWeight: "600",
    color: t.buttonPrimaryText,
  },
deleteButton: {
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "center",
    gap: 8,
    padding: 16,
    borderRadius: 12,
    backgroundColor: t.surfaceCritical,
  },
deleteButtonText: {
    fontSize: 16,
    fontWeight: "600",
    color: t.error,
  },
})
