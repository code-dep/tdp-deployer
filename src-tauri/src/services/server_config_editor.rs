use crate::{
    db::server_repository,
    models::config::{ServerConfigFile, ServerConfigFileContent},
};

use std::{
    fs,
    path::{Component, Path, PathBuf},
    time::SystemTime,
};

use tauri::AppHandle;

const ALLOWED_EXTENSIONS: &[&str] = &[
    "cfg", "json", "lua", "xml", "txt", "yaml", "yml",
];

const SKIPPED_DIRECTORIES: &[&str] = &[
    "resources",
    "cache",
    "db",
    "node_modules",
];

pub fn list_config_files(
    app: &AppHandle,
    server_id: &str,
) -> Result<Vec<ServerConfigFile>, String> {
    let server = get_server(app, server_id)?;
    let data_directory = PathBuf::from(&server.data_directory);

    if !data_directory.exists() {
        return Err(format!(
            "Data directory was not found: {}",
            data_directory.display()
        ));
    }

    let mut files = Vec::new();

    collect_config_files(&data_directory, &data_directory, &mut files)?;

    files.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));

    Ok(files)
}

pub fn read_config_file(
    app: &AppHandle,
    server_id: &str,
    relative_path: &str,
) -> Result<ServerConfigFileContent, String> {
    let server = get_server(app, server_id)?;
    let data_directory = PathBuf::from(&server.data_directory);
    let file_path = resolve_config_path(&data_directory, relative_path)?;

    let content = fs::read_to_string(&file_path).map_err(|error| {
        format!(
            "Unable to read {}: {error}",
            file_path.display()
        )
    })?;

    Ok(ServerConfigFileContent {
        relative_path: relative_path.to_string(),
        content,
    })
}

pub fn write_config_file(
    app: &AppHandle,
    server_id: &str,
    relative_path: &str,
    content: &str,
) -> Result<ServerConfigFileContent, String> {
    let server = get_server(app, server_id)?;
    let data_directory = PathBuf::from(&server.data_directory);
    let file_path = resolve_config_path(&data_directory, relative_path)?;

    if let Some(parent) = file_path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "Unable to create directory {}: {error}",
                parent.display()
            )
        })?;
    }

    fs::write(&file_path, content).map_err(|error| {
        format!(
            "Unable to write {}: {error}",
            file_path.display()
        )
    })?;

    Ok(ServerConfigFileContent {
        relative_path: relative_path.to_string(),
        content: content.to_string(),
    })
}

fn get_server(
    app: &AppHandle,
    server_id: &str,
) -> Result<crate::models::server::ManagedServer, String> {
    server_repository::get_server_by_id(app, server_id)?
        .ok_or_else(|| format!("Server {server_id} was not found."))
}

fn collect_config_files(
    base_directory: &Path,
    current_directory: &Path,
    files: &mut Vec<ServerConfigFile>,
) -> Result<(), String> {
    let entries = fs::read_dir(current_directory).map_err(|error| {
        format!(
            "Unable to read directory {}: {error}",
            current_directory.display()
        )
    })?;

    for entry in entries {
        let entry = entry.map_err(|error| {
            format!(
                "Unable to read directory entry in {}: {error}",
                current_directory.display()
            )
        })?;

        let path = entry.path();

        if path.is_dir() {
            let directory_name = path
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or_default();

            if directory_name.starts_with('.')
                || SKIPPED_DIRECTORIES.contains(&directory_name)
            {
                continue;
            }

            collect_config_files(base_directory, &path, files)?;
            continue;
        }

        if !is_allowed_config_file(&path) {
            continue;
        }

        let relative_path = path
            .strip_prefix(base_directory)
            .map_err(|error| {
                format!(
                    "Unable to determine relative path for {}: {error}",
                    path.display()
                )
            })?
            .to_string_lossy()
            .replace('\\', "/");

        let metadata = entry.metadata().map_err(|error| {
            format!(
                "Unable to read metadata for {}: {error}",
                path.display()
            )
        })?;

        let updated_at = metadata
            .modified()
            .unwrap_or(SystemTime::UNIX_EPOCH)
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|duration| duration.as_secs() as i64)
            .unwrap_or(0);

        files.push(ServerConfigFile {
            name: path
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or("unknown")
                .to_string(),
            relative_path,
            size_bytes: metadata.len(),
            updated_at,
        });
    }

    Ok(())
}

fn resolve_config_path(
    base_directory: &Path,
    relative_path: &str,
) -> Result<PathBuf, String> {
    let trimmed_path = relative_path.trim();

    if trimmed_path.is_empty() {
        return Err("A config file path is required.".to_string());
    }

    let candidate = Path::new(trimmed_path);

    if candidate.is_absolute() {
        return Err("Absolute paths are not allowed.".to_string());
    }

    for component in candidate.components() {
        match component {
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err("Path traversal is not allowed.".to_string());
            }

            _ => {}
        }
    }

    let resolved_path = base_directory.join(candidate);

    if !resolved_path.starts_with(base_directory) {
        return Err("The requested file is outside the server data directory.".to_string());
    }

    if !is_allowed_config_file(&resolved_path) {
        return Err("Only supported configuration file types can be edited.".to_string());
    }

    Ok(resolved_path)
}

fn is_allowed_config_file(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| {
            ALLOWED_EXTENSIONS
                .iter()
                .any(|allowed| allowed.eq_ignore_ascii_case(extension))
        })
        .unwrap_or(false)
}
