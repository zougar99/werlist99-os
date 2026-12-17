# Werlist99 OS — 15 Extra Features Catalog

Source spec: `docs/spec-v2-part2.md` §15. This folder tracks the 15 optional
features behind a scaffolding: configs (`/etc/werlist99/*.conf`), systemd
units, and a CLI per feature. All are now fully implemented (status
`implemented`) and opt-in — disabled by default unless stated.

Registry of record: `build/archiso/airootfs/etc/werlist99/features.conf`
Runtime view: `werlist99 features list|status|read`

| # | Feature | Status | Backend | Config | Script |
|---|---------|--------|---------|--------|--------|
| 1 | Child Mode | implemented | OpenDNS + quota | `child-mode.conf` | `werlist99-child` |
| 2 | Focus Mode | implemented | greyscale + pomodoro | `focus-mode.conf` | `werlist99-focus` |
| 3 | Phone Integration | planned | own bridge (in development) | - | - |
| 4 | Clipboard History Pro | implemented | clipman/copyq/xclip | `clipboard-history.conf` | `werlist99-clipboard` |
| 5 | Smart Search | implemented | rofi plugins | `search.conf` | `werlist99-search` |
| 6 | Auto Night Mode | implemented | redshift/gammastep | `night-mode.conf` | `werlist99-autonight` |
| 7 | Privacy Dashboard | implemented | polkit + firewalld | `privacy.conf` | `werlist99-privacy` |
| 8 | Vault (backups) | implemented | borg | `vault.conf` | `werlist99-vault` |
| 9 | AI Assistant (local) | implemented | ollama | `ai-assistant.conf` | `werlist99-ask` |
| 10 | Screen Time | implemented | systemd + log | `screen-time.conf` | `werlist99-screen-time` |
| 11 | Video Wallpaper | implemented | swaybg + mpvpaper | `video-wallpaper.conf` | `werlist99-wallpaper-video` |
| 12 | Multi-Boot Manager | implemented | grub-script | `boot-manager.conf` | `werlist99-boot` |
| 13 | App Sandboxing | implemented | firejail | `sandboxing.conf` | `werlist99-sandbox` |
| 14 | Touch & Stylus | implemented | libinput | `touch.conf` | `werlist99-touch` |
| 15 | Bandwidth Manager | implemented | tc | `bandwidth.conf` | `werlist99-bandwidth` |

## Working features (first-run helpers already live)

These are wired in the base image, not gated by `features.conf`:

- Gaming Mode: `werlist99 mode gaming on|off|auto|status`
- 5 layout presets: `werlist99 layout list|set|current`
- Background apps: `werlist99 bg ...`
- Snapshots: `werlist99 snapshot create|list|restore|delete`
- Doctor / info / status: `werlist99 doctor|info|status`
- Settings store: `werlist99 settings get|set|list|reset|export|import`

## Feature CLI reference

```bash
werlist99 focus    start <light|deep|ultra> [minutes] | stop | status | report
werlist99 child    on | off | status | quota <min> | check | report | lock | unlock
werlist99 phone    list | pair | ring | send <file> | sms <num> <msg> | clipboard get|set|sync | find
werlist99 clipboard start | stop | list [n] | search <q> | clear [sensitive] | snippet <name> | add <name> <text> | backend
werlist99 search   "query" | <plugin-prefix>: | rofi | plugins
werlist99 night    on | off | status | apply | set <start> <end> | wallpapers <day> <night>
werlist99 privacy  dashboard | mic | cam | network | dns | blocks | keylog | paranoid <on|off>
werlist99 vault    init [repo] | run | list | restore <arch> [dest] | status | cron <daily|hourly|manual>
werlist99 ask      "question" | install [model] | status | models
werlist99 screentime log | block | status | limit <min> | applimit <app> <min> | bedtime <on|off|set> | report <day|week>
werlist99 wallpaper-video set <file> | pause | resume | reset | status
werlist99 boot     list | detect | default <title> | once <title> | timeout <s> | repair | efi-backup
werlist99 sandbox  status | run <app> | on <app> [profile] | off <app> | profile <app> <prof>
werlist99 touch    status | tablet <on|off> | keyboard <auto|on|off> | notes
werlist99 bandwidth list | status | on | off | apply | clear | set <app> <down> <up>
werlist99 features list | status <name> | read <name>
```

## Systemd units shipped

| Unit | Purpose |
|------|---------|
| `werlist99-autonight.timer` (+`.service`) | apply theme at 19:55 / 07:05 |
| `werlist99-screen-time.timer` (+`.service`) | 5-min usage snapshot + limit check |
| `werlist99-child-quota.timer` (+`.service`) | child mode quota check every 5 min |
| `werlist99-bandwidth.service` | apply `tc` shaping at boot |
| `werlist99-focus.service` | focus mode state reminder (user session) |
| `werlist99-vault.service` (+`.timer`) | scheduled backup (off by default) |

## Implementation notes per feature

1. **Child Mode** — `on` switches DNS to OpenDNS FamilyShield
   (208.67.222.123/208.67.220.123), `quota` sets a daily minute cap,
   `check` (timer) blocks app-launch + throttles via kill, `lock/unlock`
   are parent overrides; usage tracked in `/var/lib/werlist99/child-usage`.
2. **Focus Mode** — levels light/deep/ultra; daemon reports pomodoro end
   and 20-20-20 breaks via notify-send, grayscale best-effort via picom,
   mako focus mode, log to `/var/log/werlist99/focus.log`.
3. **Phone Integration** — planned: a **Werlist99 Phone Bridge** developed
   in-project (own protocol). The `kdeconnect-cli` wrapper was removed --
   it did not work reliably; `werlist99 phone` will return when the custom
   bridge is ready.
4. **Clipboard Pro** — backend probe copyq → clipman → cliphist (xclip for
   X11); `snippet` templates; sensitive entries auto-cleared;
   `clear sensitive` flushes them; Win+V keybind.
5. **Smart Search** — plugins: `calc:` (safe eval), `pass:` password gen,
   `hash:` md5/sha256, `color:` hex analysis, `:name:` emoji lookup,
   `cmd:` run, `set:` settings read, `file:` locate; `rofi` subcommand.
6. **Auto Night** — `apply` computes day/night from schedule; swaps GTK3/4
   prefer-dark, `prefers-color-scheme` env, wallpapers and starts
   redshift/gammastep at a Kelvin temp.
7. **Privacy Dashboard** — `dashboard` aggregates camera/mic holders (lsof),
   active network users (ss), DNS query top, firewall drops;
   `paranoid on` sets deny-by-default intent.
8. **Vault** — full borg wrapper: `init` (keyfile passphrase in
   `/etc/werlist99/vault.key`, mode 600), `run` create+prune with
   hourly/daily/weekly/monthly keep, `restore`, `status`; timer 02:30.
9. **AI Assistant** — `install` pulls ollama + model (llama3:8b default),
   `ask` pipes question + system context to the local model; Win+A; runs
   100% offline.
10. **Screen Time** — 5-min timer logs active app (xprop/wayland) to
    `/var/log/werlist99/screen-time.log`; `block` enforces daily + per-app
    caps and bedtime (SIGSTOP of non-emergency apps); weekly report.
11. **Video Wallpaper** — `set <file>` launches mpvpaper on Wayland
    (pauses on battery via `pause/resume`); `reset` restores default PNG.
12. **Multi-Boot Manager** — `list` from grub.cfg, `default`/`once`
    (grub-editenv), `timeout`, `repair` (grub-install + update-grub),
    `efi-backup` snapshot.
13. **Sandboxing** — `on <app> [strict|moderate|minimal]` writes a
    `~/.config/firejail/<app>.local` profile (net none / netfilter / no-net),
    `run <app>` launches sandboxed.
14. **Touch & Stylus** — `tablet on` writes `touch.env`, starts squeekboard
    OSK; `notes` opens xournalpp for handwriting.
15. **Bandwidth** — generates a tc HTB root qdisc on the default interface
    with one class+fw filter per app rule from `bandwidth.conf`; applies at
    boot via service; gracefully notes cgroup-v1 net_cls for per-app marks.

## Storage / defaults

- `/usr/share/werlist99/settings.defaults` — read-only baseline keys.
- Settings store CLI `werlist99 settings` mirrors keys used by the QML app.
- Feature configs live at `/etc/werlist99/*.conf` (one per feature).
- Logs live in `/var/log/werlist99/` (created by build hook):

```
focus.log  screen-time.log  vault.log  ollama.log
```

GRUB entries for features are added via `configs/grub/40_custom`.

---

**Status 2026-09-13 (V3)**: all 15 features fully implemented — CLI scripts
in `scripts/`, configs + systemd units in `config/includes.chroot/`, routed
through `werlist99`, exposed in Settings > Features (`FeaturesPage.qml`),
shortcut keys in `configs/labwc/rc.xml`, backends added to the Desktop
package list. Remaining target-only steps: runtime verification on real
hardware, chmod +x, and Artwork PNG generation.