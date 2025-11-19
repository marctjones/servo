/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! ServoApp - Language-agnostic desktop application framework
//!
//! ServoApp allows developers to build desktop applications using web
//! technologies for the UI and any backend language (Python, Ruby, Go, etc.)
//! connected via Unix Domain Sockets.

pub mod config;
pub mod process;

pub use config::{AppConfig, ConfigError};
pub use process::{BackendProcess, ProcessError};
