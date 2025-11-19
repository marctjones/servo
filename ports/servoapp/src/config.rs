/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Configuration parsing for ServoApp

use serde::Deserialize;
use std::path::Path;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("Failed to read config file: {0}")]
    Io(#[from] std::io::Error),

    #[error("Failed to parse config: {0}")]
    Parse(#[from] toml::de::Error),

    #[error("Invalid config: {0}")]
    Validation(String),
}

/// Main application configuration
#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub app: AppInfo,
    pub backend: BackendConfig,
    #[serde(default)]
    pub window: WindowConfig,
    #[serde(default)]
    pub ui: UiConfig,
}

/// Application metadata
#[derive(Debug, Deserialize, Clone)]
pub struct AppInfo {
    pub name: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub id: Option<String>,
}

/// Backend process configuration
#[derive(Debug, Deserialize, Clone)]
pub struct BackendConfig {
    /// Command to start the backend (e.g., "gunicorn app:app --bind unix:/tmp/app.sock")
    pub command: String,

    /// Path to the Unix socket
    pub socket_path: String,

    /// Working directory for the backend process
    #[serde(default)]
    pub working_directory: Option<String>,

    /// Environment file to load
    #[serde(default)]
    pub env_file: Option<String>,

    /// Whether to auto-restart on crash
    #[serde(default = "default_true")]
    pub auto_restart: bool,

    /// Health check endpoint
    #[serde(default = "default_health_endpoint")]
    pub health_check_endpoint: String,

    /// Health check interval in seconds
    #[serde(default = "default_health_interval")]
    pub health_check_interval: u64,

    /// Startup timeout in seconds
    #[serde(default = "default_startup_timeout")]
    pub startup_timeout: u64,
}

/// Window configuration
#[derive(Debug, Deserialize, Clone)]
pub struct WindowConfig {
    /// Window title (defaults to app name)
    #[serde(default)]
    pub title: Option<String>,

    /// Initial width
    #[serde(default = "default_width")]
    pub width: u32,

    /// Initial height
    #[serde(default = "default_height")]
    pub height: u32,

    /// Minimum width
    #[serde(default = "default_min_size")]
    pub min_width: u32,

    /// Minimum height
    #[serde(default = "default_min_size")]
    pub min_height: u32,

    /// Whether the window is resizable
    #[serde(default = "default_true")]
    pub resizable: bool,

    /// Whether to use frameless window
    #[serde(default)]
    pub frameless: bool,

    /// Whether window should always be on top
    #[serde(default)]
    pub always_on_top: bool,

    /// Path to window icon
    #[serde(default)]
    pub icon: Option<String>,
}

/// UI behavior configuration
#[derive(Debug, Deserialize, Clone)]
pub struct UiConfig {
    /// Initial page to load
    #[serde(default = "default_entry_point")]
    pub entry_point: String,

    /// How to handle external links: "system_browser" or "in_app"
    #[serde(default = "default_external_links")]
    pub external_links: String,

    /// Enable developer tools
    #[serde(default)]
    pub dev_tools: bool,
}

// Default value functions
fn default_version() -> String {
    "0.0.1".to_string()
}

fn default_true() -> bool {
    true
}

fn default_health_endpoint() -> String {
    "/health".to_string()
}

fn default_health_interval() -> u64 {
    30
}

fn default_startup_timeout() -> u64 {
    10
}

fn default_width() -> u32 {
    1024
}

fn default_height() -> u32 {
    768
}

fn default_min_size() -> u32 {
    400
}

fn default_entry_point() -> String {
    "/".to_string()
}

fn default_external_links() -> String {
    "system_browser".to_string()
}

impl Default for WindowConfig {
    fn default() -> Self {
        WindowConfig {
            title: None,
            width: default_width(),
            height: default_height(),
            min_width: default_min_size(),
            min_height: default_min_size(),
            resizable: true,
            frameless: false,
            always_on_top: false,
            icon: None,
        }
    }
}

impl Default for UiConfig {
    fn default() -> Self {
        UiConfig {
            entry_point: default_entry_point(),
            external_links: default_external_links(),
            dev_tools: false,
        }
    }
}

impl AppConfig {
    /// Load configuration from a TOML file
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, ConfigError> {
        let content = std::fs::read_to_string(path)?;
        let config: AppConfig = toml::from_str(&content)?;
        config.validate()?;
        Ok(config)
    }

    /// Validate the configuration
    fn validate(&self) -> Result<(), ConfigError> {
        // Validate socket path
        if self.backend.socket_path.is_empty() {
            return Err(ConfigError::Validation(
                "backend.socket_path cannot be empty".to_string(),
            ));
        }

        // Validate command
        if self.backend.command.is_empty() {
            return Err(ConfigError::Validation(
                "backend.command cannot be empty".to_string(),
            ));
        }

        // Validate window dimensions
        if self.window.width < self.window.min_width {
            return Err(ConfigError::Validation(
                "window.width cannot be less than window.min_width".to_string(),
            ));
        }

        if self.window.height < self.window.min_height {
            return Err(ConfigError::Validation(
                "window.height cannot be less than window.min_height".to_string(),
            ));
        }

        Ok(())
    }

    /// Get the window title
    pub fn window_title(&self) -> &str {
        self.window
            .title
            .as_deref()
            .unwrap_or(&self.app.name)
    }

    /// Get the UDS URL for connecting to the backend
    pub fn backend_url(&self) -> String {
        format!(
            "http::unix//{}{}",
            self.backend.socket_path,
            self.ui.entry_point
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_minimal_config() {
        let toml = r#"
            [app]
            name = "Test App"

            [backend]
            command = "python app.py"
            socket_path = "/tmp/test.sock"
        "#;

        let config: AppConfig = toml::from_str(toml).unwrap();
        assert_eq!(config.app.name, "Test App");
        assert_eq!(config.backend.socket_path, "/tmp/test.sock");
        assert_eq!(config.window.width, 1024);
        assert_eq!(config.window.height, 768);
    }

    #[test]
    fn test_parse_full_config() {
        let toml = r#"
            [app]
            name = "Full App"
            version = "1.0.0"
            description = "A test application"

            [backend]
            command = "gunicorn app:app --bind unix:/tmp/app.sock"
            socket_path = "/tmp/app.sock"
            working_directory = "./backend"
            auto_restart = false

            [window]
            title = "My Window"
            width = 1200
            height = 800
            resizable = false
        "#;

        let config: AppConfig = toml::from_str(toml).unwrap();
        assert_eq!(config.app.version, "1.0.0");
        assert_eq!(config.window.title, Some("My Window".to_string()));
        assert_eq!(config.window.width, 1200);
        assert!(!config.window.resizable);
        assert!(!config.backend.auto_restart);
    }

    #[test]
    fn test_backend_url() {
        let toml = r#"
            [app]
            name = "Test"

            [backend]
            command = "python app.py"
            socket_path = "/tmp/test.sock"

            [ui]
            entry_point = "/app"
        "#;

        let config: AppConfig = toml::from_str(toml).unwrap();
        assert_eq!(config.backend_url(), "http::unix///tmp/test.sock/app");
    }

    #[test]
    fn test_validation_empty_socket() {
        let toml = r#"
            [app]
            name = "Test"

            [backend]
            command = "python app.py"
            socket_path = ""
        "#;

        let config: AppConfig = toml::from_str(toml).unwrap();
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_window_title_fallback() {
        let toml = r#"
            [app]
            name = "My App"

            [backend]
            command = "python app.py"
            socket_path = "/tmp/test.sock"
        "#;

        let config: AppConfig = toml::from_str(toml).unwrap();
        assert_eq!(config.window_title(), "My App");
    }
}
