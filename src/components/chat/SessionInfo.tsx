import type { Theme } from "../../lib/theme"
import { useTheme } from "../../stores/theme"
import { useMemo } from "react"
import { View, Text, StyleSheet, TouchableOpacity, ActivityIndicator } from "react-native"
import { Ionicons } from "@expo/vector-icons"
import { useTranslation } from "react-i18next"
import type { Message, Session } from "../../lib/sdk"
import { formatSessionCost, sessionCost } from "../../lib/session-cost"
import type { Provider } from "../../stores/catalog"

interface Props {
  session: Session | null
  messages: Message[]
  providers: Provider[]
  visible: boolean
  isDark: boolean
  hasMore: boolean
  loadingAll: boolean
  onLoadAll: () => void
  onScrollToTop: () => void
  onClose: () => void
}

function compact(n: number): string {
  if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(1)}M`
  if (n >= 1_000) return `${(n / 1_000).toFixed(1)}K`
  return String(n)
}

function formatTime(ts: number, t: (key: string, opts?: Record<string, unknown>) => string): string {
  const diff = Date.now() - ts
  const mins = Math.floor(diff / 60_000)
  if (mins < 1) return t("chat.sessionInfo.time.justNow")
  if (mins < 60) return t("chat.sessionInfo.time.minutesAgo", { count: mins })
  const hours = Math.floor(mins / 60)
  if (hours < 24) return t("chat.sessionInfo.time.hoursAgo", { count: hours })
  const days = Math.floor(hours / 24)
  if (days < 7) return t("chat.sessionInfo.time.daysAgo", { count: days })
  return new Date(ts).toLocaleDateString(undefined, { month: "short", day: "numeric" })
}

export function SessionInfo({
  session,
  messages,
  providers,
  visible,
  isDark,
  hasMore,
  loadingAll,
  onLoadAll,
  onScrollToTop,
  onClose,
}: Props) {
  const theme = useTheme()
  const s = useMemo(() => createStyles(theme), [theme])
  const { t } = useTranslation()
  // Match TUI: last assistant message tokens (context window), cumulative cost
  const stats = useMemo(() => {
    const cost = sessionCost(messages)
    let last: Message | null = null

    for (const msg of messages) {
      if (msg.role !== "assistant") continue
      if (msg.tokens && msg.tokens.output > 0) last = msg
    }

    // Last assistant message token breakdown (what the TUI shows)
    const tokens = last?.tokens
    const input = tokens?.input || 0
    const output = tokens?.output || 0
    const reasoning = tokens?.reasoning || 0
    const cacheRead = tokens?.cache?.read || 0
    const cacheWrite = tokens?.cache?.write || 0
    const total = input + output + reasoning + cacheRead + cacheWrite

    // Find context limit from provider catalog
    let context = 0
    if (last?.providerID && last?.modelID) {
      const provider = providers.find((p) => p.id === last!.providerID)
      const model = provider?.models.find((m) => m.id === last!.modelID)
      context = model?.limit?.context || 0
    }
    const percent = context > 0 ? Math.round((total / context) * 100) : 0

    return { cost, input, output, reasoning, cacheRead, cacheWrite, total, percent, context }
  }, [messages, providers])

  if (!visible) return null

  const hasTokens = stats.total > 0
  const hasCost = stats.cost > 0
  const summary = session?.summary
  const created = session?.time.created
  const updated = session?.time.updated

  return (
    <View style={[s.container, ]}>
      {/* Top row: tokens + context % + cost — matches TUI header */}
      <View style={s.row}>
        <View style={s.costRow}>
          <Ionicons name="stats-chart-outline" size={14} color={theme.textBase} />
          {hasTokens && (
            <Text style={[s.tokens, ]}>
              {stats.total.toLocaleString()}
              {stats.percent > 0 && <Text style={[s.percent, ]}>{`  ${stats.percent}%`}</Text>}
            </Text>
          )}
          {hasCost && <Text style={[s.cost, ]}>({formatSessionCost(stats.cost)})</Text>}
          {!hasTokens && !hasCost && (
            <Text style={[s.cost, ]}>{t("chat.sessionInfo.noUsageData")}</Text>
          )}
        </View>
        <TouchableOpacity onPress={onClose} hitSlop={8}>
          <Ionicons name="close" size={16} color={theme.textWeak} />
        </TouchableOpacity>
      </View>

      {/* Context bar */}
      {stats.percent > 0 && (
        <View style={[s.bar, ]}>
          <View
            style={[
              s.barFill,
              { width: `${Math.min(stats.percent, 100)}%` },
              stats.percent > 80 ? s.barWarn : stats.percent > 50 ? s.barMid : s.barOk,
            ]}
          />
        </View>
      )}

      {/* Token breakdown pills */}
      {hasTokens && (
        <View style={s.breakdown}>
          <TokenPill label={t("chat.sessionInfo.pills.in")} value={stats.input} color="#1456F7" isDark={isDark} />
          <TokenPill label={t("chat.sessionInfo.pills.out")} value={stats.output} color="#089B00" isDark={isDark} />
          {stats.reasoning > 0 && (
            <TokenPill label={t("chat.sessionInfo.pills.think")} value={stats.reasoning} color="#C78B05" isDark={isDark} />
          )}
          {stats.cacheRead > 0 && (
            <TokenPill label={t("chat.sessionInfo.pills.cacheRead")} value={stats.cacheRead} color="#1456F7" isDark={isDark} />
          )}
          {stats.cacheWrite > 0 && (
            <TokenPill
              label={t("chat.sessionInfo.pills.cacheWrite")}
              value={stats.cacheWrite}
              color="#ec4899"
              isDark={isDark}
            />
          )}
        </View>
      )}

      {/* Session metadata */}
      <View style={s.meta}>
        {created && (
          <MetaItem icon="time-outline" label={t("chat.sessionInfo.meta.created")} value={formatTime(created, t)} isDark={isDark} />
        )}
        {updated && updated !== created && (
          <MetaItem icon="refresh-outline" label={t("chat.sessionInfo.meta.updated")} value={formatTime(updated, t)} isDark={isDark} />
        )}
        <MetaItem
          icon="chatbubbles-outline"
          label={t("chat.sessionInfo.meta.messages")}
          value={String(messages.length) + (hasMore ? "+" : "")}
          isDark={isDark}
        />
        {summary && summary.files > 0 && (
          <MetaItem
            icon="code-outline"
            label={t("chat.sessionInfo.meta.changes")}
            value={`${summary.files}f +${summary.additions} -${summary.deletions}`}
            isDark={isDark}
          />
        )}
        {session?.share?.url && (
          <MetaItem icon="share-outline" label={t("chat.sessionInfo.meta.shared")} value={t("chat.sessionInfo.meta.yes")} isDark={isDark} />
        )}
      </View>

      {/* Navigation actions */}
      <View style={s.actions}>
        {hasMore && (
          <TouchableOpacity style={[s.action, ]} onPress={onLoadAll} disabled={loadingAll}>
            {loadingAll ? (
              <ActivityIndicator size="small" color={theme.textBase} />
            ) : (
              <Ionicons name="download-outline" size={14} color={theme.textBase} />
            )}
            <Text style={[s.actionText, ]}>
              {loadingAll ? t("chat.sessionInfo.loading") : t("chat.sessionInfo.loadOlderMessages")}
            </Text>
          </TouchableOpacity>
        )}
        {messages.length > 0 && (
          <TouchableOpacity style={[s.action, ]} onPress={onScrollToTop}>
            <Ionicons name="arrow-up-outline" size={14} color={theme.textBase} />
            <Text style={[s.actionText, ]}>{t("chat.sessionInfo.jumpToBeginning")}</Text>
          </TouchableOpacity>
        )}
      </View>
    </View>
  )
}

function MetaItem({ icon, label, value, isDark }: { icon: string; label: string; value: string; isDark: boolean }) {
  const theme = useTheme()
  const s = useMemo(() => createStyles(theme), [theme])
  return (
    <View style={s.metaItem}>
      <Ionicons name={icon as any} size={12} color={theme.textWeak} />
      <Text style={[s.metaLabel, ]}>{label}</Text>
      <Text style={[s.metaValue, ]}>{value}</Text>
    </View>
  )
}

function TokenPill({ label, value, color, isDark }: { label: string; value: number; color: string; isDark: boolean }) {
  const theme = useTheme()
  const s = useMemo(() => createStyles(theme), [theme])
  return (
    <View style={[s.pill, { borderColor: color + "40" }, isDark && { backgroundColor: color + "15" }]}>
      <View style={[s.dot, { backgroundColor: color }]} />
      <Text style={[s.pillLabel, ]}>{label}</Text>
      <Text style={[s.pillValue, ]}>{compact(value)}</Text>
    </View>
  )
}

const createStyles = (t: Theme) => StyleSheet.create({
container: {
    paddingHorizontal: 12,
    paddingVertical: 8,
    borderBottomWidth: 1,
    borderBottomColor: t.borderWeak,
    backgroundColor: t.background,
    gap: 8,
  },
row: {
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "space-between",
  },
costRow: {
    flexDirection: "row",
    alignItems: "center",
    gap: 6,
  },
tokens: {
    fontSize: 14,
    fontWeight: "700",
    color: t.textStrong,
    fontVariant: ["tabular-nums"],
  },
percent: {
    fontSize: 13,
    fontWeight: "500",
  },
cost: {
    fontSize: 13,
    color: t.textWeak,
    fontVariant: ["tabular-nums"],
  },
bar: {
    height: 4,
    borderRadius: 2,
    backgroundColor: t.borderWeak,
    overflow: "hidden",
  },
barFill: {
    height: "100%",
    borderRadius: 2,
  },
barOk: { backgroundColor: t.interactive },
barMid: { backgroundColor: t.warning },
barWarn: { backgroundColor: t.error },
breakdown: {
    flexDirection: "row",
    flexWrap: "wrap",
    gap: 6,
  },
pill: {
    flexDirection: "row",
    alignItems: "center",
    gap: 4,
    borderWidth: 1,
    borderRadius: 10,
    paddingHorizontal: 8,
    paddingVertical: 3,
    backgroundColor: t.surfaceRaised,
  },
dot: {
    width: 6,
    height: 6,
    borderRadius: 3,
  },
pillLabel: {
    fontSize: 11,
    color: t.textBase,
  },
pillValue: {
    fontSize: 11,
    fontWeight: "600",
    color: t.textStrong,
    fontVariant: ["tabular-nums"],
  },
meta: {
    flexDirection: "row",
    flexWrap: "wrap",
    gap: 12,
  },
metaItem: {
    flexDirection: "row",
    alignItems: "center",
    gap: 4,
  },
metaLabel: {
    fontSize: 11,
    color: t.textWeak,
  },
metaValue: {
    fontSize: 11,
    fontWeight: "600",
    color: t.textBase,
  },
actions: {
    flexDirection: "row",
    gap: 8,
  },
action: {
    flexDirection: "row",
    alignItems: "center",
    gap: 5,
    backgroundColor: t.surfaceRaised,
    borderWidth: 1,
    borderColor: t.borderWeak,
    borderRadius: 8,
    paddingHorizontal: 10,
    paddingVertical: 6,
  },
actionText: {
    fontSize: 12,
    color: t.textBase,
    fontWeight: "500",
  },
})
