import { execSync } from "node:child_process"
import { readFileSync, existsSync } from "node:fs"
import { resolve } from "node:path"
import { pathToFileURL } from "node:url"

// Agent-facing text budget. Prose that restates code or can be checked
// mechanically lives here as executable checks instead of markdown.
// The only markdown allowed to stay large is human-facing copy
// (distribution/, growth/, docs/) which no agent loads as instructions.
export const AGENTS_MD_MAX = 2500
export const AGENT_MD_DIRS = [".agents/", ".autopilot/", ".tasks/"]
export const ANY_BASELINE = 15
export const FORBIDDEN_CUA_PHRASES = ["even if empty", "empty is fine", "may be empty", "list may be empty"]

export function isAgentMd(file) {
  return file === "AGENTS.md" || AGENT_MD_DIRS.some((d) => file.startsWith(d))
}

export function checkGradleInvariants({ gradleProperties, standaloneBuildGradle, manifest }) {
  const problems = []
  const need = (text, re, label) => { if (!re.test(text)) problems.push(`missing ${label}`) }
  need(gradleProperties, /^org\.gradle\.caching=true$/m, "org.gradle.caching=true (build cache; without it every local build recompiles all native modules)")
  need(gradleProperties, /^expo\.useLegacyPackaging=true$/m, "expo.useLegacyPackaging=true")
  need(gradleProperties, /doNotStrip=\*\*\/libopencode\.so/, "packaging doNotStrip libopencode.so")
  need(gradleProperties, /pickFirsts=META-INF\/versions\/9\/OSGI-INF\/MANIFEST\.MF/, "packaging pickFirsts META-INF")
  need(manifest, /extractNativeLibs="true"/, 'manifest extractNativeLibs="true"')
  if (!/com\.flyfishxu:kadb:1\.2\.1/.test(standaloneBuildGradle)) problems.push("kadb must stay pinned to 1.2.1 (2.x needs Kotlin 2.4 metadata, Expo 54 ships 2.1)")
  if (/com\.flyfishxu:kadb:(?!1\.2\.1")/.test(standaloneBuildGradle)) problems.push("kadb version drift from 1.2.1")
  return problems
}

export function checkCrossPorts({ kotlinServer, kotlinBridge, tsStandalone }) {
  const problems = []
  const tsPort = tsStandalone.match(/STANDALONE_CONNECTION_URL\s*=\s*"http:\/\/127\.0\.0\.1:(\d+)"/)?.[1]
  const ktPort = kotlinServer.match(/currentPort\s*=\s*(\d+)/)?.[1]
  if (!tsPort) problems.push("TS STANDALONE_CONNECTION_URL port not found")
  if (!ktPort) problems.push("Kotlin currentPort not found")
  if (tsPort && ktPort && tsPort !== ktPort) problems.push(`server port mismatch TS ${tsPort} vs Kotlin ${ktPort}`)
  const bridgePort = kotlinBridge.match(/BRIDGE_PORT\s*=\s*(\d+)/)?.[1]
  if (!bridgePort) problems.push("Kotlin BRIDGE_PORT not found")
  if (bridgePort && !kotlinServer.includes(`127.0.0.1:${bridgePort}`)) problems.push(`on-device shizuku script does not reference bridge port ${bridgePort}`)
  return problems
}

export function checkPackageParity({ appJsonPackage, gradleNamespace, gradleApplicationId }) {
  const problems = []
  const values = { appJsonPackage, gradleNamespace, gradleApplicationId }
  for (const [k, v] of Object.entries(values)) if (!v) problems.push(`${k} missing`)
  const present = Object.values(values).filter(Boolean)
  if (new Set(present).size > 1) problems.push(`package mismatch: ${JSON.stringify(values)}`)
  return problems
}

export function checkSetupNotRouted({ layout }) {
  // Startup crash history: rendering SetupScreen inline inside RootLayout
  // is required; navigating to /setup before <Stack> mounts crashes.
  return /router\.replace\(["']\/setup["']\)/.test(layout)
    ? ["app/_layout.tsx must not router.replace('/setup') before Stack mounts — render SetupScreen inline"]
    : []
}

export function checkCuaScript(text) {
  const problems = []
  const lower = text.toLowerCase()
  for (const phrase of FORBIDDEN_CUA_PHRASES) {
    if (lower.includes(phrase)) problems.push(`CUA goal contains vacuous phrase "${phrase}" — an empty-result pass condition hides the bug it guards`)
  }
  const reload = text.search(/_run\(\s*"sessions_reload"/)
  const typescript = text.search(/_run\(\s*"typescript"/)
  if (reload === -1) problems.push("showcase sessions_reload phase not found")
  if (typescript === -1) problems.push("showcase typescript phase not found")
  if (reload !== -1 && typescript !== -1 && reload > typescript) {
    problems.push("sessions_reload must run before the model-dependent typescript phase")
  }
  return problems
}

export function checkFastlaneLimits({ title, short, full }) {
  const problems = []
  const len = (s) => [...(s || "").trim()].length
  if (len(title) > 30) problems.push(`fastlane title ${len(title)} > 30 chars (Play limit)`)
  if (len(short) > 80) problems.push(`fastlane short_description ${len(short)} > 80 chars (Play limit)`)
  if (len(full) > 4000) problems.push(`fastlane full_description ${len(full)} > 4000 chars (Play limit)`)
  return problems
}

export function countAny(text) {
  return (text.match(/:\s*any\b|as any\b|<any>/g) || []).length
}

export function checkTrackedFiles(files) {
  const problems = []
  for (const f of files) {
    if (f === ".env" || f.startsWith(".env.")) problems.push(`tracked env file ${f} — secrets belong in the vault/CI secrets, never git`)
    if (f.startsWith(".supervisor/")) problems.push(`tracked supervisor log ${f} — ephemeral agent state must not be committed`)
  }
  return problems
}

export function checkAgentBudgets({ agentsMdBytes, agentMdTotalBytes }) {
  const problems = []
  if (agentsMdBytes > AGENTS_MD_MAX) problems.push(`AGENTS.md ${agentsMdBytes}B exceeds budget ${AGENTS_MD_MAX}B — move enforceable claims into this script/tests`)
  return problems
}

function trackedFiles() {
  return execSync("git ls-files", { encoding: "utf8" }).trim().split(/\r?\n/).filter(Boolean)
}

function read(p) {
  return existsSync(p) ? readFileSync(p, "utf8") : ""
}

export function inventory(rootFiles = null) {
  const files = rootFiles || trackedFiles()
  const md = files.filter((f) => f.endsWith(".md") && existsSync(f))
  const agentMd = md.filter(isAgentMd)
  const sizes = Object.fromEntries(agentMd.map((f) => [f, readFileSync(f).length]))
  return {
    agentMdFiles: agentMd.length,
    agentMdBytes: Object.values(sizes).reduce((s, n) => s + n, 0),
    allMdFiles: md.length,
    allMdBytes: md.reduce((s, f) => s + readFileSync(f).length, 0),
    sizes,
  }
}

export function main() {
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
  const files = trackedFiles()
  problems.push(...checkTrackedFiles(files))
  const agentsMd = read("AGENTS.md")
  problems.push(...checkAgentBudgets({ agentsMdBytes: Buffer.byteLength(agentsMd) }))
  const srcProd = files.filter((f) => /^src\/.*\.(ts|tsx)$/.test(f) && !f.includes(".test."))
  const anyTotal = srcProd.reduce((s, f) => s + countAny(read(f)), 0)
  if (anyTotal > ANY_BASELINE) problems.push(`explicit any count ${anyTotal} exceeds ratchet baseline ${ANY_BASELINE} — do not add new any`)

  if (process.argv.includes("--inventory")) {
    console.log(JSON.stringify(inventory(files), null, 2))
  }
  if (problems.length) {
    console.error(problems.map((p) => `- ${p}`).join("\n"))
    process.exitCode = 1
  } else {
    console.log("agent-text checks: all invariants hold")
  }
}

const isMain = process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href
if (isMain) main()
