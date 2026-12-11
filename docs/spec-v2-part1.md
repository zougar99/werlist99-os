# WERLIST99 OS - COMPLETE SYSTEM SPECIFICATION V2 (Part 1: Sections 0-4)

> **Complete Specification V2** — supersedes all previous specifications.
> Sections 5–15 are in `spec-v2-part2.md`.
> ⚠️ **The base system is now Arch Linux** — see `docs/arch-base.md`
> (it supersedes section 2).

---

## 0. SYSTEM IDENTITY

```yaml
NAME:            Werlist99 OS
SHORT_NAME:      werlist99
VERSION:         1.0
CODENAME:        "Atlas"
LOGO_FILE:       werlist99-logo.svg (+ png 16/32/64/128/256/512)
WALLPAPER:       werlist99-default.jpg (light/dark pair)
WEBSITE:         https://github.com/zougar99/werlist99-os
DOCS:            file:///usr/share/doc/werlist99/html
REPOSITORY:      https://github.com/zougar99/werlist99-os

TARGET_HARDWARE:
  Primary:       Modern laptop/desktop (4+ GB RAM, SSD, Intel/AMD)
  Secondary:     10-year-old laptop (2 GB RAM, HDD, Core 2 Duo)
  VM_TARGETS:    QEMU/KVM, VirtualBox, VMware
```

---

## 1. CORE PHILOSOPHY

### 1.1 Design Principles

```yaml
Invisibility:
  - Linux is the engine, but the user only meets it in the Terminal
  - No technical messages, no Linux jargon for the regular user

Aesthetics:
  - Look: macOS (clean, rounded 12px, Inter font, shadows, translucent)
  - Behavior: Windows 11 (taskbar, Start, Win key, right-click, Alt+Tab)
  - Personality: switchable (Windows/macOS/Linux keyboard shortcuts)

Performance Targets (HARD LIMITS):
  - Idle RAM (Desktop):  ≤ 500 MB  (tested in CI)
  - Idle RAM (Core):     ≤ 350 MB  (tested in CI)
  - Idle CPU:            ≤ 1%     (no polling, events only)
  - Boot time (SSD):     ≤ 20s    (Plymouth → Desktop)
  - ISO size (Desktop):  ≤ 1.8 GB
  - ISO size (Core):     ≤ 1.0 GB
  - Fresh install:       ≤ 6 GB
  - GPU:                 Works on llvmpipe (CPU), optimized for Mesa

Privacy:
  - Zero telemetry
  - Zero forced accounts
  - Zero background bloat
  - All "nice to have" features OFF by default
```

### 1.2 Target Editions

| Edition | Target | RAM Idle | Apps | ISO Size |
|---------|--------|----------|------|----------|
| **Desktop** | Modern PC | ≤500 MB | Full set | ≤1.8 GB |
| **Core** | Old laptop | ≤350 MB | Essential | ≤1.0 GB |
| **Technician** | Live USB | N/A | Repair tools | ≤1.5 GB |

---

## 2. BASE SYSTEM

### 2.1 Distribution Base

```yaml
Base:              Debian 12 (Bookworm) Stable
Reason:            Reliability, stability, large repo, security updates
Build_Tool:        live-build (debian-live)
Architecture:      amd64 only (x86_64)
```

### 2.2 Kernel & Boot

```bash
# PACKAGES
linux-image-amd64              # Debian stable kernel (default)
linux-headers-amd64
firmware-linux-free
firmware-linux-nonfree
firmware-misc-nonfree
firmware-realtek               # Wi-Fi/Ethernet
firmware-intel-sound
firmware-atheros
intel-microcode
amd64-microcode

# OPTIONAL (advanced users can install)
linux-image-rt-amd64           # Realtime kernel (for gaming/audio)
```

**Kernel Parameters:**

```bash
# /etc/default/grub
GRUB_CMDLINE_LINUX_DEFAULT="quiet splash loglevel=0 rd.udev.log_level=0 vt.global_cursor_default=0 systemd.show_status=0 mitigations=auto"
```

### 2.3 Init System (systemd)

```yaml
Init:           systemd (Debian default)
D-Bus:          dbus-broker (faster than dbus-daemon)
OOM_Killer:     earlyoom (better than systemd-oomd)
Process_Nice:   ananicy-cpp (automatic nice priorities)

Disabled_Units: (unless hardware needs them)
  - ModemManager.service         # No WWAN
  - bluetooth.service            # Socket-activated instead
  - cups.service                 # Socket-activated
  - avahi-daemon.service         # Socket-activated
  - systemd-oomd.service         # Using earlyoom instead

Journal_Settings:
  - SystemMaxUse=100M            # Limit journal size
  - Storage=persistent           # Keep logs
  - MaxRetentionSec=1week
```

**Files:**

```bash
# /etc/systemd/journald.conf
[Journal]
Storage=persistent
SystemMaxUse=100M
RuntimeMaxUse=50M
MaxRetentionSec=1week
ForwardToSyslog=no
ForwardToKMsg=no
ForwardToConsole=no
ForwardToWall=yes

# /etc/systemd/system.conf
[Manager]
LogLevel=notice
DumpCore=no
CrashShell=no
DefaultTimeoutStartSec=30s
DefaultTimeoutStopSec=15s
```

### 2.4 Filesystem

```yaml
Default:        Btrfs (zstd:3 compression)
Alternative:    Ext4 (user choice in installer)
Subvolumes:
  - @           → /
  - @home       → /home
  - @snapshots  → /.snapshots
  - @log        → /var/log
  - @cache      → /var/cache

Snapshots:      snapper (automatic + manual)
Boot_Restore:   grub-btrfs (restore from GRUB menu)
```

**Fstab:** (see `configs/fstab.example` in this repo)

**Snapper Config:**

```bash
# /etc/snapper/configs/root
SUBVOLUME="/"
FSTYPE="btrfs"
NUMBER_CLEANUP="yes"
NUMBER_LIMIT="10"
NUMBER_LIMIT_IMPORTANT="5"
TIMELINE_CREATE="yes"
TIMELINE_CLEANUP="yes"
TIMELINE_LIMIT_HOURLY="5"
TIMELINE_LIMIT_DAILY="7"
TIMELINE_LIMIT_WEEKLY="0"
TIMELINE_LIMIT_MONTHLY="0"
TIMELINE_LIMIT_YEARLY="0"
```

### 2.5 Memory Management

```yaml
ZRAM:
  - Tool: zram-tools + systemd-zram-generator
  - Algorithm: zstd
  - Size: 100% of RAM (max 8 GB)  # min(ram * 1.5, 8192) swap
  - Priority: 100 (highest)

Swap:
  - On-disk swap: Optional (low priority 10)
  - zram ONLY for ≤8 GB RAM / zram + disk swap for >8 GB RAM

Swappiness:  vm.swappiness=180 (aggressive with zram)

OOM:  earlyoom (-m 5 -s 10, avoid init/systemd/Xorg/labwc/waybar,
      prefer firefox/chromium/electron/code)
```

### 2.6 Storage Optimization

```yaml
APT_NoExtract:  keep ar/en/fr locales only, exclude doc/man...
Pacman-like_cleanup: auto-remove, clean cache, no downloaded packages
Tmpfs:  /tmp on RAM, browser cache ≤500 MB, ~/.cache ≤2 GB
```

**Files:** `dpkg.cfg.d/01_werlist99` + `apt.conf.d/99werlist99` (see `build/.../includes.chroot/etc/`)

### 2.7 Package Management

```yaml
Native:     APT (Debian)
Flatpak:    Yes (sandboxed apps)
AppImage:   Yes (AppImageLauncher)
Snap:       No (too heavy, telemetry)

Personal_Repo:
  - Name: werlist99-repo
  - Location: /var/werlist99/repo (local)
  - Content: werlist99-base, werlist99-desktop, werlist99-settings,
             werlist99-themes, debranded packages
```

### 2.8 Boot System

```yaml
Bootloader:     GRUB (UEFI + BIOS)
Theme:          werlist99-grub
Plymouth:       werlist99-plymouth (logo + progress)
Silent_Boot:    Yes

Boot_Entries:
  1. Werlist99 OS (default kernel)
  2. Werlist99 OS (recovery mode)
  3. Werlist99 OS (previous snapshot)
  4. Memory Test (memtest86+)
  5. FORMAT MODE (⚠️ careful!)
```

### 2.9 Security & Firewall

```yaml
Firewall:       nftables (default ON)
GUI:            firewalld + gufw
AppArmor:       Enabled (profiles for browser, downloads)
Encryption:     LUKS2 (optional in installer)
TPM2:           Auto-unlock (if available)
Secure_Boot:    Optional

Default_Rules: deny incoming (except established), allow outgoing,
               allow SSH if enabled, allow mDNS for printers, log drops
```

---

## 3. INSTALLER & FIRST RUN

### 3.1 Live Session

```yaml
Auto_Start:     Yes (boots to desktop immediately)
Hardware_Check: Popup (Wi-Fi, GPU, Bluetooth, Sound, Touchpad, Fingerprint)
Edition_Detect:
  - RAM < 3 GB → suggest Core
  - GPU = llvmpipe → suggest Basic render (X11)
  - SSD → TRIM on / HDD → reduce writes
Desktop_Icon:   "Install Werlist99 OS"
```

### 3.2 Installer (Calamares)

```yaml
Tool:           Calamares
Branding:       100% Werlist99
Offline:        Yes
Steps:          6 (Welcome, Keyboard, Partitions, User, Summary, Install)
```

**Calamares modules-scan:** `[ local, /usr/lib/calamares/modules ]`

**Sequence (show/exec per spec-v2 part1 §3.2):**

```yaml
- show: welcome, locale, keyboard, partition, users, summary
- exec: partition, mount, unpackfs, sources-media, machineid, fstab,
        locale, keyboard, localecfg, users, displaymanager, networkcfg,
        hwclock, services-systemd, bootloader-config, grubcfg, bootloader, umount
- show: finished
```

### 3.3 Windows Migration Assistant

```yaml
Trigger:  If Windows partition detected
Copies:   Documents/Pictures/Downloads/Desktop/Music/Videos → ~/
Bookmarks: Chrome, Edge → Firefox
Shows:    Progress + "Skip"
```

### 3.4 Welcome App (First Login)

```yaml
Trigger:    First login
Screens:    5-6 skippable
  1. Welcome + theme (Light/Dark/Auto)
  2. Layout preset (Hybrid/Windows11/macOS/Minimal) live preview
  3. Personality (Windows/macOS/Linux shortcuts)
  4. Window buttons (Left ●●● / Right ×□-)
  5. Optional software (drivers, codecs, MS fonts)
  6. Done!
```

---

## 4. DESKTOP SHELL

### 4.1 Wayland Compositor (Primary): **labwc**

```yaml
RAM: 15 MB idle  /  CPU: 0.1% idle
Tools: swaybg, grim, slurp, swappy, wl-clipboard, wtype, wlr-randr, xwayland
Keybinds (Win=Mod4):
  W-Return foot | W-d ToggleShowDesktop | W-Left/Right Snap | W-Up Maximize
  A-Tab NextWindow | W-Tab overview | W-f fullscreen | Print screenshot
Decor: cornerRadius 12, theme Werlist99
WindowRules: firefox starts maximized
```

### 4.2 Panel - Waybar

```yaml
Tool: waybar (25 MB, event-driven only)
Modules: custom/start, custom/appmenu, wlr/taskbar, clock,
         custom/gaming, tray, network, pulseaudio, battery, custom/control-center
Style: rgba(30,30,30,.95), Inter 13px, accent #0078D4
```

### 4.3 X11 Fallback: Openbox + tint2 + picom

```yaml
WM: openbox (12 MB) | Panel: tint2 (18 MB) | Compositor: picom (20 MB)
Sessions in LightDM: Werlist99 (Wayland) / Werlist99 (X11) / Werlist99 (Recovery)
```

### 4.4 Layout Presets (5)

```yaml
1. Hybrid (Default)   top bar + bottom taskbar
2. Windows 11         bottom-only center taskbar 48px
3. macOS              top bar 28px + dock autohide
4. Minimal            top bar 24px, tiling, gaps 8
5. Gaming             top bar 28px autohide + FPS/CPU/GPU/RAM
Switch: werlist99 layout set <name> / Settings → Personalization → Layout
```

---

*(Continue to `spec-v2-part2.md` for sections 5-15.)*