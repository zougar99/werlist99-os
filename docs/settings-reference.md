# Settings reference

The Qt6/QML app is launched with `werlist99 settings gui` or
`werlist99-settings-gui` (Desktop edition). The command `werlist99 settings`
without `gui` remains the key/value CLI interface.

The app now uses a macOS-inspired System Settings layout: a searchable sidebar,
back/forward navigation, rounded controls and cards, and matching Light/Dark
palettes. Light/Dark/Auto is saved as the per-user `theme.dark` preference.
The palette applies to Werlist99 Settings; GTK and other Qt applications still
use their own appearance tools.

Working GUI actions include live layout changes, system information and health
checks, a read-only privacy report, Do Not Disturb, read-only Gaming Mode
status, installed-app listing, and launchers for available Network, Sound,
Display and keyboard tools. The Open-Source Tools page reads the Settings
entries from the packaged toolbox catalog, displays package/license/source
metadata, and offers safe open, source, and source-development actions.
Format, account, broad desktop-theme integration, accessibility backends,
firewall administration and system updates remain limited until their
backends and privilege flows are complete; inactive controls are not presented
as working settings.

The sidebar contains these 14 categories:

1. **Network** — Wi-Fi, Ethernet, VPN and proxy connection editor
2. **Sound** — output/input devices, volume and application mixer
3. **Appearance** — Settings Light/Dark/Auto palette and desktop layout presets
4. **System** — device information, health check, connected-output inventory
   (`werlist99 display list`) and the open-source `wdisplays` arranger; `kanshi`
   is available for persistent output profiles
5. **Privacy & Security** — read-only privacy report and Do Not Disturb
6. **Gaming Mode** — read-only Gaming Mode status
7. **Format Mode** — destructive-operation warnings and usage guidance
8. **Apps** — installed application listing
9. **Accounts** — guidance for system-managed users and passwords
10. **Time & Language** — input-method settings launcher and guidance
11. **Accessibility** — accessible shell controls and status of unfinished backends
12. **Update & Recovery** — one-shot update check and health check
13. **Open-Source Tools** — 20 catalog entries with license, package, upstream
    source, launch availability and a developer action
14. **About** — Werlist99 and system information

The shell follows the system text direction, mirrors its sidebar and content
layout for RTL locales, provides keyboard navigation and focus indication, and
uses accessible names on its search and navigation controls. QML strings use
`qsTr()` to support translation. Arabic RTL layout is supported; a complete
Arabic translation catalog is not yet shipped.

## Open-source Settings modules

The GUI discovers external QML modules at startup and when **Open-Source
Tools → Refresh** is used. Search paths, from system to user override, are:

- `/usr/share/werlist99/settings/modules/<module-id>/`
- `/usr/local/share/werlist99/settings/modules/<module-id>/`
- `$XDG_DATA_HOME/werlist99/settings/modules/<module-id>/` (default:
  `~/.local/share/werlist99/settings/modules/<module-id>/`)

A module contains `manifest.json` and a QML `Page` or `Item` entrypoint. Minimal
manifest:

```json
{
  "id": "display-tweaks",
  "name": "Display Tweaks",
  "category": "Extensions",
  "version": "0.1.0",
  "description": "User display preferences",
  "license": "GPL-3.0-only",
  "source": "https://example.org/your-module",
  "entrypoint": "Main.qml"
}
```

Create and check one with the bundled open-source starter:

```bash
werlist99-settings-module create display-tweaks "Display Tweaks"
werlist99-settings-module validate \
  "$HOME/.local/share/werlist99/settings/modules/display-tweaks"
```

Edit its `Main.qml`, then refresh the module list in Settings. The template is
installed at `/usr/share/werlist99/settings/module-template/` and is also
tracked at `packages/werlist99-settings/module-template/`. `settingsTheme`
provides palette colors and `systemActions` provides the existing app actions.
New CLI actions must be explicitly added to the safe allow-list in
`packages/werlist99-settings/src/systemactions.cpp`; calls are passed as argv
without a shell. Root changes are not exposed through this API.

**Trust boundary:** a QML module executes inside the Settings process as the
signed-in user; it is not a sandbox. Install only modules whose source you
trust. Modules must declare a license; publish their source URL and retain
upstream notices when redistributing them.

## Open-source tools and packages

The Settings catalog is sourced from
`build/archiso/airootfs/etc/werlist99/toolbox.conf` and is bundled as a
fallback in the app. Each entry carries its upstream source URL and license.
Launchers are fixed allow-listed executable names; tools not installed on the
system are marked unavailable. Open-source catalog packages can be installed
from the CLI with `werlist99 toolbox install <name>`; the GUI does not attempt
privileged package installation. See [settings-tools.md](settings-tools.md) for
the complete catalog and development notes.

## CLI backend

The GUI's C++ bridge starts the `werlist99` router with `QProcess` arguments
(no shell). Only an explicit allow-list is callable from QML. The bridge reads
module manifests but rejects invalid IDs, missing licenses, unsafe entrypoint
paths and non-QML entrypoints. User preference writes are limited to known
keys; root-scoped work is not performed by the Settings process. The same
actions remain available from the CLI: `werlist99 layout`, `werlist99 mode`,
`werlist99 dnd`, `werlist99 privacy`, `werlist99 display list`,
`werlist99 toolbox`, `werlist99 settings`, and `werlist99 settings-module`.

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

Common keys: `display.scale`, `theme.accent`, `theme.dark` (`auto`, `true`, or
`false`), `nightmode.{enabled,start,end}`,
`gaming.{governor,kill_background,autodetect}`, `bg.mode`,
`childmode.enabled`, `screentime.daily_limit`, `vault.repo`, `clipboard.keep`,
`privacy.paranoid`, `update.auto`.

### Feature settings

`werlist99 focus|child|night|screentime|clipboard|bandwidth|vault` each read
their own config in `/etc/werlist99/` (see `docs/features-15.md`).
