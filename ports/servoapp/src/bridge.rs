/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Native bridge APIs for ServoApp
//!
//! This module provides native OS functionality to web content running in ServoApp,
//! similar to Electron's IPC system. These APIs allow JavaScript to:
//! - Open/save file dialogs
//! - Show system notifications
//! - Access clipboard
//! - Get app information
//! - Control app lifecycle

use arboard::Clipboard;
use log::{debug, error, info, warn};
use notify_rust::Notification;
use rfd::FileDialog;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum BridgeError {
    #[error("Clipboard error: {0}")]
    Clipboard(String),

    #[error("Notification error: {0}")]
    Notification(String),

    #[error("File dialog error: {0}")]
    FileDialog(String),

    #[error("Unknown method: {0}")]
    UnknownMethod(String),

    #[error("Invalid parameters: {0}")]
    InvalidParams(String),
}

/// Options for file dialogs
#[derive(Debug, Deserialize, Default)]
pub struct FileDialogOptions {
    /// Dialog title
    pub title: Option<String>,
    /// Default file name (for save dialog)
    pub default_name: Option<String>,
    /// Starting directory
    pub directory: Option<String>,
    /// File filters (e.g., [{"name": "Images", "extensions": ["png", "jpg"]}])
    pub filters: Option<Vec<FileFilter>>,
    /// Allow multiple file selection (for open dialog)
    pub multiple: Option<bool>,
}

/// File filter for dialogs
#[derive(Debug, Deserialize)]
pub struct FileFilter {
    pub name: String,
    pub extensions: Vec<String>,
}

/// Result of a file dialog
#[derive(Debug, Serialize)]
pub struct FileDialogResult {
    /// Whether the dialog was cancelled
    pub cancelled: bool,
    /// Selected file path(s)
    pub paths: Vec<String>,
}

/// Options for notifications
#[derive(Debug, Deserialize)]
pub struct NotificationOptions {
    /// Notification title
    pub title: String,
    /// Notification body
    pub body: Option<String>,
    /// Notification icon path
    pub icon: Option<String>,
    /// Notification timeout in milliseconds
    pub timeout: Option<u32>,
}

/// App information
#[derive(Debug, Serialize)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub platform: String,
}

/// Native bridge for ServoApp
///
/// Provides native OS functionality to web content.
pub struct NativeBridge {
    clipboard: Option<Clipboard>,
    app_name: String,
    app_version: String,
}

impl NativeBridge {
    pub fn new() -> Self {
        let clipboard = match Clipboard::new() {
            Ok(c) => Some(c),
            Err(e) => {
                warn!("Failed to initialize clipboard: {}", e);
                None
            },
        };

        Self {
            clipboard,
            app_name: "ServoApp".to_string(),
            app_version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }

    /// Set app information
    pub fn set_app_info(&mut self, name: &str, version: &str) {
        self.app_name = name.to_string();
        self.app_version = version.to_string();
    }

    /// Handle a bridge request from JavaScript
    pub fn handle(&mut self, method: &str, params: Value) -> Value {
        debug!("Bridge call: {} with params: {:?}", method, params);

        let result = match method {
            "showOpenDialog" => self.show_open_dialog(params),
            "showSaveDialog" => self.show_save_dialog(params),
            "showNotification" => self.show_notification(params),
            "readClipboard" => self.read_clipboard(),
            "writeClipboard" => self.write_clipboard(params),
            "getAppInfo" => self.get_app_info(),
            "quit" => self.quit(),
            _ => Err(BridgeError::UnknownMethod(method.to_string())),
        };

        match result {
            Ok(value) => value,
            Err(e) => {
                error!("Bridge error: {}", e);
                json!({ "error": e.to_string() })
            },
        }
    }

    /// Show an open file dialog
    fn show_open_dialog(&self, params: Value) -> Result<Value, BridgeError> {
        let options: FileDialogOptions = serde_json::from_value(params)
            .map_err(|e| BridgeError::InvalidParams(e.to_string()))?;

        let mut dialog = FileDialog::new();

        if let Some(title) = &options.title {
            dialog = dialog.set_title(title);
        }

        if let Some(directory) = &options.directory {
            dialog = dialog.set_directory(directory);
        }

        if let Some(filters) = &options.filters {
            for filter in filters {
                let extensions: Vec<&str> = filter.extensions.iter().map(|s| s.as_str()).collect();
                dialog = dialog.add_filter(&filter.name, &extensions);
            }
        }

        let result = if options.multiple.unwrap_or(false) {
            dialog.pick_files()
        } else {
            dialog.pick_file().map(|p| vec![p])
        };

        let dialog_result = match result {
            Some(paths) => FileDialogResult {
                cancelled: false,
                paths: paths
                    .into_iter()
                    .map(|p| p.to_string_lossy().to_string())
                    .collect(),
            },
            None => FileDialogResult {
                cancelled: true,
                paths: vec![],
            },
        };

        Ok(serde_json::to_value(dialog_result).unwrap())
    }

    /// Show a save file dialog
    fn show_save_dialog(&self, params: Value) -> Result<Value, BridgeError> {
        let options: FileDialogOptions = serde_json::from_value(params)
            .map_err(|e| BridgeError::InvalidParams(e.to_string()))?;

        let mut dialog = FileDialog::new();

        if let Some(title) = &options.title {
            dialog = dialog.set_title(title);
        }

        if let Some(directory) = &options.directory {
            dialog = dialog.set_directory(directory);
        }

        if let Some(default_name) = &options.default_name {
            dialog = dialog.set_file_name(default_name);
        }

        if let Some(filters) = &options.filters {
            for filter in filters {
                let extensions: Vec<&str> = filter.extensions.iter().map(|s| s.as_str()).collect();
                dialog = dialog.add_filter(&filter.name, &extensions);
            }
        }

        let result = dialog.save_file();

        let dialog_result = match result {
            Some(path) => json!({
                "cancelled": false,
                "path": path.to_string_lossy().to_string()
            }),
            None => json!({
                "cancelled": true,
                "path": null
            }),
        };

        Ok(dialog_result)
    }

    /// Show a system notification
    fn show_notification(&self, params: Value) -> Result<Value, BridgeError> {
        let options: NotificationOptions = serde_json::from_value(params)
            .map_err(|e| BridgeError::InvalidParams(e.to_string()))?;

        let mut notification = Notification::new();
        notification.summary(&options.title);

        if let Some(body) = &options.body {
            notification.body(body);
        }

        if let Some(icon) = &options.icon {
            notification.icon(icon);
        }

        if let Some(timeout) = options.timeout {
            notification.timeout(notify_rust::Timeout::Milliseconds(timeout));
        }

        notification
            .show()
            .map_err(|e| BridgeError::Notification(e.to_string()))?;

        info!("Notification shown: {}", options.title);

        Ok(json!({ "success": true }))
    }

    /// Read from system clipboard
    fn read_clipboard(&mut self) -> Result<Value, BridgeError> {
        let clipboard = self
            .clipboard
            .as_mut()
            .ok_or_else(|| BridgeError::Clipboard("Clipboard not available".to_string()))?;

        let text = clipboard
            .get_text()
            .map_err(|e| BridgeError::Clipboard(e.to_string()))?;

        Ok(json!({ "text": text }))
    }

    /// Write to system clipboard
    fn write_clipboard(&mut self, params: Value) -> Result<Value, BridgeError> {
        let text = params["text"]
            .as_str()
            .ok_or_else(|| BridgeError::InvalidParams("Missing 'text' parameter".to_string()))?;

        let clipboard = self
            .clipboard
            .as_mut()
            .ok_or_else(|| BridgeError::Clipboard("Clipboard not available".to_string()))?;

        clipboard
            .set_text(text)
            .map_err(|e| BridgeError::Clipboard(e.to_string()))?;

        debug!("Wrote to clipboard: {} chars", text.len());

        Ok(json!({ "success": true }))
    }

    /// Get app information
    fn get_app_info(&self) -> Result<Value, BridgeError> {
        let info = AppInfo {
            name: self.app_name.clone(),
            version: self.app_version.clone(),
            platform: std::env::consts::OS.to_string(),
        };

        Ok(serde_json::to_value(info).unwrap())
    }

    /// Quit the application
    fn quit(&self) -> Result<Value, BridgeError> {
        info!("Quit requested via bridge");
        // This will be handled by the main event loop
        // For now, just return success
        Ok(json!({ "success": true, "action": "quit" }))
    }
}

impl Default for NativeBridge {
    fn default() -> Self {
        Self::new()
    }
}

/// JavaScript code to inject into pages for the servoApp API
pub const SERVOAPP_JS: &str = r#"
(function() {
    'use strict';

    // ServoApp API
    window.servoApp = {
        // Platform information
        platform: '%PLATFORM%',
        version: '%VERSION%',

        // File dialogs
        async showOpenDialog(options = {}) {
            return await this._invoke('showOpenDialog', options);
        },

        async showSaveDialog(options = {}) {
            return await this._invoke('showSaveDialog', options);
        },

        // Notifications
        async showNotification(title, body, options = {}) {
            return await this._invoke('showNotification', {
                title,
                body,
                ...options
            });
        },

        // Clipboard
        async readClipboard() {
            return await this._invoke('readClipboard', {});
        },

        async writeClipboard(text) {
            return await this._invoke('writeClipboard', { text });
        },

        // App info
        async getAppInfo() {
            return await this._invoke('getAppInfo', {});
        },

        // App lifecycle
        quit() {
            this._invoke('quit', {});
        },

        // Internal: invoke native method
        async _invoke(method, params) {
            return new Promise((resolve, reject) => {
                const callbackId = Date.now().toString() + Math.random().toString(36);
                window.__servoAppCallbacks__ = window.__servoAppCallbacks__ || {};
                window.__servoAppCallbacks__[callbackId] = (result) => {
                    delete window.__servoAppCallbacks__[callbackId];
                    if (result && result.error) {
                        reject(new Error(result.error));
                    } else {
                        resolve(result);
                    }
                };

                // Call native bridge
                if (window.__servoAppBridge__) {
                    window.__servoAppBridge__(method, JSON.stringify(params), callbackId);
                } else {
                    reject(new Error('ServoApp bridge not available'));
                }
            });
        }
    };

    // Freeze the API to prevent tampering
    Object.freeze(window.servoApp);

    console.log('ServoApp API loaded');
})();
"#;

/// Get the JavaScript injection code with platform-specific values
pub fn get_injection_script(app_name: &str, app_version: &str) -> String {
    SERVOAPP_JS
        .replace("%PLATFORM%", std::env::consts::OS)
        .replace("%VERSION%", app_version)
        .replace("%APP_NAME%", app_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_native_bridge_creation() {
        let bridge = NativeBridge::new();
        assert_eq!(bridge.app_name, "ServoApp");
    }

    #[test]
    fn test_set_app_info() {
        let mut bridge = NativeBridge::new();
        bridge.set_app_info("My App", "1.0.0");
        assert_eq!(bridge.app_name, "My App");
        assert_eq!(bridge.app_version, "1.0.0");
    }

    #[test]
    fn test_get_app_info() {
        let mut bridge = NativeBridge::new();
        bridge.set_app_info("Test App", "2.0.0");

        let result = bridge.handle("getAppInfo", json!({}));
        assert_eq!(result["name"], "Test App");
        assert_eq!(result["version"], "2.0.0");
    }

    #[test]
    fn test_unknown_method() {
        let mut bridge = NativeBridge::new();
        let result = bridge.handle("unknownMethod", json!({}));
        assert!(result["error"].is_string());
    }

    #[test]
    fn test_write_clipboard_missing_text() {
        let mut bridge = NativeBridge::new();
        let result = bridge.handle("writeClipboard", json!({}));
        // Should return an error for missing text parameter
        assert!(result.get("error").is_some() || result.get("success").is_none());
    }

    #[test]
    fn test_file_dialog_options_deserialization() {
        let json = json!({
            "title": "Open File",
            "directory": "/home",
            "filters": [
                {"name": "Text", "extensions": ["txt", "md"]}
            ],
            "multiple": true
        });

        let options: FileDialogOptions = serde_json::from_value(json).unwrap();
        assert_eq!(options.title, Some("Open File".to_string()));
        assert_eq!(options.directory, Some("/home".to_string()));
        assert!(options.multiple.unwrap());
        assert_eq!(options.filters.as_ref().unwrap().len(), 1);
    }

    #[test]
    fn test_notification_options_deserialization() {
        let json = json!({
            "title": "Test",
            "body": "Test body",
            "timeout": 5000
        });

        let options: NotificationOptions = serde_json::from_value(json).unwrap();
        assert_eq!(options.title, "Test");
        assert_eq!(options.body, Some("Test body".to_string()));
        assert_eq!(options.timeout, Some(5000));
    }

    #[test]
    fn test_get_injection_script() {
        let script = get_injection_script("My App", "1.0.0");
        assert!(script.contains(std::env::consts::OS));
        assert!(script.contains("1.0.0"));
        assert!(script.contains("window.servoApp"));
    }
}
