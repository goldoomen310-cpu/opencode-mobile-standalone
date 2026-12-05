import assert from "node:assert/strict"
import { test } from "node:test"

import { tokenizeLine } from "./syntax.ts"

const kinds = (line: string, lang?: string) => tokenizeLine(line, lang).map((s) => s.kind)
const texts = (line: string, lang?: string) => tokenizeLine(line, lang).map((s) => s.text)

test("spans always reconstruct the original line", () => {
  for (const line of [
    "",
    "const x = 42 // answer",
    "if (foo(bar, 'baz')) { return `tpl ${x}` }",
    "/* block */ MAX_SIZE = 0xFF_FF",
    "def f(x):\n".trim(),
    "s = \"esc\\\"aped\" + 'raw'",
  ]) {
    assert.equal(tokenizeLine(line).map((s) => s.text).join(""), line, JSON.stringify(line))
  }
})

test("comments win over strings inside them", () => {
  assert.deepEqual(kinds("// just \"a string\""), ["comment"])
  assert.deepEqual(kinds("x /* mid */ y"), ["plain", "comment", "plain"])
})

test("strings including escapes and templates", () => {
  assert.deepEqual(kinds(`"a\\"b" + 'c'`), ["string", "plain", "string"])
  assert.deepEqual(kinds("`tpl ${x}`"), ["string"])
  assert.deepEqual(kinds('"unterminated'), ["string"])
})

test("numbers: int, float, hex, exponent", () => {
  assert.deepEqual(kinds("42 3.14 0xFF 1_000 1e3"), ["number", "plain", "number", "plain", "number", "plain", "number", "plain", "number"])
})

test("keywords, types, constants, calls", () => {
  assert.deepEqual(kinds("const"), ["keyword"])
  assert.deepEqual(kinds("return"), ["keyword"])
  assert.deepEqual(kinds("MyType"), ["type"])
  assert.deepEqual(kinds("MAX_SIZE"), ["constant"])
  assert.deepEqual(kinds("compute("), ["function", "plain"])
  assert.deepEqual(kinds("value"), ["plain"])
})

test("hash comments: whole-line always, inline only with a hash language", () => {
  assert.deepEqual(kinds("#!/usr/bin/env node"), ["comment"])
  assert.deepEqual(kinds("x = 1 # set x", "python").at(-1), "comment")
  assert.ok(!kinds("a # b").includes("comment"), "JS-style mid-line # is not a comment")
  assert.deepEqual(texts("# note", "python"), ["# note"])
})
