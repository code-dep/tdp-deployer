use crate::{
    db::server_repository,
    models::server::{CreateServerRequest, ManagedServer},
    services::server_installer,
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
