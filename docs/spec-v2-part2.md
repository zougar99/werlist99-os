# WERLIST99 OS - COMPLETE SYSTEM SPECIFICATION V2 (Part 2: Sections 5-15)

> **Continuation of Specification V2.** Sections 0–4 are in
> `docs/spec-v2-part1.md` (introduction + full system). This document covers
> sections 5 through 15.

---

## 5. FILE MANAGER

### 5.1 Choice

```yaml
Tool:       Thunar (Xfce) - light and fast
RAM when open: ~30 MB
Why:
  - Croa (GTK, maps well to Werlist99 GTK theme)
  - Plugins: thunar-archive-plugin
  - Good multi-tab + split
  - Works in both Wayland & X11
```

### 5.2 Layout

```
┌─────────────────────────────────────────────────────────┐
│  ☰  ☐  Files                                  🔍 Search  │
├──────────┬──────────────────────────────────────────────┤
│  🏠 Home │  Name        Size    Type         Modified   │
│  📁 Des.. │  Documents   4.2 GB  Folder       Today      │
│  📁 Dow.. │  Pictures    1.8 GB  Folder       Yesterday  │
│  🎵 Music │  archive.zip 12 MB   Zip archive  Dec 10     │
│  🎬 Vid.. │  report.pdf  2 MB    PDF          Dec 08     │
│          │                                              │
│  💾 Disks │                                              │
│  🖥️ Work  │                                              │
└──────────┴──────────────────────────────────────────────┘
```

### 5.3 Key features

```yaml
Tabs:            Ctrl+T (many tabs, drag to reorder)
Split view:      F3
Search:          Ctrl+F (recursive, by name/content)
Archives:        thunar-archive-plugin (create/extract)
Context menu:    Copy / Cut / Paste / Delete / Rename / Properties
Terminal here:   F4 (opens foot in current folder)
Move to:         F6 (tar, Move, Copy)
Hidden files:    Ctrl+H
Thumbnails:      thumbnails on, cache limited 500 MB
```

### 5.4 Werlist99 customizations

```yaml
# /etc/xdg/Thunar/uca.xml   (Custom Actions)
1. "Compare"      → meld        (on 2+ files)
2. "Open terminal" → foot       (on any)
3. "Extract here"  → 7z x       (on archives)
4. "Convert to PDF" → libreoffice --convert-to pdf
5. "Set as wallpaper" → werlist99-set-wallpaper

# /etc/xdg/Thunar/thunar.xml  (Accelerators)
Ctrl+T new tab, F3 split, F4 terminal-here.
```

### 5.5 Default places

```yaml
~/Desktop, ~/Documents, ~/Downloads, ~/Pictures, ~/Music, ~/Videos
+ Quick access:
  - Snapshots (btrfs) → /var/lib/snapper/...  (read-only)
  - Werlist99 repo   → /var/werlist99/repo
  - Live USB (if present)
```

---

## 6. UNIFIED TERMINAL

### 6.1 Foot (Wayland) / xfce4-terminal (X11)

```yaml
Default shell:  zsh with zsh-autosuggestions + zsh-syntax-highlighting
Fallback:       bash
```

### 6.2 Quake mode (F12)

```yaml
Trigger:     F12 (anywhere, even fullscreen apps)
Behavior:    Drop-down terminal from top (like Quake)
Config:      Foot server + footclient
Spawn:       werlist99-terminal

# app installed as: xdg-terminal-exec werlist99-terminal.desktop
# Override any app's terminal via env TERMINAL=foot
```

### 6.3 Profiles

```yaml
Default:       zsh + autocd + suggestions + git-prompt
Root:          red prompt warning
PowerShell:    pwsh (optional flatpak)
CMD-compat:    bash --posix
```

### 6.4 Foot themes

```ini
[colors]
foreground=#F5F5F5
background=#1E1E1E
regular0=#1E1E1E regular1=#E53935 regular2=#4CAF50 regular3=#F9A825
regular4=#1565C0 regular5=#AB47BC regular6=#00897B regular7=#DDD
bright0=#616161 bright1=#EF5350 bright2=#81C784 bright3=#FFB74D
bright4=#42A5F5 bright5=#CE93D8 bright6=#26A69A bright7=#FFFFFF
```

### 6.5 Integrations

```yaml
Clipboard:  foot integrates wl-clipboard (Ctrl+Shift+C/V)
Terminal-here:  from Thunar (F4)
SSH:        ssh from anywhere; keep passphrase in keyring
Dotfiles:   werlist99-dotfiles sync script (opt-in)
```

---

## 7. SETTINGS APP

### 7.1 Stack

```yaml
Toolkit:    Qt6 + QML (fast, light ~40 MB, modern)
Framework:  Qt QML pages + C++ action bridge ← Rust/zbus D-Bus daemon
Launch:     werlist99-settings
RTL:        Full Arabic right-to-left support
```

### 7.2 Pages (13) + Search

```
Aufbau (Navigation):
  Category list (left) → Pages (right)
  Search box (top) filters categories

Categories (13):
  🌐 Network      🔊 Sound        🎨 Personalization  ⚙️ System
  🔒 Privacy      🎮 Gaming       🗑️ Format           📱 Apps
  👤 Accounts     🌍 Lang/TZ      ♿ Accessibility    🔄 Update
  ℹ️ About
```

### 7.3 Architecture

```
┌─────────────────────────────────────────────┐
│  werlist99-settings (Qt6/QML GUI)           │
│  — qtwayland / xcb backend                  │
├─────────────────────────────────────────────┤
│  werlist99-bus (D-Bus service)              │
│  org.werlist99.Settings                     │
│  — reads/writes configs (yaml/json)         │
│  — systemctl / nft / grub / snapper calls   │
│  — auth via polkit                          │
├─────────────────────────────────────────────┤
│  Config files                               │
│  /etc/werlist99/*.conf + *.{json,yaml}      │
│  + /etc/nftables.conf, /etc/snapper/...     │
└─────────────────────────────────────────────┘
```

### 7.4 Page list (brief)

```yaml
Network:   Wi-Fi list+connect, Ethernet, VPN, Proxy, Data usage
Sound:     Output/Input devices, per-app volumes, effects
Personalization: Wallpaper, Theme, Accent, Layout, Buttons, Icons, Fonts
System:    Display/Scale/Refresh, Night light, Storage+Snapshots, Power, Multitasking
Privacy:   Firewall, AppArmor, Permissions, Background apps
Gaming:    Mode, Performance toggles, Overlay, Library
Format:    Password + warnings + how-to
Apps:      Installed, Default apps, Startup, Store settings
Accounts:  User, Password type, Others, Guest, Auto-login
Lang/TZ:   Display language, formats, keyboard layouts, date/Hijri
Access.:   Vision, Hearing, Keyboard
Update:    Check, Channel, Snapshots, Recovery, Firmware
About:     Version, specs, rename PC, licenses
```

---

## 8. DEFAULT APPS

### 8.1 Table

| Purpose | App (RAM idle) | Alternative |
|---------|----------------|-------------|
| File manager | Thunar (30 MB) | Nautilus |
| Settings | werlist99-settings (40 MB) | — |
| Terminal | foot / xfce4-terminal | — |
| Text editor | mousepad (20 MB) | VSCodium |
| Calculator | galculator (10 MB) | qalculate |
| Photos | ristretto (22 MB) | gThumb |
| Video | mpv/celluloid (35 MB) | VLC |
| Music | pragha (28 MB) | Amberol |
| Archive | xarchiver (15 MB) | file-roller |
| Screenshot | grim+slurp+swappy / flameshot | — |
| Browser | Firefox ESR | Falkon (Core) |
| Monitor | lxtask / btop | htop |

### 8.2 Browser hardening / kit (Firefox ESR)

```yaml
Preconfigured:
  - uBlock Origin preinstalled
  - VA-API hardware decode
  - No telemetry (MOZ_LEAK reporter off, telemetry off)
  - Startup: New Tab blank
  - Home: about:blank
  - Enhanced tracking protection: strict
autoConfig:  /etc/firefox-esr/policies.json (GPO-style)
```

### 8.3 App sources

```yaml
APT:        base + werlist99-repo
Flatpak:    optional (flathub filtered by app)
AppImage:   AppImageLauncher integration
Snap:       NOT shipped (opt-in via apt if desired)
```

---

## 9. DESIGN SYSTEM & POLISH

### 9.1 Branding

```yaml
Logo:     werlist99-logo.svg (vector master)
Sizes:    16/32/64/128/256/512 PNG (automated)
Favicon:  derived 32px
Colors:
  Primary:    #0078D4     (blue)
  Secondary:  #1E1E1E     (dark bg)
  Accent ALT: #0067C0     (W11), #007AFF (macOS)
  Text:       #F5F5F5, muted #A0A0A0
  Warn:       #F9A825, Danger #E53935, OK #4CAF50
Fonts:
  UI:        Inter (variable) + Noto Sans Arabic
  Mono:      JetBrains Mono (or Noto Sans Mono)
Radius:      12px windows, 14px panels, full-round buttons
Shadows:     Subtle ambient (0 8px 24px rgba(0,0,0,.25))
```

### 9.2 GTK theme (Werlist99)

```yaml
Couldn't-miss:  GTK3 + GTK4 + libadwaita overrides
Files:  themes/gtk/Werlist99/{gtk-3.0,gtk-4.0}/gtk.css
Sets:
  - Window round 12px, accent buttons
  - Notebook tabs rounded, hover states
  - GTK4: CSS-driven (gtk-4.0/gtk.css)
  - Dark variant as default (toggled by theme Auto)
```

### 9.3 Qt / Kvantum theme

```yaml
themes/qt/Werlist99.kvantum/
  Kvantum/Kvantum.kvconfig   (accent-driven)
  Kvantum/webcolors/…         (blue)
  Translucent menus, rounded translucent panels
```

### 9.4 Icon theme

```yaml
Base:      Papirus (installed)
Override:  werlist99-icons (delta over Papirus)
  - Start/logo, folder accents, custom tools
  - Installed at /usr/share/icons/Werlist99
Icon spec: hicolor-compatible
```

### 9.5 Cursor & sounds

```yaml
Cursor:   Nordzy-cursors (or werlist99-cursors)
Sounds:   Openbox-ish, subtle:
  - login, shutdown, error, notification (short, neutral)
```

### 9.6 Layout presets styling (FRAGMENT)

Applied live via `werlist99-layout set <name>`:

```bash
- hybrid    → waybar top+bottom, accent #0078D4
- windows11 → waybar bottom centered 48px, corners rounded
- macos     → waybar top 28px + dock (nwg-dock / wl-dock)
- minimal   → waybar top 24px, tiling, gaps 8
- gaming    → waybar top 28px autohide + MangoHud overlay
```

---

## 10. RELIABILITY & SECURITY

### 10.1 Snapshots (btrfs + snapper)

```yaml
Auto:      hourly (5), daily (7), before/after apt (keep 10 total)
Boot:      grub-btrfs → "Werlist99 OS (previous snapshot)" enter
Manual:    werlist99 snapshot now "label"
Settings:  GUI → System → Storage → Snapshots (list + Restore)
```

### 10.2 Boot recovery

```yaml
Runtime strategy:
  1. Normal boot → if crash logged, suggest snapshot
  2. grub-btrfs list in GRUB menu

Service:   werlist99-bootguard
  - Detect 2 consecutive failed boots
  - At boot: prompt "Boot from last good snapshot? [y/N]"
  - Clean mode: rollback automatically? NO (always confirm)
```

### 10.3 Security stack

```yaml
Firewall:  nftables (deny-in, allow-established+out)
GUI:       firewalld + gufw (optional, in repo)
AppArmor:  enforce (browser, download dirs) + aa-enforce profiles
Encryption: LUKS2 (optional, installer)
TPM2:      auto-unlock when LUKS + TPM (systemd-cryptenroll)
Secure Boot: optional (user)
Passwords:
  Login   (numeric/letters/mixed, must differ from default `1234`?)
  Format  (`1234` default, confirm `<pass>a`)
  Sudo    (same-as-login default, separate option)
```

### 10.4 Anti-crash UX

```yaml
Systemd `DumpCore=no` small cores.
earlyoom avoids core services.
App crash dialog:
  - "App crashed" → [Restart] [Details] (no telemetry, no send)
  - Uses journalctl snippet for "Details".
```

---

## 11. PERSONAL-USE SPECIFICS

### 11.1 One-user assumption

```yaml
Auto-login as werlist99 (optional, but default)
Sudo:  passwordless? default NO, keep password to reduce foot-gun.
Rest:  no guest session, no extra users by default.
```

### 11.2 Format Mode (recap + safety)

```yaml
Access:  GRUB entry → systemd.unit=werlist99-format.service
Password: /etc/werlist99/format.pass (600), default 1234
Confirm:  pass + "a"
Action:   restore snapshot 1, wipe /home, re-create user, clean apt, reboot
```

### 11.3 Daily rituals (scripts)

```yaml
werlist99 update   → apt update + upgrade + flatpak; snapshot name "u-YYYYMMDD"
werlist99 snapshot → snapper create "manual"
werlist99 clean    → apt autoremove, journal vacuum, cache cleanup
werlist99 backup   → btrfs send|receive to $BACKUP_DIR
```

### 11.4 Background apps (recap levels)

```yaml
Auto  → rules on battery / AC / gaming / idle-15
Manual→ werlist99-bg list|suspend|resume|kill
Whitelist: systemd, dbus-broker, labwc, pipewire, wireplumber, NetworkManager
Blacklist: baloo, tracker, zeitgeist, evolution-data-server
```

---

## 12. DE-BRANDING

### 12.1 What gets de-branded

```yaml
Linux logos in boot & UI:
  - GRUB → "Werlist99" only
  - Plymouth → logo only (no Tux)
  - neofetch/terminal → custom ascii
  - Browser new-tab → blank, no mozilla page
  - "Debian" in Update → kept visible (useful) OR hidden (clean), user choice
```

### 12.2 Implementation

```bash
# scripts/werlist99-debrand
#  1. Replace plymouth theme
#  2. Replace grub theme text
#  3. Set firefox policies (about:blank home/newtab)
#  4. Custom motd with welcome + shortcuts
#  5. Replace /etc/os-release BEAUTIFUL_NAME → "Werlist99 OS" (keep PRETTY_NAME Debian? user choice)
```

### 12.3 Terminal banner

```
 _       ____  ____  ____  ____   ___
| |     |  _ \|  _ \|  _ \|  _ \ / _ \
| |___  | |_) | |_) | |_) | |_) | | | |
|_____| |  __/|  __/|  __/|  _ <| |_| |
         |_|   |_|   |_|   |_| \_\\___/
    Werlist99 OS 1.0 "Atlas" — Debian 12
```

---

## 13. PERFORMANCE ENGINEERING

### 13.1 Process & memory (budget table)

```yaml
Component            RAM idle      CPU idle
  labwc (Wayland)      15 MB        0.1%
  waybar               25 MB       0 (events)
  pipewire+wp          12 MB        0
  systemd stack        80 MB        0.2%
  dbus-broker          4 MB         0
  earlyoom             4 MB         0
  journald             8 MB         0
  misc/other           19 MB        0.2
  -------------------------------
  TOTAL (Wayland)     ~167 MB     <0.5%
  + buffers/cache     ~50-80 MB
  Realistic desktop   ~220-250 MB
```

### 13.2 Anti-polling rules (rules of order)

```yaml
1. No while-true polling in UI daemons (events only)
2. Monitoring service sleeps ≥5s (games detector)
3. Waybar modules: all D-Bus/event-driven
4. Widgets: no per-second timers (only clock 60s)
5. System monitor opens on demand only
```

### 13.3 Disk / boot optimization

```yaml
- noatime everywhere
- journald limit 100M
- apt auto-clean, no-doc
- /tmp tmpfs
- pm-utils initramfs gzip→zstd? (kernel dep; keep gzip default)
- systemd-analyze critical chain tracked in CI
```

### 13.4 GPU fallback path

```yaml
- Mesa (amd64) present always
- llvmpipe on old GPUs → Recommend X11 fallback session (lower GL overhead)
- Enable `--enable-features=VaapiVideoDecoder` only if GPU present
- No NVIDIA driver on ISO (user adds from repo if needed)
```

### 13.5 CI budget enforcement

```yaml
# tests/resource-test.sh exits non-zero on exceed
Desktop: ram≤500 MB, cpu≤1%, boot≤20s
Core:    ram≤350 MB, cpu≤1%
Run on:  qemu-test-with-install (GitHub Actions, weekly)
```

---

## 14. DELIVERABLES

### 14.1 Repo layout (V2)

```
zougar99/werlist99-os/
├── README.md (AR/EN/FR)
├── LICENSE (GPL-3.0)
├── CHANGELOG.md
├── docs/
│   ├── spec-v2-part1.md        (0-4)
│   ├── spec-v2-part2.md        (5-15)  ← you are here
│   ├── installation.md, layout-presets.md, gaming-mode.md,
│   ├── format-mode.md, passwords.md, settings-reference.md
│   └── de-branding.md, performance.md, welcome-app.md
├── build/debian-live-config/   (live-build, build.sh)
├── packages/                   (werlist99-{base,desktop,core,technician}.deb)
├── scripts/
│   ├── werlist99               (main CLI)
│   ├── werlist99-layout        (presets)
│   ├── werlist99-mode          (gaming)
│   ├── werlist99-bg            (background apps)
│   ├── werlist99-password      (passwords)
│   ├── werlist99-format        (format mode)
│   ├── werlist99-gaming-monitor
│   ├── werlist99-repo-build    (local repo)
│   ├── werlist99-debrand
│   ├── werlist99-snapshot      (snapshot helper)
│   ├── werlist99-bootguard     (failed-boot detection)
│   ├── werlist99-welcome       (first login)
│   └── werlist99-dotfiles      (opt-in sync)
├── configs/                    (labwc, waybar, calamares, foot, thunar, ...)
├── themes/                     (gtk, qt/kvantum, icons, plymouth, grub)
├── tests/                      (qemu, resource, ci)
└── artwork/                    (source SVG/PNG + scripts)
```

### 14.2 Checklist (per normal spec §14.1 & 15)

```
✅ build/ (src + build.sh)
✅ package lists (desktop/core/technician)
✅ configs/  (all shell pieces pre-wired)
✅ scripts/  (full CLI suite above)
✅ themes/   (gtk/qt/icons/plymouth placeholders + colors)
✅ docs/     (all guides)
✅ tests/    (qemu + resource) (+ CI)
✅ artwork/  (logo.svg master + generated set script)
⚠️  packages/werlist99-settings (GUI scaffold; QML pages growing)
```

### 14.3 Next actions (12-month → 9-month)

```yaml
M1-2  Base system + live-build + budgets
M3-4  Desktop shell (labwc+waybar+layouts)
M5-6  Core features (gaming, format, bg-apps, passwords)
M7-8  Settings App (Qt6/QML, 13 pages, backend bus)
M9    Installer polish + welcome app + de-branding
M10   Editions (desktop/core/technician) + QEMU CI
M11   Release 1.0 "Atlas"
```

---

## 15. EXTRA FEATURES (15 IDEAS)

Ranked by value for a personal system:

1. **🎮 Gaming Mode** — auto-detect + manual (DONE, S6)
2. **🗑️ Format Mode** — instant wipe & restore (DONE, S5)
3. **🖥️ Snapshots/Rollback** — btrfs + grub-btrfs + settings GUI
4. **🎨 Layout presets** — 5 switchable skins (DONE, S4)
5. **💡 Night Light w/ schedule** — red-shift auto by sunset
6. **🔋 Battery care** — charge limit (when battery supports), slow-charge night
7. **📥 App migration tool** — import Windows files/bookmarks
8. **👁️ Private browsing session** — one-click incognito Firefox (memory-isolated profile)
9. **📋 Clipboard history** — short-lived (wl-clipboard + cliphist), opt-in
10. **⌨️ Combo shortcuts** — Win+1..9 launch pinned apps; Win+W workspace grid
11. **🎯 Snapping helpers** — Win+Left/Right/Up quarters; F11 fullscreen
12. **🧹 Auto-clean** — weekly: journal vacuum, apt clean, ~/.cache trim
13. **🌙 Do Not Disturb** — mute all notifications until toggle off
14. **🛡️ Firewall presets** — "Home / Public / Strict" one-click profiles
15. **🚀 Quake terminal** — F12 dropdown everywhere (DONE, S6)

---

*(End of Werlist99 OS V2 spec, sections 5-15.)*