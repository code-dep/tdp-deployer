use crate::state::AppState;

use std::{
    fs::{self, OpenOptions},
    path::Path,
    process::{Command, Stdio},
    thread,
    time::Duration,
};

use tauri::{AppHandle, Manager};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

pub fn start_server(
    app: &AppHandle,
    server_id: &str,
    root_directory: &Path,
    binaries_directory: &Path,
    data_directory: &Path,
    tx_admin_port: u16,
) -> Result<u32, String> {
    let executable = binaries_directory.join("FXServer.exe");

    if !executable.exists() {
        return Err(format!(
            "FXServer.exe was not found in {}.",
            executable.display()
        ));
    }

    let logs_directory = root_directory.join("logs");

    fs::create_dir_all(&logs_directory).map_err(|error| {
        format!(
            "Unable to create logs directory {}: {error}",
            logs_directory.display()
        )
    })?;

    let log_path = logs_directory.join("fxserver.log");

    let stdout_log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .map_err(|error| format!("Unable to open log file {}: {error}", log_path.display()))?;

    let stderr_log = stdout_log
        .try_clone()
        .map_err(|error| format!("Unable to clone log handle: {error}"))?;

    let state = app.state::<AppState>();

    {
        let processes = state
            .processes
            .lock()
            .map_err(|_| "Process state lock was poisoned.".to_string())?;

        if processes.contains_key(server_id) {
            return Err("This server is already running.".to_string());
        }
    }

    let mut command = Command::new(&executable);

    command
        .current_dir(data_directory)
        .arg("+set")
        .arg("txAdminPort")
        .arg(tx_admin_port.to_string())
        .arg("+exec")
        .arg("server.cfg")
        .stdin(Stdio::piped())
        .stdout(Stdio::from(stdout_log))
        .stderr(Stdio::from(stderr_log));

    #[cfg(target_os = "windows")]
    command.creation_flags(CREATE_NO_WINDOW);

    let mut child = command
        .spawn()
        .map_err(|error| format!("Unable to start {}: {error}", executable.display()))?;

    let process_id = child.id();

    // Verifica minima: se termina immediatamente, l'avvio è fallito.
    thread::sleep(Duration::from_millis(1500));

    if let Some(exit_status) = child
        .try_wait()
        .map_err(|error| format!("Unable to inspect FXServer: {error}"))?
    {
        return Err(format!(
            "FXServer terminated immediately with status {exit_status}. \
             Check {}.",
            log_path.display()
        ));
    }

    let mut processes = match state.processes.lock() {
        Ok(processes) => processes,
        Err(_) => {
            let _ = child.kill();

            return Err("Process state lock was poisoned.".to_string());
        }
    };

    processes.insert(server_id.to_string(), child);

    Ok(process_id)
}
