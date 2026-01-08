//! Query OS media subcommand implementation.

use std::collections::HashMap;
use std::io::IsTerminal;

use clap::Args;
use osinfo::{MediaMatch, MediaQuery, load_default};
use tabled::builder::Builder;
use tabled::settings::peaker::Priority;
use tabled::settings::{Style, Width};
use tracing::{debug, info, instrument};

use crate::output::{OutputFormat, get_terminal_size, output_with_pager};

/// Format a URL as a clickable hyperlink using OSC 8 escape sequences.
/// Only applies the escape sequence if stdout is a terminal.
fn format_url(url: &str) -> String {
    if std::io::stdout().is_terminal() {
        // OSC 8 hyperlink: \x1b]8;;URL\x1b\\TEXT\x1b]8;;\x1b\\
        // This makes the URL clickable even when truncated
        format!("\x1b]8;;{}\x1b\\{}\x1b]8;;\x1b\\", url, url)
    } else {
        url.to_string()
    }
}

#[derive(Args)]
pub struct QueryOsMediaArgs {
    /// Filter conditions (KEY=VALUE). Supported keys: id, short-id, os-name,
    /// os-version, os-family, os-distro, arch, live, installer, url, variant,
    /// volume-id, publisher-id, application-id, system-id, volume-size
    #[arg(value_parser = parse_condition)]
    conditions: Vec<(String, String)>,

    /// Sort by property
    #[arg(short = 's', long)]
    sort_key: Option<String>,

    /// Fields to display (comma-separated)
    #[arg(short = 'f', long, value_delimiter = ',')]
    fields: Option<Vec<String>>,

    /// Output format
    #[arg(short = 'o', long, default_value = "table")]
    format: OutputFormat,

    /// Show all available fields
    #[arg(short = 'a', long)]
    all_fields: bool,
}

fn parse_condition(s: &str) -> Result<(String, String), String> {
    let parts: Vec<&str> = s.splitn(2, '=').collect();
    if parts.len() != 2 {
        return Err(format!("Invalid condition '{}', expected KEY=VALUE", s));
    }
    Ok((parts[0].to_string(), parts[1].to_string()))
}

/// Property accessor for MediaMatch results.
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
        "url" => m.media.url.as_ref().map(|u| format_url(u.value.as_str())),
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

#[instrument(skip(args))]
pub fn run(args: QueryOsMediaArgs) -> anyhow::Result<()> {
    info!("Loading database from default locations...");
    let db = load_default()?;
    info!(os_count = db.os_count(), "Database loaded");

    // Separate conditions into media query conditions and OS filter conditions
    let mut media_query = MediaQuery::new();
    let mut os_filters: Vec<(&str, &str)> = Vec::new();
    let mut has_media_conditions = false;

    for (key, value) in &args.conditions {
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
                    anyhow::bail!("Invalid volume-size value '{}', expected integer", value);
                }
            }
            // OS filter conditions
            "id" | "short-id" | "os-name" | "os-version" | "os-family" | "os-distro" | "arch"
            | "live" | "installer" | "url" | "variant" => {
                os_filters.push((key.as_str(), value.as_str()));
            }
            _ => anyhow::bail!(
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
    info!(matches = results.len(), "Media query complete");

    let default_fields = vec!["os-short-id", "os-name", "arch", "url", "live", "installer"];
    let all_fields = vec![
        "os-id",
        "os-short-id",
        "os-name",
        "os-version",
        "os-family",
        "os-distro",
        "arch",
        "url",
        "live",
        "installer",
        "installer-script",
        "installer-reboots",
        "eject-after-install",
        "variant",
        "kernel",
        "initrd",
        "volume-id",
        "publisher-id",
        "application-id",
        "system-id",
        "volume-size",
    ];

    let fields: Vec<&str> = if args.all_fields {
        all_fields.clone()
    } else {
        args.fields
            .as_ref()
            .map(|f| f.iter().map(|s| s.as_str()).collect())
            .unwrap_or(default_fields)
    };

    // Sort results
    let sort_key = args.sort_key.as_deref().unwrap_or(fields[0]);
    results.sort_by(|a, b| {
        let va = get_media_match_property(a, sort_key).unwrap_or_default();
        let vb = get_media_match_property(b, sort_key).unwrap_or_default();
        va.cmp(&vb)
    });

    output_media_results(&results, &fields, &args.format)
}

fn output_media_results(
    results: &[MediaMatch],
    fields: &[&str],
    format: &OutputFormat,
) -> anyhow::Result<()> {
    if results.is_empty() {
        println!("No matches found");
        return Ok(());
    }

    match format {
        OutputFormat::Table => {
            let mut builder = Builder::default();

            // Add header
            builder.push_record(fields.iter().map(|h| h.to_uppercase()));

            // Add rows
            for m in results {
                let row: Vec<String> = fields
                    .iter()
                    .map(|f| get_media_match_property(m, f).unwrap_or_default())
                    .collect();
                builder.push_record(row);
            }

            let mut table = builder.build();
            table.with(Style::sharp());

            // Only truncate to terminal width when outputting to a terminal
            if std::io::stdout().is_terminal() {
                let (width, _) = get_terminal_size();
                table.with(
                    Width::truncate(width)
                        .priority(Priority::max(true))
                        .suffix("…"),
                );
            }

            output_with_pager(&table.to_string());
        }
        OutputFormat::Json => {
            let data: Vec<HashMap<&str, String>> = results
                .iter()
                .map(|m| {
                    fields
                        .iter()
                        .map(|&f| (f, get_media_match_property(m, f).unwrap_or_default()))
                        .collect()
                })
                .collect();
            let json = serde_json::to_string_pretty(&data)?;
            output_with_pager(&json);
        }
        OutputFormat::Csv => {
            let mut output = fields.join(",");
            output.push('\n');
            for m in results {
                let row: Vec<String> = fields
                    .iter()
                    .map(|f| {
                        let val = get_media_match_property(m, f).unwrap_or_default();
                        if val.contains(',') || val.contains('"') {
                            format!("\"{}\"", val.replace('"', "\"\""))
                        } else {
                            val
                        }
                    })
                    .collect();
                output.push_str(&row.join(","));
                output.push('\n');
            }
            output_with_pager(&output);
        }
    }

    Ok(())
}
