import type { Part } from "./sdk"

// Plain-text rendering of a message's parts for the full-screen selection
// sheet. Selection needs a single selectable <Text> (FlatList rows break
// Android selection — react-native#46999), so every part kind is flattened
// into one text blob: assistant text verbatim, reasoning under a "Thinking"
// heading, tool calls as name + input + result/error blocks.

export type SheetLabels = {
  thinking: string
  tool: string
  input: string
  result: string
  error: string
  file: string
}

const DEFAULT_LABELS: SheetLabels = {
  thinking: "Thinking",
  tool: "Tool",
  input: "Input",
  result: "Result",
  error: "Error",
  file: "File",
}

function formatValue(value: unknown): string {
  if (typeof value === "string") return value
  try {
    return JSON.stringify(value, null, 2) ?? String(value)
  } catch {
    return String(value)
  }
}

export function messagePartsToSelectableText(parts: Part[], labels: SheetLabels = DEFAULT_LABELS): string {
  return messagePartsToSelectableTextValue(parts, labels)
}

/** Untyped core of messagePartsToSelectableText, split out for the Rust port. */
export function messagePartsToSelectableTextValue(parts: unknown, labels?: unknown): string {
  const sheet = (labels === undefined ? DEFAULT_LABELS : labels) as SheetLabels
  const blocks: string[] = []
  for (const part of parts as Part[]) {
    if (part.type === "text") {
      if (part.text) blocks.push(part.text)
      continue
    }
    if (part.type === "reasoning") {
      if (part.text) blocks.push(`${sheet.thinking}:\n${part.text}`)
      continue
    }
    if (part.type === "tool") {
      const lines = [`${sheet.tool}: ${part.tool || part.callID || "unknown"}`]
      if (part.state?.input !== undefined) {
        lines.push(`${sheet.input}:\n${formatValue(part.state.input)}`)
      }
      if (part.state?.status === "error") {
        lines.push(`${sheet.error}:\n${part.state.error?.message || "Tool call failed"}`)
      } else if (part.state?.output !== undefined) {
        lines.push(`${sheet.result}:\n${formatValue(part.state.output)}`)
      }
      blocks.push(lines.join("\n"))
      continue
    }
    if (part.type === "file" && part.filename) {
      blocks.push(`${sheet.file}: ${part.filename}`)
    }
  }
  return blocks.join("\n\n")
}

// True when a message has any part worth opening the selection sheet for.
export function hasSelectableContent(parts: Part[]): boolean {
  return hasSelectableContentValue(parts)
}

/** Untyped core of hasSelectableContent, split out for the Rust port. */
export function hasSelectableContentValue(parts: unknown): boolean {
  return (parts as Part[]).some(
    (part) =>
      (part.type === "text" && !!part.text) ||
      (part.type === "reasoning" && !!part.text) ||
      part.type === "tool" ||
      (part.type === "file" && !!part.filename),
  )
}
