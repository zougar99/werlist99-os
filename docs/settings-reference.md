# Settings reference

Qt6/QML app, launched via `werlist99-settings`. All 13 categories:

1. **🌐 Network & Internet** — Wi-Fi, Ethernet, VPN, Proxy, Airplane Mode,
   Data Usage
2. **🔊 Sound** — output/input devices, volume, per-app volumes, effects
3. **🎨 Personalization** — wallpaper, theme (Light/Dark/Auto), accent color,
   layout preset, window buttons, icons, fonts, lock screen, sounds
4. **⚙️ System** — display/resolution/scale/refresh, night light, storage &
   snapshots (Restore), power & battery, multitasking
5. **🔒 Privacy & Security** — firewall (nftables), AppArmor, permissions
   (camera/mic/location/files), background apps
6. **🎮 Gaming Mode** — auto/manual/off, performance toggles, overlay
   position, game library
7. **🗑️ Format Mode** — warnings, format password, usage instructions
8. **📱 Apps** — installed apps, default apps, startup apps, store settings
9. **👤 Accounts** — username, avatar, password type, change password,
   other users, guest session, auto-login
10. **🌍 Time & Language** — display language, region formats, keyboard
    layouts (Win+Space), date/time, Hijri date
11. **♿ Accessibility** — high contrast, large text, screen reader, color
    filters, hearing, sticky/slow/bounce keys, on-screen keyboard
12. **🔄 Update & Recovery** — check for updates, channel (stable/rolling),
    snapshots, Reset this PC, firmware
13. **ℹ️ About** — OS version, device, specs, rename PC, licenses

## CLI backend
Every setting maps to a CLI action:
`werlist99-layout`, `werlist99-mode`, `werlist99-bg`,
`werlist99-password`, `werlist99-settings`.

### werlist99 settings (key=value store)

Backing store (precedence low → high):

| File | Scope |
|------|-------|
| `/usr/share/werlist99/settings.defaults` | read-only defaults |
| `/etc/werlist99/settings.conf` | system (sudo writes) |
| `~/.config/werlist99/settings.conf` | user override (wins) |

Commands (add `--user` before the command to write the user file):

```bash
werlist99 settings get <key>          # value or exit 1
werlist99 settings set <key> <value>
werlist99 settings list               # merged key=value
werlist99 settings reset <key>        # drop override
werlist99 settings export <file>
werlist99 settings import <file>
```

Common keys: `display.scale`, `theme.accent`, `theme.dark`,
`nightmode.{enabled,start,end}`, `gaming.{governor,kill_background,autodetect}`,
`bg.mode`, `childmode.enabled`, `screentime.daily_limit`, `vault.repo`,
`clipboard.keep`, `privacy.paranoid`, `update.auto`.

### Feature settings
`werlist99 focus|child|night|screentime|clipboard|bandwidth|vault` each
read their own config in `/etc/werlist99/` (see `docs/features-15.md`).