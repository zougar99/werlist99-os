# Layout Presets

5 presets defined in `/etc/werlist99/layouts.json`:

| Preset       | Bar            | Taskbar | Notes |
|--------------|----------------|---------|-------|
| `hybrid`     | top + bottom   | both    | default |
| `windows11`  | bottom only    | centered| rounded corners, accent #0067C0 |
| `macos`      | top only + dock| dock    | magnification, accent #007AFF |
| `minimal`    | top thin       | none    | tiling, gaps 8 |
| `gaming`     | top autohide   | none    | FPS/CPU/GPU/RAM/NET overlay |

## Switching
```bash
werlist99-layout set hybrid          # GUI: Settings -> Personalization -> Layout
werlist99-layout list
werlist99-layout current
```

The current preset is stored in
`~/.config/werlist99/layout.current` and regenerates Waybar on switch.
