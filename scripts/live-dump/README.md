# Live dump (virtual sandbox) + downloadable decompile assets

Live-dump support for decompiling a game **while it runs**, without root and
without embedding Frida-sized binaries in the APK.

## How it works

| Route | What | When |
|---|---|---|
| **A. Sandbox loader** (default, `modules/virtual-runtime`) | Loads the target APK in-process under a virtual `Context`, runs its `Application`, harvests DEX dropped into the virtual dirs, copies extracted `.so`/assets, and dumps loaded native ranges from `/proc/self/mem`. Writes `manifest.json`. | First try for most targets. No repack, original signature intact. |
| **B. Frida Gadget repack** (`repack-gadget.sh`) | Re-signs a clone with `libfrida-gadget.so` force-loaded from the target `Application`; a Frida client then hooks Java/native/Lua-buffer routines live. | Offline/single-player targets whose `Application` doesn't unpack/decrypt enough for route A. |
| **C. Frida-server attach** | Included in the asset bundle for debuggable apps or rooted devices. | Only when `detect` reports `debuggable: true` (or the device is rooted) — Android blocks ptrace otherwise. |

Why not attach to the *installed* game from the shell bridge? On a
non-root device, uid 2000 cannot ptrace, read `/proc/<pid>/maps|mem`, or
`run-as`/`dumpheap` a non-debuggable app (all verified on-device). Route A
sidesteps ptrace because the dump code runs in the same process as the
loaded target code.

## Downloadable assets (not embedded)

Settings → **Standalone & Shizuku → Live Dump → Download decompile assets**
pulls `live-dump-assets.zip` from this repo's fixed `live-dump-assets`
GitHub release, verifies its SHA-256 (sidecar + in-zip `SHA256SUMS`),
and installs atomically to:

```
/sdcard/Android/data/cc.agentlabs.opencode/files/live-dump-assets/
  manifest.json  SHA256SUMS  installed.json
  tools/libfrida-gadget.so  tools/frida-server
  scripts/dump-all.js  scripts/libfrida-gadget.config.so  scripts/patch_application.py
```

That location is deliberate: the uid-2000 bridge and the re-tools guest
(`/host_sdcard/...`) can read and use the assets. This repo is private, so
either make the release public or paste a GitHub token in the (session-only,
never persisted) token field — it is sent only to `api.github.com` for that
one download.

Rebuild/publish the bundle with the **Live Dump Assets** workflow
(`.github/workflows/live-dump-assets.yml`, manual or `live-dump-assets-v*`
tag) or locally: `bash scripts/live-dump/build-assets.sh <staging-dir> <version>`.
Frida is pinned by version + SHA-256 in `build-assets.sh`; bump deliberately.

## Rust core

The pure logic (fingerprinting, maps selection, caps, path guards,
SHA256SUMS parsing, manifest schema) lives in `rust/liveDump-rs` — the
canonical, host-tested implementation following this repo's Rust ports.
The Kotlin files are Android-framework glue mirroring it (shadow pair)
until a JNI bridge to the Rust cdylib replaces them.

## Agent control plane

The agent controls the sandbox through the bridge HTTP API on
`127.0.0.1:4097` (also exposed as StandaloneRuntime TS functions
`getSandboxStatus` / `listSandboxFiles` / `readSandboxFile` /
`execSandboxCommand` / `launchSandboxApp` / `stopSandboxApp` /
`captureSandboxScreenshot` / `clearSandboxData`):

- `GET /vm/status|files|file?package=...` — capped, traversal-guarded
  inspection of the latest dump bundle and its `virtual-data`.
- `POST /vm/exec` — shell inside the sandbox workdir (cleared env,
  concurrent capped draining, hard timeout; HTTP cap 25s).
- `POST /vm/launch|stop` — foreground/force-stop the real target via ADB.
- `POST /vm/screenshot` — shell `screencap` pulled back to
  `live-dumps/<pkg>-screenshots/` (app-uid screencap is denied; the
  phase-1 sandbox has no window, so launch the target first).

Host exec efficiency: each bridge exec is a fresh ADB shell channel, so
batch compound commands into one call, cap/page output via files, use
internal `timeout`, and detach anything over ~25s to a log. The in-app
local exec path drains stdout/stderr concurrently with a 512 KiB cap and
a 120s timeout (it previously read stdout fully before stderr — a pipe
deadlock risk — with no timeout).

## Agent flow (via the Shizuku bridge)

1. Detect: Settings UI, or ask the user to run a dump. Dumps land in
   `/sdcard/Android/data/cc.agentlabs.opencode/files/live-dumps/<pkg>-<stamp>/`
   (`manifest.json`, `apk/`, `dex/` incl. `dex/runtime/`, `libs/<abi>/`,
   `assets/`, `native/`, `virtual-data/`).
2. Decompile: `/data/local/tmp/re-tools/bin/jadx -d <out> <dump>/apk/*.apk`
   and prefer `dex/runtime/*.dex` over static `classes*.dex` when present
   (decrypted by the running target).
3. Gadget fallback (route B), in the guest — copy assets to `/host_tmp` first:
   `repack-gadget.sh <target.apk> <assets-dir> <out.apk>`, install the clone
   with `pm install -r` as uid 2000, launch it, then connect a Frida client
   to `127.0.0.1:27042` and load `scripts/dump-all.js`. Needs ARM64 `aapt2`
   in the guest for `apktool b` (`apk add --no-cache aapt2` via `re-guest`,
   or run in CI).

## Phase-1 limits (honest list)

- Activities are **not** virtualized yet (no stub-activity engine), so games
  that only unpack in an `Activity` yield the static bundle + whatever
  `Application.onCreate` drops — not a running game world. Full
  VirtualApp-style activity virtualization is the planned phase 2; upstream
  VirtualApp's GitHub code is 2017-era/commercial-licensed now and BlackBox
  was deleted by its author, so neither can be vendored into this MIT repo.
- Target native libraries load only if the target loads them via the
  virtual native-lib dir; Android W^X rules may reject `.so` loads from app
  data. Extracted `.so` files are always copied for offline (Ghidra) use.
- A crashing target `Application` can crash the host app (same process).
  Use **not** running the application for untrusted targets.
- Repacked (route B) clones carry a debug signature: they fail apps that
  verify signing certificates / Play Integrity (e.g. most online games).
  Roblox-class clients also keep server scripts server-side — only client
  bytecode is ever present to dump. Modifying an official client may violate
  its ToS and risk account penalties; use offline targets / your own apps.

## Security notes

- Asset downloads are fail-closed on digest mismatch; zip entries are
  zip-slip-checked; per-file `SHA256SUMS` are re-verified after extraction.
- Dumps can contain decrypted game content. They stay in the app's external
  files dir; delete them with `rm -rf` via the bridge when done.
