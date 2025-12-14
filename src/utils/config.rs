//! Application Configuration

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Theme name
    pub theme: String,
    /// Window width
    pub window_width: u32,
    /// Window height
    pub window_height: u32,
    /// Last used CPU algorithm
    pub last_cpu_algorithm: Option<String>,
    /// Last used PRA algorithm
    pub last_pra_algorithm: Option<String>,
    /// Enable autosave
    pub autosave: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: "Dark".to_string(),
            window_width: 1200,
            window_height: 800,
            last_cpu_algorithm: None,
            last_pra_algorithm: None,
            autosave: true,
        }
    }
}

impl AppConfig {
    /// Load configuration from file
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let config_path = Self::config_path()?;

        if config_path.exists() {
            let contents = std::fs::read_to_string(config_path)?;
            let config: AppConfig = serde_json::from_str(&contents)?;
            Ok(config)
        } else {
            Ok(Self::default())
        }
    }

    /// Save configuration to file
    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let config_path = Self::config_path()?;

        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let contents = serde_json::to_string_pretty(self)?;
        std::fs::write(config_path, contents)?;

        Ok(())
    }

    /// Get the configuration file path
    fn config_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
        let config_dir = dirs::config_dir()
            .ok_or("Could not determine config directory")?;

        Ok(config_dir.join("quantum_queue").join("config.json"))
    }
}
