# Werlist99 Settings module starter

This directory is a minimal external QML module. Copy it into the per-user
module directory, then edit `manifest.json` and `Main.qml`:

```sh
werlist99-settings-module create display-tweaks "Display Tweaks"
werlist99-settings-module validate "$HOME/.local/share/werlist99/settings/modules/display-tweaks"
```

The module manifest declares its display name, category, version, license,
optional HTTPS source URL and QML entrypoint (prefer an SPDX license ID and add
your repository URL before publishing). The app discovers valid modules on startup or
when **Open-Source Tools → Refresh** is clicked. The entrypoint must be a QML
`Page` or `Item`; `systemActions` and `settingsTheme` are provided as QML
context objects.

Modules execute as the signed-in user inside the Settings process. They are
not a security sandbox. Only Werlist99 operations explicitly allow-listed in
`systemactions.cpp` can be invoked through `systemActions.run()`; do not put
root or shell commands in a module. Keep the license and upstream attribution
with any fork, and publish the module's source URL in its manifest.
