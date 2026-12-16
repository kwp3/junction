# Contributing to Junction

Thanks for helping! Junction is small on purpose, so most changes are easy to
review and land quickly.

## Setup

Prerequisites: Windows 10/11, [Node.js](https://nodejs.org) 20+,
[Rust](https://rustup.rs) stable, and the
[Tauri prerequisites](https://tauri.app/start/prerequisites/) (C++ Build Tools,
WebView2). WSL2 is needed only to try the WSL2 actions by hand.

```powershell
git clone https://github.com/kwp3/junction.git
cd junction
npm ci
npm run tauri dev
```

## Project layout

| Path | What lives there |
| --- | --- |
| `src/` | React + TypeScript UI (components, `useShortcuts` hook, `lib/invoke.ts` bridge to Rust) |
| `src-tauri/src/` | Rust backend: `defaults.rs` (first-launch shortcuts), `commands/config.rs` (load/save config), `commands/open.rs` (Explorer / WSL terminal / VS Code) |
| `tests/` | Vitest + Testing Library frontend tests |
| `scripts/verify.ps1` | Install + all tests + build in one command |
| `docs/` | Screenshot, decisions log, good-first-issue ideas |

## Before you open a PR

1. Run the full check and make sure it passes:
   ```powershell
   powershell -ExecutionPolicy Bypass -File scripts/verify.ps1 -NoBundle
   ```
2. Add or update tests for behaviour you change (`tests/` for UI, `#[cfg(test)]` modules for Rust).
3. Keep these stable unless the PR is explicitly about them (they affect existing users):
   - the config file location `%APPDATA%\Junction\config.json` and its format `{ "shortcuts": [{ id, name, path, action, osTag }] }`
   - the default shortcuts in `src-tauri/src/defaults.rs`
4. Use a clear, conventional-style commit message (`feat:`, `fix:`, `docs:`, `chore:`, …).
5. Include a screenshot or GIF for any visible UI change.

## Good first issues

See [docs/good-first-issues.md](docs/good-first-issues.md) for well-scoped
starter tasks. Comment on the issue (or open one) so nobody duplicates work.

## Reporting bugs

Use the **Bug report** issue template. The most useful details are your Windows
version, WSL distro, the shortcut path and action, and what happened vs what
you expected.

## License

By contributing you agree that your contributions are licensed under the
[MIT License](LICENSE).
