//! Query subcommand implementation.

use std::sync::Arc;

use clap::{Args, ValueEnum};
use osinfo::{Database, Datamap, Deployment, Device, InstallScript, Os, Platform, load_default};
use tracing::{debug, info, instrument};

use crate::output::{OutputFormat, output_results};

#[derive(Args)]
pub struct QueryArgs {
    /// Entity type to query
    #[arg(value_enum)]
    entity_type: EntityType,

    /// Filter conditions (KEY=VALUE)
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

#[derive(Clone, Debug, ValueEnum)]
enum EntityType {
    Os,
    Platform,
    Device,
    Deployment,
    Datamap,
    InstallScript,
}

fn parse_condition(s: &str) -> Result<(String, String), String> {
    let parts: Vec<&str> = s.splitn(2, '=').collect();
    if parts.len() != 2 {
        return Err(format!("Invalid condition '{}', expected KEY=VALUE", s));
    }
    Ok((parts[0].to_string(), parts[1].to_string()))
}

#[instrument(skip(args))]
pub fn run(args: QueryArgs) -> anyhow::Result<()> {
    info!("Loading database from default locations...");
    let db = load_default()?;
    info!(
        os_count = db.os_count(),
        platform_count = db.platform_count(),
        device_count = db.device_count(),
        "Database loaded"
    );

    debug!(entity_type = ?args.entity_type, "Querying entity type");
    match args.entity_type {
        EntityType::Os => query_os(&db, &args),
        EntityType::Platform => query_platform(&db, &args),
        EntityType::Device => query_device(&db, &args),
        EntityType::Deployment => query_deployment(&db, &args),
        EntityType::Datamap => query_datamap(&db, &args),
        EntityType::InstallScript => query_install_script(&db, &args),
    }
}

/// Property accessor for OS entities.
fn get_os_property(os: &Os, prop: &str) -> Option<String> {
    match prop {
        "short-id" => os.short_ids.first().map(|s| s.value.to_string()),
        "name" => os.names.first().map(|n| n.value.to_string()),
        "version" => os.version.as_ref().map(|v| v.value.to_string()),
        "family" => os.family.as_ref().map(|f| f.value.to_string()),
        "distro" => os.distro.as_ref().map(|d| d.value.to_string()),
        "vendor" => os.vendors.first().map(|v| v.value.to_string()),
        "release-date" => os.release_date.as_ref().map(|d| d.value.to_string()),
        "eol-date" => os.eol_date.as_ref().map(|d| d.value.to_string()),
        "codename" => os.codename.as_ref().map(|c| c.value.to_string()),
        "id" => Some(os.id.to_string()),
        "release-status" => os.release_status.as_ref().map(|s| s.value.to_string()),
        _ => None,
    }
}

fn query_os(db: &Database, args: &QueryArgs) -> anyhow::Result<()> {
    let default_fields = vec!["short-id", "name", "version", "id"];
    let all_fields = vec![
        "short-id",
        "name",
        "version",
        "family",
        "distro",
        "vendor",
        "release-date",
        "eol-date",
        "codename",
        "id",
        "release-status",
    ];

    let fields: Vec<&str> = if args.all_fields {
        all_fields.clone()
    } else {
        args.fields
            .as_ref()
            .map(|f| f.iter().map(|s| s.as_str()).collect())
            .unwrap_or(default_fields)
    };

    // Filter entities
    let mut results: Vec<Arc<Os>> = db
        .all_oses()
        .filter(|os| {
            args.conditions.iter().all(|(key, value)| {
                get_os_property(os, key)
                    .map(|v| v.contains(value))
                    .unwrap_or(false)
            })
        })
        .collect();

    // Sort
    let sort_key = args.sort_key.as_deref().unwrap_or(fields[0]);
    results.sort_by(|a, b| {
        let va = get_os_property(a, sort_key).unwrap_or_default();
        let vb = get_os_property(b, sort_key).unwrap_or_default();
        va.cmp(&vb)
    });

    // Output
    output_results(&results, &fields, &args.format, get_os_property)
}

/// Property accessor for Platform entities.
fn get_platform_property(platform: &Platform, prop: &str) -> Option<String> {
    match prop {
        "short-id" => platform.short_ids.first().map(|s| s.value.to_string()),
        "name" => platform.names.first().map(|n| n.value.to_string()),
        "version" => platform.version.as_ref().map(|v| v.value.to_string()),
        "vendor" => platform.vendors.first().map(|v| v.value.to_string()),
        "release-date" => platform.release_date.as_ref().map(|d| d.value.to_string()),
        "eol-date" => platform.eol_date.as_ref().map(|d| d.value.to_string()),
        "codename" => platform.codename.as_ref().map(|c| c.value.to_string()),
        "id" => Some(platform.id.to_string()),
        _ => None,
    }
}

fn query_platform(db: &Database, args: &QueryArgs) -> anyhow::Result<()> {
    let default_fields = vec!["short-id", "name", "version", "vendor", "id"];
    let all_fields = vec![
        "short-id",
        "name",
        "version",
        "vendor",
        "release-date",
        "eol-date",
        "codename",
        "id",
    ];

    let fields: Vec<&str> = if args.all_fields {
        all_fields.clone()
    } else {
        args.fields
            .as_ref()
            .map(|f| f.iter().map(|s| s.as_str()).collect())
            .unwrap_or(default_fields)
    };

    let mut results: Vec<Arc<Platform>> = db
        .all_platforms()
        .filter(|p| {
            args.conditions.iter().all(|(key, value)| {
                get_platform_property(p, key)
                    .map(|v| v.contains(value))
                    .unwrap_or(false)
            })
        })
        .collect();

    let sort_key = args.sort_key.as_deref().unwrap_or(fields[0]);
    results.sort_by(|a, b| {
        let va = get_platform_property(a, sort_key).unwrap_or_default();
        let vb = get_platform_property(b, sort_key).unwrap_or_default();
        va.cmp(&vb)
    });

    output_results(&results, &fields, &args.format, get_platform_property)
}

/// Property accessor for Device entities.
fn get_device_property(device: &Device, prop: &str) -> Option<String> {
    match prop {
        "name" => device.names.first().map(|n| n.value.to_string()),
        "vendor" => device.vendors.first().map(|v| v.value.to_string()),
        "vendor-id" => device.vendor_id.as_ref().map(|v| v.value.to_string()),
        "product" => device.product.as_ref().map(|p| p.value.to_string()),
        "product-id" => device
            .product_id
            .as_ref()
            .map(|p| p.product_id_choice.to_string()),
        "class" => device.class.as_ref().map(|c| c.class_choice.to_string()),
        "bus-type" => device
            .bus_type
            .as_ref()
            .map(|b| b.bus_type_choice.to_string()),
        "id" => Some(device.id.to_string()),
        _ => None,
    }
}

fn query_device(db: &Database, args: &QueryArgs) -> anyhow::Result<()> {
    let default_fields = vec![
        "vendor",
        "vendor-id",
        "product",
        "product-id",
        "name",
        "class",
        "bus-type",
        "id",
    ];
    let all_fields = default_fields.clone();

    let fields: Vec<&str> = if args.all_fields {
        all_fields.clone()
    } else {
        args.fields
            .as_ref()
            .map(|f| f.iter().map(|s| s.as_str()).collect())
            .unwrap_or(default_fields)
    };

    let mut results: Vec<Arc<Device>> = db
        .all_devices()
        .filter(|d| {
            args.conditions.iter().all(|(key, value)| {
                get_device_property(d, key)
                    .map(|v| v.contains(value))
                    .unwrap_or(false)
            })
        })
        .collect();

    let sort_key = args.sort_key.as_deref().unwrap_or(fields[0]);
    results.sort_by(|a, b| {
        let va = get_device_property(a, sort_key).unwrap_or_default();
        let vb = get_device_property(b, sort_key).unwrap_or_default();
        va.cmp(&vb)
    });

    output_results(&results, &fields, &args.format, get_device_property)
}

/// Property accessor for Deployment entities.
fn get_deployment_property(deployment: &Deployment, prop: &str) -> Option<String> {
    match prop {
        "id" => Some(deployment.id.to_string()),
        "os" => Some(deployment.os.id.to_string()),
        "platform" => Some(deployment.platform.id.to_string()),
        _ => None,
    }
}

fn query_deployment(db: &Database, args: &QueryArgs) -> anyhow::Result<()> {
    let default_fields = vec!["id", "os", "platform"];
    let all_fields = default_fields.clone();

    let fields: Vec<&str> = if args.all_fields {
        all_fields.clone()
    } else {
        args.fields
            .as_ref()
            .map(|f| f.iter().map(|s| s.as_str()).collect())
            .unwrap_or(default_fields)
    };

    let mut results: Vec<Arc<Deployment>> = db
        .all_deployments()
        .filter(|d| {
            args.conditions.iter().all(|(key, value)| {
                get_deployment_property(d, key)
                    .map(|v| v.contains(value))
                    .unwrap_or(false)
            })
        })
        .collect();

    let sort_key = args.sort_key.as_deref().unwrap_or(fields[0]);
    results.sort_by(|a, b| {
        let va = get_deployment_property(a, sort_key).unwrap_or_default();
        let vb = get_deployment_property(b, sort_key).unwrap_or_default();
        va.cmp(&vb)
    });

    output_results(&results, &fields, &args.format, get_deployment_property)
}

/// Property accessor for Datamap entities.
fn get_datamap_property(datamap: &Datamap, prop: &str) -> Option<String> {
    match prop {
        "id" => Some(datamap.id.to_string()),
        _ => None,
    }
}

fn query_datamap(db: &Database, args: &QueryArgs) -> anyhow::Result<()> {
    let default_fields = vec!["id"];
    let all_fields = default_fields.clone();

    let fields: Vec<&str> = if args.all_fields {
        all_fields.clone()
    } else {
        args.fields
            .as_ref()
            .map(|f| f.iter().map(|s| s.as_str()).collect())
            .unwrap_or(default_fields)
    };

    let mut results: Vec<Arc<Datamap>> = db
        .all_datamaps()
        .filter(|d| {
            args.conditions.iter().all(|(key, value)| {
                get_datamap_property(d, key)
                    .map(|v| v.contains(value))
                    .unwrap_or(false)
            })
        })
        .collect();

    let sort_key = args.sort_key.as_deref().unwrap_or(fields[0]);
    results.sort_by(|a, b| {
        let va = get_datamap_property(a, sort_key).unwrap_or_default();
        let vb = get_datamap_property(b, sort_key).unwrap_or_default();
        va.cmp(&vb)
    });

    output_results(&results, &fields, &args.format, get_datamap_property)
}

/// Property accessor for InstallScript entities.
fn get_install_script_property(script: &InstallScript, prop: &str) -> Option<String> {
    match prop {
        "id" => Some(script.id.to_string()),
        "profile" => Some(script.profile.value.to_string()),
        "expected-filename" => script
            .expected_filename
            .as_ref()
            .map(|f| f.value.to_string()),
        _ => None,
    }
}

fn query_install_script(db: &Database, args: &QueryArgs) -> anyhow::Result<()> {
    let default_fields = vec!["id", "profile", "expected-filename"];
    let all_fields = default_fields.clone();

    let fields: Vec<&str> = if args.all_fields {
        all_fields.clone()
    } else {
        args.fields
            .as_ref()
            .map(|f| f.iter().map(|s| s.as_str()).collect())
            .unwrap_or(default_fields)
    };

    let mut results: Vec<Arc<InstallScript>> = db
        .all_install_scripts()
        .filter(|s| {
            args.conditions.iter().all(|(key, value)| {
                get_install_script_property(s, key)
                    .map(|v| v.contains(value))
                    .unwrap_or(false)
            })
        })
        .collect();

    let sort_key = args.sort_key.as_deref().unwrap_or(fields[0]);
    results.sort_by(|a, b| {
        let va = get_install_script_property(a, sort_key).unwrap_or_default();
        let vb = get_install_script_property(b, sort_key).unwrap_or_default();
        va.cmp(&vb)
    });

    output_results(&results, &fields, &args.format, get_install_script_property)
}
