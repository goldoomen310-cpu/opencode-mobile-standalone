import type { Theme } from "../../lib/theme"
import { useMemo, useState } from "react"
import { View, Text, TouchableOpacity, StyleSheet, useColorScheme, Platform } from "react-native"
import * as Clipboard from "expo-clipboard"
import { wideTextSelection } from "../../lib/scroll-config"
import { tokenizeLine } from "../../lib/syntax"
import { useTheme } from "../../stores/theme"

interface Props {
  code: string
  language?: string
}

export function CodeBlock({ code, language }: Props) {
  const isDark = useColorScheme() === "dark"
  const theme = useTheme()
  const styles = useMemo(() => createStyles(theme), [theme])
  const [copied, setCopied] = useState(false)
  const sel = wideTextSelection(Platform.OS)

  // Cosmetic wrapping: one Text per logical line, so indentation survives and a
  // long line folds inside the block instead of needing sideways scrolling.
  // The clipboard gets `code` — the raw string from the server — so what you
  // paste is byte-identical to what was sent, line breaks and all. Wrapping only
  // exists in the rendering. See ../../lib/scroll-config for why these blocks no
  // longer scroll horizontally.
  const lines = code.split("\n")

  const copy = async () => {
    try {
      await Clipboard.setStringAsync(code)
      setCopied(true)
      setTimeout(() => setCopied(false), 2000)
    } catch {}
  }

  return (
    <View style={[styles.container, ]}>
      <View style={[styles.header, ]}>
        <Text style={[styles.language, ]}>{language || "code"}</Text>
        <TouchableOpacity onPress={copy} hitSlop={8}>
          <Text style={[styles.copyBtn, ]}>{copied ? "Copied!" : "Copy"}</Text>
        </TouchableOpacity>
      </View>
      <View style={styles.codeBody} testID="code-block-body">
        {lines.map((line, idx) => (
          // An empty Text collapses to zero height, which would eat blank lines
          // and make pasted-vs-displayed line counts disagree.
          <Text key={idx} style={[styles.code, ]} selectable={sel.selectable}>
            {line.length > 0
              ? tokenizeLine(line, language).map((span, spanIdx) =>
                  span.kind === "plain" ? (
                    <Text key={spanIdx}>{span.text}</Text>
                  ) : (
                    <Text key={spanIdx} style={{ color: theme.syntax[span.kind] }}>
                      {span.text}
                    </Text>
                  ),
                )
              : " "}
          </Text>
        ))}
      </View>
    </View>
  )
}

const createStyles = (t: Theme) => StyleSheet.create({
container: {
    backgroundColor: t.borderWeaker,
    borderRadius: 8,
    marginVertical: 8,
    overflow: "hidden",
  },
header: {
    flexDirection: "row",
    justifyContent: "space-between",
    alignItems: "center",
    paddingHorizontal: 12,
    paddingVertical: 6,
    backgroundColor: "#e8e8e8",
  },
language: {
    fontSize: 11,
    fontWeight: "600",
    color: t.textBase,
    textTransform: "uppercase",
  },
copyBtn: {
    fontSize: 11,
    color: t.interactive,
    fontWeight: "600",
  },
codeBody: {
    padding: 12,
  },
code: {
    fontFamily: Platform.OS === "ios" ? "Menlo" : "monospace",
    fontSize: 13,
    lineHeight: 20,
    color: "#1a1a1a",
  },
})
