import type { Theme } from "../../lib/theme"
import { useTheme } from "../../stores/theme"
import { useState, useCallback, useMemo } from "react"
import { View, Text, TouchableOpacity, StyleSheet } from "react-native"
import { Ionicons } from "@expo/vector-icons"
import BottomSheet, { BottomSheetBackdrop, BottomSheetFlatList, BottomSheetTextInput } from "@gorhom/bottom-sheet"
import { useTranslation } from "react-i18next"

interface Props {
  sheetRef: React.RefObject<BottomSheet | null>
  current?: string
  recents: string[]
  serverHome: string | null
  isDark: boolean
  onSwitch: (directory?: string) => void
  // Opens a browsable folder picker rooted at the server's filesystem, as an
  // alternative to typing a path. Optional so existing callers keep working.
  onBrowse?: () => void
}

export function DirectorySwitcher({ sheetRef, current, recents, serverHome, isDark, onSwitch, onBrowse }: Props) {
  const theme = useTheme()
  const s = useMemo(() => createStyles(theme), [theme])
  const { t } = useTranslation()
  const [custom, setCustom] = useState("")

  const handleSelect = useCallback(
    (dir?: string) => {
      onSwitch(dir)
      setCustom("")
      sheetRef.current?.close()
    },
    [onSwitch, sheetRef],
  )

  const handleCustomSubmit = useCallback(() => {
    const dir = custom.trim()
    if (!dir) return
    handleSelect(dir)
  }, [custom, handleSelect])

  // Build list: server default + recents (excluding current)
  const items = useMemo(() => {
    const list: Array<{ label: string; dir?: string; active: boolean }> = [
      { label: t("chat.directorySwitcher.serverDefaultLabel"), dir: undefined, active: !current },
    ]
    for (const dir of recents) {
      if (dir === current) continue
      const short = dir.split("/").filter(Boolean).pop() || dir
      list.push({ label: short, dir, active: false })
    }
    return list
  }, [recents, current, t])

  const shortCurrent = current ? current.split("/").filter(Boolean).pop() || current : null

  return (
    <BottomSheet
      ref={sheetRef}
      index={-1}
      snapPoints={["45%", "70%"]}
      // See DirectoryBrowserSheet.tsx for why this is required alongside
      // static snapPoints (issue #104): without it the sheet can never open.
      enableDynamicSizing={false}
      enablePanDownToClose
      keyboardBehavior="interactive"
      keyboardBlurBehavior="restore"
      android_keyboardInputMode="adjustResize"
      backgroundStyle={s.sheet}
      handleIndicatorStyle={{ backgroundColor: isDark ? theme.textWeak : theme.textWeaker }}
      backdropComponent={(props) => (
        <BottomSheetBackdrop {...props} disappearsOnIndex={-1} appearsOnIndex={0} opacity={0.5} />
      )}
      onChange={(idx) => {
        if (idx === -1) setCustom("")
      }}
    >
      <View style={s.header}>
        <Text style={[s.title, isDark && s.white]}>{t("chat.directorySwitcher.title")}</Text>
        {shortCurrent && (
          <View style={s.current}>
            <Ionicons name="folder" size={14} color="#1456F7" />
            <Text style={s.currentText} numberOfLines={1}>
              {shortCurrent}
            </Text>
          </View>
        )}
      </View>

      {/* Custom directory input */}
      <View style={s.inputWrap}>
        <BottomSheetTextInput
          style={[s.input, ]}
          placeholder={serverHome ? `${serverHome}/...` : "/path/to/project"}
          placeholderTextColor={theme.textWeak}
          value={custom}
          onChangeText={(text) => {
            if (serverHome && text === "~") setCustom(serverHome)
            else if (serverHome && text.startsWith("~/")) setCustom(serverHome + text.slice(1))
            else setCustom(text)
          }}
          onSubmitEditing={handleCustomSubmit}
          returnKeyType="go"
          autoCapitalize="none"
          autoCorrect={false}
        />
        {custom.trim() && (
          <TouchableOpacity style={[s.goBtn, ]} onPress={handleCustomSubmit}>
            <Ionicons name="arrow-forward" size={18} color={theme.buttonPrimaryText} />
          </TouchableOpacity>
        )}
      </View>

      {/* Quick path chips */}
      {(serverHome || onBrowse) && (
        <View style={s.chips}>
          {serverHome && (
            <>
              <TouchableOpacity style={[s.chip, ]} onPress={() => setCustom(serverHome)}>
                <Text style={[s.chipText, ]}>~</Text>
              </TouchableOpacity>
              <TouchableOpacity style={[s.chip, ]} onPress={() => setCustom(serverHome + "/")}>
                <Text style={[s.chipText, ]}>~/</Text>
              </TouchableOpacity>
            </>
          )}
          {onBrowse && (
            <TouchableOpacity
              style={[s.chip, s.chipBrowse, ]}
              onPress={() => {
                sheetRef.current?.close()
                onBrowse()
              }}
            >
              <Ionicons name="folder-open-outline" size={14} color={theme.interactive} />
              <Text style={[s.chipText, ]}>{t("chat.directorySwitcher.browseLabel")}</Text>
            </TouchableOpacity>
          )}
        </View>
      )}

      {/* Recent directories */}
      <BottomSheetFlatList
        data={items}
        keyExtractor={(item: (typeof items)[number], i: number) => item.dir || `default-${i}`}
        renderItem={({ item }: { item: (typeof items)[number] }) => (
          <TouchableOpacity
            style={[s.row,  item.active && s.rowActive]}
            onPress={() => handleSelect(item.dir)}
          >
            <View style={s.rowIcon}>
              <Ionicons
                name={item.dir ? "folder-outline" : "server-outline"}
                size={20}
                color={item.active ? (theme.interactive) : theme.textBase}
              />
            </View>
            <View style={s.rowContent}>
              <Text style={[s.rowLabel, isDark && s.white, item.active && s.rowLabelActive]} numberOfLines={1}>
                {item.label}
              </Text>
              {item.dir && (
                <Text style={[s.rowPath, ]} numberOfLines={1}>
                  {item.dir}
                </Text>
              )}
              {!item.dir && (
                <Text style={[s.rowPath, ]}>{t("chat.directorySwitcher.usesServerDir")}</Text>
              )}
            </View>
            {item.active && <Ionicons name="checkmark-circle" size={20} color="#1456F7" />}
          </TouchableOpacity>
        )}
        contentContainerStyle={s.list}
        ListHeaderComponent={
          items.length > 1 ? (
            <Text style={[s.section, ]}>{t("chat.directorySwitcher.recentProjectsLabel")}</Text>
          ) : null
        }
      />
    </BottomSheet>
  )
}

const createStyles = (t: Theme) => StyleSheet.create({
sheet: { backgroundColor: t.surfaceRaised },
header: { paddingHorizontal: 16, paddingBottom: 8, gap: 6 },
title: { fontSize: 18, fontWeight: "700", color: t.textStrong },
white: { color: t.buttonPrimaryText },
current: {
    flexDirection: "row",
    alignItems: "center",
    gap: 6,
  },
currentText: {
    fontSize: 13,
    color: t.interactive,
    fontWeight: "500",
  },
inputWrap: {
    flexDirection: "row",
    alignItems: "center",
    paddingHorizontal: 16,
    paddingBottom: 8,
    gap: 8,
  },
chips: {
    flexDirection: "row",
    gap: 8,
    paddingHorizontal: 16,
    paddingBottom: 12,
  },
chip: {
    paddingHorizontal: 12,
    paddingVertical: 6,
    backgroundColor: t.surfaceInteractiveWeak,
    borderRadius: 16,
  },
chipBrowse: {
    flexDirection: "row",
    alignItems: "center",
    gap: 4,
  },
chipText: {
    fontSize: 13,
    fontWeight: "600",
    color: t.interactive,
  },
input: {
    flex: 1,
    backgroundColor: t.borderWeaker,
    borderRadius: 10,
    paddingHorizontal: 14,
    paddingVertical: 10,
    fontSize: 15,
    color: t.textStrong,
  },
goBtn: {
    width: 36,
    height: 36,
    borderRadius: 18,
    backgroundColor: t.buttonPrimary,
    justifyContent: "center",
    alignItems: "center",
  },
list: { paddingBottom: 40 },
section: {
    fontSize: 12,
    fontWeight: "700",
    color: t.textWeak,
    textTransform: "uppercase",
    letterSpacing: 0.5,
    paddingHorizontal: 16,
    paddingTop: 4,
    paddingBottom: 8,
  },
row: {
    flexDirection: "row",
    alignItems: "center",
    paddingHorizontal: 16,
    paddingVertical: 12,
    borderBottomWidth: StyleSheet.hairlineWidth,
    borderBottomColor: t.borderWeak,
    gap: 12,
  },
rowActive: { backgroundColor: t.surfaceInteractiveWeak },
rowIcon: { width: 28, alignItems: "center" },
rowContent: { flex: 1 },
rowLabel: { fontSize: 15, fontWeight: "500", color: t.textStrong },
rowLabelActive: { color: t.interactive },
rowPath: { fontSize: 12, color: t.textWeak, marginTop: 1 },
})
