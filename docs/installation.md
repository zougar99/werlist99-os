# Installation

## Requirements
- 2 GB RAM minimum (Core) / 4 GB recommended (Desktop)
- SSD recommended (boot < 20s); HDD works (reduce unnecessary writes)
- UEFI firmware (BIOS fallback supported)
- Technician edition boots from USB for repair (no install needed)

## Edition detection (automatic in live session)
- RAM < 3 GB → suggests **Core** edition
- Old GPU → suggests X11 fallback session
- SSD detected → TRIM enabled automatically

## Steps (6)
1. **Welcome** — choose language (العربية / English / Français)
2. **Keyboard** — Arabic / French AZERTY / English QWERTY (test box)
3. **Disk** — Erase disk / Alongside Windows / Manual
   - optional: `[x] Encrypt disk` (LUKS2)
   - Filesystem: **Btrfs** (default) or Ext4
   - Btrfs subvolumes: `@` /, `@home`, `@snapshots`, `@log`, `@cache`
4. **User** — username, password type (numbers/letters/mixed),
   Format password (optional), `[x] Auto-login`, `[x] Same password for sudo`
5. **Summary** — review choices
6. **Install** — slideshow + progress bar (~15 min)

## Windows Migration Assistant
If a Windows partition is detected, the installer offers to copy your
Documents/Pictures/Downloads/Desktop/Music/Videos to `/home/werlist99/`.
Browser bookmarks (Chrome/Edge → Firefox) are converted automatically.

## Password Types

| Password | Purpose | Default |
|----------|---------|---------|
| Login    | Account (numbers/letters/mixed) | set during install |
| Format   | Wipe everything via GRUB | `1234`, confirm `1234a` |
| Sudo     | Admin elevation | same as login |

## Format Mode
Reboot → hold **Shift** during GRUB → "Format & Reset Werlist99" → enter format password → confirm.
Cleans `/home`, recreates `werlist99` user, restores first-install snapshot, reboots.
See [Format Mode](format-mode.md) for details.