// Minimal line tokenizer for code-block syntax coloring. Deliberately
// small and dependency-free: comments, strings, numbers, keywords,
// capitalized types, ALL_CAPS constants, and call names. Anything else
// stays plain (inherits the block's base color). Pure + per-line so it is
// unit-testable under node --test like the other lib modules.

export type SyntaxKind = "plain" | "comment" | "string" | "number" | "keyword" | "type" | "function" | "constant"

export interface SyntaxSpan {
  text: string
  kind: SyntaxKind
}

const KEYWORDS = new Set([
  "const", "let", "var", "function", "return", "if", "else", "elif", "for", "while", "do",
  "switch", "case", "break", "continue", "new", "delete", "typeof", "instanceof", "in", "of",
  "class", "extends", "interface", "type", "enum", "namespace", "import", "from", "export",
  "await", "async", "yield", "throw", "try", "catch", "finally", "public", "private",
  "protected", "static", "readonly", "abstract", "implements", "void", "null", "true",
  "false", "undefined", "this", "super", "get", "set", "as", "def", "lambda", "pass",
  "raise", "with", "global", "nonlocal", "assert", "del", "print",
])

const NUMBER_RE = /^(?:0[xX][0-9a-fA-F_]+|\d[\d_]*(?:\.\d+)?(?:[eE][+-]?\d+)?)\b/
const IDENT_RE = /^[A-Za-z_$][A-Za-z0-9_$]*/

function scanString(line: string, start: number): number {
  const quote = line[start]
  let i = start + 1
  while (i < line.length) {
    const ch = line[i]
    if (ch === "\\") i += 2
    else if (ch === quote) return i + 1
    else i++
  }
  return line.length
}

function classifyIdent(word: string, line: string, end: number): SyntaxKind {
  if (KEYWORDS.has(word)) return "keyword"
  if (word.length > 1 && word === word.toUpperCase() && /^[A-Z][A-Z0-9_]*$/.test(word)) return "constant"
  if (/^[A-Z]/.test(word)) return "type"
  if (line[end] === "(") return "function"
  return "plain"
}

export function tokenizeLine(line: string, language?: string): SyntaxSpan[] {
  const spans: SyntaxSpan[] = []
  const push = (text: string, kind: SyntaxKind) => {
    if (!text) return
    const last = spans[spans.length - 1]
    if (last && last.kind === kind) last.text += text
    else spans.push({ text, kind })
  }

  const hashComment = language !== undefined && /^(python|py|shell|bash|sh|ruby|rb|yaml|yml)$/i.test(language)
  let i = 0
  // Hash comments: whole-line when no language hint, anywhere with one.
  while (i < line.length) {
    const rest = line.slice(i)
    if (rest.startsWith("//")) {
      push(rest, "comment")
      break
    }
    if (rest.startsWith("/*")) {
      const close = rest.indexOf("*/", 2)
      const end = close === -1 ? line.length : i + close + 2
      push(line.slice(i, end), "comment")
      i = end
      continue
    }
    if (rest[0] === "#" && (hashComment || line.slice(0, i).trim() === "")) {
      push(rest, "comment")
      break
    }
    const ch = rest[0]
    if (ch === '"' || ch === "'" || ch === "`") {
      const end = scanString(line, i)
      push(line.slice(i, end), "string")
      i = end
      continue
    }
    const num = rest.match(NUMBER_RE)
    if (num && /[\d]/.test(ch)) {
      push(num[0], "number")
      i += num[0].length
      continue
    }
    const ident = rest.match(IDENT_RE)
    if (ident) {
      push(ident[0], classifyIdent(ident[0], line, i + ident[0].length))
      i += ident[0].length
      continue
    }
    push(ch, "plain")
    i++
  }
  return spans
}
