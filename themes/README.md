# Werlist99 OS - theme assets overview

| Theme | Purpose | Status |
|-------|---------|--------|
| `gtk/Werlist99`      | GTK3/GTK4 widgets | scaffold |
| `qt/Werlist99.kvantum` | Qt5/6 widgets (Kvantum) | scaffold |
| `icons/Werlist99`    | icon theme (base: Papirus) | scaffold |
| `plymouth/werlist99` | boot splash (already wired to the archiso build) | active |

## Pipeline
`scripts/make-branding.sh` generates: logo (.svg→.png set), GRUB background,
wallpaper pack, Plymouth bitmaps, Calamares welcome slide.

Placeholders live in:
- `build/.../usr/share/pixmaps/werlist99-logo.svg`
- `build/.../usr/share/plymouth/themes/werlist99/`

## Accent palette
- Primary: `#0078D4` (LIGHT `#0067C0`, macOS `#007AFF`)
- Background: `#1E1E1E` / surface `#2B2B2B` / border `#3A3A3A`
- Text: `#F5F5F5` / muted `#A0A0A0`
- Danger: `#E53935`, Warning: `#F9A825`