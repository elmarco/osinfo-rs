//! osinfo-rs CLI tool for querying the osinfo database.

mod output;
mod query;

use clap::{Parser, Subcommand};
use tracing::info;

#[derive(Parser)]
#[command(name = "osinfo-rs")]
#[command(about = "Query and manage the osinfo database")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Query the osinfo database
    Query(query::QueryArgs),
}

fn main() -> anyhow::Result<()> {
    // Initialize tracing subscriber with RUST_LOG env filter
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    info!("osinfo-rs starting");

    let cli = Cli::parse();

    match cli.command {
        Commands::Query(args) => query::run(args),
    }
}
