import type { Theme } from "../../lib/theme"
import { useTheme } from "../../stores/theme"
import { useMemo } from "react"
import { View, Text, TouchableOpacity, ScrollView, StyleSheet, Keyboard, Platform } from "react-native"
import { Ionicons } from "@expo/vector-icons"
import { useTranslation } from "react-i18next"

export interface SlashCommand {
  trigger: string
  title: string
  description?: string
  icon: string
  type: "builtin" | "custom"
}

interface Props {
  query: string
  commands: SlashCommand[]
  isDark: boolean
  onSelect: (cmd: SlashCommand) => void
}

export function SlashPopover({ query, commands, isDark, onSelect }: Props) {
  const theme = useTheme()
  const s = useMemo(() => createStyles(theme), [theme])
  const { t } = useTranslation()
  const filtered = useMemo(() => {
    const q = query.toLowerCase()
    return commands.filter((c) => c.trigger.toLowerCase().startsWith(q) || c.title.toLowerCase().includes(q))
  }, [query, commands])

  if (filtered.length === 0) return null

  return (
    <View style={[s.popover, ]}>
      <ScrollView keyboardShouldPersistTaps="always" style={s.scroll}>
        {filtered.map((cmd) => (
          <TouchableOpacity key={cmd.trigger} style={[s.item, isDark && s.itemDark]} onPress={() => onSelect(cmd)}>
            <Ionicons
              name={cmd.icon as any}
              size={18}
              color={cmd.type === "custom" ? (theme.interactive) : theme.textBase}
            />
            <View style={s.textCol}>
              <Text style={[s.trigger, isDark && s.textWhite]}>/{cmd.trigger}</Text>
              {cmd.description && (
                <Text style={[s.desc, ]} numberOfLines={1}>
                  {cmd.description}
                </Text>
              )}
            </View>
            {cmd.type === "custom" && (
              <View style={[s.badge, ]}>
                <Text style={s.badgeText}>{t("chat.slashPopover.customBadge")}</Text>
              </View>
            )}
          </TouchableOpacity>
        ))}
      </ScrollView>
    </View>
  )
}

const createStyles = (t: Theme) => StyleSheet.create({
popover: {
    backgroundColor: t.surfaceRaised,
    borderTopWidth: 1,
    borderTopColor: t.borderWeak,
    maxHeight: 220,
  },
scroll: { paddingVertical: 4 },
item: {
    flexDirection: "row",
    alignItems: "center",
    gap: 10,
    paddingHorizontal: 16,
    paddingVertical: 10,
  },
itemDark: {},
textCol: { flex: 1 },
trigger: { fontSize: 14, fontWeight: "600", color: t.textStrong },
textWhite: { color: t.buttonPrimaryText },
desc: { fontSize: 12, color: t.textWeak, marginTop: 1 },
badge: {
    backgroundColor: t.surfaceInteractiveWeak,
    paddingHorizontal: 6,
    paddingVertical: 2,
    borderRadius: 4,
  },
badgeText: { fontSize: 10, color: t.interactive, fontWeight: "600" },
})
