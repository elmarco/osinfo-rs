//! osinfo-rs CLI tool for querying the osinfo database.

mod download_os_media;
mod output;
mod query;
mod query_os_media;

use std::io::Write;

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
    /// Query OS media information (ISOs)
    QueryOsMedia(query_os_media::QueryOsMediaArgs),
    /// Download OS media (ISOs)
    DownloadOsMedia(download_os_media::DownloadOsMediaArgs),
}

fn main() -> anyhow::Result<()> {
    // Reset SIGPIPE to default behavior so broken pipes cause silent exit
    // instead of panics (common when piping to `head`, `less`, etc.)
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }

    // Initialize tracing subscriber with RUST_LOG env filter
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    info!("osinfo-rs starting");

    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Query(args) => query::run(args),
        Commands::QueryOsMedia(args) => query_os_media::run(args),
        Commands::DownloadOsMedia(args) => download_os_media::run(args),
    };

    // Flush stdout and ignore broken pipe errors
    let _ = std::io::stdout().flush();

    result
}
