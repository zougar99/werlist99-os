# Gaming Mode

## Auto-detection
`werlist99-gaming-monitor.service` polls every 5s for game processes
(steam, wine, proton, lutris, gamescope, ...) and toggles Gaming Mode on/off.

Config: `/etc/werlist99/gaming-mode.conf`

```yaml
enabled: auto          # auto, manual, off
performance:
  governor: performance
  boost: true
processes:
  kill_background: true
  whitelist: [pipewire, wireplumber, dbus-broker, systemd, labwc]
```

## Manual control
```bash
werlist99-mode gaming on
werlist99-mode gaming off
werlist99-mode gaming status
```

While enabled: CPU governor → performance, background consumers killed
(respecting whitelist), journald limited, animations off.
Releases ~150 MB RAM when active.