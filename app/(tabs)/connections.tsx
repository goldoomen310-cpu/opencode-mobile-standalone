import { useMemo } from "react"
import type { Theme } from "../../src/lib/theme"
import { useTheme } from "../../src/stores/theme"
import { View, Text, FlatList, TouchableOpacity, StyleSheet, useColorScheme, Alert } from "react-native"
import { router } from "expo-router"
import { Ionicons } from "@expo/vector-icons"
import { useTranslation } from "react-i18next"
import { useConnections } from "../../src/stores/connections"
import { useSettings } from "../../src/stores/settings"
import type { ServerConnection } from "../../src/lib/types"

const PAGE_SIZE_OPTIONS = [10, 25, 50, 100, 200] as const

function ConnectionItem({
  connection,
  isDark,
  isActive,
  onSelect,
  onEdit,
  onDelete,
}: {
  connection: ServerConnection
  isDark: boolean
  isActive: boolean
  onSelect: () => void
  onEdit: () => void
  onDelete: () => void
}) {
  const theme = useTheme()
  const styles = useMemo(() => createStyles(theme), [theme])
  const { t } = useTranslation()
  const typeIcon = connection.type === "local" ? "wifi" : connection.type === "tunnel" ? "globe" : "cloud"

  const handleLongPress = () => {
    Alert.alert(connection.name, t("connectionsList.actionsAlert.message"), [
      { text: t("common.cancel"), style: "cancel" },
      { text: t("connectionsList.actionsAlert.edit"), onPress: onEdit },
      { text: t("common.delete"), style: "destructive", onPress: onDelete },
    ])
  }

  return (
    <TouchableOpacity
      style={[
        styles.connectionItem,
        
        isActive && styles.connectionItemActive,
        
      ]}
      onPress={onSelect}
      onLongPress={handleLongPress}
    >
      <View style={styles.connectionIcon}>
        <Ionicons name={typeIcon} size={24} color={isActive ? "#22c55e" : theme.textBase} />
      </View>
      <View style={styles.connectionContent}>
        <View style={styles.connectionHeader}>
          <Text
            style={[
              styles.connectionName,
              
              isActive && styles.connectionNameActive,
              
            ]}
          >
            {connection.name}
          </Text>
          {isActive && (
            <View style={[styles.activeBadge, ]}>
              <Text style={[styles.activeBadgeText, ]}>
                {t("connectionsList.activeBadge")}
              </Text>
            </View>
          )}
        </View>
        <Text
          style={[styles.connectionUrl,  isActive && styles.connectionUrlActive]}
          numberOfLines={1}
        >
          {connection.url}
        </Text>
        {connection.lastConnected && (
          <Text style={[styles.connectionMeta, ]}>
            {t("connectionsList.lastConnected", { date: new Date(connection.lastConnected).toLocaleDateString() })}
          </Text>
        )}
      </View>
      <TouchableOpacity onPress={onEdit} hitSlop={{ top: 10, bottom: 10, left: 10, right: 10 }}>
        <Ionicons name="ellipsis-vertical" size={20} color={theme.textWeak} />
      </TouchableOpacity>
    </TouchableOpacity>
  )
}

export default function ConnectionsScreen() {
  const theme = useTheme()
  const styles = useMemo(() => createStyles(theme), [theme])
  const colorScheme = useColorScheme()
  const isDark = colorScheme === "dark"
  const { t } = useTranslation()

  // Selector-narrowed (#262 round 2 sibling sweep).
  const connections = useConnections((s) => s.connections)
  const activeConnection = useConnections((s) => s.activeConnection)
  const setActiveConnection = useConnections((s) => s.setActiveConnection)
  const removeConnection = useConnections((s) => s.removeConnection)
  const { pageSize, setPageSize } = useSettings()

  const handleDelete = (connection: ServerConnection) => {
    Alert.alert(
      t("connection.edit.alerts.deleteTitle"),
      t("connection.edit.alerts.deleteMessage", { name: connection.name }),
      [
        { text: t("common.cancel"), style: "cancel" },
        {
          text: t("common.delete"),
          style: "destructive",
          onPress: () => removeConnection(connection.id),
        },
      ],
    )
  }

  return (
    <View style={[styles.container, ]}>
      <FlatList
        data={connections}
        keyExtractor={(item) => item.id}
        renderItem={({ item }) => (
          <ConnectionItem
            connection={item}
            isDark={isDark}
            isActive={activeConnection?.id === item.id}
            onSelect={() => setActiveConnection(item.id)}
            onEdit={() => router.push(`/connection/${item.id}`)}
            onDelete={() => handleDelete(item)}
          />
        )}
        ListEmptyComponent={
          <View style={styles.emptyContainer}>
            <Ionicons name="server-outline" size={64} color={theme.textWeaker} />
            <Text style={[styles.emptyTitle, ]}>{t("connectionsList.empty.title")}</Text>
            <Text style={[styles.emptySubtitle, ]}>
              {t("connectionsList.empty.subtitle")}
            </Text>
          </View>
        }
        ListHeaderComponent={
          <View style={[styles.header, ]}>
            <Text style={[styles.headerText, ]}>{t("connectionsList.header")}</Text>
          </View>
        }
        ListFooterComponent={
          <View style={[styles.settingsSection, ]}>
            <Text style={[styles.settingsTitle, ]}>
              {t("connectionsList.preferences.title")}
            </Text>
            <View style={styles.settingRow}>
              <View style={styles.settingLabel}>
                <Ionicons name="layers-outline" size={18} color={theme.textBase} />
                <Text style={[styles.settingText, ]}>
                  {t("connectionsList.preferences.pageSizeLabel")}
                </Text>
              </View>
              <View style={styles.pagePicker}>
                {PAGE_SIZE_OPTIONS.map((size) => (
                  <TouchableOpacity
                    key={size}
                    style={[
                      styles.pageOption,
                      
                      pageSize === size && styles.pageOptionActive,
                      
                    ]}
                    onPress={() => setPageSize(size)}
                  >
                    <Text
                      style={[
                        styles.pageOptionText,
                        
                        pageSize === size && styles.pageOptionTextActive,
                      ]}
                    >
                      {size}
                    </Text>
                  </TouchableOpacity>
                ))}
              </View>
            </View>
            <Text style={[styles.settingHint, ]}>
              {t("connectionsList.preferences.pageSizeHint")}
            </Text>
          </View>
        }
        contentContainerStyle={connections.length === 0 ? styles.emptyContent : undefined}
      />

      {/* FAB to add connection */}
      <TouchableOpacity style={[styles.fab, ]} onPress={() => router.push("/connection/add")}>
        <Ionicons name="add" size={28} color={theme.buttonPrimaryText} />
      </TouchableOpacity>
    </View>
  )
}

const createStyles = (t: Theme) => StyleSheet.create({
container: {
    flex: 1,
    backgroundColor: t.surfaceRaised,
  },
header: {
    padding: 16,
    borderBottomWidth: 1,
    borderBottomColor: t.borderWeak,
  },
headerText: {
    fontSize: 13,
    color: t.textBase,
  },
connectionItem: {
    flexDirection: "row",
    alignItems: "center",
    padding: 16,
    borderBottomWidth: 1,
    borderBottomColor: t.borderWeak,
  },
connectionItemActive: {
    backgroundColor: t.surfaceSuccess,
  },
connectionIcon: {
    width: 44,
    height: 44,
    borderRadius: 22,
    backgroundColor: t.borderWeaker,
    justifyContent: "center",
    alignItems: "center",
    marginRight: 12,
  },
connectionContent: {
    flex: 1,
  },
connectionHeader: {
    flexDirection: "row",
    alignItems: "center",
    gap: 8,
  },
connectionName: {
    fontSize: 16,
    fontWeight: "600",
    color: t.textStrong,
  },
connectionNameActive: {
    color: t.textStrong,
  },
activeBadge: {
    backgroundColor: t.success,
    paddingHorizontal: 8,
    paddingVertical: 2,
    borderRadius: 4,
  },
activeBadgeText: {
    color: t.buttonPrimaryText,
    fontSize: 11,
    fontWeight: "600",
  },
connectionUrl: {
    fontSize: 13,
    color: t.textBase,
    marginTop: 2,
  },
connectionUrlActive: {
    color: t.textWeak,
  },
connectionMeta: {
    fontSize: 12,
    color: t.textWeak,
    marginTop: 4,
  },
emptyContainer: {
    flex: 1,
    justifyContent: "center",
    alignItems: "center",
    padding: 32,
  },
emptyTitle: {
    fontSize: 20,
    fontWeight: "600",
    marginTop: 16,
    color: t.textStrong,
  },
emptySubtitle: {
    fontSize: 14,
    color: t.textBase,
    marginTop: 8,
    textAlign: "center",
  },
emptyContent: {
    flex: 1,
  },
fab: {
    position: "absolute",
    right: 16,
    bottom: 16,
    width: 56,
    height: 56,
    borderRadius: 28,
    backgroundColor: t.buttonPrimary,
    justifyContent: "center",
    alignItems: "center",
    shadowColor: t.textStrong,
    shadowOffset: { width: 0, height: 2 },
    shadowOpacity: 0.25,
    shadowRadius: 4,
    elevation: 5,
  },
settingsSection: {
    padding: 16,
    borderTopWidth: 1,
    borderTopColor: t.borderWeak,
    marginTop: 16,
    gap: 10,
  },
settingsTitle: {
    fontSize: 15,
    fontWeight: "700",
    color: t.textStrong,
  },
settingRow: {
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "space-between",
  },
settingLabel: {
    flexDirection: "row",
    alignItems: "center",
    gap: 8,
  },
settingText: {
    fontSize: 14,
    color: t.textStrong,
  },
pagePicker: {
    flexDirection: "row",
    gap: 6,
  },
pageOption: {
    paddingHorizontal: 10,
    paddingVertical: 5,
    borderRadius: 8,
    borderWidth: 1,
    borderColor: t.borderWeak,
    backgroundColor: t.borderWeaker,
  },
pageOptionActive: {
    backgroundColor: t.buttonPrimary,
    borderColor: t.textStrong,
  },
pageOptionText: {
    fontSize: 13,
    fontWeight: "500",
    color: t.textBase,
  },
pageOptionTextActive: {
    color: t.buttonPrimaryText,
  },
settingHint: {
    fontSize: 12,
    color: t.textWeak,
  },
})
