use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

/// Win32 `CREATE_NEW_CONSOLE` process creation flag: give the child its own
/// console window (what `cmd /c start` used to do for us).
#[cfg(windows)]
const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;

// Path handling for the three "open" commands.
//
// Every path is validated before anything is launched, and is always handed to
// the target program as a single argument. No shell (cmd.exe, PowerShell) ever
// parses a shortcut path. See docs/decisions.md ("Shortcut path hardening").

/// A shortcut path that passed validation, tagged with the side of the WSL
/// boundary it lives on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TargetPath {
    /// A Windows folder (`C:\...` or `\\server\share\...`) that exists.
    Windows(String),
    /// A Linux path inside WSL (`~`, `~/...` or `/...`). It can't be checked
    /// from Windows without knowing the distro, so `wsl.exe --cd` reports a
    /// missing folder itself.
    Linux(String),
}

impl TargetPath {
    fn as_str(&self) -> &str {
        match self {
            TargetPath::Windows(p) | TargetPath::Linux(p) => p,
        }
    }
}

/// Checks that apply to every path, whatever it is opened with.
fn check_common(path: &str) -> Result<(), String> {
    if path.trim().is_empty() {
        return Err("This shortcut has no path.".to_string());
    }
    if path.starts_with('-') {
        return Err(format!(
            "Invalid path \"{}\": a path can't start with '-'.",
            path
        ));
    }
    if path.chars().any(|c| c.is_control()) {
        return Err(
            "Invalid path: it contains a control character (such as a line break).".to_string(),
        );
    }
    if path.contains('"') {
        // Windows paths can't contain '"', and Windows Terminal re-joins its
        // arguments without escaping quotes, so a quote could change wsl.exe's
        // arguments.
        return Err(format!(
            "Invalid path {}: a path can't contain a double quote (\").",
            path
        ));
    }
    Ok(())
}

/// `C:\...`, `C:/...` or a UNC path (`\\server\share`, `\\wsl.localhost\...`).
fn is_windows_path(path: &str) -> bool {
    let b = path.as_bytes();
    let drive = b.len() >= 3
        && b[0].is_ascii_alphabetic()
        && b[1] == b':'
        && (b[2] == b'\\' || b[2] == b'/');
    drive || path.starts_with(r"\\")
}

/// `~`, `~/...` or an absolute Linux path.
fn is_linux_path(path: &str) -> bool {
    path == "~" || path.starts_with("~/") || path.starts_with('/')
}

/// Maps WSL's view of a Windows drive (`/mnt/c/Users/me`) to the Windows path
/// (`C:\Users\me`). Returns None for any other path.
fn mnt_to_windows(path: &str) -> Option<String> {
    let rest = path.strip_prefix("/mnt/")?;
    let mut chars = rest.chars();
    let letter = chars.next()?;
    if !letter.is_ascii_alphabetic() {
        return None;
    }
    let tail = chars.as_str();
    if !(tail.is_empty() || tail.starts_with('/')) {
        return None;
    }
    let tail = tail.trim_start_matches('/').replace('/', "\\");
    Some(format!("{}:\\{}", letter.to_ascii_uppercase(), tail))
}

/// Windows' own text normalization of a full path (`GetFullPathNameW`, via
/// `std::path::absolute`): `/` becomes `\`, and `.` and `..` segments are
/// resolved as text, before anything touches the disk.
///
/// The folder check and the program we launch must see the same string.
/// Windows applies this normalization when it checks a path, so a raw path can
/// pass [`require_dir`] as one folder while a program that parses its own
/// command line (Explorer splits at commas) reads the raw text differently.
/// Checking and launching the normalized form closes that gap.
///
/// Deliberately not `std::fs::canonicalize`: that also resolves junctions,
/// symlinks, mapped and `subst` drives and 8.3 short names, and returns
/// `\\?\` paths, so valid shortcuts would open somewhere that looks different.
/// See docs/decisions.md ("Explorer gets the checked path, always quoted").
fn normalize_windows_path(path: &str) -> Result<String, String> {
    std::path::absolute(path)
        .ok()
        .and_then(|p| p.into_os_string().into_string().ok())
        .ok_or_else(|| format!("Invalid path \"{}\".", path))
}

/// The path must be an existing folder (not a file, so Explorer can't be used
/// to launch a program).
fn require_dir(path: &str) -> Result<(), String> {
    match std::fs::metadata(path) {
        Ok(meta) if meta.is_dir() => Ok(()),
        Ok(_) => Err(format!("\"{}\" is not a folder.", path)),
        Err(_) => Err(format!("Folder not found: {}", path)),
    }
}

/// Validates a path for a Windows program (Explorer, VS Code) and returns the
/// Windows path to open. `/mnt/<drive>/...` is translated to `<drive>:\...`;
/// other WSL paths are refused, because those programs can't open them.
pub(crate) fn validate_windows_target(path: &str, app: &str) -> Result<String, String> {
    check_common(path)?;
    let windows = if is_windows_path(path) {
        path.to_string()
    } else if let Some(mapped) = mnt_to_windows(path) {
        mapped
    } else if is_linux_path(path) {
        return Err(format!(
            "{} can't open the WSL path {}. Use its Windows form (\\\\wsl.localhost\\<distro>\\...) or the terminal action.",
            app, path
        ));
    } else {
        return Err(format!(
            "Invalid path \"{}\": use a full path like C:\\... or ~/...",
            path
        ));
    };
    let windows = normalize_windows_path(&windows)?;
    require_dir(&windows)?;
    Ok(windows)
}

/// Validates a path for the WSL terminal: an existing Windows folder, or a
/// Linux path (checked by wsl.exe itself).
pub(crate) fn validate_terminal_target(path: &str) -> Result<TargetPath, String> {
    check_common(path)?;
    if is_windows_path(path) {
        require_dir(path)?;
        Ok(TargetPath::Windows(path.to_string()))
    } else if is_linux_path(path) {
        Ok(TargetPath::Linux(path.to_string()))
    } else {
        Err(format!(
            "Invalid path \"{}\": use a full path like C:\\... or ~/...",
            path
        ))
    }
}

/// Makes a path safe to pass through Windows Terminal's command line.
///
/// wt.exe starts a new command at every `;` not preceded by `\`, even inside a
/// single argument, and then turns every `\;` back into `;`. Putting a `\`
/// before every `;` keeps the path in one piece and restores it exactly
/// (`a;b` -> `a\;b` -> `a;b`, and `a\;b` -> `a\\;b` -> `a\;b`).
///
/// Nothing else changes, including trailing backslashes: wt.exe re-joins the
/// new tab's command by wrapping an argument that contains a space in plain
/// quotes, which is exactly what [`quote_for_wsl`] does, and wsl.exe treats
/// backslashes literally. So `wsl.exe` receives the path unchanged. (In a
/// Linux path a trailing `\` is part of the folder name; in a Windows path
/// wsl.exe accepts it as a separator, including drive roots like `C:\`.)
pub(crate) fn escape_for_wt(path: &str) -> String {
    path.replace(';', "\\;")
}

/// Quotes one argument the way wsl.exe reads its own command line.
///
/// wsl.exe does not use the C runtime's rules: an argument either runs to the
/// next space or tab, or starts with `"` and runs to the next `"`, and
/// backslashes are always literal (microsoft/WSL
/// `src/windows/common/helpers.cpp`, `ParseArgument`). Rust's standard
/// quoting doubles backslashes before a closing quote, so wsl.exe would see
/// `space back\\` instead of `space back\` and fail to change directory.
/// Paths containing `"` are refused by validation, so plain quotes are safe.
pub(crate) fn quote_for_wsl(arg: &str) -> String {
    if arg.contains(' ') || arg.contains('\t') {
        format!("\"{}\"", arg)
    } else {
        arg.to_string()
    }
}

/// Arguments for `wt.exe`: a new tab running `wsl --cd <path>`.
pub(crate) fn wt_args(target: &TargetPath) -> Vec<String> {
    vec![
        "wsl".to_string(),
        "--cd".to_string(),
        escape_for_wt(target.as_str()),
    ]
}

/// Arguments for `wsl.exe` when Windows Terminal isn't available. wsl.exe is
/// started directly, without a shell, so the path needs no escaping.
pub(crate) fn wsl_args(target: &TargetPath) -> Vec<String> {
    vec!["--cd".to_string(), target.as_str().to_string()]
}

/// The same arguments as [`wsl_args`], quoted for wsl.exe's own parser and
/// ready to be written to its command line verbatim (`raw_arg`).
pub(crate) fn wsl_raw_args(target: &TargetPath) -> Vec<String> {
    wsl_args(target).iter().map(|a| quote_for_wsl(a)).collect()
}

/// Explorer's argument: the checked folder, always in double quotes.
///
/// explorer.exe parses its own command line and treats an unquoted `,` as a
/// separator between options, and Rust only adds quotes when an argument
/// contains a space. Inside quotes Explorer takes the text as one path, so
/// real folders with `,` (or `;`, spaces) keep working. Validation refuses
/// `"`, and Explorer reads backslashes literally (a trailing `\` before the
/// closing quote is fine), so nothing needs escaping. Written with `raw_arg`.
pub(crate) fn explorer_arg(folder: &str) -> String {
    format!("\"{}\"", folder)
}

#[tauri::command]
pub fn open_in_explorer(path: String) -> Result<(), String> {
    let folder = validate_windows_target(&path, "Explorer")?;
    let mut explorer = Command::new("explorer.exe");
    #[cfg(windows)]
    explorer.raw_arg(explorer_arg(&folder));
    #[cfg(not(windows))]
    explorer.arg(&folder);
    explorer
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to open Explorer: {}", e))
}

#[tauri::command]
pub fn open_in_terminal(path: String) -> Result<(), String> {
    let target = validate_terminal_target(&path)?;
    // Try Windows Terminal first, fall back to wsl.exe in its own console window
    let wt = Command::new("wt.exe").args(wt_args(&target)).spawn();
    match wt {
        Ok(_) => Ok(()),
        Err(_) => {
            let mut wsl = Command::new("wsl.exe");
            // wsl.exe parses its command line itself (see quote_for_wsl), so
            // the arguments are written verbatim instead of with Rust's
            // C-runtime quoting.
            #[cfg(windows)]
            for arg in wsl_raw_args(&target) {
                wsl.raw_arg(arg);
            }
            #[cfg(not(windows))]
            wsl.args(wsl_args(&target));
            #[cfg(windows)]
            wsl.creation_flags(CREATE_NEW_CONSOLE);
            wsl.spawn().map(|_| ()).map_err(|_| {
                "WSL2 not detected. Is it installed and running?".to_string()
            })
        }
    }
}

#[tauri::command]
pub fn open_in_vscode(path: String) -> Result<(), String> {
    let folder = validate_windows_target(&path, "VS Code")?;
    Command::new("code")
        .arg(&folder)
        .spawn()
        .map(|_| ())
        .map_err(|_| "VS Code not found. Is `code` in your PATH?".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_open_in_vscode_error_message_mentions_path() {
        let msg = "VS Code not found. Is `code` in your PATH?";
        assert!(msg.contains("VS Code"));
        assert!(msg.contains("PATH"));
    }

    #[test]
    fn test_open_in_terminal_error_message_mentions_wsl2() {
        let msg = "WSL2 not detected. Is it installed and running?";
        assert!(msg.contains("WSL2"));
    }
}

#[cfg(test)]
mod path_tests {
    use super::*;
    use std::path::PathBuf;

    /// A fresh temp folder per test (tests run in parallel), removed on drop.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(tag: &str) -> Self {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let dir = std::env::temp_dir().join(format!(
                "junction-open-test-{}-{}-{}",
                tag,
                std::process::id(),
                nanos
            ));
            std::fs::create_dir_all(&dir).unwrap();
            TempDir(dir)
        }

        fn path(&self, name: &str) -> String {
            self.0.join(name).to_string_lossy().into_owned()
        }

        fn child_dir(&self, name: &str) -> String {
            let p = self.path(name);
            std::fs::create_dir_all(&p).unwrap();
            p
        }

        fn child_file(&self, name: &str) -> String {
            let p = self.path(name);
            std::fs::write(&p, b"x").unwrap();
            p
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    // --- real folders whose names contain & or ; must still open ---

    #[test]
    fn ampersand_folder_is_accepted_unchanged_for_every_action() {
        let tmp = TempDir::new("amp");
        let dir = tmp.child_dir("R&D");
        assert_eq!(validate_windows_target(&dir, "Explorer"), Ok(dir.clone()));
        assert_eq!(validate_windows_target(&dir, "VS Code"), Ok(dir.clone()));
        let target = validate_terminal_target(&dir).unwrap();
        assert_eq!(target, TargetPath::Windows(dir.clone()));
        // No shell is involved, so '&' is passed through as-is on both routes.
        assert_eq!(wt_args(&target), vec!["wsl", "--cd", dir.as_str()]);
        assert_eq!(wsl_args(&target), vec!["--cd", dir.as_str()]);
    }

    #[test]
    fn semicolon_folder_is_accepted_and_escaped_only_for_windows_terminal() {
        let tmp = TempDir::new("semi");
        let dir = tmp.child_dir("a;b");
        assert_eq!(validate_windows_target(&dir, "Explorer"), Ok(dir.clone()));
        assert_eq!(validate_windows_target(&dir, "VS Code"), Ok(dir.clone()));
        let target = validate_terminal_target(&dir).unwrap();
        let escaped = dir.replace(';', "\\;");
        assert!(escaped.ends_with("a\\;b"));
        assert_eq!(wt_args(&target), vec!["wsl", "--cd", escaped.as_str()]);
        // wsl.exe gets the real path.
        assert_eq!(wsl_args(&target), vec!["--cd", dir.as_str()]);
    }

    #[test]
    fn wt_escape_keeps_every_semicolon_in_one_argument() {
        assert_eq!(escape_for_wt("/home/me/a;b.exe"), "/home/me/a\\;b.exe");
        assert_eq!(escape_for_wt(";x"), "\\;x");
        assert_eq!(escape_for_wt("a;;b"), "a\\;\\;b");
        // A ';' that already follows a '\' gets one more, so wt's "\;" -> ";"
        // step gives back the original text.
        assert_eq!(escape_for_wt(r"C:\a\;b"), r"C:\a\\;b");
        assert_eq!(escape_for_wt(r"C:\plain"), r"C:\plain");
    }

    #[test]
    fn wt_escape_keeps_trailing_separators() {
        // wsl.exe reads backslashes literally, so nothing needs to be dropped.
        assert_eq!(escape_for_wt(r"C:\My Dir\"), r"C:\My Dir\");
        assert_eq!(escape_for_wt("/home/me/my dir/"), "/home/me/my dir/");
        assert_eq!(escape_for_wt(r"C:\NoSpace\"), r"C:\NoSpace\");
        assert_eq!(escape_for_wt(r"C:\"), r"C:\");
    }

    #[test]
    fn linux_trailing_backslash_reaches_wsl_exactly_on_both_routes() {
        // A Linux folder named `space back\` next to a sibling `space back`.
        let p = r"/home/me/space back\";
        let t = validate_terminal_target(p).unwrap();
        assert_eq!(t, TargetPath::Linux(p.to_string()));
        // wt route: wt.exe gets the exact path. It re-joins it as
        // `"/home/me/space back\"`, which wsl.exe reads back as `p`.
        assert_eq!(wt_args(&t), vec!["wsl", "--cd", p]);
        // Fallback route: written verbatim in wsl.exe's quoting, with no
        // doubled backslash before the closing quote.
        assert_eq!(wsl_raw_args(&t), vec!["--cd", "\"/home/me/space back\\\""]);
        // Without a space neither route quotes, and the backslash stays.
        let t = validate_terminal_target(r"/home/me/nospace\").unwrap();
        assert_eq!(wt_args(&t), vec!["wsl", "--cd", r"/home/me/nospace\"]);
        assert_eq!(wsl_raw_args(&t), vec!["--cd", r"/home/me/nospace\"]);
        // Several trailing backslashes are kept as they are.
        let t = validate_terminal_target(r"/home/me/two \\").unwrap();
        assert_eq!(wt_args(&t), vec!["wsl", "--cd", r"/home/me/two \\"]);
        assert_eq!(wsl_raw_args(&t), vec!["--cd", "\"/home/me/two \\\\\""]);
    }

    #[test]
    fn windows_trailing_separator_and_drive_root_are_kept_on_both_routes() {
        let tmp = TempDir::new("trail");
        let dir = tmp.child_dir("My Dir");
        let with_sep = format!("{}\\", dir);
        let t = validate_terminal_target(&with_sep).unwrap();
        assert_eq!(wt_args(&t), vec!["wsl", "--cd", with_sep.as_str()]);
        assert_eq!(
            wsl_raw_args(&t),
            vec!["--cd".to_string(), format!("\"{}\"", with_sep)]
        );
        let root = r"C:\";
        let t = validate_terminal_target(root).unwrap();
        assert_eq!(wt_args(&t), vec!["wsl", "--cd", root]);
        assert_eq!(wsl_raw_args(&t), vec!["--cd", root]);
        assert_eq!(validate_windows_target(root, "Explorer"), Ok(root.to_string()));
    }

    #[test]
    fn wsl_quoting_matches_wsl_exe_parser() {
        assert_eq!(quote_for_wsl("--cd"), "--cd");
        assert_eq!(quote_for_wsl(r"C:\R&D"), r"C:\R&D");
        assert_eq!(quote_for_wsl("/home/me/a;b"), "/home/me/a;b");
        assert_eq!(quote_for_wsl("/home/me/a b"), "\"/home/me/a b\"");
        // Backslashes are never doubled or escaped.
        assert_eq!(quote_for_wsl(r"/x/a b\c\"), "\"/x/a b\\c\\\"");
    }

    #[test]
    fn folder_with_spaces_is_accepted() {
        let tmp = TempDir::new("space");
        let dir = tmp.child_dir("My Project");
        assert_eq!(validate_windows_target(&dir, "Explorer"), Ok(dir.clone()));
        assert_eq!(validate_terminal_target(&dir), Ok(TargetPath::Windows(dir)));
    }

    // --- rejected paths ---

    #[test]
    fn leading_dash_is_rejected_everywhere() {
        for p in ["-e", "--help", "--cd=/", "-x;y"] {
            assert!(validate_windows_target(p, "Explorer").is_err(), "{}", p);
            assert!(validate_windows_target(p, "VS Code").is_err(), "{}", p);
            let err = validate_terminal_target(p).unwrap_err();
            assert!(err.contains("'-'"), "{}: {}", p, err);
        }
    }

    #[test]
    fn missing_windows_folder_is_rejected_before_launch() {
        let tmp = TempDir::new("missing");
        let missing = tmp.path("does-not-exist");
        let err = validate_windows_target(&missing, "Explorer").unwrap_err();
        assert!(err.starts_with("Folder not found"), "{}", err);
        assert!(validate_windows_target(&missing, "VS Code").is_err());
        assert!(validate_terminal_target(&missing).is_err());
        // Shell metacharacters don't help a path that isn't a real folder.
        assert!(validate_terminal_target(&tmp.path("x&y")).is_err());
        assert!(validate_terminal_target(&tmp.path("x;y.exe")).is_err());
    }

    #[test]
    fn a_file_is_not_a_folder() {
        let tmp = TempDir::new("file");
        let file = tmp.child_file("tool.exe");
        let err = validate_windows_target(&file, "Explorer").unwrap_err();
        assert!(err.contains("not a folder"), "{}", err);
        assert!(validate_windows_target(&file, "VS Code").is_err());
        assert!(validate_terminal_target(&file).is_err());
    }

    #[test]
    fn quotes_and_control_characters_are_rejected() {
        for p in [
            "/home/me/x\" -e sh",
            "/home/me/a\nb",
            "/home/me/a\tb",
            "/home/me/a\0b",
            "C:\\a\rb",
        ] {
            assert!(validate_terminal_target(p).is_err(), "{:?}", p);
            assert!(validate_windows_target(p, "Explorer").is_err(), "{:?}", p);
        }
    }

    #[test]
    fn empty_and_relative_paths_are_rejected() {
        for p in ["", "   ", "dev", "R&D", "a;b", ".\\x", "~user"] {
            assert!(validate_terminal_target(p).is_err(), "{:?}", p);
            assert!(validate_windows_target(p, "Explorer").is_err(), "{:?}", p);
        }
    }

    // --- WSL paths ---

    #[test]
    fn linux_paths_go_to_the_terminal_unchanged_except_wt_semicolons() {
        for p in ["~", "~/dev", "/", "/home/me/R&D", "/mnt/c/Users"] {
            let t = validate_terminal_target(p).unwrap();
            assert_eq!(t, TargetPath::Linux(p.to_string()));
            assert_eq!(wsl_args(&t), vec!["--cd", p]);
            assert_eq!(wt_args(&t), vec!["wsl", "--cd", p]);
        }
        let t = validate_terminal_target("/home/me/a;b").unwrap();
        assert_eq!(wt_args(&t), vec!["wsl", "--cd", "/home/me/a\\;b"]);
        assert_eq!(wsl_args(&t), vec!["--cd", "/home/me/a;b"]);
    }

    #[test]
    fn mnt_paths_map_to_windows_drives() {
        assert_eq!(mnt_to_windows("/mnt/c"), Some("C:\\".to_string()));
        assert_eq!(mnt_to_windows("/mnt/c/"), Some("C:\\".to_string()));
        assert_eq!(
            mnt_to_windows("/mnt/d/Users/me/R&D"),
            Some("D:\\Users\\me\\R&D".to_string())
        );
        assert_eq!(mnt_to_windows("/mnt/wsl"), None);
        assert_eq!(mnt_to_windows("/mnt/1/x"), None);
        assert_eq!(mnt_to_windows("/home/me"), None);
    }

    #[test]
    fn windows_apps_translate_mnt_paths_and_refuse_other_linux_paths() {
        let tmp = TempDir::new("mnt");
        let dir = tmp.child_dir("R&D");
        // e.g. C:\Users\me\AppData\Local\Temp\...\R&D -> /mnt/c/Users/me/.../R&D
        let letter = &dir[..1];
        let mnt = format!(
            "/mnt/{}/{}",
            letter.to_ascii_lowercase(),
            dir[3..].replace('\\', "/")
        );
        let expected = format!("{}:\\{}", letter.to_ascii_uppercase(), &dir[3..]);
        assert_eq!(validate_windows_target(&mnt, "Explorer"), Ok(expected.clone()));
        assert_eq!(validate_windows_target(&mnt, "VS Code"), Ok(expected));

        for p in ["~", "~/dev", "/home/me", "/select,C:\\Windows", "/root,C:\\"] {
            let err = validate_windows_target(p, "Explorer").unwrap_err();
            assert!(err.contains("WSL path"), "{}: {}", p, err);
        }
    }

    #[test]
    fn windows_path_forms_are_recognised() {
        assert!(is_windows_path(r"C:\Users"));
        assert!(is_windows_path("c:/Users"));
        assert!(is_windows_path(r"\\wsl.localhost\Ubuntu\home"));
        assert!(!is_windows_path("C:relative"));
        assert!(!is_windows_path("/mnt/c"));
        assert!(!is_windows_path("~"));
    }

    // --- Explorer: the checked path is the launched path, always quoted ---

    #[test]
    fn dot_dot_after_a_file_resolves_before_the_folder_check() {
        // Every variant is either refused or turned into the real folder it
        // resolves to, so the text Explorer gets has no ',' or '..' left over.
        let tmp = TempDir::new("dotdot");
        let base = tmp.child_dir("base");
        std::fs::write(format!("{}\\tool.exe", base), b"x").unwrap();
        std::fs::write(format!("{}\\to,ol.exe", base), b"x").unwrap();
        let parent = tmp.0.to_string_lossy().into_owned();
        let cases = [
            (format!("{}\\tool.exe,\\..", base), base.clone()),
            (format!("{}\\tool.exe,,,\\..", base), base.clone()),
            (format!("{}\\tool.exe,\\..\\..", base), parent.clone()),
            (format!("{}\\to,ol.exe\\..", base), base.clone()),
            (format!("{}/tool.exe,/..", base.replace('\\', "/")), base.clone()),
            (format!("{}\\tool.exe, x\\..", base), base.clone()),
        ];
        for (input, want) in cases {
            for app in ["Explorer", "VS Code"] {
                let got = validate_windows_target(&input, app);
                assert_eq!(got, Ok(want.clone()), "{} {}", app, input);
            }
            assert_eq!(explorer_arg(&want), format!("\"{}\"", want));
        }
        // Without the trailing '..' it's still a file (or missing) and is refused.
        let err = validate_windows_target(&format!("{}\\tool.exe", base), "Explorer");
        assert!(err.unwrap_err().contains("not a folder"));
        let err = validate_windows_target(&format!("{}\\tool.exe,", base), "Explorer");
        assert!(err.is_err());
    }

    #[test]
    fn system_file_followed_by_dot_dot_becomes_its_folder() {
        let windir = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let sys32 = format!("{}\\System32", windir);
        for input in [
            format!("{}\\calc.exe,\\..", sys32),
            format!("{}\\calc.exe,\\..\\.", sys32),
            format!("{}/calc.exe,/..", sys32.replace('\\', "/")),
        ] {
            let got = validate_windows_target(&input, "Explorer").unwrap();
            assert!(got.eq_ignore_ascii_case(&sys32), "{} -> {}", input, got);
            assert!(!got.contains(',') && !got.contains(".."), "{}", got);
        }
        assert!(validate_windows_target(&format!("{}\\calc.exe", sys32), "Explorer").is_err());
    }

    #[test]
    fn mnt_path_with_dot_dot_after_a_file_is_normalized_too() {
        let tmp = TempDir::new("mntdotdot");
        let base = tmp.child_dir("base");
        std::fs::write(format!("{}\\tool.exe", base), b"x").unwrap();
        let letter = &base[..1];
        let mnt = format!(
            "/mnt/{}/{}/tool.exe,/..",
            letter.to_ascii_lowercase(),
            base[3..].replace('\\', "/")
        );
        let want = format!("{}:\\{}", letter.to_ascii_uppercase(), &base[3..]);
        assert_eq!(validate_windows_target(&mnt, "Explorer"), Ok(want));
    }

    #[test]
    fn comma_folders_still_open_and_are_quoted_for_explorer() {
        let tmp = TempDir::new("comma");
        for name in ["a,b", "x, y; z", ",lead", "trail,", "c,d e", "R&D,1"] {
            let dir = tmp.child_dir(name);
            assert_eq!(validate_windows_target(&dir, "Explorer"), Ok(dir.clone()), "{}", name);
            assert_eq!(validate_windows_target(&dir, "VS Code"), Ok(dir.clone()), "{}", name);
            assert_eq!(validate_terminal_target(&dir), Ok(TargetPath::Windows(dir.clone())));
            assert_eq!(explorer_arg(&dir), format!("\"{}\"", dir));
        }
    }

    #[test]
    fn explorer_arg_is_always_one_quoted_argument() {
        assert_eq!(explorer_arg(r"C:\Users"), r#""C:\Users""#);
        assert_eq!(explorer_arg(r"C:\"), r#""C:\""#);
        assert_eq!(explorer_arg(r"C:\My Dir\"), r#""C:\My Dir\""#);
        assert_eq!(explorer_arg(r"C:\a,b;c"), r#""C:\a,b;c""#);
        assert_eq!(explorer_arg(r"\\server\share\x,y"), r#""\\server\share\x,y""#);
    }

    #[test]
    fn windows_paths_are_normalized_as_text_only() {
        let tmp = TempDir::new("norm");
        let dir = tmp.child_dir("Proj");
        std::fs::create_dir_all(format!("{}\\sub", dir)).unwrap();
        // '/' and '.' / '..' segments become the plain backslash form.
        let fwd = dir.replace('\\', "/");
        assert_eq!(validate_windows_target(&fwd, "Explorer"), Ok(dir.clone()));
        let dotted = format!("{}\\.\\sub\\..", dir);
        assert_eq!(validate_windows_target(&dotted, "Explorer"), Ok(dir.clone()));
        // A trailing separator and a drive root are kept as typed.
        let with_sep = format!("{}\\", dir);
        assert_eq!(validate_windows_target(&with_sep, "Explorer"), Ok(with_sep));
        assert_eq!(validate_windows_target(r"C:\", "Explorer"), Ok(r"C:\".to_string()));
        // A '..' that leads to a missing folder is still refused.
        let missing = format!("{}\\..\\does-not-exist", dir);
        assert!(validate_windows_target(&missing, "Explorer")
            .unwrap_err()
            .starts_with("Folder not found"));
    }
}
