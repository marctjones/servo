/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Contains files specific to the servoshell app for Desktop systems.

mod accelerated_gl_media;
pub(crate) mod app;
mod app_state;
pub mod bookmarks;
pub(crate) mod cli;
mod components;
mod dialog;
pub(crate) mod events_loop;
mod gamepad;
pub mod geometry;
mod headed_window;
mod headless_window;
mod keyutils;
pub mod menu_bar;
mod minibrowser;
mod protocols;
mod theme;
mod tracing;
pub mod transport_manager;
pub mod url_filter;
#[cfg(feature = "webxr")]
mod webxr;
mod window_trait;
