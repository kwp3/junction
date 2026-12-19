# Decisions

Non-obvious choices and the reasons behind them. Newest first.

## 2026-12-19: v1.0.0 release and tag retired

The v1.0.0 release and its `v1.0.0` tag were deleted with the owner's approval,
after a verified offline backup of the installers, the release notes and the
pre-rewrite history. The maintainer keeps that backup. This supersedes
"v1.0.0 keeps the old history, so we ship v1.0.1" below.

- **A normal clone is small again.** The `v1.0.0` tag was the last tag or branch
  pointing at the pre-rewrite history, so a plain `git clone` (with tags) no
  longer downloads it: it's about 330 KB. `git clone --no-tags` isn't needed
  anymore. (GitHub's read-only pull-request refs still reference that history,
  but `git clone` doesn't fetch those.)
- **The name `v1.0.0` can't be reused.** GitHub never allows the tag name of a
  deleted immutable release again in this repo. Releases had already moved past
  it, so this costs nothing; don't plan a release or tag named `v1.0.0`.
- **The first published version is now v1.0.1.** Anyone who installed 1.0.0
  keeps a working app, and newer installers use the same app identity, so
  installing one upgrades it in place. Any winget
  listing should point at the latest release, not at v1.0.0.

## 2026-12-19: Path edge cases (`src-tauri/src/commands/open.rs`)

- **Error messages repeat the path as typed.** Since the 2026-12-19 follow-ups, Explorer and VS Code check and launch the normalized path (`C:/a/./b` becomes `C:\a\b`), and the "Folder not found" / "is not a folder" messages showed that normalized form. `require_dir` now takes the path to check and the path to show separately, so the message repeats exactly what is on the shortcut card. Checking and launching still use the normalized path. This also applies to `/mnt/<drive>/...` paths in Explorer and VS Code: the message shows the `/mnt/...` text that was typed, not the `C:\...` form it was checked as.
- **`\\?\` and `\\.\` paths are refused for Explorer and VS Code.** These Win32 device and verbatim forms (including `\\?\UNC\...`) skip Windows' normal path handling, and Explorer can't open them: given an existing folder written as `\\.\C:\...` it opened Documents with no message. A shortcut has no reason to use them, so `validate_windows_target` refuses any path whose first component after `\\` is `?` or `.` and names both forms in the message. Plain UNC paths (`\\server\share`, `\\wsl.localhost\...`) are unaffected. The forward-slash spellings (`//?/...`) were already refused as WSL paths, and that message is unchanged. The terminal route is left as it was: `wsl.exe --cd` itself accepts `\\?\C:\...`, so refusing it there would break something that works.
- **Explorer refuses folder paths longer than 259 characters; VS Code and the terminal are unchanged.** explorer.exe opens a folder path of up to 259 UTF-16 characters and silently opens Documents from 260 on (measured on Windows 11 with `LongPathsEnabled=1`; a trailing `\` doesn't count, because Explorer drops it). It can't be made to open the right folder without a `\\?\` path (refused above, and Explorer doesn't take those either) or 8.3 short names (often turned off, and they would show a different name in the address bar). So Explorer now shows "Explorer can't open folders whose path is longer than 259 characters: <path>" and launches nothing. VS Code opens long paths correctly, so it isn't limited. In the terminal, `wsl.exe --cd` reports its own "file name too long" error for such paths, which is the existing behaviour and out of this change's scope.
- **The terminal says "not a folder" for an ordinary Windows file under `/mnt/<drive>/`.** The path is mapped to its Windows form (`/mnt/c/x/notes.txt` to `C:\x\notes.txt`) and, only if Windows says that is an existing regular file, the usual `"<path>" is not a folder.` message is shown instead of starting WSL. Every other case still goes to `wsl.exe` unchanged: folders, missing paths, mounts that aren't Windows drives (`/mnt/wsl`), anything Windows can't read, and paths containing `\` (in Linux that is part of a name, not a separator, so the Windows check would look at a different path). A wrong "yes" would need a Linux folder at the same place a Windows file exists, so valid folders can't be refused. No new crate is needed: it's one `std::fs::metadata` call.
- **The `/mnt` file check only runs where Windows and WSL read the path the same way.** Round 1 checked every `/mnt` path, but Win32 rewrites some path text before it looks at the disk and Linux doesn't, so the Windows answer could be about a different place. With a WSL symlink or a Windows junction `alias` pointing into `real/nested`, WSL opens `alias/../notes.txt` as the folder `real/notes.txt` (it follows `alias` first), while Windows resolves `..` as text and finds the unrelated file `notes.txt` next to `alias`, so a valid folder was refused. Trailing dots and spaces (stripped by Windows) and `:` (an NTFS stream to Windows, a plain character in WSL) had the same problem: next to a file `notes.txt`, WSL folders named `notes.txt.`, `notes.txt ` and `notes.txt::$DATA` open fine in WSL but were refused. So the check is skipped, and the path goes to WSL unchanged as on main, when any component is `..`, ends in a dot or space (other than a single `.`), or contains `\ : * ? < > |` or a drvfs private-use character (U+F000-U+F0FF). A single `.` and 8.3 short names are still checked, because WSL resolves them the same way (verified with `wsl.exe --cd`). A WSL symlink as the last component can't cause a wrong `not a folder`: Windows either follows it to the same target or can't read it, and an unreadable path goes to WSL. Rejected alternatives: asking WSL (`wsl.exe --exec test -d`) would start WSL just to check and add a second or more per click, and resolving links on the Windows side can't follow WSL-only symlinks.

## 2026-12-19: Security follow-ups to the 2026-12-17 hardening

### Explorer gets the checked path, always quoted (`src-tauri/src/commands/open.rs`)

- **The folder check and the launch now use the same string.** Windows resolves `.` and `..` segments as text before it looks at the disk, so a path whose last part is `..` after a file name passed the "must be an existing folder" check as the parent folder, while Explorer was handed the raw text and read it its own way. `validate_windows_target` now normalizes the path first, checks that form and returns it, so Explorer and VS Code receive exactly the folder that was checked (`C:/a/./b/..` becomes `C:\a`).
- **Normalized with `std::path::absolute`, not `std::fs::canonicalize`.** `absolute` is the same `GetFullPathNameW` text normalization Windows applies when it opens a path, which is all that's needed to make "checked" and "launched" the same. `canonicalize` also resolves junctions, symlinks, `subst` and mapped drives and 8.3 short names, and returns `\\?\` / `\\?\UNC\` paths that would need stripping. That would change what valid shortcuts open (or how they show in Explorer's address bar), and `canonicalize` is known to fail on some network and RAM-disk volumes. `absolute` needs no prefix handling and no new crate. Normal paths come back unchanged; `/` becomes `\`, and a trailing separator or a drive root stays as typed.
- **Explorer's argument is always quoted, not refused for `,`.** explorer.exe parses its own command line and treats an unquoted `,` as a separator between its options, and Rust only adds quotes when an argument contains a space. The path is now always written as `"<folder>"` with `raw_arg`. `,` is legal in folder names (like `;`, which we kept working on 2026-12-17), so quoting keeps those folders working where refusing would break them. Nothing inside needs escaping: paths with `"` are already refused, and Explorer reads backslashes literally (checked: `"C:\"` and `"...\My Dir\"` open the right folder). A side effect: a Windows path with a space and a trailing `\` used to reach Explorer as `"...\My Dir\\"` (Rust's C-runtime quoting) and opened Documents; it now opens the folder.
- The terminal route is unchanged: it starts `wsl.exe`, which only changes directory and can't run the path as a program.

### Release workflow split into build and release jobs (`.github/workflows/release.yml`)

- **The build runs with a read-only token.** Before, one job had `contents: write` for everything, including `npm ci`, the tests and the cargo build, so any build script could use the write token. Now the `build` job (`contents: read`) checks out, runs the tests, runs `npm run tauri build` and uploads the NSIS `-setup.exe` and the `.msi` as a workflow artifact (`windows-installers`, kept 7 days).
- **A small `draft-release` job has `contents: write`** and only downloads that artifact and calls the GitHub API with `gh`: no checkout, no npm, no cargo. It checks there is exactly one setup.exe and one .msi, then creates the draft release (same title and body as before) or, if a draft for the tag already exists, replaces its installers. It runs on `ubuntu-latest` because it builds nothing.
- **tauri-action is no longer used.** In the build job it would only run `tauri build`, which `npm run tauri build` does directly with the same `tauri.conf.json` bundle settings, and the release job doesn't have the code tauri-action needs. Creating the release with `gh` keeps the write job free of third-party actions except the pinned download-artifact.
- **The release guard runs twice.** The build job fails fast if the tag is already a published release (a read-only token can see published releases). The draft-release job repeats the full check, drafts included, right before it writes, because a draft is only visible with write access and because a release could be published while the build runs.
- **New actions are pinned like the others:** actions/upload-artifact v7.0.2 (`cf430e0…`) and actions/download-artifact v8.0.2 (`9000827…`), checked against their tags on 2026-12-19. The other pins are unchanged and were re-checked against their tags the same day.
- **Not tested with a real release run** (that needs a `v*` tag). Checked with actionlint 1.7.12 + shellcheck 0.12.0, and the release job's script was run locally with a stubbed `gh` for: new tag, published tag, existing draft, missing installer and an extra installer.

### CI actions pinned (`.github/workflows/ci.yml`)

- **ci.yml uses the same full-SHA pins and versions as release.yml** (checkout v7.0.1, setup-node v7.2.0, rust-toolchain `stable` branch with `toolchain: stable`, rust-cache v2.9.3), so a moved upstream tag can't change what runs on PRs, and Dependabot bumps both files together. Checkout also gets `persist-credentials: false`, as in release.yml; nothing in CI uses git with the token.

## 2026-12-17: Shortcut path hardening and release workflow hardening

### Shortcut path hardening (`src-tauri/src/commands/open.rs`)

- **No shell ever parses a shortcut path.** The WSL fallback (used when `wt.exe` can't be started) used to run `cmd.exe /c start wsl --cd <path>`. Rust quotes arguments for the C runtime, not for cmd.exe, so cmd still acted on `&`, `|`, `^`, `<` and `>` inside the path: a real folder named `R&D` failed to open. It now starts `wsl.exe --cd <path>` directly with `CREATE_NEW_CONSOLE`, which gives the same new console window without cmd.
- **Windows Terminal: `;` is escaped, not refused.** wt.exe starts a new command at every `;` that isn't preceded by `\`, even inside one argument, and afterwards turns every `\;` back into `;` (microsoft/terminal `AppCommandlineArgs::_addCommandsForArg` and `Commandline::AddArg`). So we put a `\` before every `;` (`a;b` -> `a\;b`; `a\;b` -> `a\\;b`), which keeps the path in one argument and gives wt back the exact original text. Escaping was chosen over refusing because `;` is legal in Windows and Linux folder names and those folders must keep working. wsl.exe on the fallback route gets the path unescaped.
- **wt.exe re-joins the new tab's command without escaping:** it wraps an argument containing a space in `"..."` and does nothing about quotes or backslashes inside it (microsoft/terminal `AppCommandlineArgs::_getNewTerminalArgs`). A `"` in a path could therefore add arguments to `wsl.exe`, so paths containing `"` are refused (Windows paths can't contain `"` anyway).
- **wsl.exe reads its command line with its own rules, not the C runtime's:** an argument runs to the next space or tab, or starts with `"` and runs to the next `"`; backslashes are always literal (microsoft/WSL `src/windows/common/helpers.cpp`, `ParseArgument`; confirmed by running `wsl.exe --cd "<dir>\" -e pwd`, which prints `<dir>\`). Two consequences:
  - **Trailing backslashes are kept on both routes.** wt.exe's plain-quote re-join is exactly what wsl.exe expects, so wt gets the path unchanged apart from `;`. In a Linux path a trailing `\` is part of the folder name (`/home/me/space back\` is a different folder from `/home/me/space back`); in a Windows path wsl.exe accepts it as a separator, drive roots like `C:\` included. (An earlier version of this change dropped trailing separators from paths with a space, which silently opened the sibling folder.) Doubling the trailing backslashes, as the C runtime rule would require, is wrong here: wsl.exe would look for `space back\\`.
  - **The fallback writes wsl.exe's arguments verbatim** (`raw_arg`), quoted by `quote_for_wsl`: plain quotes around an argument with a space or tab, nothing else. Rust's standard quoting doubles backslashes before the closing quote, so wsl.exe got `space back\\`, couldn't change into it and opened `/`.
- **Known limit of the direct `wsl.exe` fallback:** the child inherits Junction's own standard handles (Rust sets them on every spawn). Started normally (Start menu, Explorer, installer shortcut) a GUI app has none, and wsl.exe uses its new console. If Junction itself is started with redirected output (seen in a test harness that piped its output), wsl.exe uses those handles instead and the window closes at once; `cmd /c start` didn't have this problem. Users don't start Junction that way, and it only affects the fallback (no Windows Terminal). A full fix needs a raw `CreateProcessW` call without `STARTF_USESTDHANDLES`.
- **Every path is validated before anything is launched,** for all three actions:
  - not empty, doesn't start with `-` (no path can be read as an option), no control characters, no `"`;
  - a Windows path (`C:\...`, `C:/...`, `\\server\share\...`) must exist and be a folder. A file is refused, so Explorer can't be used to run a program;
  - a Linux path (`~`, `~/...`, `/...`) is allowed for the terminal only. It can't be checked from Windows without knowing the distro, so `wsl --cd` reports a missing folder in the terminal itself;
  - anything else (a relative path like `dev`) is refused with a message.
- **Explorer and VS Code translate `/mnt/<drive>/...` to `<drive>:\...`** and then check it exists. Other Linux paths are refused for them with a message suggesting the `\\wsl.localhost\<distro>\...` form or the terminal action. Before, `explorer.exe /mnt/c/Users/me` silently opened Documents (so the default "Windows Drive" shortcut opened the wrong folder), and a path starting with `/` can be read as an Explorer switch (`/select,`, `/root,`). The default "Dev" shortcut (`~/dev` with VS Code) now shows that message instead of launching VS Code on a folder that doesn't exist; proper WSL support for VS Code (`code --remote wsl+<distro>`) is a separate feature.
- **The `code.cmd` launch problem stays out of scope** (VS Code is only found when `Code.exe` itself is on PATH). Whoever fixes it must not route the path through `cmd /c`: resolve `Code.exe` next to `code.cmd` (`<install>\bin\code.cmd` -> `<install>\Code.exe`) and start it directly. The validated, existing-folder path from `validate_windows_target` is the one to pass.

### Release workflow hardening (`.github/workflows/release.yml`, `.github/dependabot.yml`)

- **Every action is pinned to a full commit SHA,** with a comment naming the tag (or branch) it came from on 2026-12-17: actions/checkout v7.0.1, actions/setup-node v7.2.0, Swatinem/rust-cache v2.9.3, tauri-apps/tauri-action v0.6.2. A moved or hijacked upstream tag can no longer change what runs in the job that builds the installers.
- **dtolnay/rust-toolchain has no version tags;** it's pinned to the commit the `stable` branch pointed to, and now needs `toolchain: stable` spelled out, because the action reads the toolchain from the ref name.
- **`.github/dependabot.yml` checks GitHub Actions weekly** and opens PRs that bump the SHA and its version comment. There was no Dependabot config before (npm/cargo were only covered by security alerts), so nothing else is added here.
- **The workflow token is read-only by default;** `contents: write` is granted only to the `windows-installer` job, which needs it to create the draft release. **`persist-credentials: false`** on checkout keeps the token out of `.git/config`, where every npm and cargo build script in the job could read it. No step in the job uses git with the token: the release check uses `gh` with `GH_TOKEN`, and tauri-action uses `GITHUB_TOKEN`.
- ci.yml is not changed here; its action pinning is a separate change.

## 2026-12-17: Dependency security updates for v1.0.1 (Dependabot #5, #30, #63, #78)

- **tauri 2.10.3 -> 2.11.6** (alert #5 needs >= 2.11.1). 2.11.6 is the last patch of the 2.11 line and keeps the 1.77.2 MSRV; 2.12+ raises it to 1.90/1.92 and is a bigger jump than this release needs.
- **The tauri crate family is pinned in Cargo.lock to the set tauri 2.11.6 shipped with:** tauri-runtime 2.11.3, tauri-runtime-wry 2.11.4, tauri-utils 2.9.3, tauri-macros/tauri-codegen/tauri-build 2.6.3. Why: tauri's caret requirements let a plain `cargo update -p tauri` pull tauri-runtime 2.12.x, which does not compile against tauri 2.11.x (27 type errors, e.g. `Monitor: From<Vec<Monitor>>`). If you update tauri, move the whole family together (or go to the latest tauri, whose family resolves consistently).
- **@tauri-apps/api ^2 -> ~2.11.1.** `tauri build` refuses mismatched minors ("Found version mismatched Tauri packages ... tauri (v2.11.6) : @tauri-apps/api (v2.10.1)"). The tilde keeps a fresh install on the same minor as the crate.
- **cookie 0.18.1 -> 0.18.4, serde_with 3.18.0 -> 3.25.0** via `cargo update -p`.
- **rand is gone from the lockfile entirely** (both 0.8.5 and the build-time 0.7.3): the newer tauri-utils/phf no longer depend on it.
- Cargo.toml is unchanged; the app version stays 1.0.1.
## 2026-12-17: History rewrite and v1.0.1

### History rewritten to drop `node_modules` and `src-tauri/target`
Clones were ~540 MB because `node_modules/` and Rust build output
(`src-tauri/target/`) had been committed early on. Ken approved a rewrite on
2026-12-17. `git filter-repo` removed both paths from every commit and `main`
was force-pushed from `f4da24a` to `85ef62b`. The tree at the tip is
byte-identical, and each of the 22 commits matches its original apart from
those two paths. A clone without tags is now ~270 KB. The maintainer keeps a
full offline backup of the old history. Clones made before the rewrite are
invalid; clone again. (Since
v1.0.0 was retired on 2026-12-19, a normal clone with tags is small too.)

### v1.0.0 keeps the old history, so we ship v1.0.1 (superseded 2026-12-19)
**Superseded:** v1.0.0 and its tag were retired on 2026-12-19; see
"2026-12-19: v1.0.0 release and tag retired" above. The text below is the
original decision.

v1.0.0 was published with immutable releases enabled, so GitHub will not move
its tag. The tag still points at the pre-rewrite history, and a normal
`git clone` fetches all tags, so it still downloads ~543 MB. We therefore
release v1.0.1 from the rewritten `main` (no code changes, only the version
bump in `package.json`, `package-lock.json`, `src-tauri/tauri.conf.json`,
`src-tauri/Cargo.toml` and `src-tauri/Cargo.lock`) and retire v1.0.0 and its
tag once v1.0.1 is published, if GitHub allows removing an immutable release.
Until then, `git clone --no-tags` gave the small download (no longer needed
since the retirement). Any winget listing should point at v1.0.1.

## 2026-12-17: Vite 5 -> 6.4.6 and Vitest 3 -> 4.1.12 (dev-only Dependabot alerts)

- Clears the dev-tool alerts: vite (#66-68, #71-76), vitest/@vitest/mocker (#32, #34, #53), tinypool (#69, #70, Vitest 4 no longer uses it) and esbuild (#65, now 0.25.12 via Vite 6). None of these ship in the installer.
- Smallest upgrade that works: Vitest 4 accepts Vite 6, so we stay on Vite 6 rather than 7/8. @vitejs/plugin-react 4.x already supports Vite 6, so it is unchanged.
- No config or test changes were needed: vite.config.ts (port 1420, strictPort, src-tauri watch ignore, jsdom test setup) works as is on both majors.

## 2026-12-16: Launch-readiness pass (branch `traction/launch-ready`)

### Stop tracking `node_modules`
`node_modules/` (3,885 files) had been committed before `.gitignore` existed.
It is now removed from the index with `git rm -r --cached`; `.gitignore`
already listed it. History was rewritten later to drop the old blobs; see
"2026-12-17: History rewrite and v1.0.1" above.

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
  The tag should match `version` in `src-tauri/tauri.conf.json` (currently `1.0.2`).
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

## Review round 1 fixes

### Release tests run as one command per step
On `windows-latest` the default `run:` shell is `pwsh`, which fails a step only
on the exit code of the *last* native command. The old combined
`npm test` + `cargo test` step passed with all Vitest tests failing as long as
`cargo test` passed. `release.yml` now has separate "Frontend tests (Vitest)"
and "Rust tests" steps, the same as `ci.yml`, so either failure stops the
release before any installer is built.

### Release guard: never touch a published release
`tauri-action@v0` only honours `releaseDraft: true` when it *creates* the
release. If a release for the tag already exists and is published, it replaces
the installers on the live release. Before any build work, `release.yml` now:
1. Fails unless the tag is exactly `v` + `version` from
   `src-tauri/tauri.conf.json` (so `v1.0.2` today), so installers are never
   labelled with a different version than the tag.
2. Lists the repo's releases with `gh api` (the list endpoint includes drafts;
   the by-tag endpoint does not) and fails with a clear message if the tag's
   release exists and is published. No release, or a draft, continues.
   A failed `gh` call also fails the job rather than being treated as
   "no release".
Permissions stay at `contents: write` only.

### Immutable releases are enabled on the repo
The guard can't see a draft that someone publishes by hand while the job is
still building. Review round 2 reproduced this: a rerun of `tauri-action`
deleted an installer and re-uploaded it onto the now-published release. No
workflow check can fully close that gap. The repo therefore has GitHub's
**immutable releases** setting enabled (Ken approved this on 2026-12-16). Once a
release is published, its assets and tag can't change, so a late upload fails
instead of replacing live installers. Drafts are still mutable, so the normal
build-to-draft flow is unaffected. To re-release, bump the version and push a
new tag. Also publish a draft only after its release run has finished.

### `npm run tauri dev` uses the standard Tauri Vite settings
`tauri.conf.json` points `devUrl` at `http://localhost:1420`, but Vite served
on its default 5173, so `tauri dev` waited forever. Vite also watched
`src-tauri/target`, where Cargo's locked files crashed the watcher with `EBUSY`.
This was broken on `main` too, but the README now tells people to run it.
`vite.config.ts` now sets `server.port: 1420`, `strictPort: true` (fail loudly
instead of silently moving to another port), `server.watch.ignored:
['**/src-tauri/**']` and `clearScreen: false` (keeps Rust errors visible), as
in Tauri's own template. The `test` block is unchanged.

### First release is v1.0.0
(v1.0.0 was later retired; the first published version is now v1.0.1. See
"2026-12-19: v1.0.0 release and tag retired".)

First release is v1.0.0 (Ken, 2026-12-16). The version is 1.0.0 in `src-tauri/tauri.conf.json`,
`src-tauri/Cargo.toml` and `package.json`, so the release tag check expects
`v1.0.0` and the installers are named `junction_1.0.0_x64-setup.exe` and
`junction_1.0.0_x64_en-US.msi`. The lockfiles were regenerated with
`cargo update -p junction` and `npm version 1.0.0 --no-git-tag-version`; Cargo
also moved `Cargo.lock` from format v3 to v4 (needs Rust 1.78+, CI uses stable).

### PR CI skips installer packaging
PR CI runs the equivalent of `scripts/verify.ps1 -NoBundle` (tests plus
`tauri build --no-bundle`), not the full verify. Bundling the MSI and NSIS
installers on every PR adds minutes for little signal: packaging rarely breaks
from app changes, and `release.yml` builds both installers on every `v*` tag
anyway (the full local verify builds them too). The README and CLAUDE.md say
this rather than claiming CI runs the same steps as the default verify.

### `scripts/screenshot.ps1` always removes its temp APPDATA
The temp folder with the seeded demo config is created, and the app launched,
inside the `try` whose `finally` deletes it. Previously
`Process.Start` ran before the `try`, so a failed launch (e.g. `-Exe`
pointing at an invalid executable) left a temp copy of the seed config behind.

### Rust tests that touch environment variables hold one lock
Tests that set an environment variable (USERNAME, APPDATA), or call code that reads one another test sets, start with `let _env = set_env(&[...]);` from `src-tauri/src/test_env.rs`. `cargo test` runs tests on parallel threads that share one process environment, so without it one test can overwrite another's value between set and read (this failed release run 50539338566, attempt 1). The guard takes one shared `std::sync::Mutex`, saves and sets the variables, and restores them when dropped, even if the test panics. We don't use `--test-threads=1`, which would only hide the race.
