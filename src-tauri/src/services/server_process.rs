use crate::{
    db::server_repository,
    models::server::{
        ManagedServer,
        ServerRuntimeState,
    },
    state::AppState,
};

use reqwest::blocking::Client;

use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
    process::{
        Child,
        Command,
        Stdio,
    },
    thread,
    time::{
        Duration,
        Instant,
    },
};

use tauri::{
    AppHandle,
    Emitter,
    Manager,
};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

const RUNTIME_EVENT: &str = "server-runtime-changed";

pub fn start_server(
    app: &AppHandle,
    server_id: &str,
) -> Result<ServerRuntimeState, String> {
    let server = get_server(app, server_id)?;

    remove_finished_process(app, server_id)?;

    {
        let state = app.state::<AppState>();

        let mut processes = state
            .processes
            .lock()
            .map_err(|_| {
                "Unable to access the process registry.".to_string()
            })?;

        if let Some(child) = processes.get_mut(server_id) {
            if child
                .try_wait()
                .map_err(|error| {
                    format!("Unable to inspect FXServer: {error}")
                })?
                .is_none()
            {
                return Ok(ServerRuntimeState {
                    server_id: server_id.to_string(),
                    status: "running".to_string(),
                    process_id: Some(child.id()),
                    message: Some(
                        "The server is already running.".to_string(),
                    ),
                });
            }
        }
    }

    update_and_emit(
        app,
        server_id,
        "starting",
        None,
        None,
        Some("Starting FXServer..."),
    )?;

    let spawn_result = spawn_fxserver(&server);

    let mut child = match spawn_result {
        Ok(child) => child,

        Err(error) => {
            update_and_emit(
                app,
                server_id,
                "error",
                None,
                Some(&error),
                Some("Unable to start FXServer."),
            )?;

            return Err(error);
        }
    };

    let process_id = child.id();

    let is_online = match wait_until_ready(
        &mut child,
        server.game_port,
        Duration::from_secs(30),
    ) {
        Ok(value) => value,

        Err(error) => {
            update_and_emit(
                app,
                server_id,
                "error",
                None,
                Some(&error),
                Some("FXServer terminated during startup."),
            )?;

            return Err(error);
        }
    };

    let state = app.state::<AppState>();

    state
        .processes
        .lock()
        .map_err(|_| {
            "Unable to access the process registry.".to_string()
        })?
        .insert(server_id.to_string(), child);

    let status = if is_online {
        "running"
    } else {
        "starting"
    };

    let message = if is_online {
        "FXServer is running."
    } else {
        "FXServer is still starting."
    };

    update_and_emit(
        app,
        server_id,
        status,
        Some(process_id),
        None,
        Some(message),
    )
}

pub fn stop_server(
    app: &AppHandle,
    server_id: &str,
) -> Result<ServerRuntimeState, String> {
    let server = get_server(app, server_id)?;

    update_and_emit(
        app,
        server_id,
        "stopping",
        server.process_id,
        None,
        Some("Stopping FXServer..."),
    )?;

    let state = app.state::<AppState>();

    let child = state
        .processes
        .lock()
        .map_err(|_| {
            "Unable to access the process registry.".to_string()
        })?
        .remove(server_id);

    let Some(mut child) = child else {
        if server_http_online(server.game_port) {
            let error = concat!(
                "The server appears to be online, but its process ",
                "was not started by this application session."
            );

            update_and_emit(
                app,
                server_id,
                "unmanaged",
                server.process_id,
                Some(error),
                Some(error),
            )?;

            return Err(error.to_string());
        }

        return update_and_emit(
            app,
            server_id,
            "offline",
            None,
            None,
            Some("The server is already offline."),
        );
    };

    if let Some(stdin) = child.stdin.as_mut() {
        writeln!(
            stdin,
            "quit \"Stopped from TDP Deployer\""
        )
        .map_err(|error| {
            format!("Unable to send quit command: {error}")
        })?;

        stdin.flush().map_err(|error| {
            format!("Unable to flush quit command: {error}")
        })?;
    }

    if !wait_for_exit(
        &mut child,
        Duration::from_secs(12),
    )? {
        child.kill().map_err(|error| {
            format!(
                "FXServer did not stop gracefully and could not be killed: {error}"
            )
        })?;

        let _ = child.wait();
    }

    update_and_emit(
        app,
        server_id,
        "offline",
        None,
        None,
        Some("FXServer has been stopped."),
    )
}

pub fn restart_server(
    app: &AppHandle,
    server_id: &str,
) -> Result<ServerRuntimeState, String> {
    let server = get_server(app, server_id)?;

    let is_managed = app
        .state::<AppState>()
        .processes
        .lock()
        .map_err(|_| {
            "Unable to access the process registry.".to_string()
        })?
        .contains_key(server_id);

    if is_managed || server_http_online(server.game_port) {
        stop_server(app, server_id)?;

        thread::sleep(Duration::from_millis(750));
    }

    start_server(app, server_id)
}

pub fn announce(
    app: &AppHandle,
    server_id: &str,
    message: &str,
) -> Result<ServerRuntimeState, String> {
    let message = validate_console_value(
        message,
        "Announcement",
    )?;

    send_console_command(
        app,
        server_id,
        &format!("say {message}"),
    )?;

    let server = get_server(app, server_id)?;

    Ok(ServerRuntimeState {
        server_id: server_id.to_string(),
        status: "running".to_string(),
        process_id: server.process_id,
        message: Some("Announcement sent.".to_string()),
    })
}

pub fn kick_player(
    app: &AppHandle,
    server_id: &str,
    player_id: u32,
    reason: &str,
) -> Result<ServerRuntimeState, String> {
    let reason = validate_console_value(
        reason,
        "Kick reason",
    )?;

    send_console_command(
        app,
        server_id,
        &format!("clientkick {player_id} {reason}"),
    )?;

    let server = get_server(app, server_id)?;

    Ok(ServerRuntimeState {
        server_id: server_id.to_string(),
        status: "running".to_string(),
        process_id: server.process_id,
        message: Some(format!(
            "Player {player_id} was kicked."
        )),
    })
}

pub fn send_console_command(
    app: &AppHandle,
    server_id: &str,
    command: &str,
) -> Result<(), String> {
    validate_console_value(
        command,
        "Console command",
    )?;

    let state = app.state::<AppState>();

    let mut processes = state
        .processes
        .lock()
        .map_err(|_| {
            "Unable to access the process registry.".to_string()
        })?;

    let child = processes
        .get_mut(server_id)
        .ok_or_else(|| {
            "The server process is not managed by this application session."
                .to_string()
        })?;

    if child
        .try_wait()
        .map_err(|error| {
            format!("Unable to inspect FXServer: {error}")
        })?
        .is_some()
    {
        return Err(
            "The FXServer process is no longer running.".to_string(),
        );
    }

    let stdin = child.stdin.as_mut().ok_or_else(|| {
        "FXServer standard input is unavailable.".to_string()
    })?;

    writeln!(stdin, "{command}").map_err(|error| {
        format!("Unable to write to FXServer console: {error}")
    })?;

    stdin.flush().map_err(|error| {
        format!("Unable to flush FXServer console: {error}")
    })
}

fn spawn_fxserver(
    server: &ManagedServer,
) -> Result<Child, String> {
    let binaries_directory =
        Path::new(&server.binaries_directory);

    let data_directory =
        Path::new(&server.data_directory);

    let executable =
        binaries_directory.join("FXServer.exe");

    if !executable.exists() {
        return Err(format!(
            "FXServer.exe was not found at {}.",
            executable.display()
        ));
    }

    if !data_directory.join("server.cfg").exists() {
        return Err(format!(
            "server.cfg was not found in {}.",
            data_directory.display()
        ));
    }

    let logs_directory =
        Path::new(&server.root_directory).join("logs");

    fs::create_dir_all(&logs_directory).map_err(|error| {
        format!(
            "Unable to create logs directory {}: {error}",
            logs_directory.display()
        )
    })?;

    let log_path =
        logs_directory.join("fxserver.log");

    let stdout = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .map_err(|error| {
            format!(
                "Unable to open log file {}: {error}",
                log_path.display()
            )
        })?;

    let stderr = stdout.try_clone().map_err(|error| {
        format!("Unable to clone log file handle: {error}")
    })?;

    let mut command = Command::new(&executable);

    command
        .current_dir(data_directory)
        .arg("+set")
        .arg("txAdminPort")
        .arg(server.tx_admin_port.to_string())
        .arg("+exec")
        .arg("server.cfg")
        .stdin(Stdio::piped())
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(stderr));

    #[cfg(target_os = "windows")]
    command.creation_flags(CREATE_NO_WINDOW);

    command.spawn().map_err(|error| {
        format!(
            "Unable to start {}: {error}",
            executable.display()
        )
    })
}

fn wait_until_ready(
    child: &mut Child,
    game_port: u16,
    timeout: Duration,
) -> Result<bool, String> {
    let client = Client::builder()
        .timeout(Duration::from_secs(1))
        .build()
        .map_err(|error| {
            format!("Unable to create health-check client: {error}")
        })?;

    let deadline = Instant::now() + timeout;

    while Instant::now() < deadline {
        if let Some(exit_status) = child
            .try_wait()
            .map_err(|error| {
                format!(
                    "Unable to inspect FXServer startup: {error}"
                )
            })?
        {
            return Err(format!(
                "FXServer terminated during startup with status {exit_status}."
            ));
        }

        let url = format!(
            "http://127.0.0.1:{game_port}/dynamic.json"
        );

        if client
            .get(url)
            .send()
            .map(|response| response.status().is_success())
            .unwrap_or(false)
        {
            return Ok(true);
        }

        thread::sleep(Duration::from_millis(500));
    }

    Ok(false)
}

fn server_http_online(game_port: u16) -> bool {
    Client::builder()
        .timeout(Duration::from_secs(1))
        .build()
        .and_then(|client| {
            client
                .get(format!(
                    "http://127.0.0.1:{game_port}/dynamic.json"
                ))
                .send()
        })
        .map(|response| response.status().is_success())
        .unwrap_or(false)
}

fn wait_for_exit(
    child: &mut Child,
    timeout: Duration,
) -> Result<bool, String> {
    let deadline = Instant::now() + timeout;

    while Instant::now() < deadline {
        if child
            .try_wait()
            .map_err(|error| {
                format!("Unable to inspect FXServer: {error}")
            })?
            .is_some()
        {
            return Ok(true);
        }

        thread::sleep(Duration::from_millis(100));
    }

    Ok(false)
}

fn remove_finished_process(
    app: &AppHandle,
    server_id: &str,
) -> Result<(), String> {
    let state = app.state::<AppState>();

    let mut processes = state
        .processes
        .lock()
        .map_err(|_| {
            "Unable to access the process registry.".to_string()
        })?;

    let should_remove = match processes.get_mut(server_id) {
        Some(child) => child
            .try_wait()
            .map_err(|error| {
                format!("Unable to inspect FXServer: {error}")
            })?
            .is_some(),

        None => false,
    };

    if should_remove {
        processes.remove(server_id);
    }

    Ok(())
}

fn get_server(
    app: &AppHandle,
    server_id: &str,
) -> Result<ManagedServer, String> {
    server_repository::get_server_by_id(
        app,
        server_id,
    )?
    .ok_or_else(|| {
        format!("Server {server_id} was not found.")
    })
}

fn update_and_emit(
    app: &AppHandle,
    server_id: &str,
    status: &str,
    process_id: Option<u32>,
    last_error: Option<&str>,
    message: Option<&str>,
) -> Result<ServerRuntimeState, String> {
    server_repository::update_runtime_status(
        app,
        server_id,
        status,
        process_id,
        last_error,
    )?;

    let payload = ServerRuntimeState {
        server_id: server_id.to_string(),
        status: status.to_string(),
        process_id,
        message: message.map(str::to_string),
    };

    let _ = app.emit(
        RUNTIME_EVENT,
        payload.clone(),
    );

    Ok(payload)
}

fn validate_console_value(
    value: &str,
    field_name: &str,
) -> Result<String, String> {
    let value = value.trim();

    if value.is_empty() {
        return Err(format!("{field_name} cannot be empty."));
    }

    if value
        .chars()
        .any(|character| matches!(character, '\r' | '\n' | '\0'))
    {
        return Err(format!(
            "{field_name} contains unsupported characters."
        ));
    }

    Ok(value.to_string())
}