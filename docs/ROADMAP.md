# Werlist99 OS — Analysis & Roadmap

> Project analysis + development plan.
> Last updated: 2026-12-11

---

## 1. Current state (analysis)

### Strengths

| Area | State | Notes |
|------|-------|-------|
| Spec (V2) | ✅ Strong | 2 parts, ~960 lines; §2 superseded by docs/arch-base.md (Arch) |
| CLI suite | ✅ Strong | 45 scripts + router, all shellcheck-clean at warning level |
| ISO build (archiso) | ✅ Wired | 3 editions (desktop/core/technician), PKGBUILDs + local repo, greetd, Plymouth |
| Installer | ✅ Wired | Calamares with full Werlist99 branding |
| Settings app | ⚠️ Scaffold | Qt6/QML, 16 pages + D-Bus backend (`werlist99-bus`); pages thin |
| Tests | ✅ Growing | 47 unit tests + QEMU smoke + resource budgets + CI (lint/config/unit) |
| Docs | ✅ Good | spec + 11 guides; AR/EN README |
| Themes | ⚠️ Placeholder | GTK/Qt/icon themes are color stubs |
| Artwork | ⚠️ Basic | Logo SVG exists; wallpapers referenced but not generated |

### Bugs fixed in the 2026-12-11 dev pass

1. `werlist99-child` — duplicate `mpv` case pattern (SC2221/2222), unquoted
   `basename $(dirname ...)`, fragile `=~` matching.
2. `werlist99-firewall` (new) — syntax error in `status` (unquoted parens).
3. `werlist99-features read` — trailing comma captured in filename glob →
   `cat vault.conf,` failed for every feature.
4. `werlist99 help` — sed range stopped at first blank line, hiding the whole
   command list.
5. `werlist99-mode` — `nice_priority` config was never applied; dead code.
6. `werlist99-boot` — `grub-editenv` helper defined but never used (3 call
   sites duplicated the literal).
7. All 41 scripts were `100644` (not executable) in git — fixed to `100755`.
8. `werlist99-appmenu` reported labwc's own comm as the "focused app".

### Gaps vs spec (remaining)

| Gap | Spec | Severity |
|-----|------|----------|
| Welcome GUI (`werlist99-welcome-gui`, 5 screens) | §3.4 | High (first impression) |
| Windows migration bookmarks → Firefox live import | §3.3 | Medium (export done) |
| Settings pages: real backends (Network/Sound/System…) | §7.4 | High |
| Theme kit: GTK/Qt/icons beyond color stubs | §9 | Medium |
| Wallpaper pair (light/dark) + generated PNG logo set | §0 | Medium |
| AppArmor profiles (browser, downloads) | §2.9 | Medium |
| grub-btrfs integration (snapshot boot entries) | §2.4 | Medium |
| i18n (AR RTL in settings app, fr locale strings) | §1/§7 | Low |
| Win+1..9 pinned-launch combos | §15 | Low |
| Combo snapping helpers (quarters) completeness | §15 | Low |

---

## 1b. Base switch: Arch Linux (2026-12-11, this pass)

The whole system is being **rebuilt on Arch Linux** (open source, GPL-3.0,
branded Werlist99):

- `build/archiso/` replaces `build/debian-live-config/` (archiso/mkarchiso,
  `profiledef.sh`, `pacman.conf.in` with a local `[werlist99]` repo).
- Edition package lists translated to pacman names (`build/archiso/editions/*.pkgs`)
  — single source of truth; metapackage PKGBUILDs generate `depends` from them.
- `packages/*/debian/` → `packages/*/PKGBUILD` (makepkg): `werlist99-base`
  (CLI suite + /etc/werlist99 + systemd enablement + branding), edition
  metapackages, `werlist99-settings` (Qt6).
- All apt/dpkg usage in the CLI suite ported to pacman (`update`, `clean`,
  `doctor`, `werlist99-update`, `werlist99-repo-build`, `werlist99-format`).
- Live session: archiso has no default user; `werlist99-greetd-setup` now
  detects `/run/archiso` and creates the live user at first boot.
- Docs: `docs/arch-base.md` supersedes spec §2.

## 2. Done in this pass (2026-12-11)

- **5 new spec'd features** (§15 ideas + §3.3), CLI + config + wiring:
  - `werlist99-migrate` — Windows Migration Assistant (files + Chrome/Edge
    bookmark conversion to Firefox HTML import, `migration.conf`)
  - `werlist99-dnd` — Do Not Disturb (pause notify daemons + mute audio,
    auto-off timer via `systemd-run`, `dnd.conf`)
  - `werlist99-firewall` — Home/Public/Strict nftables presets
    (`firewall.conf`, persisted ruleset)
  - `werlist99-private` — memory-only private browsing session
    (`private-browsing.conf`)
  - `werlist99-battery` — battery care: charge limit, health, slow night
    charge (`battery-care.conf`)
- **Unit test suite** `tests/unit/run-tests.sh` — 47 assertions, no root,
  runs in CI (`unit-tests` job) and locally.
- Router resolves sibling scripts (works from repo checkout, not just
  `/usr/local/bin`) + `WERLIST99_*` env overrides for testability.
- `docs/de-branding.md`, `docs/performance.md` (deliverables §14.1).
- CI: script inventory 39 → 44; warning-level shellcheck clean.

---

## 3. Roadmap (priority order)

### P0 — First-run experience
1. **Welcome GUI** (Qt/QML dialog app `werlist99-welcome-gui`): 5 skippable
   screens (theme, layout preview, personality, window buttons, extras).
2. **Calamares late-chroot hook**: run `werlist99-debrand` + create
   first-run flag; verify Windows-partition detection triggers `migrate`.

### P1 — Settings app real backends
3. Wire pages to `werlist99-bus` actions: Personalization (wallpaper/theme/
   layout), System (snapshots + TRIM), Privacy (firewall presets + bg apps),
   Gaming, Update, About.
4. Network/Sound pages via NetworkManager/PulseAudio D-Bus (read-only first).

### P2 — System deepening
5. grub-btrfs: snapshot entries in GRUB + `werlist99 snapshot boot <num>`.
6. AppArmor profiles for Firefox + downloads dir.
7. Theme kit: full GTK3/4 + Kvantum + Papirus-folders accent, generated
   wallpaper pair from the SVG master.
8. Profile-guided benchmark: run QEMU boot test in CI nightly, publish budget
   table.

### P3 — Polish
9. i18n (AR RTL strings in QML, `LANG=ar` switch in LanguagePage).
10. Win+1..9 pinned apps + quarter snapping helpers in `rc.xml`.
11. Release engineering: `werlist99-repo-build` → GitHub Pages apt repo,
    signed ISO (`build.sh sign`), CHANGELOG → release notes.

---

## 3b. Arch-specific next steps

1. First full `mkarchiso` build + QEMU boot test on an Arch host (budgets:
   boot ≤ 20s, idle RAM ≤ 500MB).
2. Optional AUR layer: `yay` bootstrap script + `grub-btrfs`, `rofi-wayland`,
   `ananicy-cpp` (see docs/arch-base.md).
3. `pacman` hook: auto `werlist99-debrand` post-transaction.
4. GitHub Actions: archiso container build workflow (manual `[build]` trigger).

For a wider menu of future features (47 ideas across desktop, system,
branded apps, AI, gaming, privacy, ecosystem), see [IDEAS.md](IDEAS.md).

## 4. Working agreements

- Every new feature ships with: script + `/etc/werlist99/*.conf` + router
  route + CI inventory entry + unit test + docs line.
- `tests/unit/run-tests.sh` must stay green; shellcheck warning level clean.
- Performance budgets (docs/performance.md) are regression gates.
