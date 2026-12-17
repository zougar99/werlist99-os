#!/bin/bash
#
# Werlist99 OS - Build script (Arch Linux / archiso)
# https://github.com/zougar99/werlist99-os
#
# Usage:
#   ./build.sh              # build Desktop edition
#   ./build.sh core         # build Core edition
#   ./build.sh technician   # build Technician (repair) edition
#   ./build.sh clean        # clean build artifacts
#
# Host requirements: archiso, makepkg (pacman), squashfs-tools, xorriso,
# and network access to Arch mirrors. Run as root (mkarchiso requires it);
# package builds run as an unprivileged 'builder' user (makepkg rule).
#
set -euo pipefail

BASE_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$BASE_DIR/../.." && pwd)"
VERSION="1.0"
CODENAME="Atlas"
BUILD_DATE=$(date +%Y%m%d)
EDITION="${1:-desktop}"
OUT_DIR="${BASE_DIR}/out"
WORK_DIR="${BASE_DIR}/work"
REPO_DIR="${BASE_DIR}/repo"
PROFILE_DIR="${WORK_DIR}/profile"
BUILDER="${SUDO_USER:-builder}"

RED='\033[0;31m'; GREEN='\033[0;32m'; YELLOW='\033[1;33m'; BLUE='\033[0;34m'; NC='\033[0m'

banner() {
    echo -e "${BLUE}"
    cat << "EOF"
╦ ╦┌─┐┬─┐┬  ┬┌─┐┌┬┐39  ┌─┐┌─┐
║║║├┤ ├┬┘│  │└─┐ │ ██  │ │└─┐
╚╩╝└─┘┴└─┴─┘┴└─┘ ┴     └─┘└─┘
        Arch Linux base
EOF
    echo -e "       ${VERSION} ${CODENAME}${NC}"
}

# ---------------- clean ----------------
if [ "$EDITION" = "clean" ]; then
    echo "==> Cleaning build artifacts"
    rm -rf "$WORK_DIR" "$OUT_DIR" "$REPO_DIR"
    echo "==> Clean"
    exit 0
fi

case "$EDITION" in
    desktop|core|technician) ;;
    *) echo "usage: ./build.sh [desktop|core|technician|clean]" >&2; exit 1 ;;
esac

banner

if [ "$EUID" -ne 0 ]; then
    echo -e "${RED}==> ERROR: run as root (sudo ./build.sh ${EDITION})${NC}" >&2
    exit 1
fi

# ---------------- host dependencies ----------------
echo -e "${YELLOW}==> Checking host dependencies${NC}"
DEPS=(archiso makepkg squashfs-tools xorriso mtools dosfstools libisoburn)
MISSING=()
for p in "${DEPS[@]}"; do
    pacman -Q "$p" >/dev/null 2>&1 || MISSING+=("$p")
done
if [ "${#MISSING[@]}" -gt 0 ]; then
    echo "==> Installing missing build dependencies: ${MISSING[*]}"
    pacman -Sy --needed --noconfirm "${MISSING[@]}"
fi

# ---------------- unprivileged builder for makepkg ----------------
if ! id "$BUILDER" >/dev/null 2>&1; then
    useradd -m -s /bin/bash "$BUILDER"
fi

# ---------------- build custom packages → local repo ----------------
echo -e "${YELLOW}==> Building Werlist99 packages (makepkg)${NC}"
mkdir -p "$REPO_DIR"
PKG_ROOT="${REPO_ROOT}/packages"

# source tarball shared by werlist99-base + werlist99-settings
TARBALL="${PKG_ROOT}/_src/werlist99-${VERSION}.tar.gz"
mkdir -p "${PKG_ROOT}/_src"
tar -C "$REPO_ROOT" -czf "$TARBALL" \
    scripts configs \
    packages/werlist99-settings/src \
    packages/werlist99-settings/module-template \
    build/archiso/airootfs \
    2>/dev/null || true

for mp in werlist99-base "werlist99-${EDITION}" werlist99-settings; do
    [ -d "${PKG_ROOT}/${mp}" ] || continue
    echo "   -> ${mp}"
    chmod -R a+rX "${PKG_ROOT}/${mp}"
    ( cd "${PKG_ROOT}/${mp}" && runuser -u "$BUILDER" -- env SRCDEST="${PKG_ROOT}/_src" makepkg -sf --noconfirm --nodeps )
done
find "${PKG_ROOT}" -maxdepth 2 -name '*.pkg.tar.*' -exec cp -f {} "$REPO_DIR/" \;
runuser -u "$BUILDER" -- bash -c "cd '$REPO_DIR' && repo-add --verify --remove werlist99.db.tar.gz ./*.pkg.tar.*"
echo "==> Local repo: $(ls "$REPO_DIR"/*.pkg.tar.* 2>/dev/null | wc -l) package(s)"

# ---------------- assemble archiso profile ----------------
echo -e "${YELLOW}==> Assembling profile (edition: ${EDITION})${NC}"
rm -rf "$PROFILE_DIR"
mkdir -p "$PROFILE_DIR"
cp "$BASE_DIR/profiledef.sh" "$PROFILE_DIR/"
sed "s|@REPO@|file://${REPO_DIR}|" "$BASE_DIR/pacman.conf.in" > "$PROFILE_DIR/pacman.conf"
cat "$BASE_DIR/packages.base" "$BASE_DIR/editions/werlist99-${EDITION}.pkgs" \
    | grep -Ev '^\s*(#|$)' | sort -u > "$PROFILE_DIR/packages.x86_64"
cp -a "$BASE_DIR/airootfs" "$PROFILE_DIR/airootfs"
echo "==> Packages: $(wc -l < "$PROFILE_DIR/packages.x86_64")"

# ---------------- build ISO ----------------
echo -e "${GREEN}==> Building ISO (this takes a while)...${NC}"
START_TIME=$(date +%s)

rm -rf "$WORK_DIR/mkarchiso"
mkdir -p "$OUT_DIR"
mkarchiso -v -w "$WORK_DIR/mkarchiso" -o "$OUT_DIR" "$PROFILE_DIR"

END_TIME=$(date +%s)
BUILD_TIME=$((END_TIME - START_TIME))

ISO_SRC="$(ls -t "$OUT_DIR"/werlist99-*.iso 2>/dev/null | head -1)"
[ -n "$ISO_SRC" ] || { echo -e "${RED}!! ISO not produced; check output above${NC}" >&2; exit 1; }

ISO_NAME="werlist99-${EDITION}-${VERSION}-${BUILD_DATE}-x86_64.iso"
mv -f "$ISO_SRC" "${OUT_DIR}/${ISO_NAME}"
# drop archiso's own checksums; regenerate with final name
rm -f "$OUT_DIR"/werlist99-*.iso.sha256 "$OUT_DIR"/werlist99-*.iso.sha512 2>/dev/null || true

cd "$OUT_DIR"
sha256sum "$ISO_NAME" > "${ISO_NAME}.sha256"
md5sum "$ISO_NAME" > "${ISO_NAME}.md5"
ISO_SIZE=$(du -h "$ISO_NAME" | cut -f1)

echo ""
echo "=============================================="
echo "  Build finished successfully"
echo "  File:  ${OUT_DIR}/${ISO_NAME}"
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
        "${REPO_ROOT}/tests/qemu-test.sh" "${OUT_DIR}/${ISO_NAME}"
    fi
fi
