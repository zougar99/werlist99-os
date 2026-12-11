#!/bin/bash
#
# Werlist99 OS - unit tests for the CLI suite (no root required)
# Usage: ./tests/unit/run-tests.sh
#
# Runs every werlist99 script against a throwaway $HOME and asserts on
# output/exit codes. Safe to run anywhere (CI, dev machine, container).
#
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
SCRIPTS="$ROOT/scripts"
TMP="$(mktemp -d /tmp/werlist99-test-XXXXXX)"
export HOME="$TMP/home"
export XDG_CONFIG_HOME="$TMP/config"
export XDG_STATE_HOME="$TMP/state"
mkdir -p "$HOME" "$XDG_CONFIG_HOME" "$XDG_STATE_HOME"

PASS=0
FAIL=0
LAST_OUT=""

cleanup() { rm -rf "$TMP"; }
trap cleanup EXIT

ok()   { PASS=$((PASS + 1)); printf '  \033[32mPASS\033[0m %s\n' "$1"; }
bad()  { FAIL=$((FAIL + 1)); printf '  \033[31mFAIL\033[0m %s\n' "$1"; [ -n "${2:-}" ] && printf '       %s\n' "$2"; }

run() { # run <cmd...> -> captures stdout+stderr and exit code in $LAST_OUT / $RC
    LAST_OUT="$("$@" 2>&1)"
    RC=$?
}

expect_eq() { # expect_eq <name> <got> <want>
    if [ "$2" = "$3" ]; then ok "$1"; else bad "$1" "got: [$2] want: [$3]"; fi
}

expect_contains() { # expect_contains <name> <haystack> <needle>
    case "$2" in *"$3"*) ok "$1" ;; *) bad "$1" "missing [$3] in: [$2]" ;; esac
}

expect_rc() { # expect_rc <name> <got-rc> <want-rc>
    if [ "$2" = "$3" ]; then ok "$1"; else bad "$1" "rc=$2 want=$3  output: $LAST_OUT"; fi
}

expect_fail() { # expect_fail <name> <cmd...>
    local name="$1"; shift
    run "$@"
    if [ "$RC" != "0" ]; then ok "$name"; else bad "$name" "expected failure, got rc=0: $LAST_OUT"; fi
}

W="$SCRIPTS/werlist99"

echo "== router =="
run "$W" version
expect_contains "version prints release" "$LAST_OUT" "Werlist99 OS 1.0 Atlas"
run "$W" about
expect_contains "about mentions license" "$LAST_OUT" "GPL-3.0"
run "$W" help
expect_contains "help lists layout" "$LAST_OUT" "layout"
expect_contains "help lists firewall" "$LAST_OUT" "firewall"
run "$W" version
expect_rc "version exits 0" "$RC" 0

echo "== settings store =="
export WERLIST99_SETTINGS_DEFAULTS="$TMP/defaults.conf"
export WERLIST99_SETTINGS_SYSTEM="$TMP/system.conf"
printf 'theme=dark\nlayout=hybrid\n' > "$WERLIST99_SETTINGS_DEFAULTS"
run "$SCRIPTS/werlist99-settings" --user get theme
expect_eq "get falls back to defaults" "$LAST_OUT" "dark"
run "$SCRIPTS/werlist99-settings" --user set theme light
expect_rc "set exits 0" "$RC" 0
run "$SCRIPTS/werlist99-settings" --user get theme
expect_eq "user override wins" "$LAST_OUT" "light"
run "$SCRIPTS/werlist99-settings" --user set accent blue
run "$SCRIPTS/werlist99-settings" --user list
expect_contains "list shows accent" "$LAST_OUT" "accent=blue"
expect_contains "list shows defaults key" "$LAST_OUT" "layout=hybrid"
run "$SCRIPTS/werlist99-settings" --user reset theme
run "$SCRIPTS/werlist99-settings" --user get theme
expect_eq "reset falls back to defaults" "$LAST_OUT" "dark"
run "$SCRIPTS/werlist99-settings" --user export "$TMP/exported.conf"
expect_rc "export exits 0" "$RC" 0
run "$SCRIPTS/werlist99-settings" --user import "$TMP/exported.conf"
expect_rc "import exits 0" "$RC" 0
expect_fail "get unknown key fails" "$SCRIPTS/werlist99-settings" --user get no-such-key
expect_fail "set without value fails" "$SCRIPTS/werlist99-settings" --user set onlykey

echo "== layout =="
export WERLIST99_LAYOUTS="$TMP/layouts.json"
cp "$ROOT/configs/layouts.json" "$WERLIST99_LAYOUTS"
run "$SCRIPTS/werlist99-layout" list
expect_contains "list shows hybrid" "$LAST_OUT" "hybrid"
expect_contains "list shows gaming" "$LAST_OUT" "gaming"
run "$SCRIPTS/werlist99-layout" set macos
expect_contains "set macos ok" "$LAST_OUT" "Layout set: macos"
run "$SCRIPTS/werlist99-layout" current
expect_eq "current remembers choice" "$LAST_OUT" "macos"
expect_fail "invalid layout rejected" "$SCRIPTS/werlist99-layout" set windows95

echo "== smart search =="
run "$SCRIPTS/werlist99-search" "calc:2+2"
expect_contains "calc plugin" "$LAST_OUT" "calc: 4"
run "$SCRIPTS/werlist99-search" "calc:sqrt(16)"
expect_contains "calc functions" "$LAST_OUT" "calc: 4.0"
run "$SCRIPTS/werlist99-search" "calc:__import__('os')"
expect_rc "calc sandbox rejects imports (no result)" "$RC" 0
[ "$LAST_OUT" = "" ] && ok "calc sandbox output empty" || bad "calc sandbox output empty" "got: $LAST_OUT"
run "$SCRIPTS/werlist99-search" "hash:abc"
expect_contains "hash md5" "$LAST_OUT" "900150983cd24fb0d6963f7d28e17f72"
expect_contains "hash sha256" "$LAST_OUT" "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
run "$SCRIPTS/werlist99-search" "color:#ff0000"
expect_contains "color plugin" "$LAST_OUT" "rgb(255, 0, 0)"
run "$SCRIPTS/werlist99-search" "pass:12"
pw="$(echo "$LAST_OUT" | awk '{print $2}')"
expect_eq "pass length 12" "${#pw}" "12"
run "$SCRIPTS/werlist99-search" plugins
expect_contains "plugins lists calc" "$LAST_OUT" "calc"

echo "== feature registry =="
export WERLIST99_FEATURES_CONF="$ROOT/build/archiso/airootfs/etc/werlist99/features.conf"
run "$SCRIPTS/werlist99-features" list
expect_contains "registry lists child-mode" "$LAST_OUT" "child-mode"
run "$SCRIPTS/werlist99-features" status child-mode
expect_contains "status implemented" "$LAST_OUT" "implemented"
run "$SCRIPTS/werlist99-features" read vault
expect_contains "read returns config body" "$LAST_OUT" "borg"

echo "== do not disturb =="
run "$SCRIPTS/werlist99-dnd" status
expect_contains "dnd starts OFF" "$LAST_OUT" "OFF"
run "$SCRIPTS/werlist99-dnd" on
expect_contains "dnd on" "$LAST_OUT" "ON"
run "$SCRIPTS/werlist99-dnd" status
expect_contains "dnd status ON" "$LAST_OUT" "ON"
run "$SCRIPTS/werlist99-dnd" toggle
expect_contains "dnd toggle -> OFF" "$LAST_OUT" "OFF"
run "$SCRIPTS/werlist99-dnd" on 2
[ -f "$XDG_STATE_HOME/werlist99/dnd.state.hours" ] && ok "dnd auto-off hours recorded" || bad "dnd auto-off hours recorded"
run "$SCRIPTS/werlist99-dnd" off

echo "== firewall =="
run "$SCRIPTS/werlist99-firewall" status
expect_contains "firewall status prints preset" "$LAST_OUT" "Preset:"
expect_fail "unknown preset rejected" "$SCRIPTS/werlist99-firewall" paranoiac

echo "== private browsing =="
run "$SCRIPTS/werlist99-private" status
expect_contains "private not running" "$LAST_OUT" "not running"
expect_fail "unsupported browser rejected" "$SCRIPTS/werlist99-private" lynx

echo "== battery care =="
run "$SCRIPTS/werlist99-battery" status
expect_contains "battery status runs" "$LAST_OUT" "Slow night charge:"
expect_fail "limit rejects non-numeric" "$SCRIPTS/werlist99-battery" limit abc
expect_fail "limit rejects out-of-range" "$SCRIPTS/werlist99-battery" limit 10

echo "== windows migration =="
run "$SCRIPTS/werlist99-migrate"
expect_contains "migrate prints usage" "$LAST_OUT" "Usage:"
run "$SCRIPTS/werlist99-migrate" detect
expect_rc "detect exits 0" "$RC" 0

echo "== gaming status module =="
run "$SCRIPTS/werlist99-gaming-status"
expect_contains "waybar JSON shape" "$LAST_OUT" "gaming-off"

echo "== pacman repo builder =="
export REPO_DIR="$TMP/repo"
expect_fail "repo-build rejects empty pool" "$SCRIPTS/werlist99-repo-build"
if command -v repo-add >/dev/null 2>&1; then
    ok "repo-add available (full repo test skipped without root)"
else
    ok "repo-add absent (builder-only tool; CI Ubuntu has none)"
fi

echo ""
echo "== RESULT: $PASS passed, $FAIL failed =="
[ "$FAIL" -eq 0 ]
