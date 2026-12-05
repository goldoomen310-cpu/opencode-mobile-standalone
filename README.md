# OpenCode Mobile Standalone (Android ARM64)

A standalone, on-device Android fork of [dzianisv/opencode-mobile](https://github.com/dzianisv/opencode-mobile) that runs the **OpenCode** AI coding agent directly on your phone—no PC, external Termux app, or separate Shizuku app required.

## What's Added in This Standalone Edition

### 1. Embedded On-Device OpenCode Server (`libopencode.so`)
* Bundles the Pure Bionic ARM64 `opencode` binary from [bd-loser/opencode-bionic](https://github.com/bd-loser/opencode-bionic) in `android/app/src/main/jniLibs/arm64-v8a/libopencode.so` (`useLegacyPackaging = true`, `extractNativeLibs = true`).
* **Auto-starts on launch** inside an Android Foreground Service (`OpenCodeServerService`) on `http://127.0.0.1:4096` with automatic per-install HTTP Basic Auth (`OPENCODE_SERVER_USERNAME` / `OPENCODE_SERVER_PASSWORD`).
* Connects automatically as the built-in on-device engine without cluttering the **Connections** tab (which remains available for optional remote servers).

### 2. First-Run Setup & Built-in Shizuku-style Wireless ADB (`uid 2000`)
* First launch opens the **Setup** screen (`app/setup.tsx`) while the local OpenCode engine boots in the background.
* **Built-in Wireless Debugging Pairing (no separate Shizuku app needed):**
  * Powered by [flyfishxu/Kadb](https://github.com/flyfishxu/Kadb) (`1.2.1`) and Android's native `NsdManager` (`_adb-tls-pairing._tcp.` / `_adb-tls-connect._tcp.`).
  * Tapping **Set Up via Wireless Debugging** posts a high-priority notification with an inline **Enter Pairing Code** (`RemoteInput`) reply action (supporting `123456` or `123456:port`) and opens Android **Developer Options** directly.
* **Local Shizuku HTTP Bridge (`http://127.0.0.1:4097`):**
  * `AdbShellBridgeServer` exposes `GET /status` and `POST /exec` on localhost so the OpenCode agent can run shell commands as `uid=2000(shell)` (accessing `/sdcard/Android/data`, `/sdcard`, `pm`, `am`, `dumpsys`, `logcat`, etc.).
  * `OpenCodeServerService` automatically writes `~/.config/opencode/AGENTS.md`, `<workspace>/AGENTS.md`, and `shizuku.sh` before starting `opencode serve` so the agent knows how to use the bridge.

### 3. OpenCode Infinite Mode
* Inspired by [jekooo/opencode-infinite](https://gitlab.com/jekooo/opencode-infinite), `src/lib/infinite.ts` and `src/stores/infinite.ts` detect quota/rate-limit errors (`429`, `usage limit`, `insufficient_quota`) and can automatically rotate HTTP proxies (`HTTP_PROXY` / `HTTPS_PROXY`) and restart the local `opencode` server.
* Configurable under **Settings → Standalone & Shizuku**.

## Building via GitHub Actions

The workflow `.github/workflows/build-standalone.yml` builds the standalone ARM64 release APK automatically on pushes to `main` or `v*` tags:
1. Installs JS dependencies and runs `npm run typecheck`.
2. Downloads and SHA-256-verifies the latest `opencode` Bionic ARM64 binary from `bd-loser/opencode-bionic`.
3. Generates a CI debug keystore (if no release keystore is configured) and builds `android/app/build/outputs/apk/release/app-release.apk`.
4. Uploads the **`opencode-mobile-standalone-arm64`** artifact.

### Built-in reverse-engineering bundle (`re-tools.tar.gz`)

Every standalone build first runs the `build-re-tools` job on a native ARM64
GitHub runner (`ubuntu-24.04-arm`). It downloads pinned, SHA-256-verified
inputs (Alpine 3.22 minirootfs, static PRoot, JADX, apktool, GitHub CLI;
downloads are cached across runs), installs OpenJDK 17 headless, Python 3,
git, curl, ripgrep and jq into the rootfs with `apk`, smoke-tests every tool,
and packs `re-tools.tar.gz` (~190 MB). The APK job then embeds that bundle
plus `scripts/re-tools/install-re-tools.sh` into the APK as
`assets/re-tools.tar.gz` / `assets/re-tools-install.sh` and fails the build
if either asset is missing from the final APK. The bundle is also uploaded
as the separate `re-tools-arm64` artifact.

On device, install once as uid 2000 via the bridge (Android only permits
execution from `/data/local/tmp`):

```sh
unzip -p $(pm path cc.agentlabs.opencode | head -n 1 | sed 's/^package://') assets/re-tools-install.sh > /data/local/tmp/install-re-tools.sh
chmod +x /data/local/tmp/install-re-tools.sh
/data/local/tmp/install-re-tools.sh   # via ~/shizuku.sh "..."
```

This creates wrappers in `/data/local/tmp/re-tools/bin` (`jadx`, `apktool`,
`python3`, `gh`, `git`, `curl`, `rg`, `jq`, `re-guest`). The guest sees
`/sdcard` at `/host_sdcard` and `/data/local/tmp` at `/host_tmp`.
`re-guest '<command>'` runs arbitrary guest shell commands (e.g. `apk add`
more packages or `pip3 install androguard`).

Known limit: `apktool b` (rebuild) needs an ARM64 `aapt2`, which upstream
apktool does not bundle for Linux ARM64, so on-device use is decode-only
(JADX + apktool decode, both verified); rebuild in CI or on a desktop.

### Live dump (virtual sandbox) + downloadable decompile assets

Settings → **Standalone & Shizuku → Live Dump** can dump a game *while it
runs*: the `virtual-runtime` module loads the target in-process under a
virtual context, runs its `Application`, and harvests decrypted DEX,
extracted native libs, and loaded native ranges into
`live-dumps/<package>-<stamp>/manifest.json` — no ptrace/root needed (the
shell bridge cannot ptrace non-debuggable apps). Frida Gadget / frida-server
are **not embedded** in the APK: they are an optional, SHA-256-verified
download from this repo's `live-dump-assets` GitHub release (published by
`.github/workflows/live-dump-assets.yml`), installed to
`live-dump-assets/` for Gadget-repack and debuggable-target workflows.
See `scripts/live-dump/README.md` for the flow and phase-1 limits. The pure
dump logic is authored in Rust (`rust/liveDump-rs`, host-tested); Kotlin
remains only the Android-framework glue pending a JNI bridge.

## Credits
* Upstream client: [dzianisv/opencode-mobile](https://github.com/dzianisv/opencode-mobile)
* Native Bionic `opencode` binary: [bd-loser/opencode-bionic](https://github.com/bd-loser/opencode-bionic)
* Kotlin ADB & Wireless Debugging pairing: [flyfishxu/Kadb](https://github.com/flyfishxu/Kadb)
* Proxy-rotation recovery concept: [jekooo/opencode-infinite](https://gitlab.com/jekooo/opencode-infinite)
