# Werlist99 whole-system helper tools

These user-facing CLI tools implement eight of the ideas from the project
backlog. They run locally; they do not upload device information or run system
changes silently. Use `werlist99 <command> help` for command syntax.

## Startup applications and services

```sh
werlist99 autostart list
werlist99 autostart disable org.example.App.desktop
werlist99 autostart enable org.example.App.desktop
werlist99 autostart service-disable example.service
werlist99 autostart service-enable example.service
```

Desktop entries are disabled for the current user with a reversible XDG
`Hidden=true` override. If the entry was already in the user's autostart folder,
Werlist99 saves its original contents and restores them on enable. The manager
refuses to overwrite edits made to its override. Systemd operations are limited
to the current user's `.service` units; running services are not stopped.

## Disk health

```sh
werlist99 disk-health report
```

Reads SMART health, temperature, wear, and selected error counters using
`smartctl`. It only reports data and never changes drive settings. Install
`smartmontools` if unavailable. Some USB bridges and virtual drives do not
expose SMART. Access may depend on the device and user permissions. Treat SMART
warnings as a reason to make a backup and investigate, not as a guarantee of
imminent failure or a substitute for backups.

## Private local file drop

```sh
werlist99 share send ~/Documents/report.pdf
werlist99 share send ~/Documents/report.pdf --encrypt
```

The sender runs a temporary server on the local network, displays a
short-lived random link (and a terminal QR code when `qrencode` is installed),
and stops after one download or ten minutes. The recipient sees a page and
must click **Confirm and download**. By default the file uses plain HTTP, so
only use a trusted LAN and do not send sensitive files. With `--encrypt`, GnuPG
prompts for a passphrase and shares an AES-256-encrypted `.gpg` file. Give the
passphrase to the recipient through a separate trusted channel; the recipient
needs GnuPG to decrypt it. The sender binds on all network interfaces by
default; use `--bind <ip>` to restrict it. Check the displayed address before
sharing. The firewall is never changed automatically: if a recipient cannot
connect, allow only the displayed TCP port from the trusted LAN, and never
disable the firewall on a public network.

## Printers and scanners

```sh
werlist99 printers list
werlist99 printers add office ipp://printer.local/ipp/print
werlist99 printers test office
```

Discovery uses CUPS and SANE. Adding a printer is an explicit system change via
CUPS `lpadmin` and may request administrator approval; only driverless IPP or
IPPS URIs are accepted. The test action queues a small text page. Install or
enable CUPS/SANE if the commands are unavailable.

## Pacman transaction history

```sh
werlist99 history list [count]
werlist99 history show 1
```

Shows package changes from `/var/log/pacman.log`; number `1` means the newest
transaction. If a Snapper root configuration is accessible, the detail view
also shows same-day snapshots for manual comparison. It never rolls back
packages automatically. Snapshot and package recovery are different operations;
back up important data and review the exact snapshot before using
`werlist99 snapshot restore`.

## Removable USB media

```sh
werlist99 usb list
werlist99 usb watch
werlist99 usb eject sdb
werlist99 usb auto-mount status|on|off
```

`watch` is an opt-in foreground monitor that sends a desktop notification when
a new removable disk appears. `eject` accepts only disks `lsblk` identifies as
removable, unmounts their mounted partitions through UDisks, then requests a
safe power-off. Auto-mount settings apply to the current user's Thunar volume
manager. Install `udisks2`, `xfconf`, and `libnotify` for those respective
features.

## Opt-in app session restore

```sh
werlist99 session available
werlist99 session add org.example.Writer.desktop
werlist99 session list
werlist99 session enable
werlist99 session disable
werlist99 session remove org.example.Writer.desktop
```

The restore list stores only desktop application IDs chosen by the user—no
window titles, document paths, or process snapshots. Login restore is disabled
until explicitly enabled. `enable` adds a clearly marked block to the user's
labwc autostart file; `disable` removes only that block. `restore` launches the
selected apps using `gtk-launch`.

## Audio device profiles

```sh
werlist99 audio status
werlist99 audio default <node-id>
```

Lists PipeWire nodes and sets a default output or input with `wpctl`. The
selected node ID must come from the displayed local list. Requires PipeWire and
WirePlumber to be running in the user session.

## Tests and implementation scope

Rust unit tests cover parsing, validation, one-time download flow, autostart
restore safety, and history processing. Hardware-facing actions (CUPS, SMART,
USB, PipeWire, GPG, and the full labwc login path) require an Arch desktop to
validate end to end; CI help checks do not replace that runtime testing.
