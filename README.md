# Werlist99 OS

**Werlist99 OS** — نظام تشغيل شخصي مبني على **Arch Linux**،
خفيف، سريع، بدون تتبع (0% telemetry)، مفتوح المصدر بالكامل (GPL-3.0).

WeW_السير هنا...

---

## الميزات / Features

| AR | EN |
|----|----|
| إقلاع أقل من 20 ثانية | Boot < 20s (SSD) |
| استهلاك RAM أقل من 500 MB | Idle RAM < 500 MB Desktop / < 350 MB Core |
| وضع ألعاب تلقائي | Automatic Gaming Mode |
| وضع فورمات سريع | Format Mode (wipe & restore) |
| 5 أوضاع تصميم | 5 layout presets (Hybrid/Win11/macOS/Minimal/Gaming) |
| فحص فشل الإقلاع + استرجاع snapshot | Boot guard + snapshot rollback |
| De-branding كامل | No Linux/Tux branding visible |
| تحكم بتطبيقات الخلفية | Background apps control (auto/manual) |
| Wayland + X11 fallback | labwc (Wayland) + Openbox (X11) |
| Arch Linux base | rolling, pacman, archiso, PKGBUILD |

## Editions

| Edition | Target | RAM idle | ISO |
|---------|--------|----------|-----|
| **Desktop** | Modern PC | ≤500 MB | ≤1.8 GB |
| **Core** | Old laptop (2 GB) | ≤350 MB | ≤1.0 GB |
| **Technician** | Live USB repair | n/a | ≤1.5 GB |

## البنية / Structure

```
werlist99-os/
├── build/
│   └── archiso/                # Arch Linux ISO build (archiso/mkarchiso)
│       ├── build.sh            # ./build.sh [desktop|core|technician|clean]
│       ├── profiledef.sh       # archiso profile
│       ├── pacman.conf.in      # core/extra/multilib + [werlist99] repo
│       ├── editions/           # Desktop/Core/Technician package lists (pacman)
│       └── airootfs/           # /etc/werlist99 + systemd + skel + branding
├── configs/                    # labwc, waybar, calamares, foot, grub, snapper
├── scripts/                    # werlist99 CLI suite (46 scripts)
│   └── werlist99               # main router → sub-scripts
├── packages/                   # PKGBUILDs (base, metapackages, settings app)
├── themes/                     # GTK/Qt/icons/plymouth
├── artwork/                    # logo master + make-branding.sh
├── docs/                       # arch-base + spec-v2 + guides + features-15
└── tests/                      # unit + QEMU + resource budget tests
```

## CLI Quick Reference

```
werlist99 layout list|set <preset>|current
werlist99 mode  gaming on|off|auto|status
werlist99 bg    list|suspend|resume|kill|suspend-all|resume-all|auto on|off
werlist99 passwd login|format|sudo|type
werlist99 settings get|set|list|reset|export|import
werlist99 features list|status|read
werlist99 doctor
werlist99 info
werlist99 update
werlist99 snapshot create|list|restore|delete
werlist99 focus   start <level>|stop|status
werlist99 child   on|off|status
werlist99 night   on|off|status|apply
werlist99 clipboard list|search|clear
werlist99 vault   init|run|status
werlist99 migrate detect|files|bookmarks|all    # Windows migration
werlist99 dnd     on|off|status|toggle          # Do Not Disturb
werlist99 firewall home|public|strict|status    # firewall presets
werlist99 private [browser]|status              # private browsing session
werlist99 battery status|limit|slow|apply       # battery care
```

## البناء / Build

```bash
cd build/archiso
./build.sh            # Desktop
./build.sh core       # Core (old hardware)
./build.sh technician # Repair live USB
./build.sh clean      # clean artifacts
```

يتطلب Arch Linux مع `archiso`, `makepkg`, `squashfs-tools`, `xorriso`.
البناء يستعمل **PKGBUILD** + مستودع محلي (`repo-add`) ثم `mkarchiso`.

## الاختبار / Test

`build.sh` يولد checksums (sha256/md5) ويقدم اختبار QEMU تلقائياً.

```bash
./tests/unit/run-tests.sh       # CLI unit tests (47 checks, no root)
./tests/qemu-test.sh ../iso/werlist99-desktop-1.0-<date>-amd64.iso
```

## المواصفات الكاملة / Full Spec

- [Spec V2 — Part 1 (sections 0-4)](docs/spec-v2-part1.md)
- [Spec V2 — Part 2 (sections 5-15)](docs/spec-v2-part2.md)

## الوثائق / Docs

- [Analysis & Roadmap](docs/ROADMAP.md)
- [Base system (Arch Linux)](docs/arch-base.md)
- [Installation](docs/installation.md)
- [Layout presets](docs/layout-presets.md)
- [Gaming Mode](docs/gaming-mode.md)
- [Format Mode](docs/format-mode.md)
- [Passwords](docs/passwords.md)
- [Settings reference](docs/settings-reference.md)
- [De-branding](docs/de-branding.md)
- [Performance](docs/performance.md)
- [15 Extra Features catalog](docs/features-15.md)

## الترخيص / License

GPL-3.0 — see [LICENSE](LICENSE)

---

© 2024 github.com/zougar99 — نظام شخصي للاستخدام الخاص.