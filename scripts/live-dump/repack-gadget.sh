#!/bin/sh
# Repack a single APK with the Frida Gadget (fallback live-dump route for
# targets the in-process sandbox loader cannot initialize).
#
# Usage: repack-gadget.sh <target.apk> <assets-dir> <out.apk>
#   <assets-dir> is an installed live-dump-assets dir (see AssetStore):
#     tools/libfrida-gadget.so, tools/frida-server, scripts/dump-all.js
#
# Runs in the re-tools PRoot guest on-device (or anywhere with apktool,
# aapt2, apksigner/zipalign, python3, keytool). Set AAPT2=/path/to/aapt2
# if aapt2 is not on PATH. apktool rebuild needs an ARM64 aapt2 on-device:
#   re-guest 'apk add --no-cache aapt2'   (or bundle it in CI)
#
# The output APK is signed with a throwaway debug key: it is a *different*
# signature than the original, so it installs as a new package signature
# and will fail apps that verify their signing certificate / Play
# Integrity. Prefer the sandbox loader for those. Split APKs are not
# handled here: repack a standalone (monolithic) APK, or process every
# split with the gadget placed in the split that carries lib/arm64-v8a.
set -eu

# See build-assets.sh: PRoot wrapper TMPDIR may not exist inside the guest.
[ -d "${TMPDIR:-/tmp}" ] || TMPDIR=/tmp
export TMPDIR

log() { printf '[repack-gadget] %s\n' "$*"; }
die() { printf '[repack-gadget] ERROR: %s\n' "$*" >&2; exit 1; }

[ "$#" -eq 3 ] || die "usage: $0 <target.apk> <assets-dir> <out.apk>"
APK=$1
ASSETS=$2
OUT=$3
GADGET="$ASSETS/tools/libfrida-gadget.so"
CONFIG_SRC="$ASSETS/scripts/libfrida-gadget.config.so"
[ -f "$APK" ] || die "target apk not found: $APK"
[ -f "$GADGET" ] || die "gadget not found: $GADGET (download decompile assets in app Settings first)"
[ -f "$CONFIG_SRC" ] || die "gadget config not found: $CONFIG_SRC"

for tool in apktool python3; do
  command -v "$tool" >/dev/null 2>&1 || die "missing tool: $tool"
done
AAPT2=${AAPT2:-aapt2}
command -v "$AAPT2" >/dev/null 2>&1 || \
  die "aapt2 not found (needed by apktool b). Install an ARM64 aapt2 into the guest or run in CI. Override with AAPT2=/path/to/aapt2"

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT INT TERM

log "decoding $APK"
apktool d -f -o "$WORK/decoded" "$APK" >/dev/null

log "patching Application to load frida-gadget"
python3 "$SCRIPT_DIR/patch_application.py" "$WORK/decoded"

log "injecting gadget + listen config (127.0.0.1:27042)"
LIBDIR="$WORK/decoded/lib/arm64-v8a"
mkdir -p "$LIBDIR"
cp "$GADGET" "$LIBDIR/libfrida-gadget.so"
cp "$CONFIG_SRC" "$LIBDIR/libfrida-gadget.config.so"
# extractNativeLibs apps keep .so in the APK; legacy-packaging apps get
# extracted by the platform. Either way the .so must be present in lib/.
# Remove any stale signature block artifacts from the decoded tree.
rm -f "$WORK/decoded"/META-INF/*.SF "$WORK/decoded"/META-INF/*.RSA "$WORK/decoded"/META-INF/*.MF 2>/dev/null || true

log "rebuilding"
apktool b -o "$WORK/unsigned.apk" "$WORK/decoded" >/dev/null

ALIGNED="$WORK/aligned.apk"
if command -v zipalign >/dev/null 2>&1; then
  zipalign -f -p 4 "$WORK/unsigned.apk" "$ALIGNED"
else
  log "WARNING: zipalign not found; using unaligned apk (apksigner may still accept)"
  ALIGNED="$WORK/unsigned.apk"
fi

mkdir -p "$(dirname -- "$OUT")"
if command -v apksigner >/dev/null 2>&1 && command -v keytool >/dev/null 2>&1; then
  KEYSTORE="$WORK/debug.keystore"
  if [ ! -f "$KEYSTORE" ]; then
    keytool -genkeypair -keystore "$KEYSTORE" -storepass android -keypass android \
      -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 \
      -dname "CN=Android Debug,O=Android,C=US" >/dev/null 2>&1
  fi
  log "signing with throwaway debug key"
  apksigner sign --ks "$KEYSTORE" --ks-pass pass:android --key-pass pass:android \
    --out "$OUT" "$ALIGNED"
  apksigner verify "$OUT"
elif command -v jarsigner >/dev/null 2>&1 && command -v keytool >/dev/null 2>&1; then
  KEYSTORE="$WORK/debug.keystore"
  [ -f "$KEYSTORE" ] || keytool -genkeypair -keystore "$KEYSTORE" -storepass android -keypass android \
    -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 \
    -dname "CN=Android Debug,O=Android,C=US" >/dev/null 2>&1
  log "signing with jarsigner (v1 only; may be rejected on modern Android)"
  cp "$ALIGNED" "$OUT"
  jarsigner -keystore "$KEYSTORE" -storepass android -keypass android "$OUT" androiddebugkey >/dev/null
else
  die "neither apksigner nor jarsigner found; cannot sign output"
fi

log "done: $OUT ($(du -h "$OUT" | cut -f1))"
log "install (as uid 2000 via bridge): pm install -r $OUT"
log "after launch, connect a Frida client to 127.0.0.1:27042 and load scripts/dump-all.js"
