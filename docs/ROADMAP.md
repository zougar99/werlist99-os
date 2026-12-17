# Werlist99 OS — Analysis & Roadmap

> Project analysis + development plan.
> Last updated: 2026-12-15

---

## 1. Current state (analysis)

### Strengths

| Area | State | Notes |
|------|-------|-------|
| Spec (V2) | ✅ Strong | 2 parts, ~960 lines; §2 superseded by docs/arch-base.md (Arch) |
| CLI suite | ✅ Strong | 67 commands/launchers + router; new Rust-backed helpers included |
| ISO build (archiso) | ✅ Wired | 3 editions (desktop/core/technician), PKGBUILDs + local repo, greetd, Plymouth |
| Installer | ✅ Wired | Calamares with full Werlist99 branding |
| Settings app | 🟡 In progress | macOS-inspired Qt6/QML shell, Light/Dark/Auto palette, open-source catalog and external QML modules; advanced system backends remain partial |
| Tests | 🟡 CI configured | CLI/Rust, D-Bus and Qt offscreen jobs are defined; targeted shell checks run in this workspace, but full Cargo/Qt/ISO validation remains pending |
| Docs | ✅ Good | spec + implementation guides; AR/EN README |
| Themes | 🟡 Partial | Settings palette is active; GTK/Qt/icon themes remain scaffolds |
| Artwork | ⚠️ Basic | Logo SVG exists; wallpapers referenced but not generated |

### Bugs fixed in the 2026-12-11 dev pass

1. `werlist99-child` — duplicate `mpv` case pattern (SC2221/2222), unquoted
   `basename $(dirname ...)`, fragile `=~` matching.
2. `werlist99-firewall` (new) — syntax error in `status` (unquoted parens).
3. `werlist99-features read` — trailing comma captured in filename glob →
   `cat vault.conf,` failed for every feature.
4. `werlist99 help` — sed range stopped at first blank line, hiding the whole
   command list.
5. `werlist99-mode` — `nice_priority` config was never applied; dead code.
6. `werlist99-boot` — `grub-editenv` helper defined but never used (3 call
   sites duplicated the literal).
7. All 41 scripts were `100644` (not executable) in git — fixed to `100755`.
8. `werlist99-appmenu` reported labwc's own comm as the "focused app".

### Gaps vs spec (remaining)

| Gap | Spec | Severity |
|-----|------|----------|
| Welcome GUI: richer previews and optional-software actions (current zenity/rofi tour is wired per-user) | §3.4 | Medium |
| Windows migration bookmarks → Firefox live import | §3.3 | Medium (export done) |
| Settings pages: real backends (Network/Sound/System…) | §7.4 | High |
| Theme kit: GTK/Qt/icons beyond the active Settings palette | §9 | Medium |
| Wallpaper pair (light/dark) + generated PNG logo set | §0 | Medium |
| AppArmor profiles (browser, downloads) | §2.9 | Medium |
| grub-btrfs integration (snapshot boot entries) | §2.4 | Medium |
| Complete i18n (AR page strings and French locale; RTL mirroring exists) | §1/§7 | Low |
| Win+1..9 pinned-launch combos | §15 | Low |
| Combo snapping helpers (quarters) completeness | §15 | Low |

---

## 1b. Base switch: Arch Linux (2026-12-11, this pass)

The whole system is being **rebuilt on Arch Linux** (open source, GPL-3.0,
branded Werlist99):

- `build/archiso/` replaces `build/debian-live-config/` (archiso/mkarchiso,
  `profiledef.sh`, `pacman.conf.in` with a local `[werlist99]` repo).
- Edition package lists translated to pacman names (`build/archiso/editions/*.pkgs`)
  — single source of truth; metapackage PKGBUILDs generate `depends` from them.
- `packages/*/debian/` → `packages/*/PKGBUILD` (makepkg): `werlist99-base`
  (CLI suite + /etc/werlist99 + systemd enablement + branding), edition
  metapackages, `werlist99-settings` (Qt6).
- All apt/dpkg usage in the CLI suite ported to pacman (`update`, `clean`,
  `doctor`, `werlist99-update`, `werlist99-repo-build`, `werlist99-format`).
- Live session: archiso has no default user; `werlist99-greetd-setup` now
  detects `/run/archiso` and creates the live user at first boot.
- Docs: `docs/arch-base.md` supersedes spec §2.

## 2. Done in this pass (2026-12-11)

- **5 new spec'd features** (§15 ideas + §3.3), CLI + config + wiring:
  - `werlist99-migrate` — Windows Migration Assistant (files + Chrome/Edge
    bookmark conversion to Firefox HTML import, `migration.conf`)
  - `werlist99-dnd` — Do Not Disturb (pause notify daemons + mute audio,
    auto-off timer via `systemd-run`, `dnd.conf`)
  - `werlist99-firewall` — Home/Public/Strict nftables presets
    (`firewall.conf`, persisted ruleset)
  - `werlist99-private` — memory-only private browsing session
    (`private-browsing.conf`)
  - `werlist99-battery` — battery care: charge limit, health, slow night
    charge (`battery-care.conf`)
- **Unit test suite** `tests/unit/run-tests.sh` — 47 assertions, no root,
  runs in CI (`unit-tests` job) and locally.
- Router resolves sibling scripts (works from repo checkout, not just
  `/usr/local/bin`) + `WERLIST99_*` env overrides for testability.
- `docs/de-branding.md`, `docs/performance.md` (deliverables §14.1).
- CI: script inventory 39 → 44; warning-level shellcheck clean.

---

## 3. Roadmap (priority order)

### P0 — First-run experience
1. The existing `werlist99-welcome` tour is now launched at labwc login and
   stores completion in a per-user config marker; improve its previews and
   make the optional-software choices install real packages.
2. **Calamares late-chroot hook**: run `werlist99-debrand` + create
   first-run state; verify Windows-partition detection triggers `migrate`.

### P1 — Settings app real backends
3. Extend the macOS-inspired Settings shell with additional safe backends:
   Personalization (wallpaper/theme/layout), System (snapshots + TRIM), Privacy
   (firewall presets + background apps), Gaming, Update, and About.
4. Network/Sound pages via NetworkManager/PipeWire interfaces (read-only first).

### P2 — System deepening
5. grub-btrfs: snapshot entries in GRUB + `werlist99 snapshot boot <num>`.
6. AppArmor profiles for Firefox + downloads dir.
7. Theme kit: full GTK3/4 + Kvantum + Papirus-folders accent, generated
   wallpaper pair from the SVG master.
8. Profile-guided benchmark: run QEMU boot test in CI nightly, publish budget
   table.

### P3 — Polish
9. Complete Arabic translations for page content and add French strings; RTL shell mirroring and Arabic sidebar labels are implemented.
10. Win+1..9 pinned apps + quarter snapping helpers in `rc.xml`.
11. Release engineering: `werlist99-repo-build` → GitHub Pages apt repo,
    signed ISO (`build.sh sign`), CHANGELOG → release notes.

---

## 3b. Arch-specific next steps

1. First full `mkarchiso` build + QEMU boot test on an Arch host (budgets:
   boot ≤ 20s, idle RAM ≤ 500MB).
2. Optional AUR layer: `yay` bootstrap script + `grub-btrfs`, `rofi-wayland`,
   `ananicy-cpp` (see docs/arch-base.md).
3. `pacman` hook: auto `werlist99-debrand` post-transaction.
4. GitHub Actions: archiso container build workflow (manual `[build]` trigger).

For a wider menu of future features (63 ideas across desktop, system,
apps, networking, privacy, security, and accessibility), see [IDEAS.md](IDEAS.md).

## 4. Working agreements

- Every new feature ships with: script + `/etc/werlist99/*.conf` + router
  route + CI inventory entry + unit test + docs line.
- `tests/unit/run-tests.sh` must stay green; shellcheck warning level clean.
- Performance budgets (docs/performance.md) are regression gates.

---

## 5. Implementation audit — 2026-12-15

### Baseline and findings

The repository's existing headless CLI suite passed **117 assertions** before
this pass. A source-level review found that the Settings app was not actually
reachable in a Desktop ISO despite being built, and its QML could not reliably
start: the qrc resource aliases did not match the URL loaded by C++, the page
stack began with no selected index, category clicks did not update the stack,
and several pages used a `Process` QML type that Qt Quick does not provide.
The quick-settings fallback also launched the CLI preference store instead of
the GUI. Separately, `werlist99 about` still identified the old Debian base.

### Changes made

- Added `werlist99-settings` to the Desktop edition package set and exposed the
  GUI as `werlist99 settings gui` / `werlist99-settings-gui`.
- Corrected qrc aliases and the Settings startup/navigation/search path.
- Replaced the unsupported QML `Process` elements with a C++/QProcess bridge
  that uses argv (never a shell), limits callable commands and avoids root-only
  operations. Wired the safe core workflows and made unfinished controls say so
  rather than appearing functional.
- Fixed the quick-settings/full-settings launch path, corrected Arch identity
  in the About/assistant/installer surfaces, and ported de-branding from stale
  Debian tooling to Arch paths plus `mkinitcpio`.
- Changed layout selection to persist only in the user's state directory; the
  shared `/etc/werlist99/layouts.json` preset catalog is now read-only.
- Fixed ISO host dependency checks: `makepkg` is no longer treated as a
  pacman package, Qt build tools are installed before the Settings PKGBUILD,
  and dependency installation uses a full Arch upgrade (`pacman -Syu`).
- Reworked the session D-Bus service to register an introspected interface,
  read the actual `key=value` settings format, write user preferences atomically
  with mode `0600`, and enforce an exact read-only command allow-list.
- Added static Settings wiring checks, a D-Bus integration smoke test, and a
  Qt6 offscreen build/QML smoke job in CI.

### Remaining release gates

1. Run the new Qt/D-Bus CI jobs and fix any Arch/Qt-version-specific issues.
2. Build and boot each ISO edition on an Arch host/QEMU; this Debian-based
   workspace cannot perform a real `mkarchiso` build.
3. Continue the global GTK/Qt theme kit, complete Arabic page translations,
   account and accessibility backends, and privileged update/firewall flows.
   RTL shell mirroring and safe user-level appearance preferences are now in
   place; privileged administration remains outside the Settings bridge.

---

## 6. Whole-system helper implementation — 2026-12-15

Added eight Rust-backed commands behind `werlist99`, registered them in
`features.conf`, added their Desktop Edition runtime tools, documented the
commands, and put help checks in CI:

- Startup entries and per-user systemd services (`werlist99 autostart`).
- SMART health/error/temperature/wear reports (`disk-health`).
- Expiring one-use LAN file share with a recipient download click and optional
  GPG encryption (`share`).
- Printer/scanner discovery, IPP/IPPS setup, and a small test print (`printers`).
- Pacman transaction details plus visible same-day Snapper entries (`history`).
- USB inventory/notifications/safe eject and Thunar auto-mount preferences (`usb`).
- Explicit app selection and opt-in labwc startup restore (`session`).
- PipeWire node listing and default device selection (`audio`).

These are CLI-first MVPs. The optional Settings GUI pages and actual Arch
hardware/session end-to-end tests remain follow-up work; see
[docs/system-tools.md](system-tools.md).

---

## 7. Settings/Desktop polish — 2026-12-15

- Reworked the Qt6/QML Settings shell with a macOS-inspired searchable
  sidebar, history navigation, rounded controls and Light/Dark/Auto palette.
- Added the 20-entry open-source Settings catalog to the GUI, with package,
  license and upstream source metadata; launching is fixed-allow-list only,
  and source development is shell-free and restricted to catalog entries.
- Added discoverable external QML modules, a GPL-3.0 starter template,
  `werlist99-settings-module create|validate|path|list`, per-user refresh, and
  module manifest/path validation. Module code is explicitly documented as
  trusted user code, not sandboxed.
- Wired the welcome tour into labwc autostart with a per-user marker and added
  a read-only connected-display inventory plus the `wdisplays` arranger entry.
  Arabic sidebar labels, RTL layout mirroring, keyboard focus and accessible
  control names were added; full page translations remain open.

### Validation status

Shell syntax checks and `git diff --check` passed. Targeted module scaffold /
validation, toolbox source/develop dry-run, display inventory mock, and welcome
per-user marker/reset checks passed. This workspace does not have Cargo, qmake,
Qt QML tools or an Arch build host installed, so the full unit suite, Qt offscreen
build/runtime, ISO build and real hardware/session tests have **not** been run.
The CI configuration now builds every built-in page and a sample external QML
module offscreen; its result is not available until CI runs.
