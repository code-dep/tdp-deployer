use crate::{
    db::server_repository,
    models::console::ConsoleLogChunk,
    services::server_process,
};

use std::{
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    path::Path,
};

use tauri::AppHandle;

const DEFAULT_MAX_BYTES: u32 = 64 * 1024;
const TAIL_BYTES: u64 = 48 * 1024;

pub fn read_console_logs(
    app: &AppHandle,
    server_id: &str,
    offset: Option<u64>,
    max_bytes: Option<u32>,
) -> Result<ConsoleLogChunk, String> {
    let server = server_repository::get_server_by_id(app, server_id)?
        .ok_or_else(|| format!("Server {server_id} was not found."))?;

    let log_path = console_log_path(&server.root_directory);

    if !log_path.exists() {
        return Ok(ConsoleLogChunk {
            content: String::new(),
            offset: 0,
            truncated: false,
        });
    }

    let max_bytes = max_bytes.unwrap_or(DEFAULT_MAX_BYTES) as u64;
    let file_size = fs::metadata(&log_path)
        .map_err(|error| {
            format!(
                "Unable to read log metadata for {}: {error}",
                log_path.display()
            )
        })?
        .len();

    let mut start_offset = offset.unwrap_or_else(|| {
        file_size.saturating_sub(TAIL_BYTES)
    });

    if start_offset > file_size {
        start_offset = 0;
    }

    if offset.is_none() && start_offset > 0 {
        start_offset = align_to_next_line(&log_path, start_offset)?;
    }

    let mut file = File::open(&log_path).map_err(|error| {
        format!(
            "Unable to open log file {}: {error}",
            log_path.display()
        )
    })?;

    file.seek(SeekFrom::Start(start_offset))
        .map_err(|error| {
            format!(
                "Unable to seek log file {}: {error}",
                log_path.display()
            )
        })?;

    let mut buffer = vec![0u8; max_bytes as usize];

    let bytes_read = file.read(&mut buffer).map_err(|error| {
        format!(
            "Unable to read log file {}: {error}",
            log_path.display()
        )
    })?;

    let content = String::from_utf8_lossy(&buffer[..bytes_read]).to_string();
    let next_offset = start_offset + bytes_read as u64;

    Ok(ConsoleLogChunk {
        content,
        offset: next_offset,
        truncated: next_offset < file_size,
    })
}

pub fn send_console_command(
    app: &AppHandle,
    server_id: &str,
    command: &str,
) -> Result<(), String> {
    server_process::send_console_command(app, server_id, command)
}

fn console_log_path(root_directory: &str) -> std::path::PathBuf {
    Path::new(root_directory)
        .join("logs")
        .join("fxserver.log")
}

fn align_to_next_line(
    log_path: &Path,
    offset: u64,
) -> Result<u64, String> {
    let mut file = File::open(log_path).map_err(|error| {
        format!(
            "Unable to open log file {}: {error}",
            log_path.display()
        )
    })?;

    file.seek(SeekFrom::Start(offset))
        .map_err(|error| {
            format!(
                "Unable to seek log file {}: {error}",
                log_path.display()
            )
        })?;

    let mut buffer = [0u8; 1];

    while file.read_exact(&mut buffer).is_ok() {
        if buffer[0] == b'\n' {
            let position = file.stream_position().map_err(|error| {
                format!(
                    "Unable to determine log position for {}: {error}",
                    log_path.display()
                )
            })?;

            return Ok(position);
        }
    }

    Ok(offset)
}
