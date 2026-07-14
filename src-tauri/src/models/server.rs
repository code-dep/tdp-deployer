use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateServerNameRequest {
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateServerRequest {
    pub id: String,
    pub name: String,
    pub license_key: String,
    pub directory: String,

    pub project_name: Option<String>,
    pub description: Option<String>,
    pub tags: Option<String>,
    pub locale: Option<String>,
    pub max_clients: Option<u16>,
    pub steam_web_api_key: Option<String>,

    pub game_port: Option<u16>,
    pub tx_admin_port: Option<u16>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManagedServer {
    pub id: String,
    pub name: String,

    pub root_directory: String,
    pub binaries_directory: String,
    pub data_directory: String,

    pub project_name: String,
    pub description: String,
    pub tags: String,
    pub locale: String,
    pub max_clients: u16,

    pub game_port: u16,
    pub tx_admin_port: u16,

    pub artifact_url: String,

    pub status: String,
    pub process_id: Option<u32>,
    pub last_error: Option<String>,

    pub created_at: i64,
}

#[derive(Debug, Clone)]
pub struct StoredServer {
    pub server: ManagedServer,

    // Per ora salvate in SQLite.
    // Non vengono restituite da get_servers.
    pub license_key: String,
    pub steam_web_api_key: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerInstallProgress {
    pub server_id: String,
    pub stage: String,
    pub message: String,
    pub progress: u8,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerRuntimeState {
    pub server_id: String,
    pub status: String,
    pub process_id: Option<u32>,
    pub message: Option<String>,
}