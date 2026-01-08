//! Output formatting for CLI results.

use std::collections::HashMap;
use std::io::{IsTerminal, Write};
use std::process::{Command, Stdio};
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

/// Get terminal size (width, height), defaulting to (80, 24) if unavailable.
pub fn get_terminal_size() -> (usize, usize) {
    terminal_size::terminal_size()
        .map(|(w, h)| (w.0 as usize, h.0 as usize))
        .unwrap_or((80, 24))
}

/// Output text, using a pager if stdout is a terminal and output exceeds terminal height.
pub fn output_with_pager(text: &str) {
    // Only use pager when outputting to a terminal
    if !std::io::stdout().is_terminal() {
        print!("{}", text);
        return;
    }

    let (_, height) = get_terminal_size();
    let line_count = text.lines().count();

    // Use pager if output exceeds terminal height (leave room for prompt)
    if line_count > height.saturating_sub(2) {
        if let Err(_) = try_pager(text) {
            // Fallback to direct output if pager fails
            print!("{}", text);
        }
    } else {
        print!("{}", text);
    }
}

/// Try to run the output through a pager.
fn try_pager(text: &str) -> std::io::Result<()> {
    let pager = std::env::var("PAGER").unwrap_or_else(|_| "less".to_string());

    // Handle "less" specifically with useful flags
    let mut cmd = if pager == "less" {
        let mut c = Command::new("less");
        c.args(["-R", "-S", "-F", "-X"]); // Raw colors, chop long lines, quit if one screen, no init
        c
    } else {
        Command::new(&pager)
    };

    let mut child = cmd.stdin(Stdio::piped()).spawn()?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(text.as_bytes())?;
    }

    child.wait()?;
    Ok(())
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
            let table = build_table(results, fields, &get_prop);
            output_with_pager(&table);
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
            let json = serde_json::to_string_pretty(&data)?;
            output_with_pager(&json);
        }
        OutputFormat::Csv => {
            let mut output = fields.join(",");
            output.push('\n');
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
                output.push_str(&row.join(","));
                output.push('\n');
            }
            output_with_pager(&output);
        }
    }

    Ok(())
}

fn build_table<T, F>(results: &[Arc<T>], fields: &[&str], get_prop: &F) -> String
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

    table.to_string()
}
