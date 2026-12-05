import type { Theme } from "../../lib/theme"
import { useTheme } from "../../stores/theme"
import { useMemo, useState } from "react"
import { View, Text, TouchableOpacity, StyleSheet } from "react-native"
import { Ionicons } from "@expo/vector-icons"
import { useTranslation } from "react-i18next"

interface Props {
  text: string
  isDark: boolean
}

export function ReasoningBlock({ text, isDark }: Props) {
  const theme = useTheme()
  const s = useMemo(() => createStyles(theme), [theme])
  const { t } = useTranslation()
  const [expanded, setExpanded] = useState(false)

  return (
    <TouchableOpacity
      style={[s.block, ]}
      onPress={() => setExpanded(!expanded)}
      activeOpacity={0.7}
    >
      <View style={s.header}>
        <Ionicons name="bulb-outline" size={14} color="#C78B05" />
        <Text style={[s.label, ]}>{t("chat.reasoningBlock.label")}</Text>
        <Ionicons name={expanded ? "chevron-up" : "chevron-down"} size={14} color={theme.textWeak} />
      </View>
      {expanded && (
        <Text style={[s.text, ]} selectable>
          {text}
        </Text>
      )}
    </TouchableOpacity>
  )
}

const createStyles = (t: Theme) => StyleSheet.create({
block: {
    backgroundColor: t.markdownCodeBg,
    borderRadius: 8,
    padding: 10,
    marginBottom: 8,
    borderWidth: 1,
    borderColor: t.markdownCodeBg,
  },
header: { flexDirection: "row", alignItems: "center", gap: 6 },
label: { fontSize: 12, fontWeight: "600", color: t.warning, flex: 1 },
text: { fontSize: 13, lineHeight: 20, color: t.warning, marginTop: 8 },
})
