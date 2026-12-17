# Base system — Arch Linux (supersedes spec v2 §2)

> ⚠️ **This document is authoritative for the base system.** Spec V2 §2
> described the original Debian 12 design; Werlist99 OS is now built on
> **Arch Linux** (rolling, pacman, archiso). All other spec sections remain
> valid.

## Why the switch

| | Debian 12 (before) | Arch Linux (now) |
|---|---|---|
| Model | frozen stable | rolling (always current packages) |
| Packages | apt / .deb | pacman / PKGBUILD, `makepkg`, AUR |
| ISO build | live-build | **archiso** (`mkarchiso`) |
| Gaming stack | older Mesa/Proton | current Mesa, Steam, Proton |
| Kernel | distro-pinned | `linux` (latest) + optional `linux-zen` |
| Custom packages | debian/ dirs | `PKGBUILD` in `packages/` |

## Structure

```
build/archiso/
├── build.sh               # ./build.sh [desktop|core|technician|clean]
├── profiledef.sh          # archiso profile (labels, boot modes, squashfs xz)
├── pacman.conf.in         # core/extra/multilib + [werlist99] local repo
├── packages.base          # common package list (all editions)
├── editions/              # werlist99-{desktop,core,technician}.pkgs (pacman)
└── airootfs/              # system overlay (/etc/werlist99, systemd, skel,
                           # plymouth, calamares branding, greetd scripts)

packages/                  # PKGBUILDs (makepkg)
├── werlist99-base/        # CLI suite + /etc/werlist99 + units + branding
├── werlist99-desktop/     # metapackage (depends ← editions/*.pkgs)
├── werlist99-core/        # metapackage
├── werlist99-technician/  # metapackage
└── werlist99-settings/    # Qt6/QML settings app
```

`build.sh` builds the PKGBUILDs (as an unprivileged `builder` user via
`makepkg`), publishes them into a local `repo/` (`repo-add`), assembles the
archiso profile for the chosen edition, and runs `mkarchiso`.

The host needs `archiso`, `base-devel`, `qt6-base`, `qt6-declarative` and
`qt6-tools` (for `qmake6`), plus `squashfs-tools`, `xorriso`, `mtools`,
`dosfstools` and `libisoburn`. `build.sh` checks and installs missing packages
with a full `pacman -Syu`; `makepkg` itself is supplied by the `pacman` package,
not by a package named `makepkg`.

## Boot & init

```yaml
Init:           systemd
D-Bus:          dbus-broker
OOM:            earlyoom (systemd-oomd masked)
ZRAM:           zram-generator + zram-tools (zstd, swappiness 180)
Login:          greetd + greetd-tuigreet (live: autologin into labwc)
Bootloader:     GRUB (UEFI + BIOS) + Plymouth (werlist99 theme)
Journal:        SystemMaxUse=100M, MaxRetentionSec=1week
Firewall:       nftables (werlist99 presets: home/public/strict)
Snapshots:      snapper + btrfs subvolumes (@ @home @snapshots @log @cache)
```

Unit enablement is **declarative**: `werlist99-base` ships
`/etc/systemd/system/*.wants/` symlinks (greetd, earlyoom, nftables,
bootguard, gaming-monitor, feature timers; cups/bluetooth socket-activated;
getty@tty1 + systemd-oomd masked).

## Package management

```yaml
Native:     pacman (core/extra/multilib)
Local:      [werlist99] repo at /var/werlist99/repo (werlist99-repo-build)
AUR:        optional, via yay/paru (user choice; never preinstalled)
Flatpak:    yes (sandboxed apps)
AppImage:   yes (optional appimagelauncher from AUR)
Snap:       no
```

System updates: `werlist99 update` → snapshot → `pacman -Syu` → flatpak →
`werlist99-debrand` (re-scrub branding). Package updates for the Werlist99
channel: `werlist99-update` (GitHub Releases, `*.pkg.tar.zst` via `pacman -U`).

## AUR items (optional, post-install)

These are not shipped in the ISO (not in official repos):

| Package | Purpose | Replaces |
|---------|---------|----------|
| `rofi-wayland` | native Wayland rofi | `rofi` (XWayland) |
| `swaylock-effects` | fancy lock screen | `swaylock` |
| `ananicy-cpp` | auto nice priorities | gaming-mode renice |
| `grub-btrfs` | snapshots in GRUB menu | `werlist99 snapshot` CLI |
| `appimagelauncher` | AppImage integration | manual |
| `squeekboard` | on-screen keyboard | squeekboard (touch) |
| `yay` / `paru` | AUR helper | — |

## Differences vs Debian build (migration notes)

- `werlist99-repo-build` builds a **pacman** repo (`repo-add`) instead of an
  apt repo (`dpkg-scanpackages`).
- `werlist99 update|clean|doctor` use `pacman`/`checkupdates` instead of apt.
- `werlist99-update` installs `*.pkg.tar.zst` via `pacman -U`.
- Format mode recreates the user in the `wheel` group (not `sudo`).
- Firefox policies live at `/etc/firefox/policies/policies.json`.
- Plymouth theme is activated via `/etc/plymouth/plymouthd.conf` +
  `mkinitcpio` plymouth hook (no `update-alternatives`).
- Live session: archiso has no default user — `werlist99-greetd-setup`
  creates the `user` account on first boot (passwordless, sudo via
  `/etc/sudoers.d/99-werlist99-live`).
