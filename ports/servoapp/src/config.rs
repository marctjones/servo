/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Configuration parsing for ServoApp

use serde::Deserialize;
use std::path::Path;
use thiserror::Error;

// Re-export dotenvy for env file loading
pub use dotenvy;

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

    /// Load environment variables from the configured env file
    pub fn load_env_file(&self) -> Result<(), ConfigError> {
        if let Some(ref env_file) = self.backend.env_file {
            let env_path = if let Some(ref work_dir) = self.backend.working_directory {
                std::path::Path::new(work_dir).join(env_file)
            } else {
                std::path::PathBuf::from(env_file)
            };

            if env_path.exists() {
                dotenvy::from_path(&env_path).map_err(|e| {
                    ConfigError::Validation(format!("Failed to load env file: {}", e))
                })?;
            }
        }
        Ok(())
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
        self.window.title.as_deref().unwrap_or(&self.app.name)
    }

    /// Get the UDS URL for connecting to the backend
    pub fn backend_url(&self) -> String {
        format!(
            "http::unix//{}{}",
            self.backend.socket_path, self.ui.entry_point
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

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

    #[test]
    fn test_validation_empty_command() {
        let toml = r#"
            [app]
            name = "Test"

            [backend]
            command = ""
            socket_path = "/tmp/test.sock"
        "#;

        let config: AppConfig = toml::from_str(toml).unwrap();
        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("command"));
    }

    #[test]
    fn test_validation_window_width_less_than_min() {
        let toml = r#"
            [app]
            name = "Test"

            [backend]
            command = "python app.py"
            socket_path = "/tmp/test.sock"

            [window]
            width = 300
            min_width = 400
        "#;

        let config: AppConfig = toml::from_str(toml).unwrap();
        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("width"));
    }

    #[test]
    fn test_validation_window_height_less_than_min() {
        let toml = r#"
            [app]
            name = "Test"

            [backend]
            command = "python app.py"
            socket_path = "/tmp/test.sock"

            [window]
            height = 200
            min_height = 400
        "#;

        let config: AppConfig = toml::from_str(toml).unwrap();
        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("height"));
    }

    #[test]
    fn test_from_file() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(
            file,
            r#"
            [app]
            name = "File Test"

            [backend]
            command = "python app.py"
            socket_path = "/tmp/test.sock"
        "#
        )
        .unwrap();

        let config = AppConfig::from_file(file.path()).unwrap();
        assert_eq!(config.app.name, "File Test");
    }

    #[test]
    fn test_from_file_not_found() {
        let result = AppConfig::from_file("/nonexistent/path/config.toml");
        assert!(result.is_err());
    }

    #[test]
    fn test_from_file_invalid_toml() {
        let mut file = NamedTempFile::new().unwrap();
        writeln!(file, "this is not valid toml {{{{").unwrap();

        let result = AppConfig::from_file(file.path());
        assert!(result.is_err());
    }

    #[test]
    fn test_default_values() {
        let toml = r#"
            [app]
            name = "Test"

            [backend]
            command = "python app.py"
            socket_path = "/tmp/test.sock"
        "#;

        let config: AppConfig = toml::from_str(toml).unwrap();

        // App defaults
        assert_eq!(config.app.version, "0.0.1");
        assert_eq!(config.app.description, "");

        // Backend defaults
        assert!(config.backend.auto_restart);
        assert_eq!(config.backend.health_check_endpoint, "/health");
        assert_eq!(config.backend.health_check_interval, 30);
        assert_eq!(config.backend.startup_timeout, 10);

        // Window defaults
        assert_eq!(config.window.width, 1024);
        assert_eq!(config.window.height, 768);
        assert_eq!(config.window.min_width, 400);
        assert_eq!(config.window.min_height, 400);
        assert!(config.window.resizable);
        assert!(!config.window.frameless);
        assert!(!config.window.always_on_top);

        // UI defaults
        assert_eq!(config.ui.entry_point, "/");
        assert_eq!(config.ui.external_links, "system_browser");
        assert!(!config.ui.dev_tools);
    }

    #[test]
    fn test_backend_url_root_entry_point() {
        let toml = r#"
            [app]
            name = "Test"

            [backend]
            command = "python app.py"
            socket_path = "/tmp/test.sock"
        "#;

        let config: AppConfig = toml::from_str(toml).unwrap();
        assert_eq!(config.backend_url(), "http::unix///tmp/test.sock/");
    }

    #[test]
    fn test_backend_url_nested_entry_point() {
        let toml = r#"
            [app]
            name = "Test"

            [backend]
            command = "python app.py"
            socket_path = "/var/run/myapp.sock"

            [ui]
            entry_point = "/api/v1/dashboard"
        "#;

        let config: AppConfig = toml::from_str(toml).unwrap();
        assert_eq!(
            config.backend_url(),
            "http::unix///var/run/myapp.sock/api/v1/dashboard"
        );
    }

    #[test]
    fn test_window_title_explicit() {
        let toml = r#"
            [app]
            name = "My App"

            [backend]
            command = "python app.py"
            socket_path = "/tmp/test.sock"

            [window]
            title = "Custom Title"
        "#;

        let config: AppConfig = toml::from_str(toml).unwrap();
        assert_eq!(config.window_title(), "Custom Title");
    }

    #[test]
    fn test_ui_config_dev_tools() {
        let toml = r#"
            [app]
            name = "Test"

            [backend]
            command = "python app.py"
            socket_path = "/tmp/test.sock"

            [ui]
            dev_tools = true
        "#;

        let config: AppConfig = toml::from_str(toml).unwrap();
        assert!(config.ui.dev_tools);
    }

    #[test]
    fn test_window_config_frameless() {
        let toml = r#"
            [app]
            name = "Test"

            [backend]
            command = "python app.py"
            socket_path = "/tmp/test.sock"

            [window]
            frameless = true
            always_on_top = true
        "#;

        let config: AppConfig = toml::from_str(toml).unwrap();
        assert!(config.window.frameless);
        assert!(config.window.always_on_top);
    }

    #[test]
    fn test_app_info_with_id() {
        let toml = r#"
            [app]
            name = "Test"
            id = "com.example.test"

            [backend]
            command = "python app.py"
            socket_path = "/tmp/test.sock"
        "#;

        let config: AppConfig = toml::from_str(toml).unwrap();
        assert_eq!(config.app.id, Some("com.example.test".to_string()));
    }

    #[test]
    fn test_backend_config_env_file() {
        let toml = r#"
            [app]
            name = "Test"

            [backend]
            command = "python app.py"
            socket_path = "/tmp/test.sock"
            env_file = ".env"
        "#;

        let config: AppConfig = toml::from_str(toml).unwrap();
        assert_eq!(config.backend.env_file, Some(".env".to_string()));
    }

    #[test]
    fn test_window_config_icon() {
        let toml = r#"
            [app]
            name = "Test"

            [backend]
            command = "python app.py"
            socket_path = "/tmp/test.sock"

            [window]
            icon = "assets/icon.png"
        "#;

        let config: AppConfig = toml::from_str(toml).unwrap();
        assert_eq!(config.window.icon, Some("assets/icon.png".to_string()));
    }
}
