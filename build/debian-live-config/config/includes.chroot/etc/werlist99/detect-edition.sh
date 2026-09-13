#!/bin/bash
# Werlist99 OS - edition auto-detection (used by installer/boot)
# /etc/werlist99/detect-edition.sh

RAM_MB=$(free -m | awk '/^Mem:/{print $2}')

if [ "$RAM_MB" -lt 3000 ]; then
    echo "CORE"
else
    echo "DESKTOP"
fi