use crate::{
    db::server_repository,
    models::config::{
        ServerConfigFile,
        ServerConfigFileContent,
        WriteServerConfigFileRequest,
    },
    models::console::{
        ConsoleLogChunk,
        ReadConsoleLogsRequest,
        SendConsoleCommandRequest,
    },
    models::server::{
        CreateServerRequest,
        ManagedServer,
        ServerRuntimeState,
        UpdateServerNameRequest,
    },
    services::{
        server_config_editor,
        server_console,
        server_installer,
        server_manager,
        server_process,
    },
};

use tauri::AppHandle;

#[tauri::command]
pub async fn create_server(
    app: AppHandle,
    request: CreateServerRequest,
) -> Result<ManagedServer, String> {
    let worker_app = app.clone();

    tauri::async_runtime::spawn_blocking(move || {
        server_installer::install_and_start(&worker_app, request)
    })
    .await
    .map_err(|error| format!("Server installation task failed: {error}"))?
}

#[tauri::command]
pub async fn get_servers(app: AppHandle) -> Result<Vec<ManagedServer>, String> {
    let worker_app = app.clone();

    tauri::async_runtime::spawn_blocking(move || server_repository::list_servers(&worker_app))
        .await
        .map_err(|error| format!("Server database task failed: {error}"))?
}

#[tauri::command]
pub async fn start_server(
    app: AppHandle,
    server_id: String,
) -> Result<ServerRuntimeState, String> {
    let worker_app = app.clone();

    tauri::async_runtime::spawn_blocking(move || {
        server_process::start_server(
            &worker_app,
            &server_id,
        )
    })
    .await
    .map_err(|error| {
        format!("Start task failed: {error}")
    })?
}

#[tauri::command]
pub async fn stop_server(
    app: AppHandle,
    server_id: String,
) -> Result<ServerRuntimeState, String> {
    let worker_app = app.clone();

    tauri::async_runtime::spawn_blocking(move || {
        server_process::stop_server(
            &worker_app,
            &server_id,
        )
    })
    .await
    .map_err(|error| {
        format!("Stop task failed: {error}")
    })?
}

#[tauri::command]
pub async fn restart_server(
    app: AppHandle,
    server_id: String,
) -> Result<ServerRuntimeState, String> {
    let worker_app = app.clone();

    tauri::async_runtime::spawn_blocking(move || {
        server_process::restart_server(
            &worker_app,
            &server_id,
        )
    })
    .await
    .map_err(|error| {
        format!("Restart task failed: {error}")
    })?
}

#[tauri::command]
pub async fn announce_server(
    app: AppHandle,
    server_id: String,
    message: String,
) -> Result<ServerRuntimeState, String> {
    let worker_app = app.clone();

    tauri::async_runtime::spawn_blocking(move || {
        server_process::announce(
            &worker_app,
            &server_id,
            &message,
        )
    })
    .await
    .map_err(|error| {
        format!("Announcement task failed: {error}")
    })?
}

#[tauri::command]
pub async fn kick_player(
    app: AppHandle,
    server_id: String,
    player_id: u32,
    reason: String,
) -> Result<ServerRuntimeState, String> {
    let worker_app = app.clone();

    tauri::async_runtime::spawn_blocking(move || {
        server_process::kick_player(
            &worker_app,
            &server_id,
            player_id,
            &reason,
        )
    })
    .await
    .map_err(|error| {
        format!("Kick task failed: {error}")
    })?
}

#[tauri::command]
pub async fn list_server_config_files(
    app: AppHandle,
    server_id: String,
) -> Result<Vec<ServerConfigFile>, String> {
    let worker_app = app.clone();

    tauri::async_runtime::spawn_blocking(move || {
        server_config_editor::list_config_files(
            &worker_app,
            &server_id,
        )
    })
    .await
    .map_err(|error| {
        format!("Config file listing task failed: {error}")
    })?
}

#[tauri::command]
pub async fn read_server_config_file(
    app: AppHandle,
    server_id: String,
    relative_path: String,
) -> Result<ServerConfigFileContent, String> {
    let worker_app = app.clone();

    tauri::async_runtime::spawn_blocking(move || {
        server_config_editor::read_config_file(
            &worker_app,
            &server_id,
            &relative_path,
        )
    })
    .await
    .map_err(|error| {
        format!("Config file read task failed: {error}")
    })?
}

#[tauri::command]
pub async fn write_server_config_file(
    app: AppHandle,
    server_id: String,
    request: WriteServerConfigFileRequest,
) -> Result<ServerConfigFileContent, String> {
    let worker_app = app.clone();

    tauri::async_runtime::spawn_blocking(move || {
        server_config_editor::write_config_file(
            &worker_app,
            &server_id,
            &request.relative_path,
            &request.content,
        )
    })
    .await
    .map_err(|error| {
        format!("Config file write task failed: {error}")
    })?
}

#[tauri::command]
pub async fn update_server_name(
    app: AppHandle,
    server_id: String,
    request: UpdateServerNameRequest,
) -> Result<ManagedServer, String> {
    let worker_app = app.clone();

    tauri::async_runtime::spawn_blocking(move || {
        server_manager::update_server_name(
            &worker_app,
            &server_id,
            &request.name,
        )
    })
    .await
    .map_err(|error| {
        format!("Update server name task failed: {error}")
    })?
}

#[tauri::command]
pub async fn delete_server(
    app: AppHandle,
    server_id: String,
) -> Result<(), String> {
    let worker_app = app.clone();

    tauri::async_runtime::spawn_blocking(move || {
        server_manager::delete_server(&worker_app, &server_id)
    })
    .await
    .map_err(|error| {
        format!("Delete server task failed: {error}")
    })?
}

#[tauri::command]
pub async fn read_server_console_logs(
    app: AppHandle,
    server_id: String,
    request: ReadConsoleLogsRequest,
) -> Result<ConsoleLogChunk, String> {
    let worker_app = app.clone();

    tauri::async_runtime::spawn_blocking(move || {
        server_console::read_console_logs(
            &worker_app,
            &server_id,
            request.offset,
            request.max_bytes,
        )
    })
    .await
    .map_err(|error| {
        format!("Console log read task failed: {error}")
    })?
}

#[tauri::command]
pub async fn send_server_console_command(
    app: AppHandle,
    server_id: String,
    request: SendConsoleCommandRequest,
) -> Result<(), String> {
    let worker_app = app.clone();

    tauri::async_runtime::spawn_blocking(move || {
        server_console::send_console_command(
            &worker_app,
            &server_id,
            &request.command,
        )
    })
    .await
    .map_err(|error| {
        format!("Console command task failed: {error}")
    })?
}