use crate::{
    db::server_repository,
    models::server::ManagedServer,
    services::server_process,
};

use tauri::AppHandle;

pub fn update_server_name(
    app: &AppHandle,
    server_id: &str,
    name: &str,
) -> Result<ManagedServer, String> {
    server_repository::update_server_name(app, server_id, name)
}

pub fn delete_server(
    app: &AppHandle,
    server_id: &str,
) -> Result<(), String> {
    let server = server_repository::get_server_by_id(app, server_id)?
        .ok_or_else(|| format!("Server {server_id} was not found."))?;

    if matches!(
        server.status.as_str(),
        "running" | "starting" | "stopping"
    ) {
        let _ = server_process::stop_server(app, server_id);
    }

    server_repository::delete_server(app, server_id)
}
