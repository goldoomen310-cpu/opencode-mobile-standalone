import type { Theme } from "../../src/lib/theme"
import { useTheme } from "../../src/stores/theme"
import { useMemo, useCallback, useEffect, useState } from "react"
import {
  View,
  Text,
  ScrollView,
  TouchableOpacity,
  Switch,
  StyleSheet,
  useColorScheme,
  Linking,
  Alert,
} from "react-native"
import { Ionicons } from "@expo/vector-icons"
import { useTranslation } from "react-i18next"
import { router } from "expo-router"
import { useAuth } from "../../src/stores/auth"
import { useSettings } from "../../src/stores/settings"
import { useStandalone } from "../../src/stores/standalone"
import {
  categories,
  categoryMeta,
  setup as setupNotifications,
  granted as notificationsGranted,
} from "../../src/lib/notifications"
import type { Category } from "../../src/lib/notifications"
import { hasTelemetryConsent, setTelemetryConsent } from "../../src/lib/telemetry"
import { PRIVACY_POLICY_URL } from "../../src/lib/links"
import { CURRENT_VERSION, checkForUpdate, type AvailableUpdate } from "../../src/lib/update-check"
import type { LocalePreference } from "../../src/lib/i18n/locale-resolve"
import { PRESET_IDS, PRESET_META, getTheme } from "../../src/lib/theme"

function SettingRow({
  icon,
  label,
  description,
  isDark,
  right,
  onPress,
  testID,
}: {
  icon: keyof typeof Ionicons.glyphMap
  label: string
  description?: string
  isDark: boolean
  right?: React.ReactNode
  onPress?: () => void
  testID?: string
}) {
  const theme = useTheme()
  const styles = useMemo(() => createStyles(theme), [theme])
  const content = (
    <View style={[styles.settingRow, ]}>
      <View style={[styles.settingIcon, ]}>
        <Ionicons name={icon} size={22} color={theme.textStrong} />
      </View>
      <View style={styles.settingContent}>
        <Text style={[styles.settingLabel, ]}>{label}</Text>
        {description && <Text style={[styles.settingDescription, ]}>{description}</Text>}
      </View>
      {right}
    </View>
  )

  if (onPress) {
    return (
      <TouchableOpacity onPress={onPress} testID={testID}>
        {content}
      </TouchableOpacity>
    )
  }

  return content
}

function SettingSection({ title, children, isDark }: { title: string; children: React.ReactNode; isDark: boolean }) {
  const theme = useTheme()
  const styles = useMemo(() => createStyles(theme), [theme])
  return (
    <View style={styles.section}>
      <Text style={[styles.sectionTitle, ]}>{title}</Text>
      <View style={[styles.sectionContent, ]}>{children}</View>
    </View>
  )
}

export default function SettingsScreen() {
  const theme = useTheme()
  const styles = useMemo(() => createStyles(theme), [theme])
  const colorScheme = useColorScheme()
  const isDark = colorScheme === "dark"
  const { t } = useTranslation()

  const { settings, hasBiometrics, updateSettings, lock } = useAuth()
  const { adbStatus, startShizukuNotificationSetup } = useStandalone()
  const { notifications, setNotification, locale, setLocale, themePreset, setThemePreset } = useSettings()
  const [osGranted, setOsGranted] = useState<boolean | null>(null)
  const [telemetryUpdating, setTelemetryUpdating] = useState(false)

  // Settings is where a user goes to ask "what am I running?". Answer it, and if
  // a newer build exists say so here too — the banner on the sessions list is
  // dismissible, this row is not (AGE-110). Uses the same 24h-throttled check,
  // so opening Settings repeatedly costs no extra requests.
  const [updateAvailable, setUpdateAvailable] = useState<AvailableUpdate | null>(null)
  useEffect(() => {
    let cancelled = false
    checkForUpdate({ ignoreDismissed: true })
      .then((result) => {
        if (!cancelled) setUpdateAvailable(result)
      })
      .catch(() => undefined)
    return () => {
      cancelled = true
    }
  }, [])

  // Telemetry consent: hasTelemetryConsent() returns null (unknown), true, or false.
  // We initialise local state from in-memory value; updates call setTelemetryConsent().
  const [crashReporting, setCrashReporting] = useState<boolean>(hasTelemetryConsent() ?? false)

  const handleCrashReportingToggle = useCallback(
    async (value: boolean) => {
      setTelemetryUpdating(true)
      try {
        await setTelemetryConsent(value)
        setCrashReporting(value)
      } catch {
        setCrashReporting(hasTelemetryConsent() ?? false)
        Alert.alert(t("settings.alerts.privacyNotSavedTitle"), t("settings.alerts.privacyNotSavedMessage"))
      } finally {
        setTelemetryUpdating(false)
      }
    },
    [t],
  )

  // Check OS permission state on first toggle attempt
  const handleToggle = useCallback(
    async (category: Category, enabled: boolean) => {
      if (enabled) {
        const ok = await setupNotifications()
        setOsGranted(ok)
        if (!ok) {
          Alert.alert(t("settings.alerts.notificationsDisabledTitle"), t("settings.alerts.notificationsDisabledMessage"))
          return
        }
      }
      setNotification(category, enabled)
    },
    [setNotification, t],
  )

  // Lazy-check OS permission for status display
  if (osGranted === null) {
    notificationsGranted()
      .then(setOsGranted)
      .catch(() => setOsGranted(false))
  }

  const localeLabels: Record<LocalePreference, string> = {
    system: t("settings.language.system"),
    en: t("settings.language.en"),
    "zh-Hans": t("settings.language.zhHans"),
    ru: t("settings.language.ru"),
    ja: t("settings.language.ja"),
  }

  const handleLanguagePress = useCallback(() => {
    Alert.alert(t("settings.language.title"), undefined, [
      { text: localeLabels.system, onPress: () => setLocale("system") },
      { text: localeLabels.en, onPress: () => setLocale("en") },
      { text: localeLabels["zh-Hans"], onPress: () => setLocale("zh-Hans") },
      { text: localeLabels.ru, onPress: () => setLocale("ru") },
      { text: localeLabels.ja, onPress: () => setLocale("ja") },
      { text: t("common.cancel"), style: "cancel" },
    ])
  }, [t, setLocale, localeLabels])

  return (
    <ScrollView style={[styles.container, ]} contentContainerStyle={styles.content}>
      <SettingSection title="Standalone & Device Shell" isDark={isDark}>
        <SettingRow
          icon="terminal-outline"
          label="On-Device Server, MCPs, Skills & ADB"
          description="Manage local engine, workspace, MCPs, skills, and Wireless ADB"
          isDark={isDark}
          onPress={() => router.push("/standalone")}
          right={<Ionicons name="chevron-forward" size={20} color={theme.textWeak} />}
        />
        <SettingRow
          icon="notifications-outline"
          label={adbStatus.connected ? "Reconnect Wireless Debugging" : "Pair Wireless Debugging (Notification)"}
          description={
            adbStatus.connected
              ? `Connected (${adbStatus.uid ?? "uid=2000"}) — tap to re-pair via notification`
              : "Opens Developer Settings & posts the inline PIN notification"
          }
          isDark={isDark}
          onPress={() => void startShizukuNotificationSetup()}
          right={<Ionicons name="open-outline" size={20} color={theme.textWeak} />}
        />
      </SettingSection>

      <SettingSection title={t("settings.sections.appearance")} isDark={isDark}>
        {PRESET_IDS.map((id) => {
          const meta = PRESET_META[id]
          const selected = themePreset === id
          return (
            <SettingRow
              key={id}
              icon="color-palette-outline"
              label={meta.name}
              description={meta.blurb}
              isDark={isDark}
              onPress={() => setThemePreset(id)}
              testID={`theme-preset-${id}`}
              right={
                <View style={styles.presetRight}>
                  <View
                    style={[
                      styles.presetSwatch,
                      { backgroundColor: getTheme(isDark, id).interactive, borderColor: getTheme(isDark, id).borderWeak },
                    ]}
                  />
                  {selected && (
                    <Ionicons name="checkmark" size={20} color={getTheme(isDark).interactive} />
                  )}
                </View>
              }
            />
          )
        })}
      </SettingSection>

      <SettingSection title={t("settings.sections.security")} isDark={isDark}>
        <SettingRow
          icon="finger-print"
          label={t("settings.security.biometricOpen.label")}
          description={
            hasBiometrics
              ? t("settings.security.biometricOpen.descriptionEnabled")
              : t("settings.security.biometricOpen.descriptionUnavailable")
          }
          isDark={isDark}
          right={
            <Switch
              value={settings.requireBiometric}
              onValueChange={(value) => updateSettings({ requireBiometric: value })}
              disabled={!hasBiometrics}
              trackColor={{ false: "#767577", true: "#089B00" }}
            />
          }
        />
        <SettingRow
          icon="lock-closed"
          label={t("settings.security.biometricSend.label")}
          description={t("settings.security.biometricSend.description")}
          isDark={isDark}
          right={
            <Switch
              value={settings.requireBiometricForMessages}
              onValueChange={(value) => updateSettings({ requireBiometricForMessages: value })}
              disabled={!hasBiometrics || !settings.requireBiometric}
              trackColor={{ false: "#767577", true: "#089B00" }}
            />
          }
        />
        {settings.requireBiometric && (
          <SettingRow
            icon="exit"
            label={t("settings.security.lockNow.label")}
            description={t("settings.security.lockNow.description")}
            isDark={isDark}
            onPress={lock}
            right={<Ionicons name="chevron-forward" size={20} color={theme.textWeak} />}
          />
        )}
      </SettingSection>

      <SettingSection title={t("settings.sections.notifications")} isDark={isDark}>
        {categories.map((category) => {
          const meta = categoryMeta[category]
          return (
            <SettingRow
              key={category}
              icon={meta.icon as keyof typeof Ionicons.glyphMap}
              label={t(meta.labelKey)}
              description={t(meta.descriptionKey)}
              isDark={isDark}
              right={
                <Switch
                  value={notifications[category]}
                  onValueChange={(value) => handleToggle(category, value)}
                  trackColor={{ false: "#767577", true: "#089B00" }}
                />
              }
            />
          )
        })}
        {osGranted === false && (
          <View style={[styles.settingRow, ]}>
            <Text style={[styles.settingDescription, { color: "#CB321C", paddingLeft: 48 }]}>
              {t("settings.notifications.disabledNotice")}
            </Text>
          </View>
        )}
      </SettingSection>

      <SettingSection title={t("settings.sections.privacy")} isDark={isDark}>
        <SettingRow
          icon="shield-checkmark"
          label={t("settings.privacy.crashReporting.label")}
          description={t("settings.privacy.crashReporting.description")}
          isDark={isDark}
          right={
            <Switch
              value={crashReporting}
              onValueChange={handleCrashReportingToggle}
              disabled={telemetryUpdating}
              trackColor={{ false: "#767577", true: "#089B00" }}
            />
          }
        />
        <SettingRow
          icon="document-text"
          label={t("settings.privacy.privacyPolicy.label")}
          description={t("settings.privacy.privacyPolicy.description")}
          isDark={isDark}
          onPress={() => Linking.openURL(PRIVACY_POLICY_URL)}
          right={<Ionicons name="open-outline" size={20} color={theme.textWeak} />}
        />
      </SettingSection>

      <SettingSection title={t("settings.sections.about")} isDark={isDark}>
        <SettingRow
          icon="language"
          label={t("settings.language.label")}
          description={localeLabels[locale]}
          isDark={isDark}
          onPress={handleLanguagePress}
          right={<Ionicons name="chevron-forward" size={20} color={theme.textWeak} />}
        />
        <SettingRow
          icon="information-circle"
          label={t("settings.about.version")}
          // Was hard-coded "1.0.0" — wrong for every build ever shipped, and the
          // one place a user could have checked what they are running while 64%
          // of the base sat on a four-week-old build (AGE-110).
          description={
            updateAvailable
              ? `${CURRENT_VERSION} → ${updateAvailable.version}`
              : `${CURRENT_VERSION} · ${t("update.upToDate")}`
          }
          isDark={isDark}
          onPress={updateAvailable ? () => Linking.openURL(updateAvailable.url) : undefined}
          right={
            updateAvailable ? (
              <Ionicons name="arrow-up-circle" size={20} color={theme.interactive} />
            ) : undefined
          }
        />
        <SettingRow
          icon="logo-github"
          label={t("settings.about.github.label")}
          description={t("settings.about.github.description")}
          isDark={isDark}
          onPress={() => Linking.openURL("https://github.com/anomalyco/opencode")}
          right={<Ionicons name="open-outline" size={20} color={theme.textWeak} />}
        />
        <SettingRow
          icon="document-text"
          label={t("settings.about.docs.label")}
          description={t("settings.about.docs.description")}
          isDark={isDark}
          onPress={() => Linking.openURL("https://opencode.ai/docs")}
          right={<Ionicons name="open-outline" size={20} color={theme.textWeak} />}
        />
      </SettingSection>

      <View style={styles.footer}>
        <Text style={[styles.footerText, ]}>{t("settings.footer.appName")}</Text>
        <Text style={[styles.footerText, ]}>{t("settings.footer.tagline")}</Text>
      </View>
    </ScrollView>
  )
}

const createStyles = (t: Theme) => StyleSheet.create({
container: {
    flex: 1,
    backgroundColor: t.borderWeaker,
  },
content: {
    paddingBottom: 32,
  },
section: {
    marginTop: 24,
  },
sectionTitle: {
    fontSize: 13,
    fontWeight: "600",
    color: t.textBase,
    marginLeft: 16,
    marginBottom: 8,
    textTransform: "uppercase",
  },
sectionContent: {
    backgroundColor: t.surfaceRaised,
    borderTopWidth: 1,
    borderBottomWidth: 1,
    borderColor: t.borderWeak,
  },
settingRow: {
    flexDirection: "row",
    alignItems: "center",
    paddingVertical: 12,
    paddingHorizontal: 16,
    borderBottomWidth: 1,
    borderBottomColor: t.borderWeak,
  },
settingIcon: {
    width: 36,
    height: 36,
    borderRadius: 8,
    backgroundColor: t.borderWeaker,
    justifyContent: "center",
    alignItems: "center",
    marginRight: 12,
  },
settingContent: {
    flex: 1,
  },
settingLabel: {
    fontSize: 16,
    color: t.textStrong,
  },
settingDescription: {
    fontSize: 13,
    color: t.textBase,
    marginTop: 2,
  },
footer: {
    alignItems: "center",
    padding: 32,
  },
footerText: {
    fontSize: 13,
    color: t.textWeak,
    textAlign: "center",
  },
presetRight: {
    flexDirection: "row",
    alignItems: "center",
    gap: 10,
  },
presetSwatch: {
    width: 20,
    height: 20,
    borderRadius: 10,
    borderWidth: 1,
  },
})
