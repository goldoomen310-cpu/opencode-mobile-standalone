import type { Theme } from "../lib/theme"
import { useTheme } from "../stores/theme"
import { useMemo, useEffect, type ReactNode } from "react"
import { View, Text, TouchableOpacity, StyleSheet, useColorScheme } from "react-native"
import { Ionicons } from "@expo/vector-icons"
import { useTranslation } from "react-i18next"
import { useAuth } from "../stores/auth"

interface Props {
  children: ReactNode
}

export function AuthGate({ children }: Props) {
  const theme = useTheme()
  const styles = useMemo(() => createStyles(theme), [theme])
  const colorScheme = useColorScheme()
  const isDark = colorScheme === "dark"
  const { t } = useTranslation()

  const { isAuthenticated, settings, hasBiometrics, biometricType, authenticate, error } = useAuth()

  // Auto-prompt the OS biometric dialog once when the lock screen appears, so users
  // aren't forced to tap "Unlock" on every cold start. If they cancel/fail, the
  // manual "Unlock" button below is the fallback.
  useEffect(() => {
    if (settings.requireBiometric && hasBiometrics && !isAuthenticated) {
      authenticate()
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  // If biometric not required, or no biometrics available, show children
  if (!settings.requireBiometric || !hasBiometrics) {
    return <>{children}</>
  }

  // If authenticated, show children
  if (isAuthenticated) {
    return <>{children}</>
  }

  // Show auth screen
  const iconName =
    biometricType === 1 // FINGERPRINT
      ? "finger-print"
      : biometricType === 2 // FACIAL_RECOGNITION
        ? "scan"
        : "lock-closed"

  return (
    <View style={[styles.container, ]}>
      <View style={styles.content}>
        <Ionicons name={iconName} size={64} color={theme.textStrong} />
        <Text style={[styles.title, ]}>{t("authGate.title")}</Text>
        <Text style={[styles.subtitle, ]}>{t("authGate.subtitle")}</Text>

        {error && <Text style={styles.error}>{error}</Text>}

        <TouchableOpacity style={[styles.button, ]} onPress={authenticate}>
          <Ionicons name={iconName} size={24} color={theme.buttonPrimaryText} />
          <Text style={[styles.buttonText, ]}>{t("authGate.unlockButton")}</Text>
        </TouchableOpacity>
      </View>
    </View>
  )
}

const createStyles = (t: Theme) => StyleSheet.create({
container: {
    flex: 1,
    backgroundColor: t.surfaceRaised,
    justifyContent: "center",
    alignItems: "center",
  },
content: {
    alignItems: "center",
    padding: 32,
  },
title: {
    fontSize: 24,
    fontWeight: "600",
    marginTop: 24,
    color: t.textStrong,
  },
subtitle: {
    fontSize: 16,
    color: t.textBase,
    marginTop: 8,
    textAlign: "center",
  },
error: {
    color: t.error,
    marginTop: 16,
    fontSize: 14,
  },
button: {
    flexDirection: "row",
    alignItems: "center",
    backgroundColor: t.buttonPrimary,
    paddingHorizontal: 32,
    paddingVertical: 16,
    borderRadius: 12,
    marginTop: 32,
    gap: 12,
  },
buttonText: {
    color: t.buttonPrimaryText,
    fontSize: 18,
    fontWeight: "600",
  },
})
