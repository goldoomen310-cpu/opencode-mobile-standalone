import type { Theme } from "../../lib/theme"
import { useTheme } from "../../stores/theme"
import { useMemo, useState } from "react"
import { Modal, ScrollView, StyleSheet, Text, TouchableOpacity, View, useColorScheme } from "react-native"
import * as Clipboard from "expo-clipboard"
import { useTranslation } from "react-i18next"

interface Props {
  visible: boolean
  text: string
  onClose: () => void
}

// Full-screen selectable-text view for a chat message.
//
// Why a modal instead of selectable <Text> inside the bubble: markdown text
// nodes live in rows of the session screen's FlatList, where selectable Text
// hits the long-standing Android nesting bug (facebook/react-native#46999 —
// the reason Markdown.tsx drops `selectable` entirely). A plain ScrollView
// outside any virtualized list lets the platform's native selection
// (long-press → handles → copy) work reliably on both platforms, and gives a
// "copy all" fallback for whole-message copying.
export function MessageTextSheet({ visible, text, onClose }: Props) {
  const theme = useTheme()
  const s = useMemo(() => createStyles(theme), [theme])
  const { t } = useTranslation()
  const isDark = useColorScheme() === "dark"
  const [copied, setCopied] = useState(false)

  const copyAll = async () => {
    await Clipboard.setStringAsync(text)
    setCopied(true)
    setTimeout(() => setCopied(false), 2000)
  }

  return (
    <Modal visible={visible} animationType="slide" onRequestClose={onClose}>
      <View style={[s.container, ]}>
        <View style={[s.header, ]}>
          <Text style={[s.title, isDark && s.textWhite]}>{t("session.actions.selectText")}</Text>
          <TouchableOpacity onPress={copyAll} style={[s.copyBtn, ]} testID="text-sheet-copy">
            <Text style={[s.copyText, ]}>{copied ? t("session.actions.copied") : t("session.actions.copyAll")}</Text>
          </TouchableOpacity>
          <TouchableOpacity onPress={onClose} style={s.closeBtn} testID="text-sheet-close">
            <Text style={[s.closeText, ]}>{t("common.close")}</Text>
          </TouchableOpacity>
        </View>
        <ScrollView contentContainerStyle={s.scroll} showsVerticalScrollIndicator>
          <Text style={[s.body, isDark && s.textWhite]} selectable>
            {text}
          </Text>
        </ScrollView>
      </View>
    </Modal>
  )
}

const createStyles = (t: Theme) => StyleSheet.create({
container: { flex: 1, backgroundColor: t.background },
header: {
    flexDirection: "row",
    alignItems: "center",
    gap: 12,
    paddingHorizontal: 16,
    paddingTop: 60,
    paddingBottom: 12,
    borderBottomWidth: 1,
    borderBottomColor: t.borderWeak,
  },
title: { flex: 1, fontSize: 16, fontWeight: "600", color: t.textStrong },
textWhite: { color: t.buttonPrimaryText },
copyBtn: { paddingHorizontal: 10, paddingVertical: 6, backgroundColor: t.surfaceInteractiveWeak, borderRadius: 8 },
copyText: { color: t.interactive, fontSize: 13, fontWeight: "600" },
closeBtn: { paddingHorizontal: 10, paddingVertical: 6 },
closeText: { color: t.textBase, fontSize: 13 },
scroll: { padding: 16 },
body: { fontSize: 15, lineHeight: 23, color: t.textStrong },
})
