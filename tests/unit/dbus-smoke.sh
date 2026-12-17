#!/bin/bash
# Exercise the Rust Settings D-Bus service inside an isolated session bus.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
if [ -n "${WERLIST99_RUST_BIN:-}" ]; then
    RUST_BIN="$WERLIST99_RUST_BIN"
elif [ -x "$ROOT/rust/target/debug/werlist99-tools" ]; then
    RUST_BIN="$ROOT/rust/target/debug/werlist99-tools"
elif [ -x "$ROOT/rust/target/release/werlist99-tools" ]; then
    RUST_BIN="$ROOT/rust/target/release/werlist99-tools"
else
    command -v cargo >/dev/null 2>&1 || { echo "cargo is required to build the Rust tools" >&2; exit 127; }
    cargo build --manifest-path "$ROOT/rust/Cargo.toml"
    RUST_BIN="$ROOT/rust/target/debug/werlist99-tools"
fi
[ -x "$RUST_BIN" ] || { echo "Rust tools binary not found: $RUST_BIN" >&2; exit 127; }
export WERLIST99_RUST_BIN="$RUST_BIN"
TMP="$(mktemp -d /tmp/werlist99-bus-test-XXXXXX)"
trap 'rm -rf "$TMP"' EXIT

printf 'theme.dark=auto\nlayout=hybrid\n' > "$TMP/defaults.conf"
printf 'theme.dark=false\n' > "$TMP/system.conf"
printf 'focus-mode: { status: implemented }\n' > "$TMP/features.conf"
export WERLIST99_SETTINGS_DEFAULTS="$TMP/defaults.conf"
export WERLIST99_SETTINGS_SYSTEM="$TMP/system.conf"
export WERLIST99_SETTINGS_USER="$TMP/user/settings.conf"
export WERLIST99_FEATURES_CONF="$TMP/features.conf"
export WERLIST99_CLI="$ROOT/scripts/werlist99"
export WERLIST99_TEST_LOG="$TMP/service.log"

dbus-run-session -- bash -c '
    set -euo pipefail
    root="$1"
    "$root/scripts/werlist99-bus" serve >"$WERLIST99_TEST_LOG" 2>&1 &
    service_pid=$!
    cleanup() {
        kill "$service_pid" 2>/dev/null || true
        wait "$service_pid" 2>/dev/null || true
    }
    trap cleanup EXIT

    ready=""
    for _ in $(seq 1 50); do
        ready="$("$root/scripts/werlist99-bus" status 2>/dev/null || true)"
        case "$ready" in *"online"*) break ;; esac
        sleep 0.1
    done
    [[ "$ready" == *"online"* ]] || {
        cat "$WERLIST99_TEST_LOG" >&2
        echo "D-Bus service failed to start" >&2
        exit 1
    }

    value="$("$root/scripts/werlist99-bus" call Get theme.dark)"
    [[ "$value" == "false" ]]
    [[ "$("$root/scripts/werlist99-bus" set theme.dark true)" == "ok" ]]
    [[ "$("$root/scripts/werlist99-bus" get theme.dark)" == "true" ]]
    [[ "$(stat -c %a "$WERLIST99_SETTINGS_USER")" == "600" ]]
    [[ "$("$root/scripts/werlist99-bus" call GetFeatures)" == *"focus-mode:implemented"* ]]
    [[ "$("$root/scripts/werlist99-bus" call RunCli werlist99 version)" == "Werlist99 OS 1.0 Atlas" ]]
    blocked="$("$root/scripts/werlist99-bus" run werlist99 mode gaming on)"
    [[ "$blocked" == blocked:* ]]
    echo "Settings D-Bus smoke: settings, permissions, features and CLI allow-list OK"
' _ "$ROOT"
