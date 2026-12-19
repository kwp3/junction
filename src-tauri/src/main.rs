// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod defaults;
#[cfg(test)]
mod test_env;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::config::get_username,
            commands::config::load_config,
            commands::config::save_config,
            commands::open::open_in_explorer,
            commands::open::open_in_terminal,
            commands::open::open_in_vscode,
            defaults::get_defaults,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
