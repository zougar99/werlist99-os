#!/bin/bash
#
# Werlist99 OS - Build script
# https://github.com/zougar99/werlist99-os
#
# Usage:
#   ./build.sh              # build Desktop edition
#   ./build.sh core         # build Core edition
#   ./build.sh technician   # build Technician (repair) edition
#   ./build.sh clean        # clean build artifacts
#
set -e

# ---------------- config ----------------
BASE_DIR="$(cd "$(dirname "$0")" && pwd)"
DIST="trixie"
ARCH="amd64"
VERSION="1.0"
CODENAME="Atlas"
BUILD_DATE=$(date +%Y%m%d)
EDITION="${1:-desktop}"
OUT_DIR="${BASE_DIR}/../iso"

# ---------------- colors ----------------
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
NC='\033[0m'

banner() {
    echo -e "${BLUE}"
    cat << "EOF"
╦ ╦┌─┐┬─┐┬  ┬┌─┐┌┬┐39  ┌─┐┌─┐
║║║├┤ ├┬┘│  │└─┐ │ ██  │ │└─┐
╚╩╝└─┘┴└─┴─┘┴└─┘ ┴     └─┘└─┘
       ${VERSION} ${CODENAME}
EOF
    echo -e "${NC}"
}

# edition -> canonical package list (stored in editions/, copied into live-build)
EDITION_LIST="werlist99-desktop.list.chroot"
EDITION_PROFILE="desktop"
case "$EDITION" in
    core)       EDITION_LIST="werlist99-core.list.chroot";       EDITION_PROFILE="core" ;;
    technician) EDITION_LIST="werlist99-technician.list.chroot"; EDITION_PROFILE="technician" ;;
esac

ISO_NAME="werlist99-${EDITION}-${VERSION}-${BUILD_DATE}-amd64.iso"

# ---------------- clean ----------------
if [ "$EDITION" = "clean" ]; then
    echo "==> Cleaning build artifacts"
    sudo lb clean --purge || true
    rm -rf "${OUT_DIR}"
    mkdir -p "${OUT_DIR}"
    exit 0
fi

banner

# ---------------- root check ----------------
if [ "$EUID" -ne 0 ]; then
    echo -e "${RED}==> ERROR: run as root (sudo ./build.sh ${EDITION})${NC}" >&2
    exit 1
fi

# apt runs concurrently inside the build environment (live-build installs its
# own binary deps, e.g. isolinux, via apt while we run apt too). live-build
# runs its apt calls with an isolated config, so the reliable knobs are the
# APT_OPTIONS env it appends to every apt-get: drop dpkg's post-invoke
# 'apt-get clean' (it re-touches the same cache lock) and wait on locks.
export APT_OPTIONS="${APT_OPTIONS:--y -o DPkg::Post-Invoke= -o Acquire::Lock::Timeout=1200 -o DPkg::Lock::Timeout=1200}"

# belt & suspenders: also configure plain apt on this machine
echo 'DPkg::Lock::Timeout "1200";' > /etc/apt/apt.conf.d/99werlist99-host-lock
echo 'Acquire::Lock::Timeout "1200";' >> /etc/apt/apt.conf.d/99werlist99-host-lock

# dpkg's post-invoke spawns a NEW 'apt-get clean' that re-reads config (does
# not see CLI -o), and a concurrent live-build apt often holds the cache lock
# at that instant -> the fresh clean dies and aborts the whole build right
# before ISO creation. dpkg runs scripts with PATH=/usr/sbin:/usr/bin:/sbin:/bin
# so a /usr/local/bin shim can't intercept it; replace /usr/bin/apt-get itself
# with a wrapper that turns 'clean' into a no-op for every apt invocation,
# including inside the chroot (which shares this filesystem).
if [ -x /usr/bin/apt-get ] && [ ! -e /usr/bin/apt-get.werlist99 ]; then
    mv -f /usr/bin/apt-get /usr/bin/apt-get.werlist99
    cat > /usr/bin/apt-get <<'WRAP'
#!/bin/sh
if [ "$1" = "clean" ]; then exit 0; fi
exec /usr/bin/apt-get.werlist99 "$@"
WRAP
    chmod +x /usr/bin/apt-get
fi

# documented way to drop the compiled-in 'apt-get clean' Post-Invoke list entry
echo 'DPkg::Post-Invoke-;' > /etc/apt/apt.conf.d/98werlist99-postinvoke

# runtime diagnostics (visible in CI log before the long build)
echo "==> apt-get wrapper:"; ls -la /usr/bin/apt-get*
apt-config dump 2>/dev/null | grep -i 'Post-Invoke' || true
/usr/bin/apt-get clean; echo "clean rc=$?"

# ---------------- required host packages ----------------
echo -e "${YELLOW}==> Checking host dependencies${NC}"
DEPS=(live-build debootstrap squashfs-tools xorriso isolinux \
      syslinux-efi grub-pc-bin grub-efi-amd64-bin mtools dosfstools \
      debhelper dpkg-dev apt-utils)
MISSING=()
for p in "${DEPS[@]}"; do
    if ! dpkg -s "$p" >/dev/null 2>&1; then
        MISSING+=("$p")
    fi
done
if [ "${#MISSING[@]}" -gt 0 ]; then
    echo "==> Installing missing build dependencies: ${MISSING[*]}"
    apt-get update
    apt-get install -y "${MISSING[@]}"
fi

# ---------------- configure ----------------
cd "$BASE_DIR"

echo "==> Configuring live-build (edition: ${EDITION})"

BUILD_APPEND="boot=live components quiet splash loglevel=0 systemd.show_status=0"

# live-build installs base system + kernel + firmware only; feature/edition
# packages are installed by the 0005 chroot hook via plain apt-get (more robust
# than live-build's package-list index handling)
mkdir -p config/package-lists
rm -f config/package-lists/werlist99-*.list.chroot

lb config \
    --distribution "$DIST" \
    --architectures "$ARCH" \
    --debian-installer live \
    --archive-areas "main contrib non-free non-free-firmware" \
    --apt-recommends false \
    --apt-indices true \
    --firmware-chroot true \
    --security true \
    --updates true \
    --bootappend-live "$BUILD_APPEND" \
    --binary-images iso-hybrid \
    --iso-application "Werlist99 OS ${VERSION} ${EDITION^}" \
    --iso-preparer "github.com/zougar99" \
    --iso-publisher "Werlist99 Project" \
    --iso-volume "WERLIST99_${EDITION^^}" \
    --linux-flavours "$ARCH" \
    --memtest none \
    --compression xz \
    --bootloader "syslinux,grub-efi" \
    2>&1 | tee /tmp/werlist99-lb-config.log

# stage repo scripts into the chroot so the hook can install them
STAGE="${BASE_DIR}/config/includes.chroot/usr/src/werlist99-scripts"
mkdir -p "$STAGE"
for s in "${BASE_DIR}/../../scripts/"*; do
    [ -f "$s" ] && cp "$s" "$STAGE/"
done
echo "==> Staged scripts: $(ls "$STAGE" | wc -l)"

# ---------------- build custom metapackages & stage for the chroot hook ----------------
echo "==> Building custom metapackages"
PKG_STAGE="${BASE_DIR}/config/includes.chroot/usr/src/werlist99-packages"
mkdir -p "$PKG_STAGE"
META_SRC="${BASE_DIR}/../../packages"
for mp in werlist99-base "werlist99-${EDITION_PROFILE}"; do
    if [ -d "${META_SRC}/${mp}" ]; then
        echo "   -> ${mp}"
        (
            cd "${META_SRC}/${mp}"
            dpkg-buildpackage -us -uc -b
        )
    fi
done
find "${META_SRC}" -maxdepth 1 -name '*.deb' -exec cp -f {} "$PKG_STAGE/" \;
cp "editions/${EDITION_LIST}" "$PKG_STAGE/werlist99-packages.list.chroot"
rm -f "${META_SRC}"/*.deb
echo "==> Staged metapackages: $(ls "$PKG_STAGE" | wc -l)"

# ---------------- build ----------------
echo -e "${GREEN}==> Building (this takes a while)...${NC}"
START_TIME=$(date +%s)

# live-build's own apt calls can hit a transient cache-lock race at the binary
# stage (a sibling hook apt holding the lock while another runs its post-invoke
# clean); a plain retry defeats the small restart-jitter that fight uses
ISO="live-image-${ARCH}.hybrid.iso"
BUILD_OK=1
for attempt in 1 2 3; do
    echo "==> lb build attempt ${attempt}"
    sudo lb build 2>&1 | tee build.log
    rc=${PIPESTATUS[0]}
    echo "==> attempt ${attempt}: lb rc=${rc}, iso present: $([ -f "$ISO" ] && echo yes || echo no)"
    if [ "$rc" -eq 0 ] || [ -f "$ISO" ]; then
        BUILD_OK=0
        break
    fi
    echo "==> attempt ${attempt} failed, cleaning and retrying"
    sudo lb clean --purge || true
    rm -f "$ISO" filesystem.squashfs
done

END_TIME=$(date +%s)
BUILD_TIME=$((END_TIME - START_TIME))

FINAL="${OUT_DIR}/${ISO_NAME}"

mkdir -p "${OUT_DIR}"
if [ "${BUILD_OK}" -eq 0 ] && [ -f "$ISO" ]; then
    mv -f "$ISO" "$FINAL"
else
    echo -e "${RED}!! Build completed but ${ISO} not found; check build.log${NC}" >&2
    exit 1
fi

# ---------------- checksums ----------------
cd "${OUT_DIR}"
sha256sum "${ISO_NAME}" > "${ISO_NAME}.sha256"
md5sum "${ISO_NAME}" > "${ISO_NAME}.md5"

ISO_SIZE=$(du -h "${ISO_NAME}" | cut -f1)

echo ""
echo "=============================================="
echo "  Build finished successfully"
echo "  File:  ${FINAL}"
echo "  Size:  ${ISO_SIZE}"
echo "  Time:  $((BUILD_TIME / 60))m $((BUILD_TIME % 60))s"
echo "  HASH:  ${ISO_NAME}.sha256 ${ISO_NAME}.md5"
echo "=============================================="
echo ""

# ---------------- optional QEMU test ----------------
if [ -t 0 ] && command -v qemu-system-x86_64 >/dev/null 2>&1; then
    echo -e "${YELLOW}==> Test ISO in QEMU now? (y/n)${NC}"
    read -r answer
    if [ "$answer" = "y" ] || [ "$answer" = "Y" ]; then
        cd "${BASE_DIR}"
        "${BASE_DIR}/../../tests/qemu-test.sh" "${OUT_DIR}/${ISO_NAME}"
    fi
fi