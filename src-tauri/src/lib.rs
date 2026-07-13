mod commands;
mod db;
mod models;
mod services;
mod state;

use crate::{commands::server_commands, db::server_repository, state::AppState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            server_repository::init_database(app.handle()).map_err(std::io::Error::other)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            server_commands::create_server,
            server_commands::get_servers,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
