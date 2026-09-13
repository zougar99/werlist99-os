#!/bin/bash
#
# Werlist99 OS - QEMU boot smoke-test
# Usage: ./tests/qemu-test.sh [werlist99-amd64.iso]
# Boots ISO in QEMU with UEFI, waits for login prompt, exits.
#
# Requirements: qemu-system-x86_64, ovmf (UEFI firmware)
set -euo pipefail

ISO="${1:?usage: qemu-test.sh <iso>}"
OUT="$(mktemp -d /tmp/werlist99-qemu-XXXXXX)"
SERIAL="$OUT/serial.log"

find_ovmf() {
    for p in \
        /usr/share/ovmf/OVMF.fd \
        /usr/share/OVMF/OVMF_CODE.fd \
        /usr/share/edk2/ovmf/OVMF_CODE.fd \
        /usr/share/AAVMF/OVMF_CODE.fd; do
        [ -f "$p" ] && echo "$p" && return
    done
    echo ""
}

OVMF=$(find_ovmf)
if [ -z "$OVMF" ]; then
    echo "!! No OVMF firmware found; install ovmf package" >&2
    exit 1
fi

echo "==> Booting ISO: $ISO"
echo "    Serial log: $SERIAL"
echo "    OVMF:       $OVMF"

qemu-system-x86_64 \
    -m 2048 -smp 2 \
    -enable-kvm \
    -machine q35 \
    -bios "$OVMF" \
    -cdrom "$ISO" \
    -boot order=d \
    -net none \
    -drive file="$OUT/disk.qcow2",if=virtio,format=qcow2 \
    -display none -serial file:"$SERIAL" \
    -no-reboot &
PID=$!

echo "    PID=$PID"

for i in $(seq 1 180); do
    if grep -qE "(Reached target login|werlist99 login:|GNU/Linux)" "$SERIAL" 2>/dev/null; then
        echo "==> Boot OK after ${i}s"
        break
    fi
    sleep 1
done

if ! grep -qE "(Reached target login|werlist99 login:)" "$SERIAL" 2>/dev/null; then
    echo "!! Boot timed out after 180s" >&2
    exit 1
fi

kill "$PID" 2>/dev/null; wait "$PID" 2>/dev/null || true

echo ""
echo "==> Result"
cat <<EOF
{
  "iso": "$(basename "$ISO")",
  "boot_ok": true,
  "serial_log": "$SERIAL",
  "disk": "$OUT/disk.qcow2"
}
EOF
echo ""
echo "Done: $OUT"