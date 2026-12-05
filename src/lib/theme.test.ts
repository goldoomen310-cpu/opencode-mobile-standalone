import assert from "node:assert/strict"
import { test } from "node:test"

import { PRESET_IDS } from "./theme-presets.ts"
import { avatarColorFor, getTheme, radius } from "./theme.ts"

test("porcelain matches upstream preset values", () => {
  const light = getTheme(false, "porcelain")
  const dark = getTheme(true, "porcelain")
  assert.equal(light.background, "#F8F8F8")
  assert.equal(light.surfaceRaised, "#FFFFFF")
  assert.equal(light.textStrong, "#171717")
  assert.equal(light.interactive, "#1456F7")
  assert.equal(light.buttonPrimaryText, "#FFFFFF")
  assert.equal(dark.background, "#121212")
  assert.equal(dark.surfaceRaised, "#1C1C1C")
  assert.equal(dark.textStrong, "#EDEDED")
  assert.equal(dark.interactive, "#8BA8FF")
  assert.equal(dark.buttonPrimaryText, "#121212")
  assert.equal(dark.syntax.keyword, "#8BA8FF")
})

test("all five upstream presets resolve with distinct identities", () => {
  assert.deepEqual([...PRESET_IDS], ["porcelain", "linen", "signal", "hotline", "phosphor"])
  assert.equal(getTheme(false, "linen").background, "#F6F2EA")
  assert.equal(getTheme(true, "linen").interactive, "#C4D08A")
  assert.equal(getTheme(false, "signal").background, "#FFFFFF")
  assert.equal(getTheme(true, "signal").background, "#000000")
  assert.equal(getTheme(false, "hotline").interactive, "#FF1493")
  assert.equal(getTheme(true, "hotline").interactive, "#FF4EC4")
  assert.equal(getTheme(false, "phosphor").interactive, "#008F2A")
  assert.equal(getTheme(true, "phosphor").interactive, "#39FF14")
  for (const id of PRESET_IDS) {
    const light = getTheme(false, id)
    const dark = getTheme(true, id)
    assert.notEqual(light.background, dark.background, `${id} modes differ`)
    assert.ok(light.syntax.comment && dark.syntax.comment, `${id} syntax present`)
  }
})

test("default preset is porcelain and unknown ids fall back to it", () => {
  assert.equal(getTheme(false), getTheme(false, "porcelain"))
  assert.equal(getTheme(true, "bogus" as never), getTheme(true, "porcelain"))
})

test("radius scale matches upstream OpenCodeRadius", () => {
  assert.deepEqual({ ...radius }, { small: 8, medium: 12, large: 18, pill: 999 })
})

test("avatar color is deterministic per seed and varies across seeds", () => {
  assert.equal(avatarColorFor("/home/user/project-a"), avatarColorFor("/home/user/project-a"))
  assert.notEqual(avatarColorFor("/home/user/project-a"), avatarColorFor("/home/user/project-b"))
  assert.notEqual(avatarColorFor("opencode-mobile"), avatarColorFor("api-server"))
  assert.match(avatarColorFor(""), /^#[0-9A-F]{6}$/)
})
