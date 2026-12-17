# Updating Werlist99 OS — the one blessed path

Several tools touch "updates". **This page is the single source of truth**
for which one to use.

## Two different kinds of updates

| You want to update... | Run | What it does |
|-----------------------|-----|--------------|
| **The whole system** (Arch packages + flatpaks) | `werlist99 store update` | `pacman -Syu` + `flatpak update` — **the blessed system path** |
| **The Werlist99 suite** (our own packages) | `werlist99 update` | Downloads `werlist99-*.pkg.tar.zst` from GitHub releases and installs them, with a pre-update snapshot (`werlist99-snapshot`, best-effort) |
| Nothing (see what is available) | `werlist99 update-check` | Read-only: news + available updates |

## Rules of thumb

1. **Weekly:** `werlist99 store update` — keeps Arch + flatpaks current.
2. **When we ship a release:** `werlist99 update` — refreshes the
   Werlist99 tools themselves (safe: snapshot first, fallback `pacman -U`).
3. **Before deciding:** `werlist99 update-check` — never changes anything.
