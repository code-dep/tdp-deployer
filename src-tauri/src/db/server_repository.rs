use crate::models::server::{ManagedServer, StoredServer};

use rusqlite::{params, Connection};
use std::{collections::HashSet, fs, path::PathBuf};
use tauri::{AppHandle, Manager};

fn database_path(app: &AppHandle) -> Result<PathBuf, String> {
    let application_directory = app
        .path()
        .app_local_data_dir()
        .map_err(|error| format!("Unable to determine application data directory: {error}"))?;

    fs::create_dir_all(&application_directory).map_err(|error| {
        format!(
            "Unable to create application data directory {}: {error}",
            application_directory.display()
        )
    })?;

    Ok(application_directory.join("tdp-deployer.sqlite3"))
}

fn open_connection(app: &AppHandle) -> Result<Connection, String> {
    let path = database_path(app)?;

    Connection::open(&path)
        .map_err(|error| format!("Unable to open database {}: {error}", path.display()))
}

pub fn init_database(app: &AppHandle) -> Result<(), String> {
    let connection = open_connection(app)?;

    connection
        .execute_batch(
            r#"
            PRAGMA foreign_keys = ON;
            PRAGMA journal_mode = WAL;

            CREATE TABLE IF NOT EXISTS servers (
                id                      TEXT PRIMARY KEY,
                name                    TEXT NOT NULL,

                license_key             TEXT NOT NULL,
                steam_web_api_key       TEXT,

                root_directory          TEXT NOT NULL UNIQUE,
                binaries_directory      TEXT NOT NULL,
                data_directory          TEXT NOT NULL,

                project_name            TEXT NOT NULL,
                description             TEXT NOT NULL,
                tags                    TEXT NOT NULL,
                locale                  TEXT NOT NULL,
                max_clients             INTEGER NOT NULL,

                game_port               INTEGER NOT NULL UNIQUE,
                tx_admin_port           INTEGER NOT NULL UNIQUE,

                artifact_url            TEXT NOT NULL,

                status                  TEXT NOT NULL,
                process_id              INTEGER,
                last_error              TEXT,

                created_at              INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_servers_status
            ON servers(status);
            "#,
        )
        .map_err(|error| format!("Unable to initialise database: {error}"))
}

pub fn insert_server(app: &AppHandle, record: &StoredServer) -> Result<(), String> {
    let connection = open_connection(app)?;

    connection
        .execute(
            r#"
            INSERT INTO servers (
                id,
                name,
                license_key,
                steam_web_api_key,
                root_directory,
                binaries_directory,
                data_directory,
                project_name,
                description,
                tags,
                locale,
                max_clients,
                game_port,
                tx_admin_port,
                artifact_url,
                status,
                process_id,
                last_error,
                created_at
            )
            VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10,
                ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19
            )
            "#,
            params![
                &record.server.id,
                &record.server.name,
                &record.license_key,
                record.steam_web_api_key.as_deref(),
                &record.server.root_directory,
                &record.server.binaries_directory,
                &record.server.data_directory,
                &record.server.project_name,
                &record.server.description,
                &record.server.tags,
                &record.server.locale,
                i64::from(record.server.max_clients),
                i64::from(record.server.game_port),
                i64::from(record.server.tx_admin_port),
                &record.server.artifact_url,
                &record.server.status,
                record.server.process_id.map(i64::from),
                record.server.last_error.as_deref(),
                record.server.created_at,
            ],
        )
        .map_err(|error| format!("Unable to save server: {error}"))?;

    Ok(())
}

pub fn update_runtime_status(
    app: &AppHandle,
    server_id: &str,
    status: &str,
    process_id: Option<u32>,
    last_error: Option<&str>,
) -> Result<(), String> {
    let connection = open_connection(app)?;

    connection
        .execute(
            r#"
            UPDATE servers
            SET
                status = ?2,
                process_id = ?3,
                last_error = ?4
            WHERE id = ?1
            "#,
            params![server_id, status, process_id.map(i64::from), last_error,],
        )
        .map_err(|error| format!("Unable to update server runtime status: {error}"))?;

    Ok(())
}

pub fn list_servers(app: &AppHandle) -> Result<Vec<ManagedServer>, String> {
    let connection = open_connection(app)?;

    let mut statement = connection
        .prepare(
            r#"
            SELECT
                id,
                name,
                root_directory,
                binaries_directory,
                data_directory,
                project_name,
                description,
                tags,
                locale,
                max_clients,
                game_port,
                tx_admin_port,
                artifact_url,
                status,
                process_id,
                last_error,
                created_at
            FROM servers
            ORDER BY created_at DESC
            "#,
        )
        .map_err(|error| format!("Unable to prepare server query: {error}"))?;

    let rows = statement
        .query_map([], |row| {
            let max_clients: i64 = row.get(9)?;
            let game_port: i64 = row.get(10)?;
            let tx_admin_port: i64 = row.get(11)?;
            let process_id: Option<i64> = row.get(14)?;

            Ok(ManagedServer {
                id: row.get(0)?,
                name: row.get(1)?,

                root_directory: row.get(2)?,
                binaries_directory: row.get(3)?,
                data_directory: row.get(4)?,

                project_name: row.get(5)?,
                description: row.get(6)?,
                tags: row.get(7)?,
                locale: row.get(8)?,

                max_clients: max_clients as u16,
                game_port: game_port as u16,
                tx_admin_port: tx_admin_port as u16,

                artifact_url: row.get(12)?,
                status: row.get(13)?,

                process_id: process_id.and_then(|value| u32::try_from(value).ok()),

                last_error: row.get(15)?,
                created_at: row.get(16)?,
            })
        })
        .map_err(|error| format!("Unable to read servers: {error}"))?;

    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|error| format!("Unable to map servers: {error}"))
}

pub fn used_ports(app: &AppHandle) -> Result<(HashSet<u16>, HashSet<u16>), String> {
    let connection = open_connection(app)?;

    let mut statement = connection
        .prepare(
            r#"
            SELECT game_port, tx_admin_port
            FROM servers
            "#,
        )
        .map_err(|error| format!("Unable to prepare port query: {error}"))?;

    let rows = statement
        .query_map([], |row| {
            let game_port: i64 = row.get(0)?;
            let tx_admin_port: i64 = row.get(1)?;

            Ok((game_port as u16, tx_admin_port as u16))
        })
        .map_err(|error| format!("Unable to read assigned ports: {error}"))?;

    let mut game_ports = HashSet::new();
    let mut tx_admin_ports = HashSet::new();

    for row in rows {
        let (game_port, tx_admin_port) =
            row.map_err(|error| format!("Unable to map assigned ports: {error}"))?;

        game_ports.insert(game_port);
        tx_admin_ports.insert(tx_admin_port);
    }

    Ok((game_ports, tx_admin_ports))
}

pub fn get_server_by_id(
    app: &AppHandle,
    server_id: &str,
) -> Result<Option<ManagedServer>, String> {
    let connection = open_connection(app)?;

    let result = connection.query_row(
        r#"
        SELECT
            id,
            name,
            root_directory,
            binaries_directory,
            data_directory,
            project_name,
            description,
            tags,
            locale,
            max_clients,
            game_port,
            tx_admin_port,
            artifact_url,
            status,
            process_id,
            last_error,
            created_at
        FROM servers
        WHERE id = ?1
        "#,
        params![server_id],
        |row| {
            let max_clients: i64 = row.get(9)?;
            let game_port: i64 = row.get(10)?;
            let tx_admin_port: i64 = row.get(11)?;
            let process_id: Option<i64> = row.get(14)?;

            Ok(ManagedServer {
                id: row.get(0)?,
                name: row.get(1)?,

                root_directory: row.get(2)?,
                binaries_directory: row.get(3)?,
                data_directory: row.get(4)?,

                project_name: row.get(5)?,
                description: row.get(6)?,
                tags: row.get(7)?,
                locale: row.get(8)?,

                max_clients: max_clients as u16,
                game_port: game_port as u16,
                tx_admin_port: tx_admin_port as u16,

                artifact_url: row.get(12)?,
                status: row.get(13)?,

                process_id: process_id
                    .and_then(|value| u32::try_from(value).ok()),

                last_error: row.get(15)?,
                created_at: row.get(16)?,
            })
        },
    );

    match result {
        Ok(server) => Ok(Some(server)),

        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),

        Err(error) => Err(format!(
            "Unable to retrieve server {server_id}: {error}"
        )),
    }
}

pub fn update_server_name(
    app: &AppHandle,
    server_id: &str,
    name: &str,
) -> Result<ManagedServer, String> {
    let name = validate_server_name(name)?;

    let connection = open_connection(app)?;

    let updated_rows = connection
        .execute(
            r#"
            UPDATE servers
            SET name = ?2
            WHERE id = ?1
            "#,
            params![server_id, &name],
        )
        .map_err(|error| format!("Unable to update server name: {error}"))?;

    if updated_rows == 0 {
        return Err(format!("Server {server_id} was not found."));
    }

    get_server_by_id(app, server_id)?.ok_or_else(|| {
        format!("Server {server_id} was not found after update.")
    })
}

pub fn delete_server(
    app: &AppHandle,
    server_id: &str,
) -> Result<(), String> {
    let connection = open_connection(app)?;

    let deleted_rows = connection
        .execute(
            r#"
            DELETE FROM servers
            WHERE id = ?1
            "#,
            params![server_id],
        )
        .map_err(|error| format!("Unable to delete server: {error}"))?;

    if deleted_rows == 0 {
        return Err(format!("Server {server_id} was not found."));
    }

    Ok(())
}

fn validate_server_name(name: &str) -> Result<String, String> {
    let name = name.trim();

    if name.len() < 2 {
        return Err("Server name must contain at least 2 characters.".to_string());
    }

    if name.len() > 50 {
        return Err("Server name must contain at most 50 characters.".to_string());
    }

    if name
        .chars()
        .any(|character| matches!(character, '\r' | '\n' | '"' | '\0'))
    {
        return Err("Server name contains unsupported characters.".to_string());
    }

    Ok(name.to_string())
}