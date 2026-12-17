# Settings Tools — open source, for developing your own

All **20 settings-related open-source tools** in Werlist99, with their
source code, ready to be developed **your way** ("3la 7sabin nta"): clone
the upstream, keep the license, rebrand it Werlist99, ship it inside the
project.

The Werlist99 settings stack itself is already **GPL-3.0** with full
source in this repo. The **Open-Source Tools** page in the Settings GUI is
backed by the same `toolbox.conf` catalog: it shows package/license/source,
opens an installed GUI tool through fixed executable allow-lists, prints
upstream details, and can clone trusted catalog entries for development.
Package installation stays in the explicit CLI flow (`werlist99 toolbox
install`) rather than requesting privilege from the Settings process.

## Extend the Settings GUI with QML modules

External modules are loaded from the user or system module directories and
appear as sidebar pages after a refresh. The starter workflow is:

```bash
werlist99-settings-module create display-tweaks "Display Tweaks"
werlist99-settings-module validate \
  "$HOME/.local/share/werlist99/settings/modules/display-tweaks"
# Edit Main.qml, then choose Open-Source Tools → Refresh in Settings.
```

The user module path is `~/.local/share/werlist99/settings/modules/`; system
modules may be installed under `/usr/share/werlist99/settings/modules/`.
The starter source and manifest are in
`packages/werlist99-settings/module-template/` and the packaged copy is
`/usr/share/werlist99/settings/module-template/`. Each module has a
`manifest.json` with an ID, name, version, category, declared license
(prefer an SPDX identifier), optional HTTPS source URL and QML entrypoint. The
`settingsTheme` and `systemActions` QML context objects are
available to modules. See [settings-reference.md](settings-reference.md) for
the manifest schema and trust boundary.

Modules run in-process with the signed-in user's permissions; this is not a
QML sandbox. Keep modules open source, declare their license and source URL,
and review code before loading. The bridge accepts only explicitly
allow-listed CLI actions and never invokes a shell; adding a new action
requires a code review and change to `systemactions.cpp`.

| Component | Source (this repo) | What it does |
|-----------|--------------------|--------------|
| `werlist99-settings` | `scripts/werlist99-settings` | CLI key/value preference store; the Qt6/QML GUI is `werlist99-settings-gui` |
| `werlist99-quicksettings` | `scripts/werlist99-quicksettings` | Quick Controls panel (zenity GUI + toggles) |
| `werlist99-layout` | `scripts/werlist99-layout` | Desktop layout themes (hybrid, windows11, macos, minimal, gaming) |
| `configs/layouts/` | `configs/layouts/` | Full waybar theme sources per layout |
| `toolbox.conf` | `build/archiso/airootfs/etc/werlist99/toolbox.conf` | This catalog (single source of truth) |

## Develop any tool your way — 6 steps

```bash
werlist99 toolbox develop <name>     # 1. clone upstream source -> ~/werlist99-dev/<tool>
cd ~/werlist99-dev/<tool>            # 2. keep the upstream LICENSE (open source: respect it)
grep -ri '<upstream-name>' .         # 3. rebrand: replace upstream names with Werlist99
# 4. build it: meson / cmake / make / qmake (see the tool's README)
# 5. package it: follow the PKGBUILD pattern in packages/
# 6. ship it: add your version to toolbox.conf with your source URL
```

`WERLIST99_DEV_DIR` overrides the clone target directory. Every clone is
plain git — commit your changes to your own fork and iterate.

## The catalog (settings category)

Category | Tool | Package | License | Source code
---------|------|---------|---------|------------

settings | **GNOME Control Center** | `gnome-control-center` | GPL-3.0 | [repo](https://gitlab.gnome.org/GNOME/gnome-control-center)
settings | **KDE System Settings** | `systemsettings` | GPL-2.0 | [repo](https://invent.kde.org/plasma/systemsettings)
settings | **LXQt Config** | `lxqt-config` | LGPL-2.1 | [repo](https://github.com/lxqt/lxqt-config)
settings | **nwg-look** | `nwg-look (AUR)` | GPL-3.0 | [repo](https://github.com/nwg-piotr/nwg-look)
settings | **LXAppearance** | `lxappearance` | GPL-2.0 | [repo](https://github.com/lxde/lxappearance)
settings | **qt5ct** | `qt5ct` | BSD-2-Clause | [repo](https://github.com/trialuser02/qt5ct)
settings | **qt6ct** | `qt6ct` | BSD-2-Clause | [repo](https://github.com/trialuser02/qt6ct)
settings | **Kvantum** | `kvantum (AUR)` | GPL-3.0 | [repo](https://github.com/tsujan/Kvantum)
settings | **dconf Editor** | `dconf-editor` | GPL-3.0 | [repo](https://gitlab.gnome.org/GNOME/dconf-editor)
settings | **Pavucontrol** | `pavucontrol` | GPL-2.0 | [repo](https://gitlab.freedesktop.org/pulseaudio/pavucontrol)
settings | **Blueman** | `blueman` | GPL-3.0 | [repo](https://github.com/blueman-project/blueman)
settings | **Network Connections** | `nm-connection-editor` | GPL-2.0 | [repo](https://gitlab.gnome.org/GNOME/network-manager-applet)
settings | **wdisplays** | `wdisplays` | MIT | [repo](https://github.com/artizan/wdisplays)
settings | **wlr-randr** | `wlr-randr` | MIT | [repo](https://github.com/emersion/wlr-randr)
settings | **brightnessctl** | `brightnessctl` | MIT | [repo](https://github.com/Hummer12007/brightnessctl)
settings | **Gammastep** | `gammastep` | GPL-3.0 | [repo](https://gitlab.com/chinstrap/gammastep)
settings | **Flatseal** | `flatseal` | GPL-3.0 | [repo](https://github.com/tchx84/Flatseal)
settings | **GNOME Disks** | `gnome-disk-utility` | GPL-2.0 | [repo](https://gitlab.gnome.org/GNOME/gnome-disk-utility)
settings | **Gufw** | `gufw` | GPL-3.0 | [repo](https://github.com/costales/gufw)
settings | **LXQt PolicyKit** | `lxqt-policykit` | LGPL-2.1 | [repo](https://github.com/lxqt/lxqt-policykit)

### What each one is for

| Tool | Use it to learn / fork |
|------|------------------------|
| GNOME Control Center | The reference settings hub: search, panels, per-device pages |
| KDE System Settings | Modular KCM plugin architecture (one module per setting) |
| LXQt Config | Small, clean C++/Qt settings modules |
| nwg-look / LXAppearance | GTK theme + appearance settings on wlroots |
| qt5ct / qt6ct / Kvantum | Qt theming and appearance settings |
| dconf Editor | The low-level key/value settings database pattern |
| Pavucontrol | Audio settings/mixer UI (PulseAudio/PipeWire) |
| Blueman | Bluetooth settings + device management |
| nm-connection-editor | Network connection settings (Wi-Fi, VPN, wired) |
| wdisplays / wlr-randr | Wayland display settings (GUI + scriptable CLI) |
| brightnessctl / Gammastep | Brightness and night-light settings |
| Flatseal | Per-app permission settings (Flatpak sandbox) |
| GNOME Disks | Disk/partition settings |
| Gufw | Firewall settings UI |
| LXQt PolicyKit | Privilege escalation agent (needed by settings that write system config) |

---

20 settings tools. Full catalog with all 91 tools:
[open-source-tools.md](open-source-tools.md).
