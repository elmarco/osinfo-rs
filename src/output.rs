//! Output formatting for CLI results.

use std::collections::HashMap;
use std::sync::Arc;

use clap::ValueEnum;
use tabled::builder::Builder;
use tabled::settings::peaker::Priority;
use tabled::settings::{Style, Width};

#[derive(Clone, ValueEnum)]
pub enum OutputFormat {
    Table,
    Json,
    Csv,
}

/// Get terminal width, defaulting to 80 if unavailable.
fn get_terminal_width() -> usize {
    terminal_size::terminal_size()
        .map(|(w, _)| w.0 as usize)
        .unwrap_or(80)
}

pub fn output_results<T, F>(
    results: &[Arc<T>],
    fields: &[&str],
    format: &OutputFormat,
    get_prop: F,
) -> anyhow::Result<()>
where
    F: Fn(&T, &str) -> Option<String>,
    T: std::fmt::Debug,
{
    if results.is_empty() {
        println!("No matches found");
        return Ok(());
    }

    match format {
        OutputFormat::Table => {
            print_table(results, fields, &get_prop);
        }
        OutputFormat::Json => {
            let data: Vec<HashMap<&str, String>> = results
                .iter()
                .map(|entity| {
                    fields
                        .iter()
                        .map(|&f| (f, get_prop(entity, f).unwrap_or_default()))
                        .collect()
                })
                .collect();
            println!("{}", serde_json::to_string_pretty(&data)?);
        }
        OutputFormat::Csv => {
            println!("{}", fields.join(","));
            for entity in results {
                let row: Vec<String> = fields
                    .iter()
                    .map(|f| {
                        let val = get_prop(entity, f).unwrap_or_default();
                        if val.contains(',') || val.contains('"') {
                            format!("\"{}\"", val.replace('"', "\"\""))
                        } else {
                            val
                        }
                    })
                    .collect();
                println!("{}", row.join(","));
            }
        }
    }

    Ok(())
}

fn print_table<T, F>(results: &[Arc<T>], fields: &[&str], get_prop: &F)
where
    F: Fn(&T, &str) -> Option<String>,
{
    let mut builder = Builder::default();

    // Add header
    builder.push_record(fields.iter().map(|h| h.to_uppercase()));

    // Add rows
    for entity in results {
        let row: Vec<String> = fields
            .iter()
            .map(|f| get_prop(entity, f).unwrap_or_default())
            .collect();
        builder.push_record(row);
    }

    let width = get_terminal_width();
    let table = builder
        .build()
        .with(Style::sharp())
        .with(Width::truncate(width).priority(Priority::max(true)).suffix("…"))
        .to_string();
    println!("{}", table);
}
