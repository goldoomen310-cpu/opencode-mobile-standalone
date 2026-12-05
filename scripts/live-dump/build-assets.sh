#!/bin/sh
# Build the downloadable live-dump assets bundle (zip + sha256 sidecar).
#
# Usage: build-assets.sh <staging-dir> [asset-version]
# Env overrides (pinned, SHA-256-verified — bump deliberately):
#   FRIDA_VERSION, FRIDA_GADGET_SHA256, FRIDA_SERVER_SHA256
#
# Output (next to the staging dir's parent):
#   live-dump-assets.zip
#   live-dump-assets.zip.sha256     ("<hex>  live-dump-assets.zip")
# The app downloads these from the `live-dump-assets` GitHub release —
# nothing Frida-sized is embedded in the APK itself.
set -eu

# The on-device PRoot wrappers export a host-path TMPDIR that does not exist
# inside the guest; fall back to the guest /tmp so mktemp works everywhere.
[ -d "${TMPDIR:-/tmp}" ] || TMPDIR=/tmp
export TMPDIR

log() { printf '[build-assets] %s\n' "$*"; }
die() { printf '[build-assets] ERROR: %s\n' "$*" >&2; exit 1; }

[ "$#" -ge 1 ] || die "usage: $0 <staging-dir> [asset-version]"
STAGING=$1
ASSET_VERSION=${2:-${ASSET_VERSION:-dev}}

FRIDA_VERSION=${FRIDA_VERSION:-17.31.0}
FRIDA_GADGET_SHA256=${FRIDA_GADGET_SHA256:-5f582ac1aadbb2a79a4ab2c61b020344bef9ded7bd0faaa26b6a851b0273e5a2}
FRIDA_SERVER_SHA256=${FRIDA_SERVER_SHA256:-08c781496df6fa0ece0d997f34f0edc95b06f583675fbdc9d83403b066f7c120}
BASE_URL="https://github.com/frida/frida/releases/download/${FRIDA_VERSION}"

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
SRC_DIR="$ROOT/scripts/live-dump"
[ -f "$SRC_DIR/frida/dump-all.js" ] || die "dump script missing under $SRC_DIR/frida"

for tool in curl xz sha256sum zip python3; do
  command -v "$tool" >/dev/null 2>&1 || die "missing tool: $tool (CI: apt-get install -y xz-utils zip)"
done

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT INT TERM

dl() { # url dest sha256
  log "downloading $(basename -- "$2")"
  curl -fsSL --retry 3 -o "$2" "$1"
  printf '%s  %s\n' "$3" "$2" | sha256sum -c - >/dev/null
}

GADGET_XZ="$WORK/frida-gadget-${FRIDA_VERSION}-android-arm64.so.xz"
SERVER_XZ="$WORK/frida-server-${FRIDA_VERSION}-android-arm64.xz"
dl "${BASE_URL}/frida-gadget-${FRIDA_VERSION}-android-arm64.so.xz" "$GADGET_XZ" "$FRIDA_GADGET_SHA256"
dl "${BASE_URL}/frida-server-${FRIDA_VERSION}-android-arm64.xz" "$SERVER_XZ" "$FRIDA_SERVER_SHA256"

mkdir -p "$STAGING/tools" "$STAGING/scripts"
log "decompressing gadget + server (arm64)"
xz -dc "$GADGET_XZ" > "$STAGING/tools/libfrida-gadget.so"
xz -dc "$SERVER_XZ" > "$STAGING/tools/frida-server"
chmod +x "$STAGING/tools/frida-server"

log "copying dump scripts"
cp "$SRC_DIR/frida/dump-all.js" "$STAGING/scripts/dump-all.js"
cp "$SRC_DIR/frida/libfrida-gadget.config.so" "$STAGING/scripts/libfrida-gadget.config.so"
cp "$SRC_DIR/patch_application.py" "$STAGING/scripts/patch_application.py"

log "writing manifest + SHA256SUMS"
ASSET_VERSION="$ASSET_VERSION" FRIDA_VERSION="$FRIDA_VERSION" STAGING="$STAGING" python3 - <<'PY'
import json, os, time
manifest = {
    "assetVersion": os.environ["ASSET_VERSION"],
    "fridaVersion": os.environ["FRIDA_VERSION"],
    "createdAt": int(time.time()),
    "contents": [
        "tools/libfrida-gadget.so",
        "tools/frida-server",
        "scripts/dump-all.js",
        "scripts/libfrida-gadget.config.so",
        "scripts/patch_application.py",
    ],
}
with open(os.path.join(os.environ["STAGING"], "manifest.json"), "w") as f:
    json.dump(manifest, f, indent=2)
    f.write("\n")
PY
( cd "$STAGING" && find tools scripts manifest.json -type f -print0 | sort -z | xargs -0 sha256sum > SHA256SUMS )

OUT_ZIP="$(dirname -- "$STAGING")/live-dump-assets.zip"
log "zipping -> $OUT_ZIP"
( cd "$STAGING" && zip -qr "$OUT_ZIP" manifest.json SHA256SUMS tools scripts )
( cd "$(dirname -- "$OUT_ZIP")" && sha256sum "$(basename -- "$OUT_ZIP")" > "$(basename -- "$OUT_ZIP").sha256" )

log "done: $OUT_ZIP ($(du -h "$OUT_ZIP" | cut -f1))"
ls -lh "$OUT_ZIP" "$OUT_ZIP.sha256"
