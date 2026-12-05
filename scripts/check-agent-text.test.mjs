import assert from "node:assert/strict"
import { execSync } from "node:child_process"
import { readFileSync, existsSync } from "node:fs"
import test from "node:test"

import {
  ANY_BASELINE,
  checkAgentBudgets,
  checkCuaScript,
  checkCrossPorts,
  checkFastlaneLimits,
  checkGradleInvariants,
  checkPackageParity,
  checkSetupNotRouted,
  checkTrackedFiles,
  countAny,
  isAgentMd,
} from "./check-agent-text.mjs"

const read = (p) => (existsSync(p) ? readFileSync(p, "utf8") : "")

test("gradle invariants: all present passes, each removal fails", () => {
  const good = {
    gradleProperties: "org.gradle.caching=true\nexpo.useLegacyPackaging=true\nandroid.packagingOptions.doNotStrip=**/libopencode.so\nandroid.packagingOptions.pickFirsts=META-INF/versions/9/OSGI-INF/MANIFEST.MF\n",
    standaloneBuildGradle: 'implementation "com.flyfishxu:kadb:1.2.1"\n',
    manifest: '<application android:extractNativeLibs="true">',
  }
  assert.deepEqual(checkGradleInvariants(good), [])
  assert.ok(checkGradleInvariants({ ...good, gradleProperties: "" }).length >= 3)
  assert.ok(checkGradleInvariants({ ...good, standaloneBuildGradle: 'implementation "com.flyfishxu:kadb:2.1.0"' }).length >= 1)
  assert.ok(checkGradleInvariants({ ...good, manifest: "<application>" }).length >= 1)
})

test("cross ports: TS URL port must equal Kotlin server port; bridge port referenced on-device", () => {
  const good = {
    kotlinServer: 'private var currentPort = 4096\ncurl http://127.0.0.1:4097/exec\n',
    kotlinBridge: "const val BRIDGE_PORT = 4097",
    tsStandalone: 'export const STANDALONE_CONNECTION_URL = "http://127.0.0.1:4096"',
  }
  assert.deepEqual(checkCrossPorts(good), [])
  assert.ok(checkCrossPorts({ ...good, tsStandalone: good.tsStandalone.replace("4096", "4099") }).length >= 1)
  assert.ok(checkCrossPorts({ ...good, kotlinServer: "currentPort = 4096" }).length >= 1)
})

test("package parity: app.json, gradle namespace and applicationId must agree", () => {
  assert.deepEqual(checkPackageParity({ appJsonPackage: "cc.agentlabs.opencode", gradleNamespace: "cc.agentlabs.opencode", gradleApplicationId: "cc.agentlabs.opencode" }), [])
  assert.ok(checkPackageParity({ appJsonPackage: "ai.opencode.mobile", gradleNamespace: "cc.agentlabs.opencode", gradleApplicationId: "cc.agentlabs.opencode" }).length >= 1)
})

test("setup screen must be rendered inline, never routed to before Stack mounts", () => {
  assert.deepEqual(checkSetupNotRouted({ layout: "<Stack/> <SetupScreen/>" }), [])
  assert.ok(checkSetupNotRouted({ layout: 'router.replace("/setup")' }).length >= 1)
})

test("CUA script: vacuous pass phrases forbidden; sessions_reload runs before typescript phase", () => {
  const good = '_run("sessions_reload", goal="x")\n_run("typescript", goal="y")\n'
  assert.deepEqual(checkCuaScript(good), [])
  assert.ok(checkCuaScript(good + '"Report done when you can see the list (even if empty)"').length >= 1)
  assert.ok(checkCuaScript('_run("typescript", goal="y")\n_run("sessions_reload", goal="x")\n').length >= 1)
  assert.ok(checkCuaScript("").length >= 1)
})

test("fastlane limits are Play limits (30/80/4000)", () => {
  assert.deepEqual(checkFastlaneLimits({ title: "x".repeat(30), short: "y".repeat(80), full: "z".repeat(4000) }), [])
  assert.ok(checkFastlaneLimits({ title: "x".repeat(31), short: "", full: "" }).length >= 1)
  assert.ok(checkFastlaneLimits({ title: "", short: "y".repeat(81), full: "" }).length >= 1)
})

test("tracked files: no .env, no .supervisor logs", () => {
  assert.deepEqual(checkTrackedFiles(["src/lib/sdk.ts", "AGENTS.md"]), [])
  assert.ok(checkTrackedFiles([".env"]).length >= 1)
  assert.ok(checkTrackedFiles([".supervisor/ses_1.json"]).length >= 1)
})

test("agent budget: AGENTS.md stays minimal", () => {
  assert.deepEqual(checkAgentBudgets({ agentsMdBytes: 2000 }), [])
  assert.ok(checkAgentBudgets({ agentsMdBytes: 20000 }).length >= 1)
  assert.equal(isAgentMd("AGENTS.md"), true)
  assert.equal(isAgentMd(".agents/skills/x/SKILL.md"), true)
  assert.equal(isAgentMd("distribution/play-listing.md"), false)
})

test("countAny counts explicit any forms only", () => {
  assert.equal(countAny("const x: any = 1; y as any; z: string"), 2)
  assert.equal(countAny("company: string; many: number"), 0)
})

test("repo integration: real files satisfy every invariant", () => {
  const problems = []
  problems.push(...checkGradleInvariants({
    gradleProperties: read("android/gradle.properties"),
    standaloneBuildGradle: read("modules/standalone-runtime/android/build.gradle"),
    manifest: read("android/app/src/main/AndroidManifest.xml"),
  }))
  problems.push(...checkCrossPorts({
    kotlinServer: read("modules/standalone-runtime/android/src/main/java/expo/modules/standaloneruntime/OpenCodeServerService.kt"),
    kotlinBridge: read("modules/standalone-runtime/android/src/main/java/expo/modules/standaloneruntime/AdbShellBridgeServer.kt"),
    tsStandalone: read("src/stores/standalone.ts"),
  }))
  const appJson = JSON.parse(read("app.json") || "{}")
  const appGradle = read("android/app/build.gradle")
  problems.push(...checkPackageParity({
    appJsonPackage: appJson.expo?.android?.package,
    gradleNamespace: appGradle.match(/\bnamespace\s+'([^']+)'/)?.[1],
    gradleApplicationId: appGradle.match(/\bapplicationId\s+'([^']+)'/)?.[1],
  }))
  problems.push(...checkSetupNotRouted({ layout: read("app/_layout.tsx") }))
  problems.push(...checkCuaScript(read("scripts/android-cua-smoke.py")))
  problems.push(...checkFastlaneLimits({
    title: read("fastlane/metadata/android/en-US/title.txt"),
    short: read("fastlane/metadata/android/en-US/short_description.txt"),
    full: read("fastlane/metadata/android/en-US/full_description.txt"),
  }))
  const files = execSync("git ls-files", { encoding: "utf8" }).trim().split(/\r?\n/).filter(Boolean)
  problems.push(...checkTrackedFiles(files))
  problems.push(...checkAgentBudgets({ agentsMdBytes: Buffer.byteLength(read("AGENTS.md")) }))
  const anyTotal = files
    .filter((f) => /^src\/.*\.(ts|tsx)$/.test(f) && !f.includes(".test."))
    .reduce((s, f) => s + countAny(read(f)), 0)
  if (anyTotal > ANY_BASELINE) problems.push(`any count ${anyTotal} > baseline ${ANY_BASELINE}`)
  assert.deepEqual(problems, [])
})
