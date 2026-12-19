<div align="center">

# Junction

**One-click folder shortcuts for developers who live in both WSL2 and Windows.**

[![CI](https://github.com/kwp3/junction/actions/workflows/ci.yml/badge.svg)](https://github.com/kwp3/junction/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/kwp3/junction?include_prereleases&sort=semver)](https://github.com/kwp3/junction/releases)
[![License: MIT](https://img.shields.io/github/license/kwp3/junction)](LICENSE)
![Platform: Windows 10/11](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6)

**[⬇ Download for Windows](https://github.com/kwp3/junction/releases/latest)**

![Junction showing Windows and WSL2 folder shortcuts](docs/screenshot.png)

</div>

Junction is a small, free desktop app that gives you a dashboard of folder
shortcuts for **both** filesystems. Click a card and that folder opens exactly
where you want it: **Explorer**, a **WSL2 terminal**, or **VS Code**, or its
path goes to your clipboard.

## Why

If you develop on Windows with WSL2, your work is split across two worlds:

- `C:\Users\you\Downloads` vs `/mnt/c/Users/you/Downloads`, and
  `~/dev/my-app` vs `\\wsl.localhost\Ubuntu\home\you\dev\my-app`.
- Explorer's Quick Access can't open a folder *inside* WSL in a terminal.
  Windows Terminal profiles can't open Explorer. VS Code's recent list
  mixes everything together.
- So you end up typing `cd ~/dev/...`, `explorer.exe .`, `code .` and
  translating paths by hand dozens of times a day.

Junction puts the folders you actually use one click away, and opens each one
in the right tool on the right side of the WSL boundary.

## Features

- 🗂️ **Shortcut cards for Windows and WSL2 folders**, colour-tagged by side
- ⚡ **One click, the right tool.** Each shortcut opens in Explorer, a WSL2 terminal (Windows Terminal, falling back to a plain WSL console window), or VS Code, or copies its path
- 🔍 **Auto-detects Windows vs WSL2** from the path (`C:\...` vs `~/...` or `/mnt/...`)
- 🎯 **8 sensible defaults on first launch**: Desktop, Downloads, Documents, `C:\`, WSL Home, `~/dev`, your Windows home from WSL, and the distro root
- ✏️ **Fully editable**: add, rename, change the action, delete
- 🔒 **Local only**: config lives in `%APPDATA%\Junction\config.json`. No cloud, no account, no telemetry
- 🪶 **Lightweight**: built with [Tauri](https://tauri.app) (Rust + WebView2), not a bundled Chromium

## Install

1. Go to **[Releases](https://github.com/kwp3/junction/releases/latest)**.
2. Download `junction_<version>_x64-setup.exe` (or the `.msi`).
3. Run it. The installer isn't code-signed yet, so Windows SmartScreen may
   say *"Windows protected your PC"*. Click **More info → Run anyway**.

**Requirements:** Windows 10 or 11. Optional, depending on the actions you use:
WSL2 (for WSL2 shortcuts), Windows Terminal (recommended; falls back to a plain WSL console window),
and VS Code with `code` on your `PATH`.

## Build from source

You need [Node.js](https://nodejs.org) 20+, [Rust](https://rustup.rs) (stable),
and the [Tauri prerequisites for Windows](https://tauri.app/start/prerequisites/)
(Microsoft C++ Build Tools + WebView2, which Windows 11 already has).

```powershell
git clone https://github.com/kwp3/junction.git
cd junction
npm ci
npm run tauri dev      # run the app with hot reload
npm run tauri build    # build the installers
```

The installers are written to `src-tauri/target/release/bundle/` (`nsis/` and `msi/`).

### Verify everything in one command

```powershell
powershell -ExecutionPolicy Bypass -File scripts/verify.ps1
```

This runs a clean `npm ci`, the frontend tests (Vitest), the Rust tests
(`cargo test`), and a full `npm run tauri build`, and stops at the first
failure. Add `-NoBundle` to skip installer packaging or `-SkipInstall` to reuse
your `node_modules`. CI on every pull request runs the equivalent of
`scripts/verify.ps1 -NoBundle` (tests and an app build, no installers). The
installers are built by the full local verify and by the release workflow on
`v*` tags.

To regenerate the README screenshot from a real build with demo data (your own
config is never touched): `powershell -ExecutionPolicy Bypass -File scripts/screenshot.ps1`.

## Roadmap

Ideas, roughly in priority order. 👍 the matching issue or open one to vote.

- [ ] Search/filter shortcuts and keyboard navigation (`Ctrl+K`, `1`–`9`)
- [ ] Install via `winget` and Scoop
- [ ] Code-signed installer (no SmartScreen warning) and auto-update
- [ ] Multiple WSL distros: choose the distro per shortcut
- [ ] Drag-and-drop reordering and groups
- [ ] System tray icon and a global hotkey to summon Junction
- [ ] Import/export your shortcuts
- [ ] More actions: open in PowerShell, Git Bash, JetBrains IDEs, Cursor

## Contributing

Contributions are very welcome, especially from people who use WSL2 every day.

- Read **[CONTRIBUTING.md](CONTRIBUTING.md)** for setup and the PR checklist.
- Looking for a first task? See **[docs/good-first-issues.md](docs/good-first-issues.md)**.
- Found a bug or have an idea? [Open an issue](https://github.com/kwp3/junction/issues/new/choose).

If Junction saves you a few `cd`s a day, a ⭐ helps other WSL2 developers find it.

## License

[MIT](LICENSE)
