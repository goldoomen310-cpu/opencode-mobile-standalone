import assert from "node:assert/strict"
import { test } from "node:test"

import { avatarColorFor, darkTheme, getTheme, lightTheme, radius } from "./theme.ts"

test("porcelain tokens match upstream preset values", () => {
  assert.equal(lightTheme.background, "#F8F8F8")
  assert.equal(lightTheme.surfaceRaised, "#FFFFFF")
  assert.equal(lightTheme.textStrong, "#171717")
  assert.equal(lightTheme.interactive, "#1456F7")
  assert.equal(darkTheme.background, "#121212")
  assert.equal(darkTheme.surfaceRaised, "#1C1C1C")
  assert.equal(darkTheme.textStrong, "#EDEDED")
  assert.equal(darkTheme.interactive, "#8BA8FF")
})

test("radius scale matches upstream OpenCodeRadius", () => {
  assert.deepEqual({ ...radius }, { small: 8, medium: 12, large: 18, pill: 999 })
})

test("getTheme selects by scheme", () => {
  assert.equal(getTheme(true), darkTheme)
  assert.equal(getTheme(false), lightTheme)
})

test("avatar color is deterministic per seed and varies across seeds", () => {
  assert.equal(avatarColorFor("/home/user/project-a"), avatarColorFor("/home/user/project-a"))
  assert.notEqual(avatarColorFor("/home/user/project-a"), avatarColorFor("/home/user/project-b"))
  assert.notEqual(avatarColorFor("opencode-mobile"), avatarColorFor("api-server"))
  assert.match(avatarColorFor(""), /^#[0-9A-F]{6}$/)
})
