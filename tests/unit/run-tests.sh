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
export WERLIST99_LAYOUTS_DIR="$ROOT/configs/layouts"
cp "$ROOT/configs/layouts.json" "$WERLIST99_LAYOUTS"
run "$SCRIPTS/werlist99-layout" list
expect_contains "list shows hybrid" "$LAST_OUT" "hybrid"
expect_contains "list shows gaming" "$LAST_OUT" "gaming"
expect_contains "list shows nova" "$LAST_OUT" "nova"
run "$SCRIPTS/werlist99-layout" set macos
expect_contains "set macos ok" "$LAST_OUT" "Layout set: macos"
run "$SCRIPTS/werlist99-layout" current
expect_eq "current remembers choice" "$LAST_OUT" "macos"
expect_fail "invalid layout rejected" "$SCRIPTS/werlist99-layout" set windows95
run "$SCRIPTS/werlist99-layout" set nova
expect_contains "set nova installs theme" "$LAST_OUT" "Layout set: nova (theme:"
[ -f "$XDG_CONFIG_HOME/waybar/config" ] && ok "nova theme copied to waybar" || bad "nova theme copied to waybar"
python3 -c "import json; json.load(open('$XDG_CONFIG_HOME/waybar/config'))" 2>/dev/null \
    && ok "nova waybar config is valid JSON" || bad "nova waybar config is valid JSON"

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

echo "== welcome tour =="
export WERLIST99_FIRST_RUN="$TMP/first-run"
run "$SCRIPTS/werlist99-welcome"
expect_rc "welcome runs first time" "$RC" 0
[ "$(cat "$TMP/first-run" 2>/dev/null)" = "done" ] && ok "welcome writes done flag" || bad "welcome writes done flag"
run "$SCRIPTS/werlist99-welcome"
expect_eq "welcome skips when done" "$LAST_OUT" ""
run "$SCRIPTS/werlist99-welcome" --reset
[ ! -f "$TMP/first-run" ] && ok "welcome --reset clears flag" || bad "welcome --reset clears flag"

echo "== quick settings =="
run "$SCRIPTS/werlist99-quicksettings" --list
expect_contains "qs lists WiFi" "$LAST_OUT" "WiFi"
expect_contains "qs lists DND" "$LAST_OUT" "Do Not Disturb"
expect_contains "qs lists gaming" "$LAST_OUT" "Gaming Mode"
expect_fail "qs rejects unknown action" "$SCRIPTS/werlist99-quicksettings" bogus-action

echo "== open source toolbox =="
export WERLIST99_TOOLBOX_CONF="$ROOT/build/archiso/airootfs/etc/werlist99/toolbox.conf"
run "$SCRIPTS/werlist99-toolbox" categories
expect_contains "toolbox has internet" "$LAST_OUT" "internet"
expect_contains "toolbox has development" "$LAST_OUT" "development"
run "$SCRIPTS/werlist99-toolbox" list
expect_contains "catalog lists Firefox" "$LAST_OUT" "Firefox"
expect_contains "catalog lists KeePassXC" "$LAST_OUT" "KeePassXC"
expect_contains "catalog lists Blender" "$LAST_OUT" "Blender"
run "$SCRIPTS/werlist99-toolbox" list graphics
expect_contains "graphics set lists GIMP" "$LAST_OUT" "GIMP"
run "$SCRIPTS/werlist99-toolbox" search firefox
expect_contains "search finds firefox" "$LAST_OUT" "Firefox"
run "$SCRIPTS/werlist99-toolbox" info gimp
expect_contains "info shows license" "$LAST_OUT" "GPL-3.0"
expect_contains "info shows source" "$LAST_OUT" "https://gitlab.gnome.org/GNOME/gimp"
run "$SCRIPTS/werlist99-toolbox" source keepassxc
expect_contains "source prints repo URL" "$LAST_OUT" "https://github.com/keepassxreboot/keepassxc"
run "$SCRIPTS/werlist99-toolbox" sets
expect_contains "sets lists categories" "$LAST_OUT" "security"
expect_contains "sets lists settings" "$LAST_OUT" "settings"
run "$SCRIPTS/werlist99-toolbox" list ai
expect_contains "ai set lists Ollama" "$LAST_OUT" "Ollama"
run "$SCRIPTS/werlist99-toolbox" list gaming
expect_contains "gaming set lists Lutris" "$LAST_OUT" "Lutris"
run "$SCRIPTS/werlist99-toolbox" categories
expect_contains "categories include ai" "$LAST_OUT" "ai"
expect_contains "categories include gaming" "$LAST_OUT" "gaming"
run "$SCRIPTS/werlist99-toolbox" list settings
expect_contains "settings set lists Control Center" "$LAST_OUT" "GNOME Control Center"
expect_contains "settings set lists wdisplays" "$LAST_OUT" "wdisplays"
run "$SCRIPTS/werlist99-toolbox" info pavucontrol
expect_contains "settings tool info license" "$LAST_OUT" "GPL-2.0"
export WERLIST99_TOOLBOX_DRYRUN=1 WERLIST99_DEV_DIR="$TMP/dev"
run "$SCRIPTS/werlist99-toolbox" develop gimp
expect_contains "develop dry-run clones upstream" "$LAST_OUT" "git clone https://gitlab.gnome.org/GNOME/gimp"
expect_contains "develop prints dev guide" "$LAST_OUT" "Develop it your way"
expect_fail "toolbox rejects unknown tool" "$SCRIPTS/werlist99-toolbox" info no-such-tool
expect_fail "toolbox rejects bad cmd" "$SCRIPTS/werlist99-toolbox" bogus

echo "== phone integration removed (kdeconnect) =="
run test ! -f "$SCRIPTS/werlist99-phone"
"$SCRIPTS/werlist99" help >"$TMP/help.txt" 2>&1 || true
expect_fail "help no longer lists phone" grep -qi phone "$TMP/help.txt"

echo "== werlist99-brand (rebrand cloned sources) =="
mkdir -p "$TMP/brand/src"
echo "AcmeApp does things. acmeapp rocks." > "$TMP/brand/src/README.md"
run "$SCRIPTS/werlist99-brand" "$TMP/brand/src" acmeapp --dry-run
expect_contains "brand dry-run reports file" "$LAST_OUT" "DRYRUN"
run grep -qi acmeapp "$TMP/brand/src/README.md"
run "$SCRIPTS/werlist99-brand" "$TMP/brand/src" acmeapp --to Werlist99
expect_contains "brand summary counts replacements" "$LAST_OUT" "replacement"
run cat "$TMP/brand/src/README.md"
expect_contains "brand replaced text" "$LAST_OUT" "Werlist99"
expect_fail "brand removed upstream name" grep -qi acmeapp "$TMP/brand/src/README.md"
expect_fail "brand rejects missing args" "$SCRIPTS/werlist99-brand"

echo "== werlist99-docs (offline docs browser) =="
export WERLIST99_DOCS_DIR="$ROOT/docs"
run "$SCRIPTS/werlist99-docs" list
expect_contains "docs list has open-source-tools" "$LAST_OUT" "open-source-tools"
expect_contains "docs list has settings-tools" "$LAST_OUT" "settings-tools"
run "$SCRIPTS/werlist99-docs" search toolbox
expect_contains "docs search finds catalog doc" "$LAST_OUT" "open-source-tools"
run "$SCRIPTS/werlist99-docs" settings-tools
expect_contains "docs shows settings doc" "$LAST_OUT" "Develop any tool your way"
expect_fail "docs rejects unknown doc" "$SCRIPTS/werlist99-docs" no-such-doc

echo "== werlist99-preview (visual QA) =="
expect_fail "preview rejects missing layout" "$SCRIPTS/werlist99-preview"
if ! command -v sway >/dev/null 2>&1; then
    expect_fail "preview fails gracefully without sway" "$SCRIPTS/werlist99-preview" nova
fi

echo "== nova widgets (sidebar / stats / notifications) =="
run "$SCRIPTS/werlist99-sidebar" --print
expect_contains "sidebar has Settings" "$LAST_OUT" "Settings"
expect_contains "sidebar has Shut Down" "$LAST_OUT" "Shut Down"
expect_contains "sidebar has Lock Screen" "$LAST_OUT" "Lock Screen"
expect_fail "sidebar rejects bad arg" "$SCRIPTS/werlist99-sidebar" bogus
run "$SCRIPTS/werlist99-stats" --text
expect_contains "stats prints CPU" "$LAST_OUT" "CPU"
expect_contains "stats prints RAM" "$LAST_OUT" "RAM"
run "$SCRIPTS/werlist99-stats"
expect_contains "stats JSON shape" "$LAST_OUT" '"class":"stats"'
run "$SCRIPTS/werlist99-notifications-widget"
expect_contains "notif widget JSON" "$LAST_OUT" 'Notifications'
expect_fail "notif rejects bad arg" "$SCRIPTS/werlist99-notifications-widget" bogus

echo "== app store =="
expect_fail "store rejects empty" "$SCRIPTS/werlist99-store"
expect_fail "store search needs query" "$SCRIPTS/werlist99-store" search
run "$SCRIPTS/werlist99-store" list
expect_rc "store list exits 0" "$RC" 0

echo "== AUR layer =="
export WERLIST99_AUR_CONF="$ROOT/build/archiso/airootfs/etc/werlist99/aur.conf"
run "$SCRIPTS/werlist99-aur" list
expect_contains "aur list shows curated pkg" "$LAST_OUT" "grub-btrfs"
expect_fail "aur rejects empty" "$SCRIPTS/werlist99-aur"
expect_fail "aur install needs pkg" "$SCRIPTS/werlist99-aur" install

echo "== mirrors =="
export MIRRORLIST="$TMP/mirrorlist"
export MIRRORLIST_BACKUP_DIR="$TMP/mirror-backups"
printf 'Server = https://mirror.example/archlinux/$repo/os/$arch\n' > "$MIRRORLIST"
run "$SCRIPTS/werlist99-mirrors" status
expect_contains "mirrors status counts" "$LAST_OUT" "Mirrors:    1"
run "$SCRIPTS/werlist99-mirrors" backup
expect_contains "mirrors backup works" "$LAST_OUT" "Backup:"
expect_fail "mirrors rejects unknown cmd" "$SCRIPTS/werlist99-mirrors" bogus

echo "== screen recorder =="
run "$SCRIPTS/werlist99-record" status
expect_contains "record starts OFF" "$LAST_OUT" "OFF"
expect_fail "record rejects unknown cmd" "$SCRIPTS/werlist99-record" bogus

echo "== pinned launchers =="
export WERLIST99_PINNED_CONF="$ROOT/build/archiso/airootfs/etc/werlist99/pinned.conf"
export WERLIST99_LAUNCH_DRYRUN=1
run "$SCRIPTS/werlist99-launch" 1
expect_eq "launch slot 1 dry-run" "$LAST_OUT" "firefox"
expect_fail "launch rejects empty slot" "$SCRIPTS/werlist99-launch" 9
expect_fail "launch rejects bad slot" "$SCRIPTS/werlist99-launch" x

echo "== shortcuts overlay =="
export WERLIST99_SHORTCUTS_CONF="$ROOT/build/archiso/airootfs/etc/werlist99/shortcuts.conf"
run "$SCRIPTS/werlist99-shortcuts" --print
expect_contains "shortcuts lists Win+Q" "$LAST_OUT" "Win+Q"
expect_contains "shortcuts lists pinned" "$LAST_OUT" "Win+1..9"
expect_fail "shortcuts rejects bad arg" "$SCRIPTS/werlist99-shortcuts" bogus

echo "== power profiles =="
export WERLIST99_POWER_CONF="$TMP/power.conf"
run "$SCRIPTS/werlist99-power" status
expect_contains "power status prints profile" "$LAST_OUT" "Power profile:"
expect_fail "power rejects bad profile" "$SCRIPTS/werlist99-power" turbo

echo "== secure delete =="
expect_fail "shred rejects empty" "$SCRIPTS/werlist99-shred"
touch "$TMP/secret.txt"
run "$SCRIPTS/werlist99-shred" "$TMP/secret.txt"
expect_contains "shred deletes file" "$LAST_OUT" "shredded:"
[ ! -f "$TMP/secret.txt" ] && ok "shredded file is gone" || bad "shredded file is gone"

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
