use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct DefaultShortcut {
    pub id: String,
    pub name: String,
    pub path: String,
    pub action: String,
    #[serde(rename = "osTag")]
    pub os_tag: String,
}

#[tauri::command]
pub fn get_defaults() -> Vec<DefaultShortcut> {
    let username = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_else(|_| "user".to_string());
    vec![
        DefaultShortcut {
            id: "default-desktop".into(),
            name: "Desktop".into(),
            path: format!(r"C:\Users\{}\Desktop", username),
            action: "explorer".into(),
            os_tag: "windows".into(),
        },
        DefaultShortcut {
            id: "default-downloads".into(),
            name: "Downloads".into(),
            path: format!(r"C:\Users\{}\Downloads", username),
            action: "explorer".into(),
            os_tag: "windows".into(),
        },
        DefaultShortcut {
            id: "default-documents".into(),
            name: "Documents".into(),
            path: format!(r"C:\Users\{}\Documents", username),
            action: "explorer".into(),
            os_tag: "windows".into(),
        },
        DefaultShortcut {
            id: "default-c-root".into(),
            name: "C:\\ Root".into(),
            path: r"C:\\".into(),
            action: "explorer".into(),
            os_tag: "windows".into(),
        },
        DefaultShortcut {
            id: "default-wsl-home".into(),
            name: "Home".into(),
            path: "~".into(),
            action: "terminal".into(),
            os_tag: "wsl2".into(),
        },
        DefaultShortcut {
            id: "default-wsl-dev".into(),
            name: "Dev".into(),
            path: "~/dev".into(),
            action: "vscode".into(),
            os_tag: "wsl2".into(),
        },
        DefaultShortcut {
            id: "default-wsl-windows-drive".into(),
            name: "Windows Drive".into(),
            path: format!("/mnt/c/Users/{}", username),
            action: "explorer".into(),
            os_tag: "wsl2".into(),
        },
        DefaultShortcut {
            id: "default-wsl-root".into(),
            name: "Distro Root".into(),
            path: "/".into(),
            action: "terminal".into(),
            os_tag: "wsl2".into(),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env::set_env;

    #[test]
    fn test_get_defaults_returns_eight_shortcuts() {
        let _env = set_env(&[("USERNAME", "testuser")]);
        assert_eq!(get_defaults().len(), 8);
    }

    #[test]
    fn test_defaults_embed_username_in_windows_paths() {
        let _env = set_env(&[("USERNAME", "ken")]);
        let defaults = get_defaults();
        let desktop = defaults.iter().find(|s| s.name == "Desktop").unwrap();
        assert!(desktop.path.contains("ken"));
    }

    #[test]
    fn test_defaults_have_four_windows_and_four_wsl2() {
        let _env = set_env(&[("USERNAME", "testuser")]);
        let defaults = get_defaults();
        let win_count = defaults.iter().filter(|s| s.os_tag == "windows").count();
        let wsl_count = defaults.iter().filter(|s| s.os_tag == "wsl2").count();
        assert_eq!(win_count, 4);
        assert_eq!(wsl_count, 4);
    }
}
