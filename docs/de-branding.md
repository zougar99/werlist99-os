# De-branding (spec v2 §12)

Werlist99 OS hides the Linux/Tux identity from the casual user. Linux is the
engine underneath — but the user only meets it in the Terminal, on purpose.

## Principles

```yaml
Visible:     Werlist99 branding (logo, name, colors)
Hidden:      Linux, Tux, upstream distro logos, kernel chatter
Exceptions:  About page + terminal (truthful system info)
```

## What is de-branded

| Surface | Treatment |
|---------|-----------|
| Boot | GRUB theme `werlist99-grub`, Plymouth `werlist99` (logo + progress), silent cmdline (`quiet splash loglevel=0`) |
| Login | greetd + greeter user, Werlist99 background |
| Desktop | Werlist99 GTK/Qt theme, Inter font, accent `#0078D4` |
| Panel | Waybar with custom modules, no distro applets |
| Session | `neofetch/fastfetch` replaced by `werlist99 info` output |
| Installer | Calamares branding `werlist99` (welcome.svg, show.qml, stylesheet.qss) |
| Docs | `file:///usr/share/doc/werlist99/html` |
| Browser | Firefox policies `/etc/firefox/policies/` (blank home, no telemetry) |

## Tools

```bash
werlist99-debrand            # scan + strip residual branding (run at build + after updates)
```

`scripts/werlist99-debrand` applies the Arch-specific Plymouth/initramfs,
Firefox policy, MOTD, `/etc/os-release` display-name and shell-banner changes.
Run it as root. `werlist99 update` invokes its fast mode after package updates;
use `sudo werlist99-debrand full` when the initramfs theme must be refreshed.

## Rules

1. Never fake system information — `werlist99 info` and the About page show
   the real kernel/base (Arch Linux).
2. Updates must not re-introduce branding: `werlist99 update` runs
   `werlist99-debrand` at the end (best effort).
3. Base identity: the About page tells the truth (Arch Linux underneath).
4. Terminal is exempt: power users see the truth (`uname -a` works normally).
