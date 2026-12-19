use std::fs;
use std::path::PathBuf;

fn config_path() -> PathBuf {
    let app_data = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(app_data).join("Junction").join("config.json")
}

#[tauri::command]
pub fn get_username() -> String {
    std::env::var("USERNAME").unwrap_or_else(|_| "user".to_string())
}

#[tauri::command]
pub fn load_config() -> Result<String, String> {
    let path = config_path();
    if !path.exists() {
        return Ok(String::new());
    }
    fs::read_to_string(&path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_config(json: String) -> Result<(), String> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&path, json).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_env::set_env;

    #[test]
    fn test_config_path_contains_junction_and_config_json() {
        let _env = set_env(&[("APPDATA", "/tmp/test_appdata")]);
        let path = config_path();
        let s = path.to_string_lossy();
        assert!(s.contains("Junction"));
        assert!(s.contains("config.json"));
    }

    #[test]
    fn test_get_username_returns_nonempty() {
        // Reads USERNAME, which the defaults tests set.
        let _env = set_env(&[]);
        let username = get_username();
        assert!(!username.is_empty());
    }

    #[test]
    fn test_load_config_returns_empty_when_no_file() {
        let _env = set_env(&[("APPDATA", "/nonexistent/path/that/does/not/exist")]);
        let result = load_config();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), String::new());
    }
}
