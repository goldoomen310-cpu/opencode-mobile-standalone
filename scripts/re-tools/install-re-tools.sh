#!/system/bin/sh
# Installs the built-in reverse-engineering tools bundle into /data/local/tmp.
#
# Run this as the uid=2000 shell (via the built-in bridge), NOT as the app:
#   /system/bin/sh ~/shizuku.sh "$(cat install-re-tools.sh)"
# or, after extracting it from the APK:
#   unzip -p <base.apk> assets/re-tools-install.sh > /data/local/tmp/install-re-tools.sh
#   /system/bin/sh ~/shizuku.sh "/data/local/tmp/install-re-tools.sh"
#
# The bundle (assets/re-tools.tar.gz in the APK, built by GitHub Actions) is a
# lean Alpine ARM64 rootfs containing OpenJDK 17 (headless), JADX, apktool,
# Python 3 + pip, git, curl, ripgrep, jq, the GitHub CLI, and a static PRoot
# binary. PRoot runs the guest without root; the guest binaries live under
# /data/local/tmp because Android only permits execution from there (the
# shell domain), not from shared storage or the app's private data.
#
# Environment overrides (used by tests / CI smoke runs):
#   RE_DEST   install destination (default: /data/local/tmp/re-tools)
#   RE_TAR    extract this tarball instead of assets/re-tools.tar.gz from the APK
#   RE_FORCE  set to 1 to reinstall over an existing installation
set -eu

DEST="${RE_DEST:-/data/local/tmp/re-tools}"
ROOTFS="$DEST/rootfs"
PACKAGE="cc.agentlabs.opencode"

if [ -x "$ROOTFS/usr/bin/proot.static" ] && [ "${RE_FORCE:-0}" != "1" ]; then
  echo "re-tools already installed at $DEST (set RE_FORCE=1 to reinstall)"
  exit 0
fi

mkdir -p "$ROOTFS" "$DEST/tmp" "$DEST/bin"

if [ -n "${RE_TAR:-}" ]; then
  echo "extracting RE_TAR=$RE_TAR -> $ROOTFS"
  tar -xzf "$RE_TAR" -C "$ROOTFS"
else
  APK_PATH=$(pm path "$PACKAGE" | head -n 1 | sed 's/^package://')
  echo "extracting assets/re-tools.tar.gz from $APK_PATH -> $ROOTFS"
  unzip -p "$APK_PATH" assets/re-tools.tar.gz | tar -xz -C "$ROOTFS"
fi

# Bundle sanity markers (also verified in CI when the bundle is built).
for f in \
  "$ROOTFS/usr/bin/proot.static" \
  "$ROOTFS/usr/lib/jvm/java-17-openjdk/bin/java" \
  "$ROOTFS/opt/jadx/bin/jadx" \
  "$ROOTFS/opt/apktool/apktool.jar" \
  "$ROOTFS/usr/bin/python3"; do
  if [ ! -e "$f" ]; then
    echo "error: bundle is missing $f" >&2
    exit 1
  fi
done
chmod +x "$ROOTFS/usr/bin/proot.static" "$ROOTFS/opt/jadx/bin/jadx" 2>/dev/null || true

# The guest JVM (JADX/apktool) creates temp directories under /tmp.
mkdir -p "$ROOTFS/tmp"
chmod 1777 "$ROOTFS/tmp" 2>/dev/null || true

write_wrapper() {
  # $1 = wrapper name == guest binary name resolved via the guest PATH.
  name="$1"
  {
    printf '%s\n' '#!/system/bin/sh'
    printf 'export PROOT_TMP_DIR=%s/tmp TMPDIR=%s/tmp\n' "$DEST" "$DEST"
    printf 'exec %s/rootfs/usr/bin/proot.static -0 --rootfs=%s/rootfs -b /dev -b /proc -b /sys -b %s/rootfs/etc/resolv.conf:/etc/resolv.conf -b /sdcard:/host_sdcard -b /data/local/tmp:/host_tmp /bin/sh -c %s sh %s "$@"\n' \
      "$DEST" "$DEST" "$DEST" \
      "'export PATH=/bin:/usr/bin:/sbin:/usr/sbin:/usr/local/bin:/opt/jadx/bin; exec \"\$@\"'" \
      "$name"
  } >"$DEST/bin/$name"
  chmod +x "$DEST/bin/$name"
}

for tool in jadx apktool python3 gh git curl rg jq; do
  write_wrapper "$tool"
done

# re-guest: run an arbitrary shell command string inside the guest, e.g.
#   re-guest 'apk add --no-cache <pkg>'   or   re-guest 'pip3 install androguard'
{
  printf '%s\n' '#!/system/bin/sh'
  printf 'export PROOT_TMP_DIR=%s/tmp TMPDIR=%s/tmp\n' "$DEST" "$DEST"
  printf 'exec %s/rootfs/usr/bin/proot.static -0 --rootfs=%s/rootfs -b /dev -b /proc -b /sys -b %s/rootfs/etc/resolv.conf:/etc/resolv.conf -b /sdcard:/host_sdcard -b /data/local/tmp:/host_tmp /bin/sh -c %s sh "$@"\n' \
    "$DEST" "$DEST" "$DEST" \
    "'export PATH=/bin:/usr/bin:/sbin:/usr/sbin:/usr/local/bin:/opt/jadx/bin; exec /bin/sh -c \"\$1\"'"
} >"$DEST/bin/re-guest"
chmod +x "$DEST/bin/re-guest"

echo "re-tools installed at $DEST"
echo "wrappers: $DEST/bin/{jadx,apktool,python3,gh,git,curl,rg,jq,re-guest}"
echo "smoke test (as uid 2000): $DEST/bin/jadx --version"
