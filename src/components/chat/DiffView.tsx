import { useMemo } from "react"
import type { Theme } from "../../lib/theme"
import { useTheme } from "../../stores/theme"
import { View, Text, StyleSheet, Platform } from "react-native"
import { wideTextSelection } from "../../lib/scroll-config"
import { computeDiff } from "./diff-compute"

const mono = Platform.OS === "ios" ? "Menlo" : "monospace"

interface Props {
  before: string
  after: string
  isDark: boolean
}

export function DiffView({ before, after, isDark }: Props) {
  const theme = useTheme()
  const s = useMemo(() => createStyles(theme), [theme])
  const lines = computeDiff(before, after)
  const sel = wideTextSelection(Platform.OS)

  if (lines.length === 0) return null

  return (
    <View style={[s.container, ]} testID="diff-view">
      {lines.map((line, idx) => (
        <View
          key={idx}
          style={[
            s.line,
            line.type === "add" && s.add,
            line.type === "remove" && s.remove,
          ]}
        >
          <Text style={[s.prefix, ]}>
            {line.type === "add" ? "+" : line.type === "remove" ? "-" : " "}
          </Text>
          {/* s.text is flex:1 with no numberOfLines, so a long diff line folds
              inside its own row: the +/- gutter stays aligned with the line it
              belongs to, and nothing is truncated (issue #21). Wrapping is
              rendering only — the diff text itself is untouched. */}
          <Text
            style={[
              s.text,
              
              line.type === "add" && s.addText,
              line.type === "remove" && s.removeText,
            ]}
            selectable={sel.selectable}
          >
            {line.text.length > 0 ? line.text : " "}
          </Text>
        </View>
      ))}
    </View>
  )
}

const createStyles = (t: Theme) => StyleSheet.create({
container: {
    borderRadius: 6,
    overflow: "hidden",
    backgroundColor: t.background,
    marginTop: 6,
  },
line: {
    flexDirection: "row",
    paddingHorizontal: 8,
    paddingVertical: 1,
  },
add: { backgroundColor: t.surfaceSuccess },
remove: { backgroundColor: t.surfaceCritical },
prefix: {
    width: 16,
    fontSize: 12,
    fontFamily: mono,
    color: t.textWeak,
    lineHeight: 20,
  },
text: {
    // flex:1 is what makes the fold happen inside the row instead of pushing the
    // row wider than the screen.
    flex: 1,
    fontSize: 12,
    fontFamily: mono,
    color: t.textStrong,
    lineHeight: 20,
  },
addText: { color: t.success },
removeText: { color: t.error },
})
