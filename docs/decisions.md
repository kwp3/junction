# Decisions

Non-obvious choices and the reasons behind them. Newest first.

## 2026-12-16: Launch-readiness pass (branch `traction/launch-ready`)

### Stop tracking `node_modules`, without rewriting history
`node_modules/` (3,885 files) had been committed before `.gitignore` existed.
It is now removed from the index with `git rm -r --cached`; `.gitignore`
already listed it. **History was not rewritten**, so clones still download
the old blobs (repo is ~540 MB). Shrinking the repo needs a history rewrite
(`git filter-repo --path node_modules --invert-paths` + force-push), which
breaks existing forks and clones. That is Ken's call and is deliberately
out of scope here.

### Resync `package-lock.json` to `package.json` (package.json wins)
On `main`, `npm ci` failed on a fresh clone: the lockfile (and the committed
`node_modules`) held React 19, Vite 8, Vitest 4, TypeScript 6, while
`package.json` declares `react ^18.2`, `vite ^5`, `vitest ^3.1`, `typescript ^5`.
We regenerated the lockfile from `package.json` instead of bumping
`package.json`, because:
- `package.json` is the declared contract, and plain `npm install` on a fresh
  clone already resolves to these versions, so this is what new contributors were getting anyway.
- Bumping to React 19 / Vite 8 is a major upgrade that deserves its own PR.
All 23 Vitest tests and the 8 Rust tests pass on the resynced versions, and the
built app was launched and checked (see `docs/screenshot.png`).

**Known trade-off (open for Dev Lead/Ken):** `npm audit` reports 0 vulnerabilities in
runtime dependencies (`--omit=dev`), but 5 in dev tooling (3 critical, 2 moderate)
in Vite 5 / Vitest 3 / esbuild. They affect the dev server and test runner, not the
shipped installer. The only fixes are major upgrades (Vite 8, Vitest 5), which we're leaving
to a separate PR. Non-breaking fixes (`npm audit fix`: nanoid, postcss, source-map-js) were applied.

### Add `@tauri-apps/cli` as a devDependency
`npm run tauri` maps to `tauri`, but no CLI was installed (neither npm nor
`cargo tauri`), so the README's `npm run tauri build` could not work on a
fresh machine. Added `@tauri-apps/cli@^2`. This is build tooling only; the app's
runtime dependencies are unchanged.

### CI and releases run on `windows-latest`
The app is Windows-only (it spawns `explorer.exe`, `wt.exe`, `wsl`, `code`) and
ships an MSI/NSIS installer, so both workflows use Windows runners.
- `ci.yml` (PRs + pushes to `main`): `npm ci` → Vitest → `cargo test` →
  `tauri build --no-bundle`. Installer packaging is skipped on PRs for speed;
  it compiles the same release binary.
- `release.yml` (tags `v*`): tests, then `tauri-apps/tauri-action` builds the
  installers and attaches them to a **draft** release. A human publishes it.
  The tag should match `version` in `src-tauri/tauri.conf.json` (currently `0.1.0`).
No tag or release was created as part of this work.

### MIT license (pending Ken's confirmation)
MIT is the most common license for developer tools and the one contributors
expect; it maximizes forks and reuse. Placeholder until Ken confirms.

### Screenshot from the real app with seeded demo data
`scripts/screenshot.ps1` launches the real release build with `APPDATA`
pointed at a temp folder containing `scripts/demo-config.json`. The app's
`config_path()` already reads `%APPDATA%`, so no app code changed and the
user's real `%APPDATA%\Junction\config.json` is never read or written. It
captures with `PrintWindow(PW_RENDERFULLCONTENT)` so other windows can't cover
the shot. Demo data uses a fictional `demo` user so no real usernames leak.

### Things intentionally *not* changed
App behaviour, default shortcuts, config format and location
(`%APPDATA%\Junction\config.json`), and all existing tests. Cosmetic issues
found along the way (lowercase window title, `Cargo.toml` placeholders,
racy env-var tests, unused scaffold files) are written up in
`docs/good-first-issues.md` instead of being fixed here.
