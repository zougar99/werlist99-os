# Werlist99 OS — Idea Backlog

> Curated ideas for future development. Each item: what it is, why it
> matters, and rough effort (S = a day or less, M = a week, L = longer).
> Pick freely — the roadmap in [ROADMAP.md](ROADMAP.md) is the committed
> plan; this is the wider menu.

---

## 1. Desktop experience

| # | Idea | What / why | Effort |
|---|------|-----------|--------|
| 1 | ✅ **Welcome GUI** | First-run tour app (Qt/QML): theme, layout preview, personality, window buttons — the planned P0 | M |
| 2 | ✅ **Quick Settings panel** | Waybar popup with WiFi / Bluetooth / DND / volume / brightness sliders (currently `werlist99-control-center` opens the full Settings app) | M |
| 3 | **Widgets dashboard** | Slide-over panel: calendar, weather, system monitor, sticky notes (macOS Notification Center style) | L |
| 4 | **Window snapping quarters** | Win+arrows → half/quarter tiling with animated preview (FancyZones-like) | S |
| 5 | ✅ **Win+1..9 pinned launchers** | Launch pinned taskbar apps by number | S |
| 6 | ✅ **Global shortcuts cheat-sheet** | Hold Win (or F1) → overlay with all keybindings | S |
| 7 | **Dynamic wallpapers** | Day/night wallpaper pairs switching by sunset time (pairs with auto-night) | S |
| 8 | **Real dock (macOS layout)** | nwg-dock wrapped + branded for the macOS preset | M |
| 9 | **Exposé / window overview** | True grid overview (like GNOME) replacing the rofi fallback | L |
| 10 | ✅ **Screen recorder** | One shortcut: wf-recorder region capture + tray indicator | S |
| 11 | **Color picker** | Win+Shift+C → pick any pixel, copy hex/rgb to clipboard | S |
| 12 | **Emoji + GIF picker** | Standalone rofi emoji browser (search plugin already exists) | S |

## 2. System & reliability

| # | Idea | What / why | Effort |
|---|------|-----------|--------|
| 13 | ✅ **AUR layer** | `werlist99 aur setup` bootstraps yay/paru + curated optional AUR list (grub-btrfs, rofi-wayland, ananicy-cpp) | M |
| 14 | **Kernel manager** | `werlist99 kernel` + Settings page: switch linux / linux-zen / linux-rt with one click | M |
| 15 | **Driver manager** | Detect GPU/WiFi hardware, suggest NVIDIA/mesa/firmware packages (like ubuntu-drivers) | M |
| 16 | **`werlist99 doctor --fix`** | Auto-repair mode: failed units, broken mirrors, disk pressure, orphan packages | M |
| 17 | ✅ **Smart mirrors** | reflector integration: rank fastest Arch mirrors weekly | S |
| 18 | **A/B snapshot boot** | grub-btrfs entries + "boot into snapshot" from GRUB (recovery UX like Android) | M |
| 19 | **Secure Boot helper** | `werlist99 secureboot` — sbctl key enrollment wizard | M |
| 20 | **Benchmark suite** | `werlist99 bench` — CPU/RAM/disk scores, stored per release, regression tracking | M |
| 21 | ✅ **Power profiles** | power-saver / balanced / performance modes (tlp + CPU governor), battery-aware | S |
| 22 | **TUI recovery shell** | If the desktop fails to start, a friendly curses menu (snapshot rollback, driver fallback, terminal) | L |

## 3. Branded apps (open-source cores, Werlist99 UI)

| # | Idea | What / why | Effort |
|---|------|-----------|--------|
| 23 | ✅ **Werlist99 Store** | Unified app browser: pacman + Flatpak + AUR search, one-click install (biggest user-facing win) | L |
| 24 | **System Monitor GUI** | Qt front-end over btop/psutil: CPU, RAM, network, per-app kill | M |
| 25 | **Notes** | Minimal markdown notes app with sync folder (pairs with dotfiles) | M |
| 26 | **Screenshot studio** | grim+slurp+swappy polish: annotate, blur, share to clipboard in one flow | S |
| 27 | **Fonts manager** | Install/preview fonts, Arabic + Latin packs, per-app font override | M |
| 28 | **Backup GUI** | Front-end for `werlist99 vault` (borg): schedule, restore browser, storage gauge | M |

## 4. AI & smart features

| # | Idea | What / why | Effort |
|---|------|-----------|--------|
| 29 | ✅ **AI in Smart Search** | `ask:` prefix in the search bar → ollama answer inline (local, offline) | S |
| 30 | **Natural-language settings** | "make it darker / switch to gaming mode" → applied via ollama tool calls | M |
| 31 | **Smart summaries** | Summarize clipboard article / PDF in the private assistant | M |

## 5. Gaming

| # | Idea | What / why | Effort |
|---|------|-----------|--------|
| 32 | **MangoHud overlay toggle** | FPS/CPU/RAM overlay switch inside Gaming Mode | S |
| 33 | **Game library** | Unified launcher view (Steam + Lutris + itch) in one rofi/GUI page | L |
| 34 | **Wine/Proton prefix manager** | Per-game prefix create/clean/snapshot | L |
| 35 | **Game Mode rules editor** | GUI for gaming-mode.conf (whitelist, governor, kill list) | S |

## 6. Privacy & security

| # | Idea | What / why | Effort |
|---|------|-----------|--------|
| 36 | **Mic/cam indicators** | Waybar dot + notification when an app accesses mic/camera/clipboard | M |
| 37 | **Per-app network control** | Extend firewall presets: block internet per app (nftables owner match) | M |
| 38 | ✅ **Secure delete** | "Shred" right-click action in Thunar + trash auto-shred policy | S |
| 39 | **Encrypted vault GUI** | gocryptfs folder: mount/unlock from the tray, auto-lock on idle | M |
| 40 | **Privacy report** | Weekly summary: blocked trackers, firewall hits, app sandbox usage | M |

## 7. Ecosystem & open-source presence

| # | Idea | What / why | Effort |
|---|------|-----------|--------|
| 41 | **Website + docs site** | GitHub Pages: landing page + rendered docs (mkdocs) | M |
| 42 | ✅ **Release automation** | GH Actions: build + sign ISO on tag, publish GitHub Release with checksums | M |
| 43 | **GPG-signed ISOs + repo** | Sign artifacts with the project key; publish the public key | S |
| 44 | **AUR submission** | Publish `werlist99-settings` + `werlist99-base` to the AUR | S |
| 45 | **Translation platform** | Weblate/Crowdin for the Settings app + docs (English base today) | M |
| 46 | **Distro listing** | DistroWatch / LinuxLinks once ISOs are downloadable | S |
| 47 | **Community demos** | Screenshot gallery + short demo GIFs for the README | S |

---

## Suggested next picks (my top 5)

1. **Welcome GUI** (idea 1) — finishes the first-run experience (roadmap P0).
2. **Werlist99 Store** (idea 23) — the single most useful branded app.
3. **Quick Settings panel** (idea 2) — makes the desktop feel complete.
4. **AUR layer** (idea 13) — unlocks the whole Arch ecosystem safely.
5. **Release automation** (idea 42) — turns the project into a real distro.

Working agreement (same as ROADMAP): every shipped feature brings
script + config + router route + CI entry + unit test + docs line.

---

## 2026-12 Review — what to ADD next, what to TRIM, and the honest roadmap

### TRIM / FIX first (honesty pass)
> **Verified 2026-12:** the "fake features" (social --post/--sync,
> ai-model --set, 42 services, GPU profile, secure-boot keygen) **do not
> exist in the codebase** — only as ideas in this backlog. Nothing to
> remove there. The real removal (kdeconnect phone wrapper) and the real
> bug (calamares modules missing from the ISO) are handled in V4.6.
1. **Fake features that pretend to work** — `werlist99 social --post/--sync`,
   `werlist99 ai-model --set` (writes a name but `ai` is just web search),
   and the System catalog's "42 services / GPU profile / secure-boot keygen"
   print success without real work. Rule: **implement it for real, or move
   it to this backlog as planned — never fake success.**
2. **Two copies of Calamares branding** (`configs/calamares/` vs
   `build/archiso/airootfs/etc/calamares/`) — add a CI check that they are
   identical so they cannot drift.
3. **Several update entry points** (`werlist99-update`, `werlist99-update-check`,
   `store update`, pacman hooks) — document ONE blessed path in the docs.
4. `werlist99-layout` JSON-generation fallback emits configs that break
   custom layouts — keep it but print a clear warning pointing at full
   theme dirs.

### ADD — priority order
**P0 — make it real (biggest gap today: nobody can build the ISO):**
1. **ISO build in CI** — GitHub Actions running `archiso` on ubuntu runner
   (docker archlinux) → uploads `werlist99-os-*.iso` + SHA256 as release
   artifacts. Turns the repo from "scripts" into an actual OS.
2. **Arch container smoke tests** — run `werlist99 --help` and the CLI
   suite inside a real `archlinux:latest` container (unit tests currently
   run on Ubuntu bash).

**P1 — polish what exists:**
3. **Desktop theme** — polish the remaining layout presets and their GTK/Qt integration.
4. **`werlist99-brand`** — one command to rebrand any cloned upstream tool
   (names, logos, about strings, desktop files) — the companion of
   `werlist99 toolbox develop`.
5. **Visual regression** — headless sway + grim screenshots per layout in
   CI, so layout changes are reviewable as images.

**P2 — new value:**
6. Toolbox categories `ai` (Ollama, llama.cpp, Open WebUI, LocalAI,
   stable-diffusion-webui) and `gaming` (Lutris, Heroic, MangoHud,
   gamescope, ProtonUp-Qt) — same license + source format.
7. **SBOM + signed releases** (GPG) + reproducible-build notes.
8. `werlist99 docs` — offline docs browser (rofi) for /usr/share/doc/werlist99.
9. Calamares config validation in CI (dry-run module check).

### Verdict
Do NOT widen the surface more this milestone. Next milestone = **"a real,
buildable ISO" (P0)**, then polish the remaining desktop themes (P1). The project
is feature-wide; it now needs depth: every shipped feature must actually
do what it says.

---

## 8. Additional whole-OS ideas — 2026-12-15

> Ideas #48–55 remain candidates; #56–63 now have CLI-first implementations
> documented below. Prioritize reliability, privacy, and accessibility before
> widening the product surface further.

| # | Idea | What / why | Effort |
|---|------|-----------|--------|
| 48 | **Multi-monitor profiles** | Save display arrangement, scale, workspace placement, and preferred layout for desk/dock setups; restore when displays reconnect | M |
| 49 | **Network repair wizard** | Diagnose Wi-Fi association, DHCP, gateway, DNS, and captive-portal failures in order; explain findings and offer reversible fixes only after confirmation | M |
| 50 | **Hardware readiness report** | Summarize GPU, Wi-Fi, audio, firmware, suspend, and kernel support for troubleshooting; keep it local by default and redact identifiers before export | M |
| 51 | **Update safety assistant** | Before a system upgrade, check mirror health and free space, create a Btrfs snapshot when available, show the rollback path, and report what changed | M |
| 52 | **Storage cleanup preview** | Estimate space used by package cache, logs, and old snapshots; preview reclaimable space and require explicit confirmation—never remove personal files automatically | M |
| 53 | **Package trust cards** | In the Store, distinguish official repositories, Flatpak, and AUR; show signature/source, maintainer, update age, and risk notes before install | M |
| 54 | **Ephemeral guest session** | Offer a temporary desktop account whose session data is discarded at logout, suited to shared or demonstration machines | M |
| 55 | **Accessibility profiles** | Apply tested, reversible presets for text size, contrast, reduced motion, keyboard focus, and pointer visibility; verify that settings work across the desktop, not only QML | M |

---

## 9. More practical whole-OS ideas — 2026-12-15

> These ideas extend the existing privacy-first desktop without adding cloud
> accounts or silently changing system settings. Initial CLI implementations
> are available in [system-tools.md](system-tools.md); a full Settings GUI for
> them and real-device end-to-end validation remain future work.

| # | Idea | What / why | Effort |
|---|------|-----------|--------|
| 56 | ✅ **Autostart manager** | Inspect desktop entries and user systemd services; reversible user-scoped enable/disable controls | M |
| 57 | ✅ **Disk health monitor** | Read local SMART health, temperature, wear, and error counters; warn on concerning values without uploading device details | M |
| 58 | ✅ **Private local file drop** | One-time LAN link, recipient click-to-download, optional GPG encryption; no account or cloud relay | L |
| 59 | ✅ **Printer & scanner helper** | Discover CUPS/SANE devices, add driverless IPP/IPPS printers, and queue a test page | M |
| 60 | ✅ **Pacman transaction history** | Show package changes, same-day Snapper entries when accessible, and a manual recovery guide—no automatic downgrade | M |
| 61 | ✅ **USB privacy controls** | List/watch removable media, safe eject via UDisks, and control Thunar auto-mount settings for this user | M |
| 62 | ✅ **Opt-in session restore** | Restore only user-selected desktop app IDs at login; no window titles or document paths are stored | M |
| 63 | ✅ **Audio device profiles** | List PipeWire nodes and select a default output/input via WirePlumber | M |
