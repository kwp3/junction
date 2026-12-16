# Good first issues

Well-scoped starter tasks for new contributors. Each one is small, touches
only a few files, and has a clear "done when". These are drafts: a maintainer
will open them as GitHub issues with the `good first issue` label.

---

## 1. Add a search box to filter shortcuts

**Why:** once you have 15+ shortcuts, scanning the grid is slower than typing.

**Where:** `src/components/TopBar.tsx`, `src/App.tsx`, `src/components/CardGrid.tsx`

**Done when:**
- A search input in the top bar filters cards by name or path (case-insensitive) as you type.
- `Esc` clears the filter; an empty result shows a short "No shortcuts match" message.
- The filter never changes or saves the config. It is view-only.
- New Vitest test(s) in `tests/` cover filtering by name and by path.

---

## 2. Keyboard shortcuts: `1`–`9` open the first nine cards

**Why:** Junction is about speed; mouse-free use makes it a launcher.

**Where:** `src/App.tsx` (a `keydown` listener) and `src/components/ShortcutCard.tsx` (show a small number badge)

**Done when:**
- Pressing `1`–`9` triggers the same action as clicking that card (not while the add/edit form is open or edit mode is on).
- Each of the first nine cards shows a subtle number hint.
- Tests cover "key 2 triggers card 2" and "ignored while the form is open".

---

## 3. Remove leftover Vite/Tauri scaffold files

**Why:** unused files confuse new contributors.

**Where:** `src/App.css`, `src/index.css` (`main.tsx` imports `src/styles/index.css`),
`src/assets/react.svg`, `public/tauri.svg`, `public/vite.svg` (still used as the favicon in `index.html`)

**Done when:**
- Unused files are deleted (check with a search that nothing imports them).
- The favicon in `index.html` points at a Junction icon (e.g. copy `src-tauri/icons/32x32.png` to `public/`).
- `scripts/verify.ps1 -NoBundle` passes and the app looks identical.

---

## 4. Fill in app metadata (window title, Cargo description, authors)

**Why:** the window title is lowercase `junction` and `Cargo.toml` still says
`description = "A Tauri App"` and `authors = ["you"]`. That shows up in Windows'
installed-apps list and file properties.

**Where:** `src-tauri/tauri.conf.json` (`productName`, `app.windows[0].title`), `src-tauri/Cargo.toml`

**Done when:**
- The window title reads `Junction`; Cargo `description`/`authors` are real.
- The PR notes whether changing `productName` changes the installer file name
  and the install folder, so maintainers can decide whether it needs a release note.
  (Config location `%APPDATA%\Junction` must not change.)

---

## 5. Make Rust config tests independent of process-wide environment variables

**Why:** tests in `src-tauri/src/commands/config.rs` and `src-tauri/src/defaults.rs`
call `std::env::set_var` for `APPDATA`/`USERNAME`. `cargo test` runs tests in
parallel threads, so they can race; they pass today only because each assertion
happens to tolerate the other test's value. (Also, `set_var` is `unsafe` in the
Rust 2024 edition.)

**Where:** `src-tauri/src/commands/config.rs`, `src-tauri/src/defaults.rs`

**Done when:**
- The path/username logic is split into pure helpers that take the env value as
  a parameter (e.g. `config_path_from(app_data: Option<String>)`), with the
  `#[tauri::command]` functions as thin wrappers, so behaviour is unchanged.
- Tests call the pure helpers instead of mutating the environment.
- `cargo test` passes reliably, including with `-- --test-threads=16`.
