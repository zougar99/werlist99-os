# Werlist99 OS Changelog

## [Unreleased] - Nova removal

- Removed the Nova layout, its dedicated sidebar, stats and notification widgets, and its planned theme extension at the user's request. Existing users with Nova selected should switch to an available layout. Historical release notes below describe previous versions.

## [Unreleased] - Whole-system helper tools

- Added Rust-backed CLI tools for user autostart/services, local SMART health,
  one-time LAN file sharing (optional GPG encryption), CUPS/SANE printers,
  pacman transaction history, removable USB controls, opt-in app session
  restore, and PipeWire device selection.
- Routed all eight tools through `werlist99`, added feature-registry entries,
  Desktop runtime packages, CI help checks, unit tests, and
  [docs/system-tools.md](docs/system-tools.md).
- These are CLI-first implementations; Settings GUI pages and full Arch
  hardware/session runtime validation remain outstanding.

## [Unreleased] - Rust runtime migration

### Migrated
- Replaced the six project-owned Python runtime helpers (`werlist99-bus`,
  `werlist99-layout`, `werlist99-search`, `werlist99-aur`,
  `werlist99-appmenu`, and `werlist99-migrate`) with Rust subcommands behind
  lightweight shell launchers in `werlist99-tools`.
- Moved repository/Settings wiring checks and package-release metadata
  generation from inline Python to Rust.

### Packaging and validation
- `werlist99-base` builds and installs the shared Rust CLI; the Settings GUI
  remains Qt/C++ and QML and depends on the base package for the D-Bus service.
- Removed direct Python, pip, and PyGObject runtime dependencies after checking
  that Werlist99 scripts no longer invoke Python. Arch package dependencies
  continue to be resolved by pacman.
- Added Rust unit/build checks, formatter validation, and a Rust-backed D-Bus
  smoke test to CI.

## [Unreleased] - V4.6 (Real ISO pipeline, honesty pass, brand kit)

### Removed
- **Phone integration (kdeconnect)** — `werlist99-phone`, `phone.conf` and
  the `kdeconnect` package removed: `kdeconnect-cli` did not work reliably.
  Status in features.conf is now `planned` — a **Werlist99 Phone Bridge**
  (own protocol, developed in-project) will replace it.

### Fixed
- **Calamares installer modules were missing from the ISO** —
  `modules/partition.yml` + `users.yml` existed only in `configs/` while
  the PKGBUILD installs from `airootfs/`. Both trees are now identical
  (airootfs is master) and CI fails on any drift.
- `docs/updates.md` (new) documents the real update paths — previous
  descriptions mixed up `werlist99 update` (Werlist99 suite from GitHub
  releases) with `werlist99 store update` (pacman -Syu + flatpak).
- `werlist99-layout` now warns loudly when it falls back to generated
  waybar JSON (module lists only; widgets/dock/media are not included).

### Added
- **`.github/workflows/iso.yml`** — real ISO builds in an `archlinux`
  container (`build/archiso/build.sh`): workflow_dispatch (edition choice)
  or `v*` tags; uploads ISO + sha256 + md5 + SBOM. Replaces the broken
  `build-demo` job (wrong artifact path).
- **Arch smoke tests** — unit tests + CLI smoke run inside a real
  `archlinux:latest` container in CI.
- **`werlist99-brand`** — rebrand any cloned upstream tool as Werlist99
  (string replacement + logo swap, `--dry-run` supported). The missing
  step between `toolbox develop` and shipping.
- **`werlist99-docs`** — offline docs browser (`list`, `search`, `rofi`,
  `werlist99 docs` route).
- **`werlist99-preview <layout>`** — headless sway + grim screenshot of
  any layout (visual QA); best-effort CI job uploads the nova preview.
- **SBOM** — SPDX-lite package-list SBOM generated in CI + ISO workflow.
- Toolbox categories **`ai`** (Ollama, llama.cpp, whisper.cpp, Open
  WebUI, LocalAI, Alpaca, ComfyUI, SD WebUI, text-generation-webui) and
  **`gaming`** (Lutris, Heroic, MangoHud, gamescope, GameMode,
  ProtonUp-Qt): catalog is now **106 tools / 12 categories**.
- Tests 111 -> 128.

## [Unreleased] - V4.5 (Settings tools: develop your own, your way)

### Added — settings category + develop workflow
- `settings` toolbox category: **20 open-source settings/control-panel
  tools** with licenses + source code (GNOME Control Center, KDE System
  Settings, LXQt Config, nwg-look, LXAppearance, qt5ct/qt6ct, Kvantum,
  dconf Editor, Pavucontrol, Blueman, nm-connection-editor, wdisplays,
  wlr-randr, brightnessctl, Gammastep, Flatseal, GNOME Disks, Gufw,
  LXQt PolicyKit). Catalog is now 91 tools / 10 categories.
- `werlist99 toolbox develop <name>` — clones the tool's upstream source
  code into `~/werlist99-dev/<tool>` (override with `WERLIST99_DEV_DIR`)
  plus a 6-step "develop it your way" guide (keep license, rebrand
  Werlist99, build, PKGBUILD, ship back to toolbox.conf).
- `docs/settings-tools.md` — settings catalog + the develop guide + map
  of the GPL-3.0 Werlist99 settings stack (werlist99-settings,
  quicksettings, layouts, toolbox.conf) and where its source lives.
- `docs/open-source-tools.md` regenerated (91 tools, 10 categories).
- Tests 105 -> 111 (settings category, develop dry-run).

## [Unreleased] - V4.4 (Open Source Toolbox: 71 FOSS tools)

### Added — Open Source Toolbox
- `werlist99-toolbox` — curated catalog of **71 open-source tools** in 9
  categories (internet, media, graphics, office, development, system,
  security, education, utilities). Every entry carries its **license** and
  **upstream source code URL** so it can be studied, forked and developed
  inside the Werlist99 project.
  Commands: `categories`, `list [category]`, `search`, `info`, `source`,
  `install`, `sets`, `install-set <category>`, `rofi`.
- Catalog of record: `/etc/werlist99/toolbox.conf`
  (`category|name|package|license|source|description`); packages marked
  *(AUR)* route through `werlist99 aur`, the rest via pacman/flatpak.
- `docs/open-source-tools.md` — generated from the catalog: full tables
  with license + source-code links + how to develop a tool inside the
  project.
- `werlist99 store search` now queries the toolbox catalog first (curated
  results with license info).
- CI: toolbox catalog validator (6 fields per row, https source URLs,
  >= 50 tools); script inventory += toolbox/sidebar/stats/notifications.
- Unit tests extended — 92 -> 105.

## [Unreleased] - V4.3 (Nova layout: macOS x Linux design)

### Added — "nova" layout preset (per design reference)
- Full Waybar theme `configs/layouts/nova/waybar/` — 4 bar instances:
  floating glass **top bar** (logo, user chip, CPU/GPU/RAM pills, tray,
  WiFi/sound/battery/DND, date+time clock with calendar), centered rounded
  **dock** (launcher, taskbar with active underline, trash), bottom-left
  **media widget** (mpris track card), bottom-right **notifications
  widget**. Dark translucent glass, accent #89B4FA, Inter.
- `werlist99-sidebar` — system sidebar menu (user chip): Settings, System
  Monitor, Display Settings, Network & Internet, Personalization, Power
  Options, Lock Screen, Switch User, Log Out, Restart, Sleep, Shut Down
  (rofi/zenity/text fallbacks).
- `werlist99-stats` — CPU/GPU/RAM pill for Waybar (proc + amdgpu/nvidia
  sysfs), `--text` mode.
- `werlist99-notifications-widget` — notification card (makoctl history),
  `--open` popup + `--clear`.
- `werlist99-quicksettings --panel` — "Quick Controls" dialog (zenity
  forms): WiFi/Bluetooth/Dark Mode/DND/Battery Saver/Night Light toggles +
  Brightness/Volume sliders + "More Settings"; auto-selected UI when no
  args (panel > rofi > text).
- `werlist99-layout` now installs full layout themes (waybar config +
  style.css) from `/usr/share/werlist99/layouts/<name>/waybar/` with the
  JSON-generation fallback; `werlist99-base` PKGBUILD ships them.

### Changed
- layouts.json: `nova` preset (6 total); CI validates the nova theme files
  and its 4-bar JSON; unit tests extended (layout theme install, sidebar,
  stats, notifications) — 79 -> 92.

## [Unreleased] - V4.2 (idea batch: 12 features shipped)

### Added — new tools (each with script + config + router + tests + docs)
- `werlist99-welcome` — full first-run tour (roadmap P0): 5 skippable
  screens (theme, layout preset live-set, keyboard personality, window
  buttons, optional software), zenity/rofi/text fallbacks,
  `WERLIST99_FIRST_RUN` flag with `--force`/`--reset`.
- `werlist99-quicksettings` (Win+Q) — rofi quick-toggles panel: WiFi,
  Bluetooth, DND, night light, gaming mode, volume, brightness, layout
  picker, lock, screenshot, full settings; `--list` for CLI.
  `werlist99-control-center` now opens it (falls back to Settings app).
- `werlist99-store` — unified app store over pacman + Flatpak + AUR:
  search/info/install/remove/list/update + rofi picker (`store.conf`).
- `werlist99-aur` — curated AUR layer: setup (builds yay via makepkg),
  list (`aur.conf`), search (helper or AUR RPC fallback), info, install.
- `werlist99-mirrors` — smart mirrors (reflector): rank/apply/backup/
  restore/status with timestamped backups.
- `werlist99-record` (Win+R) — screen recorder: wf-recorder + slurp region,
  toggle/status, output to ~/Videos.
- `werlist99-launch` (Win+1..9) — pinned app launchers (`pinned.conf`,
  `WERLIST99_LAUNCH_DRYRUN` for tests).
- `werlist99-shortcuts` (Win+H) — keyboard cheat-sheet overlay
  (`shortcuts.conf`), `--print` for terminal.
- `werlist99-power` — power profiles: performance/balanced/saver (CPU
  governor + tlp), state per user.
- `werlist99-shred` — secure delete (GNU shred, 3 passes): files, `--dir`,
  `--freespace`; wired as a Thunar right-click action.
- Smart search `ask:` prefix — inline local AI answers via ollama.
- `.github/workflows/release.yml` — tag-triggered ISO builds (3 editions,
  archiso container) + checksums published as a GitHub Release.

### Changed
- labwc `rc.xml`: Win+Q quicksettings, Win+H cheat-sheet, Win+R record,
  Win+1..9 pinned launchers (skel + configs copies unified).
- Thunar `uca.xml`: "Secure delete (shred)" action.
- README CLI reference extended; `docs/IDEAS.md` items marked done (12/47).
- CI script inventory: 44 → 53; unit tests 49 → 79.

## [Unreleased] - V4.1 (English-only project)

### Changed — everything in English
- `README.md` rewritten as a complete, professional English README:
  highlights, editions, desktop stack, repository layout, full CLI quick
  reference, key features, build/install/test getting-started, docs table,
  development guidelines, license.
- All remaining Arabic content translated or removed — the repository is now
  100% English:
  - `scripts/werlist99-format` prompts/messages (Format Mode UI).
  - `docs/ROADMAP.md`, `docs/installation.md`, `docs/spec-v2-part1.md`,
    `docs/spec-v2-part2.md` notes and headings.
  - `configs/layouts.json` (`name_ar` fields removed), Thunar `uca.xml`
    (`<name_ar>` removed), `werlist99-terminal.desktop` + settings
    `PKGBUILD` (`Name[ar]` removed).
  - Calamares branding in `configs/calamares/` synced from the newer
    English airootfs versions (slideshow + branding.desc; also picks up the
    full V2 color palette and correct product art paths).

## [Unreleased] - V4.0 (Arch Linux base — open source pivot)

### Changed — base system: Debian 12 → **Arch Linux**
- New ISO build system `build/archiso/` (archiso `mkarchiso`): `build.sh`
  (same UX: `desktop|core|technician|clean`), `profiledef.sh`, `pacman.conf.in`
  (core/extra/multilib + local `[werlist99]` repo), `packages.base` +
  `editions/werlist99-{desktop,core,technician}.pkgs` (translated pacman
  package lists — single source of truth).
- System overlay moved `build/debian-live-config/config/includes.chroot` →
  `build/archiso/airootfs` (apt/dpkg/loadlin bits removed; hostname/locale/
  vconsole/greetd added; live-user configs merged into `/etc/skel`).
- Packaging: `packages/*/debian/` → **PKGBUILDs** (makepkg): `werlist99-base`
  (46 scripts → /usr/local/bin, /etc/werlist99, declarative systemd
  enablement via `*.wants/` symlinks, plymouth/mkinitcpio/grub/firefox
  conffiles, calamares branding), edition metapackages whose `depends` are
  generated from the `.pkgs` lists, `werlist99-settings` (qmake6 build).
- CLI suite ported to pacman: `werlist99 update|clean|doctor`,
  `werlist99-update` (`*.pkg.tar.zst` via `pacman -U`, `vercmp`),
  `werlist99-repo-build` (`repo-add` pacman repo, /etc/pacman.conf
  registration), `werlist99-format` (`wheel` group, `pacman -Sc`).
- Live session: `werlist99-greetd-setup` detects archiso (`/run/archiso`),
  creates the `user` live account + passwordless sudo at first boot.
- Tests/CI updated to the new layout; new checks: `.pkgs` lists carry the
  werlist99 metapackage, PKGBUILD/build.sh/profiledef.sh parse (`bash -n`);
  build-demo job now uses `archlinux:base-devel` + mkarchiso.
- Docs: `docs/arch-base.md` (supersedes spec §2), README rebranded to the
  Arch base; ROADMAP updated.

### Notes
- The old Debian live-build tree remains available in git history
  (commit `9405219` and earlier).
- Project stays 100% open source (GPL-3.0) and branded Werlist99.

## [Unreleased] - V3.2 (analysis pass: tests + 5 spec features + bug fixes)

### Added — 5 spec'd features (§15 ideas + §3.3)
- `werlist99-migrate` — Windows Migration Assistant: detect NTFS partitions,
  copy Documents/Pictures/Downloads/Desktop/Music/Videos (rsync or cp,
  skip patterns from `migration.conf`), convert Chrome/Edge bookmarks to a
  Firefox-importable HTML file.
- `werlist99-dnd` — Do Not Disturb: pause mako/dunst/swaync, mute default
  sink, optional auto-off (`systemd-run` one-shot), `dnd.conf`.
- `werlist99-firewall` — nftables presets home/public/strict with LAN CIDR
  handling, persisted to `/etc/nftables.conf`, `firewall.conf`.
- `werlist99-private` — memory-only private browsing session (Firefox
  tmpfs-backed profile / chromium / falkon), `private-browsing.conf`.
- `werlist99-battery` — battery care: charge limit (charge_control_end_threshold),
  health report, slow night charge, `battery-care.conf`.
- All wired: router routes, help header, chroot hook install list, CI script
  inventory (39 → 44).

### Added — unit test suite
- `tests/unit/run-tests.sh` — 47 assertions covering the router, settings
  store precedence (defaults/system/user), layout presets, smart-search
  plugins (incl. calculator sandbox rejection), feature registry parsing,
  dnd lifecycle, firewall/private/battery/migrate CLI contracts. No root
  needed; new CI job `unit-tests`.
- Router now resolves sibling scripts relative to itself (repo checkouts work
  without install); `WERLIST99_SETTINGS_*`, `WERLIST99_LAYOUTS`,
  `WERLIST99_FEATURES_CONF` env overrides for testability.

### Fixed
- `werlist99 help` printed only the Usage line (sed range stopped at the
  first blank line) — now shows the full command list.
- `werlist99-features read <name>` captured a trailing comma in the config
  filename (`cat vault.conf,` failed for every feature).
- `werlist99-child` suspend loop: duplicate `mpv` case pattern shadowed the
  later alternative (SC2221/2222); unquoted `basename $(dirname ...)`; the
  whitelist match used a fragile quoted `=~`.
- `werlist99-mode` never applied `nice_priority` (now renices game
  processes on gaming-on) and contained dead code.
- `werlist99-boot` defined a `grub-editenv` helper but called the literal
  3 times; now routed through `grubenv()`.
- `werlist99-appmenu` reported `labwc` comm as the focused "app"; now probes
  lswt → swaymsg → xdotool with graceful fallback.
- `werlist99-search` app discovery scanned only `/usr/share/applications`;
  now includes `~/.local/share/applications` + snap dir.
- All 41 tracked scripts were non-executable in git (100644 → 100755).
- shellcheck warning-level clean across the whole suite.

### Docs
- `docs/ROADMAP.md` — full project analysis + prioritized roadmap.
- `docs/de-branding.md`, `docs/performance.md` (deliverables §14.1).

## [Unreleased] - V3.1 (15 features fully implemented)

### Added — Settings App D-Bus backend (spec §7.3)
- `werlist99-bus` — Rust/zbus D-Bus service owning `org.werlist99.Settings`
  on the session bus: `Get`/`Set` (settings store), `GetFeatures` (registry),
  `RunCli` (read-only whitelisted werlist99 commands), `Status`.
  Client mode: `werlist99 bus get|set|features|call|run|status`.
- user unit `etc/systemd/user/werlist99-bus.service` + labwc `autostart`
  entry (`~/.config/labwc/autostart`) start it at session login.
- hook now installs `werlist99-bus`; CI script inventory → 39 scripts.
- Backs the QML app via D-Bus (spec §7.3); the Rust service ships with
  `werlist99-base` and needs no language binding at runtime.

### Added — full feature implementations
- **All 15 extra features implemented** (CLI backends complete):
  - `werlist99-child` — quota timer, whitelist DNS, check/report/lock/unlock
  - `werlist99-focus` — light/deep/ultra levels, pomodoro + break reminders,
    app blocking, grayscale best-effort, report
  - `werlist99-phone` — kdeconnect list/pair/ring/send/sms/clipboard/find
  - `werlist99-clipboard` — copyq/clipman/cliphist backends, snippets,
    auto-clear for secrets, search, Win+V
  - `werlist99-search` — calc:/pass:/hash:/color:/:emoji:/cmd:/set:/file:
    plugins + rofi mode
  - `werlist99-autonight` — schedule + GTK/wallpaper/prefers-color-scheme
    swap + redshift/gammastep temperature
  - `werlist99-privacy` — dashboard (mic/cam/network/DNS/firewall), paranoid
  - `werlist99-vault` — full borg wrapper: init/run/list/restore/status/cron
  - `werlist99-ask` — local ollama assistant: install/ask/status/models
  - `werlist99-screen-time` — usage log, daily + per-app limits, bedtime
    enforcement, 20-20-20, weekly report
  - `werlist99-wallpaper-video` — mpvpaper set/pause/resume/reset
  - `werlist99-boot` — grub list/default/once/timeout/repair/efi-backup
  - `werlist99-sandbox` — firejail profiles strict/moderate/minimal + run
  - `werlist99-touch` — tablet/mode OSK + libinput detection + notes
  - `werlist99-bandwidth` — tc HTB per-app classes applied at boot
- `werlist99` router: routes `privacy`, `ask|assistant`, `boot`, `sandbox`,
  `touch`, `wallpaper-video`; help header updated.
- systemd units added: `werlist99-child-quota.timer`(+`.service`),
  `werlist99-bandwidth.service`; hook enables child-quota timer and installs
  all 38 scripts.
- labwc `rc.xml` shortcut keys: W-v clipboard, W-g focus status, W-a AI,
  W-s smart search, W-b privacy dashboard.
- Settings App: new **Features** page (`FeaturesPage.qml`) listing all 15
  features with status/toggle via the CLI; added to `qml.qrc` + `main.qml`
  sidebar.
- Desktop package list: kdeconnect, firejail, redshift, xclip,
  libnotify-bin, borgbackup, libinput-tools, squeekboard, xournalpp,
  plocate.
- `features.conf`: all statuses → `implemented` (+`script:` field);
  `docs/features-15.md` rewritten; CI script inventory expanded to 38.
- Companion configs verified: `vault.conf` keep hourly/daily/weekly/monthly,
  `bandwidth.conf` rules, `sandboxing.conf` profiles, `night-mode.conf`
  wallpaper keys match their scripts.

## [Unreleased] - V2/V3

### Added — V3 (15 extra features scaffold + expanded CLI)
- **Desktop package list** expanded: Thunar plugins, gvfs-backends, Samba/NFS,
  printing stack (CUPS + sane), TLP, power management, full fonts/icons,
  Tesseract OCR, dev tools (jq), live-boot/live-config, 20+
  utility CLI helpers (bat, fzf, fd, rg, ncdu, etc.), ublock-origin.
- **Core package list** fully fleshed out (was abbreviated in V2); light
  substitute apps: pcmanfm, xfce4-terminal, falkon, mupdf, feh.
- `build.sh` upgraded: root check, color banner, versioned ISO name
  (`werlist99-<ed>-<ver>-<date>-amd64.iso`), sha256+md5 checksums,
  QEMU test prompt, extra live-build flags (--apt-recommends false,
  --firmware-chroot true, --security/--updates, --apt-indices false,
  --compression xz).
- **New CLI commands**: `doctor`, `info`, `about`, `snapshot list|restore|delete`,
  `settings get|set|list|reset|export|import`, `features list|status|read`,
  `focus start|stop|status`, `child on|off|status`, `night on|off|status|apply`,
  `screentime log|status|report|limit`, `clipboard list|search|clear|snippet`,
  `bandwidth list|on|off|clear`, `vault init|run|status`.
- New sub-scripts: `werlist99-settings`, `werlist99-features`,
  `werlist99-focus`, `werlist99-child`, `werlist99-autonight`,
  `werlist99-screen-time`, `werlist99-clipboard`, `werlist99-bandwidth`,
  `werlist99-vault`.
- **15 Feature scaffolding** (per spec §15):
  - `/etc/werlist99/*.conf` configs for all 15 ideas
  - `features.conf` registry (`werlist99 features list`)
  - `usr/share/werlist99/settings.defaults` (runtime default settings store)
  - systemd units: `werlist99-autonight.{service,timer}`,
    `werlist99-screen-time.{service,timer}`, `werlist99-focus.service`,
    `werlist99-vault.service` + `.timer` (disabled until init)
  - `/var/log/werlist99/` directory created by build hook
- `docs/features-15.md` — full catalog of all 15 features with
  status, backend notes, CLI reference, systemd units, and per-feature
  implementation status.

### Changed — V3
- `werlist99-layout`: `current` alias for `get`
- `werlist99-bg`: `auto` alias for `mode`
- `werlist99` router: routes new commands, updated help header
- Hook `0010-werlist99-setup.hook.chroot`: installs all new scripts,
  enables autonight + screen-time timers, creates `/var/log/werlist99`
- CI: script inventory expanded (+8 scripts), new step "Feature registry
  files exist" validates features.conf references + settings.defaults

### Added — V2 specification
- `docs/spec-v2-part1.md` (sections 0-4)
- `docs/spec-v2-part2.md` (sections 5-15: File Manager, Unified Terminal,
  Settings App, Default Apps, Design System, Reliability & Security,
  Personal-use, De-branding, Performance Engineering, Deliverables,
  15 Extra Features)
- **Technician edition** (live USB repair toolkit):
  - `package-lists/werlist99-technician.list.chroot`
  - `packages/werlist99-technician/debian/control`
- Base configs (V2): journald.conf.d, system.conf.d, zram
  `min(ram*1.5, 8192)`, earlyoom args, sysctl `cake`+`bbr`, snapper root,
  `fstab.example` (5 btrfs subvolumes), `nftables.conf`
- Storage optimization: `dpkg.cfg.d/01_werlist99` (locales ar/en/fr only),
  `apt.conf.d/99werlist99` (no recommends, auto-clean)
- Local APT repo: `werlist99-repo-build`, `sources.list.d/werlist99.list`
- Section 5 — Thunar custom actions (`etc/xdg/Thunar/uca.xml`)
- Section 6 — Unified terminal: `configs/foot/foot.ini`,
  `werlist99-terminal` (F12 quake), `werlist99-terminal.desktop`
- Section 7 — Settings App QML scaffold: `main.qml` + 13 pages,
  `qml.qrc`, `main.cpp`, build script
- Sections 11-13 — `werlist99-snapshot`, `werlist99-bootguard`
  (+ service), `werlist99-debrand`, `werlist99-welcome`,
  `werlist99-dotfiles`, `werlist99-set-wallpaper`,
  `werlist99-gaming-status`, `werlist99-appmenu[-click]`,
  `werlist99-control-center`, `werlist99-overview`, `werlist99-calendar`
- Main CLI: `update`, `snapshot`, `clean`, `backup` commands
- `werlist99-bootguard.service`
- Artwork: logo master SVG + `make-branding.sh` (PNG set, plymouth,
  grub, calamares)
- Firefox de-brand policies shipped at build time

### Changed — V2
- GRUB cmdline adds `mitigations=auto`
- logind/session split: cups/bluetooth/avahi socket-activated;
  systemd-oomd disabled (earlyoom)
- Calamares full V2 exec sequence + branding strings + users/partition
  module configs (Btrfs subvolumes, auto-login)
- labwc rc.xml: W-d, W-Left/Right, W-Up, A-Tab, W-Tab, W-f, Print, F12
- Waybar: `custom/start`, `custom/appmenu`, `wlr/taskbar`, `custom/gaming`,
  `custom/control-center`; Inter font, refined CSS
- Package lists (Desktop/Core) updated: zsh stack, meld, p7zip-full,
  tesseract, wtype, Inter fonts
- `build.sh` supports `technician`; stages `scripts/` into the chroot
- CI: qrc↔QML consistency, 3 edition lists, script inventory checks

## [1.0.0-scaffold] - Initial

### Added
- Project scaffold; live-build config; CLI suite (layout/mode/bg/password/
  format/gaming-monitor); layouts.json; labwc/waybar/calamares configs;
  metapackages base/desktop/core; QEMU + resource tests; docs; LICENSE.

---

## [1.0 Atlas] - Planned
- First stable release (see `docs/spec-v2-part2.md` §14.3)