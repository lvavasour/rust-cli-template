//! Configuration loading from YAML files and environment variables.

use anyhow::{Context, Result};
use config::{Config, Environment, File};
use serde::Deserialize;
use std::path::PathBuf;

/// Application configuration
#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    /// Application settings
    pub app: AppSettings,
}

/// Application-specific settings
#[derive(Debug, Deserialize, Clone)]
pub struct AppSettings {
    /// Application name
    pub name: String,

    /// Log level
    pub _log_level: String,
}

impl AppConfig {
    /// Load configuration from multiple sources with priority:
    /// 1. Environment variables (highest priority)
    /// 2. config.yaml in current directory
    /// 3. config.yaml in home directory
    /// 4. Default values (lowest priority)
    pub fn load() -> Result<Self> {
        let mut config = Config::new();

        // Add default configuration
        config.set_default("app.name", "mycli")?;
        config.set_default("app._log_level", "info")?;

        // Try to load from current directory
        let current_config = PathBuf::from("config.yaml");
        if current_config.exists() {
            config.merge(File::from(current_config))?;
        }

        // Try to load from home directory
        if let Some(home) = dirs::home_dir() {
            let home_config = home.join(".config").join("mycli").join("config.yaml");
            if home_config.exists() {
                config.merge(File::from(home_config))?;
            }
        }

        // Override with environment variables (prefixed with APP_)
        config.merge(Environment::with_prefix("APP"))?;

        // Deserialize
        config
            .try_into()
            .context("Failed to deserialize configuration")
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            app: AppSettings {
                name: "mycli".to_string(),
                _log_level: "info".to_string(),
            },
        }
    }
}
