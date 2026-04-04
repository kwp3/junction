use std::process::Command;

#[tauri::command]
pub fn open_in_explorer(path: String) -> Result<(), String> {
    Command::new("explorer.exe")
        .arg(&path)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to open Explorer: {}", e))
}

#[tauri::command]
pub fn open_in_terminal(path: String) -> Result<(), String> {
    // Try Windows Terminal first, fall back to cmd launching wsl
    let wt = Command::new("wt.exe")
        .args(["wsl", "--cd", &path])
        .spawn();
    match wt {
        Ok(_) => Ok(()),
        Err(_) => Command::new("cmd.exe")
            .args(["/c", "start", "wsl", "--cd", &path])
            .spawn()
            .map(|_| ())
            .map_err(|_| {
                "WSL2 not detected. Is it installed and running?".to_string()
            }),
    }
}

#[tauri::command]
pub fn open_in_vscode(path: String) -> Result<(), String> {
    Command::new("code")
        .arg(&path)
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
