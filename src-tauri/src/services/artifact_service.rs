use reqwest::{blocking::Client, Url};
use scraper::{Html, Selector};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::Path,
};

const WINDOWS_ARTIFACT_LISTING: &str =
    "https://runtime.fivem.net/artifacts/fivem/build_server_windows/master/";

pub fn resolve_recommended_artifact(client: &Client) -> Result<String, String> {
    let html = client
        .get(WINDOWS_ARTIFACT_LISTING)
        .send()
        .map_err(|error| format!("Unable to retrieve FiveM artifact listing: {error}"))?
        .error_for_status()
        .map_err(|error| format!("FiveM artifact listing returned an error: {error}"))?
        .text()
        .map_err(|error| format!("Unable to read FiveM artifact listing: {error}"))?;

    let document = Html::parse_document(&html);

    let selector =
        Selector::parse("a").map_err(|error| format!("Unable to create HTML selector: {error}"))?;

    for anchor in document.select(&selector) {
        let text = anchor
            .text()
            .collect::<Vec<_>>()
            .join(" ")
            .to_ascii_uppercase();

        if !text.contains("LATEST RECOMMENDED") {
            continue;
        }

        let href = anchor
            .value()
            .attr("href")
            .ok_or_else(|| "The recommended artifact link has no URL.".to_string())?;

        let base_url = Url::parse(WINDOWS_ARTIFACT_LISTING)
            .map_err(|error| format!("Invalid artifact base URL: {error}"))?;

        let artifact_url = base_url
            .join(href)
            .map_err(|error| format!("Invalid recommended artifact URL: {error}"))?;

        return Ok(artifact_url.to_string());
    }

    Err("Unable to find the LATEST RECOMMENDED FiveM artifact.".to_string())
}

pub fn download_artifact<F>(
    client: &Client,
    artifact_url: &str,
    destination: &Path,
    mut progress_callback: F,
) -> Result<(), String>
where
    F: FnMut(u8),
{
    let mut response = client
        .get(artifact_url)
        .send()
        .map_err(|error| format!("Unable to download FiveM artifact: {error}"))?
        .error_for_status()
        .map_err(|error| format!("FiveM artifact download returned an error: {error}"))?;

    let total_size = response.content_length();

    let mut output = File::create(destination).map_err(|error| {
        format!(
            "Unable to create artifact archive {}: {error}",
            destination.display()
        )
    })?;

    let mut downloaded = 0_u64;
    let mut last_progress = 0_u8;
    let mut buffer = [0_u8; 64 * 1024];

    progress_callback(0);

    loop {
        let read = response
            .read(&mut buffer)
            .map_err(|error| format!("Unable to read artifact download: {error}"))?;

        if read == 0 {
            break;
        }

        output
            .write_all(&buffer[..read])
            .map_err(|error| format!("Unable to write artifact archive: {error}"))?;

        downloaded += read as u64;

        if let Some(total_size) = total_size {
            let percentage = (downloaded
                .saturating_mul(100)
                .checked_div(total_size)
                .unwrap_or(0)
                .min(100)) as u8;

            if percentage != last_progress {
                last_progress = percentage;
                progress_callback(percentage);
            }
        }
    }

    output
        .sync_all()
        .map_err(|error| format!("Unable to flush artifact archive: {error}"))?;

    progress_callback(100);

    Ok(())
}

pub fn extract_artifact(archive_path: &Path, destination: &Path) -> Result<(), String> {
    fs::create_dir_all(destination).map_err(|error| {
        format!(
            "Unable to create artifact directory {}: {error}",
            destination.display()
        )
    })?;

    sevenz_rust::decompress_file(archive_path, destination).map_err(|error| {
        format!(
            "Unable to extract FiveM artifact {}: {error}",
            archive_path.display()
        )
    })
}
