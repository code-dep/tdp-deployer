use crate::{
    db::server_repository,
    models::server::{CreateServerRequest, ManagedServer, ServerInstallProgress, StoredServer},
    services::{
        artifact_service,
        server_config::{self, ServerConfig},
        server_process,
    },
    state::AppState,
};

use git2::Repository;
use reqwest::blocking::Client;
use std::{
    collections::HashSet,
    fs,
    net::{Ipv4Addr, TcpListener, UdpSocket},
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

const CFX_SERVER_DATA_REPOSITORY: &str = "https://github.com/citizenfx/cfx-server-data.git";

struct InstallationSettings {
    name: String,
    license_key: String,
    root_directory: PathBuf,

    project_name: String,
    description: String,
    tags: String,
    locale: String,
    max_clients: u16,
    steam_web_api_key: Option<String>,

    requested_game_port: Option<u16>,
    requested_tx_admin_port: Option<u16>,
}

pub fn install_and_start(
    app: &AppHandle,
    request: CreateServerRequest,
) -> Result<ManagedServer, String> {
    let state = app.state::<AppState>();

    let _installation_guard = state
        .installation_lock
        .lock()
        .map_err(|_| "Installation state lock was poisoned.".to_string())?;

    let server_id = Uuid::parse_str(&request.id.trim())
        .map_err(|_| "Invalid server installation ID.".to_string())?
        .to_string();

    let settings = normalize_request(request)?;

    emit_progress(
        app,
        &server_id,
        "preparing",
        "Preparing server installation...",
        2,
    );

    prepare_root_directory(&settings.root_directory)?;

    let (used_game_ports, used_tx_admin_ports) = server_repository::used_ports(app)?;

    let game_port = select_game_port(settings.requested_game_port, &used_game_ports)?;

    let tx_admin_port =
        select_tx_admin_port(settings.requested_tx_admin_port, &used_tx_admin_ports)?;

    let binaries_directory = settings.root_directory.join("server");
    let data_directory = settings.root_directory.join("server-data");

    if binaries_directory.exists() {
        return Err(format!("{} already exists.", binaries_directory.display()));
    }

    if data_directory.exists() {
        return Err(format!("{} already exists.", data_directory.display()));
    }

    let staging_directory = settings
        .root_directory
        .join(format!(".tdp-install-{server_id}"));

    let staging_binaries = staging_directory.join("server");
    let staging_data = staging_directory.join("server-data");
    let archive_path = staging_directory.join("server.7z");

    if staging_directory.exists() {
        fs::remove_dir_all(&staging_directory).map_err(|error| {
            format!(
                "Unable to clean previous staging directory {}: {error}",
                staging_directory.display()
            )
        })?;
    }

    fs::create_dir_all(&staging_directory).map_err(|error| {
        format!(
            "Unable to create staging directory {}: {error}",
            staging_directory.display()
        )
    })?;

    let installation_result = perform_installation(
        app,
        &server_id,
        &settings,
        game_port,
        &staging_directory,
        &staging_binaries,
        &staging_data,
        &archive_path,
        &binaries_directory,
        &data_directory,
    );

    let artifact_url = match installation_result {
        Ok(artifact_url) => artifact_url,

        Err(error) => {
            let _ = fs::remove_dir_all(&staging_directory);

            emit_progress(app, &server_id, "failed", &error, 100);

            return Err(error);
        }
    };

    let created_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("System time error: {error}"))?
        .as_secs() as i64;

    let mut server = ManagedServer {
        id: server_id.clone(),
        name: settings.name.clone(),

        root_directory: path_to_string(&settings.root_directory),
        binaries_directory: path_to_string(&binaries_directory),
        data_directory: path_to_string(&data_directory),

        project_name: settings.project_name.clone(),
        description: settings.description.clone(),
        tags: settings.tags.clone(),
        locale: settings.locale.clone(),
        max_clients: settings.max_clients,

        game_port,
        tx_admin_port,

        artifact_url,

        status: "starting".to_string(),
        process_id: None,
        last_error: None,

        created_at,
    };

    let stored_server = StoredServer {
        server: server.clone(),
        license_key: settings.license_key.clone(),
        steam_web_api_key: settings.steam_web_api_key.clone(),
    };

    emit_progress(
        app,
        &server_id,
        "database",
        "Saving server in the database...",
        94,
    );

    if let Err(error) = server_repository::insert_server(app, &stored_server) {
        let _ = fs::remove_dir_all(&binaries_directory);
        let _ = fs::remove_dir_all(&data_directory);

        return Err(error);
    }

    emit_progress(
        app,
        &server_id,
        "starting",
        "Starting FXServer...",
        97,
    );
    
    match server_process::start_server(
        app,
        &server_id,
    ) {
        Ok(runtime_state) => {
            server.status = runtime_state.status.clone();
            server.process_id = runtime_state.process_id;
            server.last_error = None;
    
            let message = runtime_state
                .message
                .as_deref()
                .unwrap_or("Server installed and started.");
    
            emit_progress(
                app,
                &server_id,
                "completed",
                message,
                100,
            );
        }
    
        Err(error) => {
            server.status = "error".to_string();
            server.process_id = None;
            server.last_error = Some(error.clone());
    
            /*
             * start_server aggiorna già normalmente il database,
             * ma questo aggiornamento difensivo copre eventuali errori
             * avvenuti prima dell'aggiornamento interno.
             */
            let _ = server_repository::update_runtime_status(
                app,
                &server_id,
                "error",
                None,
                Some(&error),
            );
    
            emit_progress(
                app,
                &server_id,
                "start_failed",
                &format!(
                    "Server installed, but FXServer could not start: {error}"
                ),
                100,
            );
        }
    }
    
    Ok(server)
}

#[allow(clippy::too_many_arguments)]
fn perform_installation(
    app: &AppHandle,
    server_id: &str,
    settings: &InstallationSettings,
    game_port: u16,
    staging_directory: &Path,
    staging_binaries: &Path,
    staging_data: &Path,
    archive_path: &Path,
    binaries_directory: &Path,
    data_directory: &Path,
) -> Result<String, String> {
    let client = Client::builder()
        .user_agent("TDP-Deployer/0.1")
        .connect_timeout(Duration::from_secs(30))
        .timeout(Duration::from_secs(20 * 60))
        .build()
        .map_err(|error| format!("Unable to create HTTP client: {error}"))?;

    emit_progress(
        app,
        server_id,
        "artifact",
        "Finding the recommended FiveM artifact...",
        5,
    );

    let artifact_url = artifact_service::resolve_recommended_artifact(&client)?;

    emit_progress(
        app,
        server_id,
        "downloading",
        "Downloading FiveM server binaries...",
        10,
    );

    artifact_service::download_artifact(
        &client,
        &artifact_url,
        archive_path,
        |download_progress| {
            let total_progress = 10 + ((u16::from(download_progress) * 35) / 100) as u8;

            emit_progress(
                app,
                server_id,
                "downloading",
                &format!("Downloading FiveM server binaries: {download_progress}%"),
                total_progress,
            );
        },
    )?;

    emit_progress(
        app,
        server_id,
        "extracting",
        "Extracting FiveM server binaries...",
        48,
    );

    artifact_service::extract_artifact(archive_path, staging_binaries)?;

    let executable = staging_binaries.join("FXServer.exe");

    if !executable.exists() {
        return Err(format!(
            "The artifact was extracted, but {} was not found.",
            executable.display()
        ));
    }

    emit_progress(app, server_id, "cloning", "Cloning cfx-server-data...", 68);

    Repository::clone(CFX_SERVER_DATA_REPOSITORY, staging_data)
        .map_err(|error| format!("Unable to clone cfx-server-data: {error}"))?;

    emit_progress(
        app,
        server_id,
        "configuring",
        "Generating server.cfg...",
        82,
    );

    server_config::write_server_config(
        staging_data,
        &ServerConfig {
            name: &settings.name,
            project_name: &settings.project_name,
            description: &settings.description,
            tags: &settings.tags,
            locale: &settings.locale,

            license_key: &settings.license_key,
            steam_web_api_key: settings.steam_web_api_key.as_deref(),

            game_port,
            max_clients: settings.max_clients,
        },
    )?;

    emit_progress(
        app,
        server_id,
        "committing",
        "Completing server installation...",
        90,
    );

    commit_installation(
        staging_binaries,
        staging_data,
        binaries_directory,
        data_directory,
    )?;

    // Rimangono soltanto l'archivio e l'eventuale cartella temporanea.
    let _ = fs::remove_dir_all(staging_directory);

    Ok(artifact_url)
}

fn commit_installation(
    staging_binaries: &Path,
    staging_data: &Path,
    binaries_directory: &Path,
    data_directory: &Path,
) -> Result<(), String> {
    fs::rename(staging_binaries, binaries_directory).map_err(|error| {
        format!(
            "Unable to move server binaries to {}: {error}",
            binaries_directory.display()
        )
    })?;

    if let Err(error) = fs::rename(staging_data, data_directory) {
        // Tentativo di rollback.
        let _ = fs::rename(binaries_directory, staging_binaries);

        return Err(format!(
            "Unable to move server data to {}: {error}",
            data_directory.display()
        ));
    }

    Ok(())
}

fn normalize_request(request: CreateServerRequest) -> Result<InstallationSettings, String> {
    let CreateServerRequest {
        id: _,
        name,
        license_key,
        directory,
        project_name,
        description,
        tags,
        locale,
        max_clients,
        steam_web_api_key,
        game_port,
        tx_admin_port,
    } = request;

    let name = required_config_value(name, "Server name")?;

    let license_key = required_config_value(license_key, "License key")?;

    let directory = directory.trim();

    if directory.is_empty() {
        return Err("Server directory is required.".to_string());
    }

    let root_directory = PathBuf::from(directory);

    if !root_directory.is_absolute() {
        return Err("Server directory must be an absolute path.".to_string());
    }

    let project_name =
        optional_config_value(project_name, &format!("{name} Project"), "Project name")?;

    let description = optional_config_value(
        description,
        "FiveM server managed by TDP Deployer",
        "Description",
    )?;

    let tags = optional_config_value(tags, "default", "Tags")?;

    let locale = optional_config_value(locale, "it-IT", "Locale")?;

    let max_clients = max_clients.unwrap_or(48);

    if !(1..=2048).contains(&max_clients) {
        return Err("Max clients must be between 1 and 2048.".to_string());
    }

    let steam_web_api_key = steam_web_api_key
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .map(|value| validate_config_value(value, "Steam Web API key"))
        .transpose()?;

    Ok(InstallationSettings {
        name,
        license_key,
        root_directory,

        project_name,
        description,
        tags,
        locale,
        max_clients,
        steam_web_api_key,

        requested_game_port: game_port,
        requested_tx_admin_port: tx_admin_port,
    })
}

fn required_config_value(value: String, field_name: &str) -> Result<String, String> {
    let value = value.trim().to_string();

    if value.is_empty() {
        return Err(format!("{field_name} is required."));
    }

    validate_config_value(value, field_name)
}

fn optional_config_value(
    value: Option<String>,
    default_value: &str,
    field_name: &str,
) -> Result<String, String> {
    let value = value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| default_value.to_string());

    validate_config_value(value, field_name)
}

fn validate_config_value(value: String, field_name: &str) -> Result<String, String> {
    if value
        .chars()
        .any(|character| matches!(character, '\r' | '\n' | '"' | '\0'))
    {
        return Err(format!("{field_name} contains unsupported characters."));
    }

    Ok(value)
}

fn prepare_root_directory(path: &Path) -> Result<(), String> {
    if path.exists() && !path.is_dir() {
        return Err(format!("{} is not a directory.", path.display()));
    }

    fs::create_dir_all(path).map_err(|error| {
        format!(
            "Unable to create server directory {}: {error}",
            path.display()
        )
    })
}

fn select_game_port(requested_port: Option<u16>, used_ports: &HashSet<u16>) -> Result<u16, String> {
    if let Some(port) = requested_port {
        if used_ports.contains(&port) {
            return Err(format!("Game port {port} is already assigned."));
        }

        if !game_port_is_available(port) {
            return Err(format!("Game port {port} is currently in use."));
        }

        return Ok(port);
    }

    find_available_port(30120, used_ports, game_port_is_available)
        .ok_or_else(|| "Unable to find an available FiveM game port.".to_string())
}

fn select_tx_admin_port(
    requested_port: Option<u16>,
    used_ports: &HashSet<u16>,
) -> Result<u16, String> {
    if let Some(port) = requested_port {
        if used_ports.contains(&port) {
            return Err(format!("txAdmin port {port} is already assigned."));
        }

        if !tcp_port_is_available(port) {
            return Err(format!("txAdmin port {port} is currently in use."));
        }

        return Ok(port);
    }

    find_available_port(40120, used_ports, tcp_port_is_available)
        .ok_or_else(|| "Unable to find an available txAdmin port.".to_string())
}

fn find_available_port<F>(
    starting_port: u16,
    used_ports: &HashSet<u16>,
    availability_check: F,
) -> Option<u16>
where
    F: Fn(u16) -> bool,
{
    for offset in 0..1000_u16 {
        let Some(port) = starting_port.checked_add(offset) else {
            break;
        };

        if used_ports.contains(&port) {
            continue;
        }

        if availability_check(port) {
            return Some(port);
        }
    }

    None
}

fn game_port_is_available(port: u16) -> bool {
    let tcp_listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port));

    let udp_socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port));

    tcp_listener.is_ok() && udp_socket.is_ok()
}

fn tcp_port_is_available(port: u16) -> bool {
    TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).is_ok()
}

fn path_to_string(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn emit_progress(app: &AppHandle, server_id: &str, stage: &str, message: &str, progress: u8) {
    let _ = app.emit(
        "server-install-progress",
        ServerInstallProgress {
            server_id: server_id.to_string(),
            stage: stage.to_string(),
            message: message.to_string(),
            progress,
        },
    );
}
