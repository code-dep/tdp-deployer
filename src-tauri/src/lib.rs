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
        
            server_commands::start_server,
            server_commands::stop_server,
            server_commands::restart_server,
            server_commands::announce_server,
            server_commands::kick_player,

            server_commands::list_server_config_files,
            server_commands::read_server_config_file,
            server_commands::write_server_config_file,

            server_commands::update_server_name,
            server_commands::delete_server,

            server_commands::read_server_console_logs,
            server_commands::send_server_console_command,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
