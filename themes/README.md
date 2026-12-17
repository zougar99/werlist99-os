# Werlist99 OS theme assets

| Theme | Purpose | Status |
|-------|---------|--------|
| `gtk/Werlist99` | GTK3/GTK4 widgets | scaffold; separately configured by the user |
| `qt/Werlist99.kvantum` | Qt5/6 widgets (Kvantum) | scaffold; separately configured by the user |
| `icons/Werlist99` | icon theme (base: Papirus) | scaffold |
| `plymouth/werlist99` | boot splash | active in the Arch ISO build |
| `werlist99-settings` palette | Settings GUI | active; macOS-inspired Light/Dark/Auto palette |

## Settings palette

The Qt6/QML Settings app exposes Light, Dark and Auto modes. The selected mode
is saved in `~/.config/werlist99/settings.conf` as `theme.dark` and changes the
Settings app palette immediately. Auto follows the Qt system palette. GTK and
other Qt programs continue to use their own open-source appearance tools; the
scaffold themes above are not yet applied globally by this selector.

Palette tokens are implemented in
`packages/werlist99-settings/src/settingstheme.cpp`:

- Light: canvas `#F5F5F7`, sidebar `#ECECF0`, surface `#FFFFFF`, text `#1D1D1F`
- Dark: canvas `#1C1C1E`, sidebar `#242426`, surface `#2C2C2E`, text `#F5F5F7`
- Accent: system blue `#007AFF` / `#0A84FF`; borders, selected rows and
  danger text follow the same light/dark palette.

## Existing branding pipeline

`scripts/make-branding.sh` generates logo (.svg→.png set), GRUB background,
wallpaper pack, Plymouth bitmaps and the Calamares welcome slide. Placeholders
live in:

- `build/archiso/airootfs/usr/share/pixmaps/werlist99-logo.svg`
- `build/archiso/airootfs/usr/share/plymouth/themes/werlist99/`
