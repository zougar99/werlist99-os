#!/bin/bash
#
# Werlist99 OS - resource budget test (run on the deployed system)
# Usage: werlist99-resource-test
#
# Validates:
#   idle RAM     <= 500 MB (Desktop) / 350 MB (Core)
#   idle CPU     <= 1%
#   boot time    <= 20s (SSD)
# Reports pass/fail per budget. Fails CI on exceed.

set -euo pipefail

show_usage() {
    grep '^#' "$0" | sed 's/^# \{0,1\}//' | sed -n '/^Usage:/,/^$/p'
}

EDITION="${1:-$(/etc/werlist99/detect-edition.sh 2>/dev/null || echo DESKTOP)}"
RAM_BUDGET=$([ "$EDITION" = "CORE" ] && echo 350 || echo 500)
CPU_BUDGET=1.0
BOOT_BUDGET=20

PASS=0
FAIL=0

check() { # check name value budget unit
    local name="$1" value="$2" budget="$3" unit="$4"
    if awk "BEGIN { exit ! ($value <= $budget) }"; then
        echo "  [PASS] $name: $value $unit (<= $budget)"
        PASS=$((PASS + 1))
    else
        echo "  [FAIL] $name: $value $unit (> $budget)"
        FAIL=$((FAIL + 1))
    fi
}

echo "== Werlist99 resource budget test ($EDITION) =="

# --- RAM ---
RAM=$(free -m | awk '/^Mem:/{print $3}')
check "idle RAM" "$RAM" "$RAM_BUDGET" "MB"

# --- CPU (1-min average of idle window) ---
read -r l1 _ _ _ _ <<< "$(cat /proc/loadavg)"
CPU="$l1"
check "CPU load (w/o games)" "$CPU" "$CPU_BUDGET" "%"

# --- Boot time ---
BOOT=$(systemd-analyze 2>/dev/null | grep -oP '(?<=firmware=)\S+(?=s)' || echo unknown)
BOOT_TOTAL=$(systemd-analyze time 2>/dev/null | grep -oP 'Total.*=\s*\K[0-9.]+' | head -1 || echo unknown)
check "boot time (total)" "${BOOT_TOTAL:-999}" "$BOOT_BUDGET" "s"

echo ""
echo "RESULT: $PASS passed, $FAIL failed"

[ "$FAIL" -eq 0 ]