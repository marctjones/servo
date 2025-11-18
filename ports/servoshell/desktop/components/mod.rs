/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Modern UI components for Servo browser

pub mod url_bar;
pub mod tab_bar;
pub mod toolbar;

pub use url_bar::{UrlBar, UrlDisplayMode, TransportBadge};
pub use tab_bar::TabBar;
pub use toolbar::Toolbar;
