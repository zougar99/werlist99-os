#!/bin/bash
#
# make-branding.sh - generate all raster assets from vector master
# Usage: ./make-branding.sh [--wallpapers]
# Requires: rsvg-convert (librsvg2-bin), optionally ImageMagick
#
# From: artwork/were-list99-logo.svg generates:
#   - logo PNG set 16/32/64/128/256/512
#   - plymouth logo.png + progress.png
#   - grub background
#   - calamares welcome.png
#
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ART="$ROOT/artwork"
OUT="$ROOT/artwork/out"
MASTER="$ART/werlist99-logo.svg"

[ -f "$MASTER" ] || { echo "!! missing master: $MASTER" >&2; exit 1; }
command -v rsvg-convert >/dev/null || { echo "!! install librsvg2-bin" >&2; exit 1; }

SIZES=(16 32 64 128 256 512)
mkdir -p "$OUT/png" "$OUT/plymouth" "$OUT/grub" "$OUT/calamares"

echo "==> Logo PNG set"
for s in "${SIZES[@]}"; do
    rsvg-convert -w "$s" -h "$s" -o "$OUT/png/werlist99-${s}.png" "$MASTER"
done

echo "==> Plymouth (logo.png 256, progress bar 400x8)"
rsvg-convert -w 256 -h 256 -o "$OUT/plymouth/logo.png" "$MASTER"
# progress bar base (400x8, accent blue) - drawn via ImageMagick if present
if command -v convert >/dev/null 2>&1; then
    convert -size 400x8 xc:none -fill "#0078D4" -draw "roundrectangle 0,0 400,8 4,4" \
            "$OUT/plymouth/progress.png"
    convert -size 1920x1080 xc:"#1E1E1E" -gravity center "$MASTER" -geometry 256x256+0-100 \
            -composite "$OUT/grub/werlist99-grub.png"
    convert -size 1920x1080 xc:"#1E1E1E" -gravity center "$MASTER" -geometry 400x400 \
            -composite "$OUT/calamares/welcome.png"
else
    echo "  (ImageMagick not found; progress/grub/welcome skipped — install imagemagick)"
fi

echo "==> Done. Assets in $OUT"
ls -lh "$OUT/png" "$OUT/plymouth" "$OUT/grub" "$OUT/calamares" 2>/dev/null | head -30 || true