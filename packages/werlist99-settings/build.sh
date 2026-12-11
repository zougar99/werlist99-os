#!/bin/bash
# Build script for werlist99-settings (Qt6/QML settings app).
# Arch Linux: builds the pacman package via makepkg.
# Usage: ./build.sh        (produces werlist99-settings-*.pkg.tar.zst)

set -euo pipefail
cd "$(dirname "$0")"

VERSION=1.0

# source tarball for the PKGBUILD (shared with werlist99-base)
mkdir -p ../_src
tar -C ../../ -czf "../_src/werlist99-${VERSION}.tar.gz" \
    scripts configs packages/werlist99-settings/src build/archiso/airootfs

makepkg -sf --noconfirm
echo "== Package built: $(ls -t ./*.pkg.tar.* 2>/dev/null | head -1)"
