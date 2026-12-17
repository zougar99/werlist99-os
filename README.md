# Werlist99 OS

**A fast, private, beautiful personal operating system built on Arch Linux.**

Werlist99 OS is a fully open-source (GPL-3.0) Linux distribution for daily
use: boots in under 20 seconds, idles under 500 MB of RAM, ships **zero
telemetry**, and hides Linux behind a clean, modern desktop. Built on a
rolling **Arch Linux** base with pacman, archiso, and standard PKGBUILDs.

The design philosophy is simple:

- **Invisible engine** — Linux powers everything, but the user only meets it
  in the Terminal, on purpose. No jargon, no Tux, no distro branding.
- **macOS aesthetics** — clean, rounded, translucent, Inter font.
- **Windows behavior** — taskbar, Start menu, Win key, Alt+Tab, right-click.
- **Privacy by default** — no telemetry, no forced accounts, no background
  bloat. Every "nice to have" feature is off until you turn it on.

---

## Highlights

| | |
|---|---|
| ⚡ Fast | Boot < 20 s (SSD) · idle RAM < 500 MB (Desktop) / < 350 MB (Core) |
| 🎮 Gaming Mode | Auto-detects games, boosts performance, silences background noise |
| 🗑️ Format Mode | One-command wipe & restore to a fresh system |
| 🖼️ 5 Layout Presets | Hybrid / Windows 11 / macOS / Minimal / Gaming — switch live |
| 💾 Snapshots | Btrfs + snapper, boot guard, one-command rollback |
| 🔒 Private | Zero telemetry · nftables firewall · sandboxing · private browsing |
| 🧩 46 CLI tools | The `werlist99` suite controls the whole system from the terminal |
| 🪟 Windows migration | Import files and bookmarks from a Windows install |
| 🔋 Battery care | Charge limits and slow night charging |
| 🏷️ Your brand | 100% Werlist99-branded — no Linux/Tux branding visible |

## Editions

| Edition | Target | Idle RAM | ISO size |
|---------|--------|----------|----------|
| **Desktop** | Modern PC (labwc + Waybar) | ≤ 500 MB | ≤ 1.8 GB |
| **Core** | Old laptop, 2 GB RAM (Openbox) | ≤ 350 MB | ≤ 1.0 GB |
| **Technician** | Live USB repair toolkit | n/a | ≤ 1.5 GB |

## Desktop

| Layer | Choice |
|-------|--------|
| Compositor | labwc (Wayland) with Openbox X11 fallback |
| Panel | Waybar (event-driven, ~25 MB) |
| Terminal | foot (F12 quake drop-down) |
| Launcher | rofi (Start menu + smart search) |
| Notifications | mako |
| File manager | Thunar + custom actions |
| Login | greetd + greetd-tuigreet |
| Boot splash | Plymouth (Werlist99 theme) |
| Installer | Calamares (fully Werlist99-branded) |
| Settings | Qt6/QML app: live layouts, system health, privacy actions and system-tool launchers |

---

## Repository layout

```
werlist99-os/
├── build/
│   └── archiso/                # Arch Linux ISO build (archiso/mkarchiso)
│       ├── build.sh            # ./build.sh [desktop|core|technician|clean]
│       ├── profiledef.sh       # archiso profile
│       ├── pacman.conf.in      # core/extra/multilib + [werlist99] repo
│       ├── editions/           # Desktop/Core/Technician package lists (pacman)
│       └── airootfs/           # /etc/werlist99 + systemd + skel + branding
├── configs/                    # labwc, waybar, calamares, foot, grub, snapper
├── scripts/                    # werlist99 CLI suite and native-tool launchers
│   └── werlist99               # main router → sub-scripts
├── rust/                       # Rust CLI, D-Bus, layout, search and migration tools
├── packages/                   # PKGBUILDs (base, metapackages, settings app)
├── themes/                     # GTK/Qt/icons/plymouth
├── artwork/                    # logo master + make-branding.sh
├── docs/                       # arch-base + spec-v2 + guides + features
└── tests/                      # unit + QEMU + resource budget tests
```

---

## CLI quick reference

Everything is scriptable through one entry point, `werlist99`:

```bash
# Desktop & system
werlist99 layout list|set <preset>|current        # Hybrid/Win11/macOS/Minimal/Gaming
werlist99 mode gaming on|off|auto|status          # Gaming Mode
werlist99 bg list|suspend|resume|kill|auto on|off # Background apps control
werlist99 settings gui                            # graphical Settings app (Desktop edition)
werlist99 settings get|set|list|reset|export|import
werlist99 doctor                                  # system health check
werlist99 info | status | about | version

# Maintenance
werlist99 update                                  # snapshot + full system update
werlist99 clean                                   # autoremove + journal + caches
werlist99 snapshot create|list|restore|delete     # btrfs snapshots
werlist99 backup [dir]                            # btrfs send/receive + rsync

# Focus & family
werlist99 focus start <light|deep|ultra>|stop|status
werlist99 child on|off|status|quota|check|report|lock|unlock
werlist99 screentime log|status|report|limit|bedtime
werlist99 night on|off|status|apply               # auto night light

# Privacy & security
werlist99 firewall home|public|strict|status|show # nftables presets
werlist99 privacy dashboard|mic|cam|network|paranoid
werlist99 private [browser]|status                # memory-only private session
werlist99 sandbox run <app>|on|off|profile        # firejail profiles
werlist99 vault init|run|list|restore|status      # borg backups
werlist99 dnd on|off|status|toggle                # Do Not Disturb

# Tools
werlist99 search "<query>"                        # calc/hash/color/emoji/files/ask
werlist99 clipboard list|search|clear|snippet
werlist99 passwd login|format|sudo|type           # password manager
werlist99 migrate detect|files|bookmarks|all      # Windows migration
werlist99 battery status|limit|slow|apply         # battery care
werlist99 boot list|default|once|repair           # multi-boot manager
werlist99 touch status|tablet|keyboard            # touch & stylus
werlist99 wallpaper-video set|pause|reset         # video wallpaper
werlist99 ask "<question>"                        # local AI assistant (ollama)
werlist99 bus get|set|features|run|status         # settings D-Bus service

# Quick tools (Win+Q / Win+H / Win+R / Win+1..9)
werlist99 quicksettings [action]|--list           # quick toggles panel
werlist99 shortcuts [--print]                     # keyboard cheat-sheet
werlist99 record start|stop|toggle|status         # screen recorder
werlist99 launch <1-9>                            # pinned app launchers
werlist99 power status|performance|balanced|saver # power profiles
werlist99 shred <files>|--dir|--freespace         # secure delete
werlist99 store search|install|remove|update|rofi # unified app store
werlist99 toolbox list|search|info|source        # open source toolbox (91 tools)
werlist99 toolbox develop <name>                # clone a tool's source to develop it your way
werlist99 docs [name|search|rofi]               # offline docs browser
werlist99-brand <srcdir> <from> [--to NAME]     # rebrand a cloned tool as Werlist99
werlist99-preview <layout>                      # headless screenshot of a layout (visual QA)
werlist99 aur setup|list|search|install           # curated AUR layer
werlist99 mirrors rank|apply|backup|restore       # smart Arch mirrors

# Whole-system helpers
werlist99 autostart list|enable|disable|service-* # per-user startup entries
werlist99 disk-health [report]                    # local SMART health report
werlist99 share send <file> [--encrypt]           # expiring local file drop
werlist99 printers list|add|test                  # CUPS printers and SANE scanners
werlist99 history list|show                       # pacman transaction history
werlist99 usb list|watch|eject|auto-mount         # removable media controls
werlist99 session available|add|remove|enable     # opt-in app session restore
werlist99 audio status|default <node-id>          # PipeWire audio profiles
```

---

## Key features

- **Gaming Mode** — auto-detects Steam/Lutris/gamescope, switches the CPU
  governor to `performance`, boosts game processes, quiets background apps.
- **Format Mode** — wipe `/home` and configs and return to a factory-fresh
  system in one command, protected by a separate format password.
- **Settings app** — the Qt6/QML interface is included in the Desktop ISO,
  opens with a working category list, applies layout presets, reports system
  health, exposes read-only privacy information, and checks Gaming Mode
  status. Disruptive gaming and privileged update/firewall actions stay explicit
  in the CLI.
- **Layout presets** — five desktop layouts, switchable live from
  the CLI or the Settings app, persisted per user.
- **Snapshots & boot guard** — Btrfs subvolumes + snapper; if boot fails,
  boot guard falls back to the last working snapshot automatically.
- **15 extra features** — child mode, focus mode, phone integration,
  clipboard history, smart search, auto night mode, privacy dashboard,
  vault backups, local AI assistant, screen time, video wallpaper,
  multi-boot manager, app sandboxing, touch & stylus, bandwidth manager.
- **Windows Migration Assistant** — detects NTFS partitions, copies your
  Documents/Pictures/Downloads/Desktop/Music/Videos, and converts
  Chrome/Edge bookmarks for Firefox import.
- **Whole-system helpers** — manage per-user autostart, view local SMART disk
  health, share files directly over a short-lived LAN link, configure/test IPP
  printers, review pacman transactions, safely eject USB media, opt in to
  privacy-minded app restore, and switch PipeWire devices. See
  [docs/system-tools.md](docs/system-tools.md) for safety notes and dependencies.
- **Open Source Toolbox** — 106 curated FOSS tools (12 categories), each
  with its license and upstream source code, installable in one command:
  `werlist99 toolbox install gimp`. Includes full **settings**, **ai** and
  **gaming** categories. Clone any tool's source with
  `werlist99 toolbox develop <name>`, rebrand it with `werlist99-brand`,
  and develop it your way — see
  [docs/open-source-tools.md](docs/open-source-tools.md) and
  [docs/settings-tools.md](docs/settings-tools.md).
- **Real ISO builds** — `.github/workflows/iso.yml` builds actual
  `werlist99-*.iso` images in an Arch container (manual dispatch or `v*`
  tags), with checksums and an SBOM. Calamares installer configs are
  drift-checked in CI (`configs/calamares` mirrors `airootfs` master).
- **De-branding** — GRUB, Plymouth, login, browser, and desktop are 100%
  Werlist99. See [docs/de-branding.md](docs/de-branding.md).

---

## Getting started

### Build the ISO (Arch Linux host required)

```bash
sudo pacman -Syu --needed base-devel archiso cargo qt6-base qt6-declarative qt6-tools \
  squashfs-tools xorriso mtools dosfstools libisoburn
git clone https://github.com/zougar99/werlist99-os.git
cd werlist99-os/build/archiso

sudo ./build.sh              # Desktop edition
sudo ./build.sh core         # Core (old hardware)
sudo ./build.sh technician   # Technician (repair live USB)
sudo ./build.sh clean        # clean build artifacts
```

The build compiles the Rust CLI and Werlist99 PKGBUILDs with `makepkg`,
publishes them into a local pacman repository (`repo-add`), assembles the archiso profile
for the chosen edition, and runs `mkarchiso`. The finished ISO lands in
`build/archiso/out/` with sha256/md5 checksums and an optional QEMU smoke
test.

Requirements: an Arch Linux host with network access to the Arch mirrors.
Full details: [docs/arch-base.md](docs/arch-base.md).

### Install

Boot the ISO (it drops straight into the live desktop), then run
**Install Werlist99 OS** from the desktop — the Calamares installer handles
partitioning (Btrfs subvolumes, optional LUKS2 encryption), users, and GRUB.
Guide: [docs/installation.md](docs/installation.md).

### Run the tests

```bash
./tests/unit/run-tests.sh        # CLI + Settings wiring checks (no root)
bash tests/unit/dbus-smoke.sh     # D-Bus integration (needs dbus-run-session and a built Rust CLI)
./tests/qemu-test.sh <iso>       # QEMU boot smoke test
tests/resource-test.sh           # budget check on the deployed system
```

---

## Documentation

| Document | Topic |
|----------|-------|
| [docs/ROADMAP.md](docs/ROADMAP.md) | Project analysis & development roadmap |
| [docs/IDEAS.md](docs/IDEAS.md) | 63-feature idea backlog and implementation status |
| [docs/system-tools.md](docs/system-tools.md) | New system helper commands and safety notes |
| [docs/arch-base.md](docs/arch-base.md) | Arch Linux base system (supersedes spec §2) |
| [docs/spec-v2-part1.md](docs/spec-v2-part1.md) | Full specification V2 — sections 0–4 |
| [docs/spec-v2-part2.md](docs/spec-v2-part2.md) | Full specification V2 — sections 5–15 |
| [docs/installation.md](docs/installation.md) | Installation guide |
| [docs/layout-presets.md](docs/layout-presets.md) | The 5 desktop layouts |
| [docs/gaming-mode.md](docs/gaming-mode.md) | Gaming Mode |
| [docs/format-mode.md](docs/format-mode.md) | Format Mode |
| [docs/passwords.md](docs/passwords.md) | Password manager |
| [docs/settings-reference.md](docs/settings-reference.md) | Settings store reference |
| [docs/de-branding.md](docs/de-branding.md) | De-branding policy |
| [docs/performance.md](docs/performance.md) | Performance budgets & engineering |
| [docs/features-15.md](docs/features-15.md) | 15 extra features catalog |
| [docs/open-source-tools.md](docs/open-source-tools.md) | Open Source Toolbox: 106 FOSS tools with licenses + source code |
| [docs/settings-tools.md](docs/settings-tools.md) | 20 open-source settings tools + how to develop them your way |
| [docs/updates.md](docs/updates.md) | The one blessed update path (which command for what) |
| [docs/welcome-app.md](docs/welcome-app.md) | First-run welcome app |

## Development

- Every feature ships with: script + `/etc/werlist99/*.conf` + router
  route + CI inventory entry + unit test + docs line.
- `tests/unit/run-tests.sh` must stay green; shellcheck must stay clean.
- Performance budgets ([docs/performance.md](docs/performance.md)) are
  regression gates.

Contributions, issues, and ideas are welcome — this is a fully open-source
project built in the open.

## License

GPL-3.0 — see [LICENSE](LICENSE).

---

© 2024–2026 [github.com/zougar99](https://github.com/zougar99) — Werlist99
Project. Built on [Arch Linux](https://archlinux.org). Free and open-source
software.
