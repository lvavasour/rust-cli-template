//! Main entry point for the CLI application.

use anyhow::Result;
use tracing_subscriber::EnvFilter;

mod cli;
mod commands;
mod config;

fn main() -> Result<()> {
    // Initialize tracing with env filter (RUST_LOG)
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    // Load environment variables from .env if present
    let _ = dotenvy::dotenv();

    // Parse CLI arguments
    let args = cli::Cli::parse_args();

    // Load configuration
    let config = config::AppConfig::load()?;

    tracing::debug!(?config, "Configuration loaded");

    // Execute command
    commands::execute(args, &config);

    Ok(())
}
