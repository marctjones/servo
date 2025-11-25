/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! ServoApp - Language-agnostic desktop application framework
//!
//! ServoApp allows developers to build desktop applications using web
//! technologies for the UI and any backend language (Python, Ruby, Go, etc.)
//! connected via Unix Domain Sockets.
//!
//! ## Architecture
//!
//! ```text
//! ┌─────────────┐     Unix Socket     ┌─────────────────┐
//! │   Servo     │ ←─────────────────→ │  Any Backend    │
//! │  (Window)   │   HTTP requests     │ (Flask/PHP/Go)  │
//! └─────────────┘                     └─────────────────┘
//! ```
//!
//! ## Usage
//!
//! ```bash
//! servoapp app.toml
//! ```
//!
//! ## Configuration
//!
//! ServoApp uses TOML configuration files:
//!
//! ```toml
//! [app]
//! name = "My App"
//! version = "1.0.0"
//!
//! [backend]
//! command = "gunicorn app:app --bind unix:/tmp/app.sock"
//! socket_path = "/tmp/app.sock"
//!
//! [window]
//! title = "My App"
//! width = 1024
//! height = 768
//! ```

pub mod bridge;
pub mod config;
pub mod health;
pub mod process;
pub mod window;

pub use bridge::{BridgeError, NativeBridge};
pub use config::{AppConfig, ConfigError};
pub use health::{HealthChecker, HealthCheckerConfig, HealthError, HealthStatus};
pub use process::{BackendProcess, ProcessError};
pub use window::{ServoApp, ServoAppEvent, ServoAppWindow, WindowError, run};
