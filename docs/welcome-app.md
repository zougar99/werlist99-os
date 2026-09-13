# Welcome App (First Login)

Triggers once after install (flag `/etc/werlist99/first-run`).

## Screens (5-6, skippable)
1. **Theme** — choose Light / Dark / Auto
2. **Layout** — pick a preset: Hybrid / Windows 11 / macOS / Minimal
   (live preview applied on selection)
3. **Personality** — keyboard style: Windows / macOS / Linux
4. **Window buttons** — Left (macOS) vs Right (Windows)
5. **Optional software** — proprietary drivers (NVIDIA), codecs, MS fonts
6. **Done** — "Enjoy Werlist99 OS"

## Implementation
`werlist99-welcome` script, backed by `werlist99-welcome-gui` (Qt/QML)
with zenity fallback. First-run flag:

```bash
# /etc/werlist99/first-run
# Contains "done" once tour is shown.
```