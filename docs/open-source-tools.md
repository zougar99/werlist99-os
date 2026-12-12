# Open Source Toolbox

> Every tool below is **free and open-source software**, curated for
> Werlist99 OS: known-good, actively maintained, and working with its own
> upstream method. Each entry lists its **license** and **source code** —
> fork it, study it, develop it inside the Werlist99 project.

Install any of them directly:

```bash
werlist99 toolbox list                    # full catalog
werlist99 toolbox info gimp               # license + source + description
werlist99 toolbox source gimp             # upstream source code URL
werlist99 toolbox develop gimp            # clone source code to develop your own version
werlist99 toolbox install gimp            # install one tool
werlist99 toolbox install-set graphics    # install a whole category
werlist99 toolbox sets                    # list installable sets
werlist99 toolbox rofi                    # interactive browser
```

The catalog of record is `/etc/werlist99/toolbox.conf`
(`category|name|package|license|source|description`) — this document is
generated from it. Packages marked *(AUR)* come from the Arch User
Repository via `werlist99 aur`; everything else is in the official Arch
repos (or Flatpak as fallback).

**How to develop a tool inside this project:** the `source` link is the
upstream repository. Run `werlist99 toolbox develop <name>` to clone it
into `~/werlist99-dev/`, then `werlist99-brand` to rebrand it as Werlist99
(the guide lives in [settings-tools.md](settings-tools.md), works for
every category).

---

## Catalog

### Internet & Communication

| Tool | Package | License | Source code | Description |
|------|---------|---------|-------------|-------------|
| **Firefox** | `firefox` | MPL-2.0 | [repo](https://github.com/mozilla/gecko-dev) | Fast private browser, preconfigured no-telemetry |
| **Thunderbird** | `thunderbird` | MPL-2.0 | [repo](https://github.com/mozilla/gecko-dev) | Email, calendar and contacts client |
| **Chromium** | `chromium` | BSD-3-Clause | [repo](https://github.com/chromium/chromium) | Open-source browser engine behind Chrome |
| **qBittorrent** | `qbittorrent` | GPL-2.0 | [repo](https://github.com/qbittorrent/qBittorrent) | BitTorrent client, no ads, no telemetry |
| **FileZilla** | `filezilla` | GPL-2.0 | [repo](https://github.com/pbberlin/filezilla) | FTP/SFTP client with site manager |
| **Signal Desktop** | `signal-desktop` | AGPL-3.0 | [repo](https://github.com/signalapp/Signal-Desktop) | Private end-to-end encrypted messaging |
| **Element** | `element-desktop` | Apache-2.0 | [repo](https://github.com/element-hq/element-web) | Matrix client for decentralized chat |
| **Telegram Desktop** | `telegram-desktop` | GPL-3.0 | [repo](https://github.com/telegramdesktop/tdesktop) | Fast cloud messaging client |
| **HexChat** | `hexchat` | GPL-2.0 | [repo](https://github.com/hexchat/hexchat) | IRC client with scripting support |

### Media (audio/video)

| Tool | Package | License | Source code | Description |
|------|---------|---------|-------------|-------------|
| **mpv** | `mpv` | GPL-2.0 | [repo](https://github.com/mpv-player/mpv) | Minimal, scriptable video player (Werlist99 default) |
| **VLC** | `vlc` | GPL-2.0 | [repo](https://code.videolan.org/videolan/vlc) | Plays everything, DVD/streaming |
| **Audacious** | `audacious` | BSD-2-Clause | [repo](https://github.com/audacious-media-player/audacious) | Lightweight music player, Winamp-style |
| **OBS Studio** | `obs-studio` | GPL-2.0 | [repo](https://github.com/obsproject/obs-studio) | Screen recording and live streaming |
| **FFmpeg** | `ffmpeg` | LGPL-2.1+ | [repo](https://github.com/FFmpeg/FFmpeg) | Audio/video Swiss army knife (CLI) |
| **Audacity** | `audacity` | GPL-2.0+ | [repo](https://github.com/audacity/audacity) | Multi-track audio editor and recorder |
| **Kdenlive** | `kdenlive` | GPL-2.0 | [repo](https://invent.kde.org/multimedia/kdenlive) | Non-linear video editor (KDE) |
| **Strawberry** | `strawberry` | GPL-3.0 | [repo](https://github.com/strawberrymusicplayer/strawberry) | Music player and collection manager |

### Graphics & Design

| Tool | Package | License | Source code | Description |
|------|---------|---------|-------------|-------------|
| **GIMP** | `gimp` | GPL-3.0 | [repo](https://gitlab.gnome.org/GNOME/gimp) | Image editor: layers, masks, filters, plugins |
| **Inkscape** | `inkscape` | GPL-3.0 | [repo](https://gitlab.com/inkscape/inkscape) | Professional vector graphics (SVG) |
| **Krita** | `krita` | GPL-3.0 | [repo](https://invent.kde.org/graphics/krita) | Digital painting studio for artists |
| **Blender** | `blender` | GPL-2.0+ | [repo](https://projects.blender.org/blender/blender) | 3D modeling, animation, rendering, video |
| **Darktable** | `darktable` | GPL-3.0 | [repo](https://github.com/darktable-org/darktable) | RAW photo workflow and lab |
| **RawTherapee** | `rawtherapee` | GPL-3.0 | [repo](https://github.com/Beep6581/RawTherapee) | RAW image processing with color science |
| **Flameshot** | `flameshot` | GPL-3.0 | [repo](https://github.com/flameshot-org/flameshot) | Screenshot tool with annotation |
| **Swappy** | `swappy` | GPL-3.0 | [repo](https://github.com/jtheoof/swappy) | Wayland screenshot annotation (grim companion) |

### Office & Documents

| Tool | Package | License | Source code | Description |
|------|---------|---------|-------------|-------------|
| **LibreOffice** | `libreoffice-fresh` | MPL-2.0 | [repo](https://github.com/LibreOffice/core) | Full office suite: Writer, Calc, Impress |
| **Okular** | `okular` | GPL-2.0+ | [repo](https://invent.kde.org/graphics/okular) | Universal document viewer (PDF, EPUB, DjVu) |
| **Xournal++** | `xournalpp` | GPL-2.0 | [repo](https://github.com/xournalpp/xournalpp) | Handwritten notes and PDF annotation |
| **Calibre** | `calibre` | GPL-3.0 | [repo](https://github.com/kovidgoyal/calibre) | E-book manager, converter and reader |
| **GnuCash** | `gnucash` | GPL-3.0 | [repo](https://github.com/Gnucash/gnucash) | Personal and small-business accounting |
| **Zathura** | `zathura` | Zlib | [repo](https://github.com/pwmt/zathura) | Minimal keyboard-driven document viewer |

### Development

| Tool | Package | License | Source code | Description |
|------|---------|---------|-------------|-------------|
| **Git** | `git` | GPL-2.0 | [repo](https://github.com/git/git) | Distributed version control (the standard) |
| **Neovim** | `neovim` | Apache-2.0 | [repo](https://github.com/neovim/neovim) | Hyperextensible Vim-based editor |
| **VSCodium** | `codium (AUR)` | MIT | [repo](https://github.com/VSCodium/vscodium) | VS Code without Microsoft tracking |
| **Docker** | `docker` | Apache-2.0 | [repo](https://github.com/moby/moby) | Container engine and tooling |
| **Podman** | `podman` | Apache-2.0 | [repo](https://github.com/containers/podman) | Daemonless container engine |
| **DBeaver Community** | `dbeaver` | Apache-2.0 | [repo](https://github.com/dbeaver/dbeaver) | Universal database tool (SQL client) |
| **Meld** | `meld` | GPL-2.0+ | [repo](https://github.com/GNOME/meld) | Visual diff and merge tool |
| **GitHub CLI** | `github-cli` | MIT | [repo](https://github.com/cli/cli) | gh: PRs, issues, releases from the terminal |
| **GDB** | `gdb` | GPL-3.0 | [repo](https://sourceware.org/git/?p=gdb.git) | The GNU debugger |
| **Valgrind** | `valgrind` | GPL-2.0 | [repo](https://sourceware.org/git/?p=valgrind.git) | Memory debugging and profiling |

### System Tools

| Tool | Package | License | Source code | Description |
|------|---------|---------|-------------|-------------|
| **btop** | `btop` | Apache-2.0 | [repo](https://github.com/aristocratos/btop) | Beautiful resource monitor (CPU/RAM/GPU/NET) |
| **htop** | `htop` | GPL-2.0 | [repo](https://github.com/htop-dev/htop) | Interactive process viewer |
| **GParted** | `gparted` | GPL-2.0 | [repo](https://gitlab.gnome.org/GNOME/gparted) | Graphical partition editor |
| **Timeshift** | `timeshift (AUR)` | GPL-3.0 | [repo](https://github.com/linuxmint/timeshift) | System snapshot and restore (btrfs) |
| **ncdu** | `ncdu` | MIT | [repo](https://dev.blicky.net/ncdu/git) | NCurses disk usage analyzer |
| **Baobab** | `baobab` | GPL-2.0+ | [repo](https://gitlab.gnome.org/GNOME/baobab) | Disk usage analyzer with sunburst chart |
| **Syncthing** | `syncthing` | MPL-2.0 | [repo](https://github.com/syncthing/syncthing) | P2P continuous file sync between devices |
| **rclone** | `rclone` | MIT | [repo](https://github.com/rclone/rclone) | Sync files to 40+ cloud storage backends |
| **restic** | `restic` | BSD-2-Clause | [repo](https://github.com/restic/restic) | Fast, encrypted, deduplicating backups |

### Settings & Control Panels

| Tool | Package | License | Source code | Description |
|------|---------|---------|-------------|-------------|
| **GNOME Control Center** | `gnome-control-center` | GPL-3.0 | [repo](https://gitlab.gnome.org/GNOME/gnome-control-center) | The GNOME system settings hub - the reference open-source settings app |
| **KDE System Settings** | `systemsettings` | GPL-2.0 | [repo](https://invent.kde.org/plasma/systemsettings) | KDE Plasma settings center with modular KCM plugins |
| **LXQt Config** | `lxqt-config` | LGPL-2.1 | [repo](https://github.com/lxqt/lxqt-config) | Lightweight modular settings suite - good pattern for small tools |
| **nwg-look** | `nwg-look (AUR)` | GPL-3.0 | [repo](https://github.com/nwg-piotr/nwg-look) | GTK theme and appearance settings for wlroots desktops |
| **LXAppearance** | `lxappearance` | GPL-2.0 | [repo](https://github.com/lxde/lxappearance) | GTK theme/icon/font settings panel |
| **qt5ct** | `qt5ct` | BSD-2-Clause | [repo](https://github.com/trialuser02/qt5ct) | Qt5 application appearance settings |
| **qt6ct** | `qt6ct` | BSD-2-Clause | [repo](https://github.com/trialuser02/qt6ct) | Qt6 application appearance settings |
| **Kvantum** | `kvantum (AUR)` | GPL-3.0 | [repo](https://github.com/tsujan/Kvantum) | Qt theme engine with its own settings manager |
| **dconf Editor** | `dconf-editor` | GPL-3.0 | [repo](https://gitlab.gnome.org/GNOME/dconf-editor) | Low-level GNOME settings database editor |
| **Pavucontrol** | `pavucontrol` | GPL-2.0 | [repo](https://gitlab.freedesktop.org/pulseaudio/pavucontrol) | Sound settings mixer for PulseAudio/PipeWire |
| **Blueman** | `blueman` | GPL-3.0 | [repo](https://github.com/blueman-project/blueman) | Bluetooth settings and device manager |
| **Network Connections** | `nm-connection-editor` | GPL-2.0 | [repo](https://gitlab.gnome.org/GNOME/network-manager-applet) | Network connection settings editor (VPN, Wi-Fi, wired) |
| **wdisplays** | `wdisplays` | MIT | [repo](https://github.com/artizan/wdisplays) | Wayland display/monitor settings GUI |
| **wlr-randr** | `wlr-randr` | MIT | [repo](https://github.com/emersion/wlr-randr) | Wayland output settings CLI - scriptable display config |
| **brightnessctl** | `brightnessctl` | MIT | [repo](https://github.com/Hummer12007/brightnessctl) | Backlight/brightness settings control |
| **Gammastep** | `gammastep` | GPL-3.0 | [repo](https://gitlab.com/chinstrap/gammastep) | Night light / color temperature settings |
| **Flatseal** | `flatseal` | GPL-3.0 | [repo](https://github.com/tchx84/Flatseal) | Flatpak app permissions settings GUI |
| **GNOME Disks** | `gnome-disk-utility` | GPL-2.0 | [repo](https://gitlab.gnome.org/GNOME/gnome-disk-utility) | Disk and partition settings tool |
| **Gufw** | `gufw` | GPL-3.0 | [repo](https://github.com/costales/gufw) | Firewall settings GUI for ufw |
| **LXQt PolicyKit** | `lxqt-policykit` | LGPL-2.1 | [repo](https://github.com/lxqt/lxqt-policykit) | PolicyKit authentication agent for settings that need privileges |

### Security & Privacy

| Tool | Package | License | Source code | Description |
|------|---------|---------|-------------|-------------|
| **KeePassXC** | `keepassxc` | GPL-2.0+ | [repo](https://github.com/keepassxreboot/keepassxc) | Offline password manager with browser integration |
| **Cryptomator** | `cryptomator (AUR)` | GPL-3.0 | [repo](https://github.com/cryptomator/cryptomator) | Client-side encryption for any cloud folder |
| **ClamAV** | `clamav` | GPL-2.0 | [repo](https://github.com/Cisco-Talos/clamav) | Open-source antivirus engine |
| **Wireshark** | `wireshark-qt` | GPL-2.0 | [repo](https://gitlab.com/wireshark/wireshark) | Network protocol analyzer |
| **WireGuard** | `wireguard-tools` | GPL-2.0 | [repo](https://github.com/WireGuard/wireguard-tools) | Modern, fast VPN (kernel + tools) |
| **Firejail** | `firejail` | GPL-2.0 | [repo](https://github.com/netblue30/firejail) | Sandbox any app (Werlist99 sandbox backend) |
| **GnuPG** | `gnupg` | GPL-3.0 | [repo](https://github.com/gpg/gnupg) | Encryption and signing (the PGP standard) |

### Education & Fun

| Tool | Package | License | Source code | Description |
|------|---------|---------|-------------|-------------|
| **GCompris** | `gcompris` | GPL-3.0 | [repo](https://github.com/gcompris/GCompris-qt) | Educational suite for children (child-mode friendly) |
| **Stellarium** | `stellarium` | GPL-2.0 | [repo](https://github.com/Stellarium/stellarium) | Realistic 3D planetarium for the desktop |
| **KiCad** | `kicad` | GPL-3.0 | [repo](https://gitlab.com/kicad/code/kicad) | Electronics schematic and PCB design |
| **Anki** | `anki (AUR)` | AGPL-3.0 | [repo](https://github.com/ankitects/anki) | Spaced-repetition flashcards |
| **Minetest** | `minetest` | LGPL-2.1+ | [repo](https://github.com/minetest/minetest) | Open-source voxel game engine (Minecraft-like) |

### Utilities

| Tool | Package | License | Source code | Description |
|------|---------|---------|-------------|-------------|
| **p7zip** | `p7zip` | BSD-3-Clause | [repo](https://github.com/p7zip-project/p7zip) | 7-Zip archive tool (7z, xz, zip, rar...) |
| **fzf** | `fzf` | MIT | [repo](https://github.com/junegunn/fzf) | Fuzzy finder for the terminal |
| **ripgrep** | `ripgrep` | MIT | [repo](https://github.com/BurntSushi/ripgrep) | Fast recursive grep (rg) |
| **fd** | `fd` | MIT | [repo](https://github.com/sharkdp/fd) | Simple, fast alternative to find |
| **bat** | `bat` | MIT | [repo](https://github.com/sharkdp/bat) | cat with syntax highlighting and git integration |
| **eza** | `eza` | MIT | [repo](https://github.com/eza-community/eza) | Modern ls replacement |
| **jq** | `jq` | MIT | [repo](https://github.com/jqlang/jq) | Command-line JSON processor |
| **tmux** | `tmux` | ISC | [repo](https://github.com/tmux/tmux) | Terminal multiplexer with sessions |
| **Zsh** | `zsh` | MIT-like | [repo](https://sourceforge.net/p/zsh/code/ci/master/tree/) | Powerful shell with completion and themes |

### AI & Local Models

| Tool | Package | License | Source code | Description |
|------|---------|---------|-------------|-------------|
| **Ollama** | `ollama` | MIT | [repo](https://github.com/ollama/ollama) | Run large language models locally - server + CLI + model library |
| **llama.cpp** | `llama.cpp` | MIT | [repo](https://github.com/ggml-org/llama.cpp) | LLM inference in plain C/C++ - llama-server, quantization, no heavy deps |
| **whisper.cpp** | `whisper.cpp (AUR)` | MIT | [repo](https://github.com/ggml-org/whisper.cpp) | Speech-to-text in C/C++ - fast local transcription |
| **Open WebUI** | `open-webui (AUR)` | BSD-3-Clause | [repo](https://github.com/open-webui/open-webui) | Self-hosted ChatGPT-style web UI for local models |
| **LocalAI** | `localai-bin (AUR)` | MIT | [repo](https://github.com/mudler/LocalAI) | Drop-in OpenAI-compatible local inference server |
| **Alpaca** | `alpaca (AUR)` | GPL-3.0 | [repo](https://github.com/Jeffser/Alpaca) | Native GTK desktop client for Ollama models |
| **ComfyUI** | `comfyui (AUR)` | GPL-3.0 | [repo](https://github.com/comfyanonymous/ComfyUI) | Node-based Stable Diffusion GUI |
| **Stable Diffusion WebUI** | `stable-diffusion-webui (AUR)` | AGPL-3.0 | [repo](https://github.com/AUTOMATIC1111/stable-diffusion-webui) | The classic Stable Diffusion web interface |
| **Text Generation WebUI** | `text-generation-webui (AUR)` | AGPL-3.0 | [repo](https://github.com/oobabooga/text-generation-webui) | Gradio web UI for running LLMs locally |

### Gaming

| Tool | Package | License | Source code | Description |
|------|---------|---------|-------------|-------------|
| **Lutris** | `lutris` | GPL-3.0 | [repo](https://github.com/lutris/lutris) | Open gaming platform - Wine, emulators, stores in one library |
| **Heroic Games Launcher** | `heroic-games-launcher-bin (AUR)` | GPL-3.0 | [repo](https://github.com/Heroic-Games-Launcher/HeroicGamesLauncher) | GOG and Epic games launcher |
| **MangoHud** | `mangohud` | MIT | [repo](https://github.com/flightlessmango/MangoHud) | In-game performance overlay (FPS, temps, frametime) |
| **gamescope** | `gamescope` | BSD-2-Clause | [repo](https://github.com/ValveSoftware/gamescope) | SteamOS micro-compositor - sharp scaling, nested mode |
| **GameMode** | `gamemode` | BSD-3-Clause | [repo](https://github.com/FeralInteractive/gamemode) | On-demand CPU/governor optimization for games |
| **ProtonUp-Qt** | `protonup-qt (AUR)` | GPL-3.0 | [repo](https://github.com/DavidoTek/ProtonUp-Qt) | Manage Proton-GE and Wine builds for Steam/Lutris/Heroic |

---

106 tools in 12 categories. Suggest additions via [GitHub issues](https://github.com/zougar99/werlist99-os/issues).
