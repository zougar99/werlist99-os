# Performance engineering (spec v2 §13)

Hard budgets are enforced by `tests/resource-test.sh` on the deployed system
and by CI smoke checks. These numbers are **limits**, not goals.

## Budgets

| Metric | Desktop | Core | How measured |
|--------|---------|------|--------------|
| Idle RAM | ≤ 500 MB | ≤ 350 MB | `free -m` after 60s idle |
| Idle CPU | ≤ 1% | ≤ 1% | `/proc/loadavg` 1-min average |
| Boot (SSD) | ≤ 20 s | ≤ 25 s | `systemd-analyze time` |
| ISO size | ≤ 1.8 GB | ≤ 1.0 GB | build output |
| Fresh install | ≤ 6 GB | ≤ 4 GB | `df /` |

## Techniques in use

- **Event-driven only**: waybar/labwc/mako — no polling daemons; timers are
  systemd `.timer` units with `AccuracySec` (autonight, screen-time, vault).
- **zram-first swap**: `zram-generator` + `zram-tools`, zstd, swappiness 180.
- **earlyoom** replaces systemd-oomd (`-m 5 -s 10`, browser-first kills).
- **Socket activation**: cups/bluetooth/avahi disabled as services, enabled as
  sockets (~0 idle RAM until used).
- **dbus-broker** instead of dbus-daemon.
- **Journal caps**: SystemMaxUse=100M, MaxRetentionSec=1week.
- **Storage**: `dpkg.cfg.d/01_werlist99` keeps only ar/en/fr locales,
  `apt.conf.d/99werlist99` disables recommends + auto-cleans caches.
- **Boot**: silent GRUB cmdline, Plymouth, `DefaultTimeoutStartSec=30s`,
  masked unused getties, greetd on tty1.
- **Gaming Mode** (`werlist99 mode gaming on`): performance governor, kills
  whitelisted-background consumers, boosts game processes (`nice_priority`).
- **AppImage/Flatpak on demand** — nothing pre-started.

## Where to look

```bash
werlist99 doctor          # RAM/load/disk/services health summary
werlist99 status          # live snapshot of key numbers
tests/resource-test.sh    # pass/fail against budgets (run on target)
```

## Known levers (future)

- ananicy-cpp auto-nice (needs kernel `CONFIG_SCHED_AUTOGROUP` care)
- BPF auto-tuning for CPU governor (power vs latency profiles)
- `systemd-blktab` for btrfs mount options (`compress=zstd:3`, `noatime`)
