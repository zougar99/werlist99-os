# Layout Presets

6 presets defined in `/etc/werlist99/layouts.json`:

| Preset       | Bar            | Taskbar | Notes |
|--------------|----------------|---------|-------|
| `hybrid`     | top + bottom   | both    | default |
| `windows11`  | bottom only    | centered| rounded corners, accent #0067C0 |
| `macos`      | top only + dock| dock    | magnification, accent #007AFF |
| `minimal`    | top thin       | none    | tiling, gaps 8 |
| `gaming`     | top autohide   | none    | FPS/CPU/GPU/RAM/NET overlay |
| `nova`       | glass top + floating dock + widgets | dock | **macOS x Linux design layout** (see below) |

## Switching
```bash
werlist99-layout set nova          # GUI: Settings -> Personalization -> Layout
werlist99-layout list
werlist99-layout get
```

The current preset is stored in
`~/.config/werlist99/layout.current` and regenerates Waybar on switch.

## The `nova` layout (macOS x Linux)

A modern glass design that combines macOS structure with Linux tooling —
deliberately **not** Windows-like. It ships a full Waybar theme
(`configs/layouts/nova/waybar/`) with four bar instances:

| Element | Look | Contents |
|---------|------|----------|
| **Top bar** | floating translucent pill | logo + user chip (opens `werlist99-sidebar`), centered **CPU/GPU/RAM pills** (`werlist99-stats`), tray, WiFi, sound, battery, DND, date + time clock |
| **Dock** | centered rounded glass bar | launcher, running windows (`wlr/taskbar` with active underline), trash |
| **Media widget** | floating card, bottom-left | current track + artist (`mpris`), click = play/pause |
| **Notifications widget** | floating card, bottom-right | recent notifications (`werlist99-notifications-widget`) |

The **Quick Controls** panel (top-bar click or `werlist99 quicksettings`)
matches the design: WiFi / Bluetooth / Dark Mode / Do Not Disturb /
Battery Saver / Night Light toggles + Brightness and Volume sliders +
"More Settings". The **system sidebar** (`werlist99-sidebar`, user chip)
gives Settings, System Monitor, Display, Network, Personalization, Power
Options, Lock Screen, Switch User, Log Out, Restart, Sleep, Shut Down.

Theme: dark translucent glass (`#11111B` at 80%), rounded 14-18px cards,
accent `#89B4FA`, Inter font.
