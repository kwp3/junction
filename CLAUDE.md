# Junction: notes for AI coding agents and contributors

Windows desktop app (Tauri 2 + React 18 + TypeScript) with folder shortcuts that
open in Explorer, a WSL2 terminal, or VS Code, or copy their path.

## Commands

```powershell
npm ci                                   # install (lockfile must stay in sync with package.json)
npm run tauri dev                        # run the app
npm test                                 # Vitest frontend tests (tests/)
cargo test --manifest-path src-tauri/Cargo.toml   # Rust tests
npm run tauri build                      # release build + MSI/NSIS installers
```

## Verify before you say you're done

```powershell
powershell -ExecutionPolicy Bypass -File scripts/verify.ps1            # full: npm ci, vitest, cargo test, tauri build
powershell -ExecutionPolicy Bypass -File scripts/verify.ps1 -NoBundle  # same as CI on PRs (skips installers)
```

The script exits non-zero at the first failing step. PR CI (`.github/workflows/ci.yml`) runs the equivalent of `-NoBundle`; installers are built only by the full verify and by `.github/workflows/release.yml` on `v*` tags.

## Screenshot / demo data

`scripts/screenshot.ps1` launches the release build with `APPDATA` pointed at a
temp dir seeded from `scripts/demo-config.json` and writes `docs/screenshot.png`.
It never touches the real `%APPDATA%\Junction\config.json`. Needs an interactive desktop.

## Do not change without an explicit request

- Config location `%APPDATA%\Junction\config.json` and format `{ "shortcuts": [{ id, name, path, action, osTag }] }`
- Default shortcuts in `src-tauri/src/defaults.rs`
- Existing tests: never edit a test to make it pass; report the problem instead

## Layout

- `src/`: UI; `src/lib/invoke.ts` is the only bridge to Rust commands
- `src-tauri/src/`: `defaults.rs`, `commands/config.rs`, `commands/open.rs`
- `docs/decisions.md`: why things are the way they are. Add an entry for non-obvious choices.
- Releases: push a `v*` tag matching `tauri.conf.json` version → draft release with installers.
