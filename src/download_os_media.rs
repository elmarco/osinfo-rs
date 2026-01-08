//! Download OS media subcommand implementation.

use std::fs::{self, File, OpenOptions};
use std::io::{IsTerminal, Read, Write};
use std::path::PathBuf;

use anyhow::{Context, bail};
use clap::Args;
use dialoguer::{FuzzySelect, theme::ColorfulTheme};
use indicatif::{ProgressBar, ProgressStyle};
use osinfo::{MediaMatch, MediaQuery, load_default};
use reqwest::blocking::Client;
use reqwest::header::RANGE;
use tracing::{debug, info, instrument};

#[derive(Args)]
pub struct DownloadOsMediaArgs {
    /// Filter conditions (KEY=VALUE). Supported keys: id, short-id, os-name,
    /// os-version, os-family, os-distro, arch, live, installer, url, variant,
    /// volume-id, publisher-id, application-id, system-id, volume-size
    #[arg(value_parser = parse_condition)]
    conditions: Vec<(String, String)>,

    /// Output directory (default: ~/.cache/osinfo-rs/)
    #[arg(short = 'd', long)]
    output_dir: Option<PathBuf>,

    /// Force re-download even if file exists
    #[arg(short = 'F', long)]
    force: bool,
}

fn parse_condition(s: &str) -> Result<(String, String), String> {
    let parts: Vec<&str> = s.splitn(2, '=').collect();
    if parts.len() != 2 {
        return Err(format!("Invalid condition '{}', expected KEY=VALUE", s));
    }
    Ok((parts[0].to_string(), parts[1].to_string()))
}

/// Property accessor for MediaMatch results (without URL formatting).
fn get_media_match_property(m: &MediaMatch, prop: &str) -> Option<String> {
    match prop {
        // OS properties (with aliases)
        "id" | "os-id" => Some(m.os.id.to_string()),
        "short-id" | "os-short-id" => m.os.short_ids.first().map(|s| s.value.to_string()),
        "os-name" => m.os.names.first().map(|n| n.value.to_string()),
        "os-version" => m.os.version.as_ref().map(|v| v.value.to_string()),
        "os-family" => m.os.family.as_ref().map(|f| f.value.to_string()),
        "os-distro" => m.os.distro.as_ref().map(|d| d.value.to_string()),

        // Media properties
        "arch" => Some(m.media.arch.to_string()),
        "url" => m.media.url.as_ref().map(|u| u.value.to_string()),
        "live" => m.media.live.as_ref().map(|l| l.to_string()),
        "installer" => m.media.installer_attr.as_ref().map(|i| i.to_string()),
        "installer-script" => m.media.installer_script.as_ref().map(|i| i.to_string()),
        "installer-reboots" => m.media.installer_reboots.as_ref().map(|r| r.to_string()),
        "eject-after-install" => m.media.eject_after_install.as_ref().map(|e| e.to_string()),
        "variant" => m.media.variant.as_ref().map(|v| v.id.to_string()),
        "kernel" => m.media.kernel.as_ref().map(|k| k.value.to_string()),
        "initrd" => m.media.initrd.as_ref().map(|i| i.value.to_string()),

        // ISO properties
        "volume-id" => m
            .media
            .iso
            .as_ref()
            .and_then(|iso| iso.volume_id.as_ref().map(|v| v.value.to_string())),
        "publisher-id" => m
            .media
            .iso
            .as_ref()
            .and_then(|iso| iso.publisher_id.as_ref().map(|p| p.value.to_string())),
        "application-id" => m
            .media
            .iso
            .as_ref()
            .and_then(|iso| iso.application_id.as_ref().map(|a| a.value.to_string())),
        "system-id" => m
            .media
            .iso
            .as_ref()
            .and_then(|iso| iso.system_id.as_ref().map(|s| s.value.to_string())),
        "volume-size" => m
            .media
            .iso
            .as_ref()
            .and_then(|iso| iso.volume_size.as_ref().map(|s| s.value.to_string())),

        _ => None,
    }
}

/// Query media from the database using the same filtering as query-os-media.
fn query_media(conditions: &[(String, String)]) -> anyhow::Result<Vec<MediaMatch>> {
    info!("Loading database from default locations...");
    let db = load_default()?;
    info!(os_count = db.os_count(), "Database loaded");

    // Separate conditions into media query conditions and OS filter conditions
    let mut media_query = MediaQuery::new();
    let mut os_filters: Vec<(&str, &str)> = Vec::new();
    let mut has_media_conditions = false;

    for (key, value) in conditions {
        match key.as_str() {
            // Media/ISO conditions
            "volume-id" => {
                media_query = media_query.with_volume_id(value);
                has_media_conditions = true;
            }
            "publisher-id" => {
                media_query = media_query.with_publisher_id(value);
                has_media_conditions = true;
            }
            "application-id" => {
                media_query = media_query.with_application_id(value);
                has_media_conditions = true;
            }
            "system-id" => {
                media_query = media_query.with_system_id(value);
                has_media_conditions = true;
            }
            "volume-size" => {
                if let Ok(size) = value.parse::<i64>() {
                    media_query = media_query.with_volume_size(size);
                    has_media_conditions = true;
                } else {
                    bail!("Invalid volume-size value '{}', expected integer", value);
                }
            }
            // OS filter conditions
            "id" | "short-id" | "os-name" | "os-version" | "os-family" | "os-distro" | "arch"
            | "live" | "installer" | "url" | "variant" => {
                os_filters.push((key.as_str(), value.as_str()));
            }
            _ => bail!(
                "Unknown condition key '{}'. Valid keys: id, short-id, os-name, os-version, os-family, os-distro, arch, live, installer, url, variant, volume-id, publisher-id, application-id, system-id, volume-size",
                key
            ),
        }
    }

    // Build initial results: either all media or filtered by media query
    let mut results: Vec<MediaMatch> = if has_media_conditions {
        debug!(?media_query, "Querying media by ISO conditions");
        db.identify_media(&media_query)
    } else {
        // No media conditions: return all media from all OSes
        debug!("Listing all media");
        db.all_oses()
            .flat_map(|os| {
                os.media
                    .iter()
                    .map(|media| MediaMatch {
                        os: os.clone(),
                        media: media.clone(),
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    };

    // Apply OS/media property filters
    if !os_filters.is_empty() {
        debug!(?os_filters, "Filtering by OS/media properties");
        results.retain(|m| {
            os_filters.iter().all(|(key, value)| {
                get_media_match_property(m, key)
                    .map(|v| v.contains(*value))
                    .unwrap_or(false)
            })
        });
    }

    // Filter out media without URLs (can't download without a URL)
    results.retain(|m| m.media.url.is_some());

    info!(matches = results.len(), "Media query complete (with URLs)");
    Ok(results)
}

/// Interactive selection of media when multiple matches exist.
/// Returns None if user cancels with 'q' or Escape.
fn select_media(results: &[MediaMatch]) -> anyhow::Result<Option<usize>> {
    let items: Vec<String> = results
        .iter()
        .map(|m| {
            let short_id = get_media_match_property(m, "short-id").unwrap_or_default();
            let name = get_media_match_property(m, "os-name").unwrap_or_default();
            let arch = get_media_match_property(m, "arch").unwrap_or_default();
            let live = get_media_match_property(m, "live")
                .map(|l| if l == "true" { " [Live]" } else { "" })
                .unwrap_or("");
            format!("{} - {} ({}){}", short_id, name, arch, live)
        })
        .collect();

    // FuzzySelect supports:
    // - Type to filter results
    // - Arrow keys or j/k (in vim mode) to navigate
    // - PgUp/PgDown when max_length is set
    // - 'q' or Escape to quit (with interact_opt)
    // - Enter to select
    let selection = FuzzySelect::with_theme(&ColorfulTheme::default())
        .with_prompt("Select media (type to filter, q to quit):")
        .items(&items)
        .default(0)
        .max_length(20)
        .highlight_matches(true)
        .interact_opt()
        .context("Failed to get user selection")?;

    Ok(selection)
}

/// Get the cache directory for a media match.
fn get_cache_dir(media: &MediaMatch, output_dir: Option<&PathBuf>) -> PathBuf {
    if let Some(dir) = output_dir {
        return dir.clone();
    }

    let base = dirs::cache_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("osinfo-rs");

    let short_id = media
        .os
        .short_ids
        .first()
        .map(|s| s.value.to_string())
        .unwrap_or_else(|| "unknown".to_string());

    base.join(short_id)
}

/// Extract filename from URL.
fn get_filename_from_url(url: &str) -> String {
    url.rsplit('/')
        .next()
        .and_then(|s| s.split('?').next())
        .unwrap_or("download.iso")
        .to_string()
}

/// Download a file with resume support and progress bar.
fn download_with_resume(url: &str, dest: &PathBuf, force: bool) -> anyhow::Result<()> {
    let client = Client::builder()
        .user_agent("osinfo-rs/0.1")
        .build()
        .context("Failed to create HTTP client")?;

    // Check existing file size for resume
    let existing_size = if !force && dest.exists() {
        fs::metadata(dest)?.len()
    } else {
        0
    };

    // HEAD request to get total size
    let head = client
        .head(url)
        .send()
        .context("Failed to send HEAD request")?;

    if !head.status().is_success() {
        bail!("HEAD request failed with status: {}", head.status());
    }

    let total_size = head
        .headers()
        .get(reqwest::header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);

    if existing_size >= total_size && total_size > 0 {
        println!("File already downloaded: {}", dest.display());
        return Ok(());
    }

    // GET with Range header for resume
    let mut request = client.get(url);
    let resuming = existing_size > 0;
    if resuming {
        request = request.header(RANGE, format!("bytes={}-", existing_size));
        println!("Resuming download from {} bytes...", existing_size);
    }

    let response = request.send().context("Failed to send GET request")?;

    if !response.status().is_success() && response.status() != reqwest::StatusCode::PARTIAL_CONTENT
    {
        bail!("GET request failed with status: {}", response.status());
    }

    // Check if server supports range requests
    let supports_resume = response.status() == reqwest::StatusCode::PARTIAL_CONTENT;
    let actual_start = if resuming && supports_resume {
        existing_size
    } else {
        0
    };

    // Setup progress bar
    let pb = ProgressBar::new(total_size);
    pb.set_style(
        ProgressStyle::default_bar()
            .template(
                "{spinner:.green} [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({bytes_per_sec}, {eta})",
            )?
            .progress_chars("#>-"),
    );
    pb.set_position(actual_start);

    // Ensure parent directory exists
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).context("Failed to create output directory")?;
    }

    // Open file for append or create
    let mut file = if actual_start > 0 {
        OpenOptions::new()
            .append(true)
            .open(dest)
            .context("Failed to open file for append")?
    } else {
        File::create(dest).context("Failed to create file")?
    };

    // Stream download with progress updates
    let mut downloaded = actual_start;
    let mut buffer = [0u8; 8192];
    let mut reader = response;

    loop {
        let bytes_read = reader
            .read(&mut buffer)
            .context("Failed to read from response")?;
        if bytes_read == 0 {
            break;
        }
        file.write_all(&buffer[..bytes_read])
            .context("Failed to write to file")?;
        downloaded += bytes_read as u64;
        pb.set_position(downloaded);
    }

    pb.finish_with_message("Download complete");
    println!("Downloaded to: {}", dest.display());

    Ok(())
}

#[instrument(skip(args))]
pub fn run(args: DownloadOsMediaArgs) -> anyhow::Result<()> {
    // Query media using same filters as query-os-media
    let results = query_media(&args.conditions)?;

    if results.is_empty() {
        bail!("No media found matching the given conditions");
    }

    // Select media if multiple matches
    let selected_index = if results.len() == 1 {
        0
    } else if std::io::stdout().is_terminal() {
        match select_media(&results)? {
            Some(idx) => idx,
            None => {
                println!("Cancelled.");
                return Ok(());
            }
        }
    } else {
        bail!(
            "Multiple matches found ({}). Use more specific filters or run in a terminal for interactive selection",
            results.len()
        );
    };

    let selected = &results[selected_index];

    // Get URL
    let url = selected
        .media
        .url
        .as_ref()
        .map(|u| u.value.to_string())
        .ok_or_else(|| anyhow::anyhow!("Selected media has no download URL"))?;

    // Determine destination path
    let cache_dir = get_cache_dir(selected, args.output_dir.as_ref());
    let filename = get_filename_from_url(&url);
    let dest = cache_dir.join(&filename);

    info!(url = %url, dest = %dest.display(), "Starting download");

    let short_id = get_media_match_property(selected, "short-id").unwrap_or_default();
    let name = get_media_match_property(selected, "os-name").unwrap_or_default();
    println!("Downloading {} - {}", short_id, name);
    println!("URL: {}", url);

    download_with_resume(&url, &dest, args.force)?;

    Ok(())
}
