/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Enhanced URL bar with transport-aware display for extended URL specification

use crate::desktop::theme::{ServoTheme, Typography};
use egui::text::{CCursor, CCursorRange};
use egui::text_edit::TextEditState;
use egui::{Button, Color32, Key, Label, Modifiers, RichText, Rounding, TextEdit, Ui};
use servo::LoadStatus;

/// Transport type for URLs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    Tcp,
    Unix,
    Quic,
    Unknown,
}

/// Security state for connections
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityState {
    Secure,   // HTTPS or UDS
    Insecure, // HTTP
    Unknown,
}

/// Display mode for URLs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UrlDisplayMode {
    Full,    // Show complete URL with transport
    Smart,   // Hide redundant information
    Compact, // Show only domain
}

/// Transport badge component
pub struct TransportBadge {
    transport: Transport,
}

impl TransportBadge {
    pub fn new(transport: Transport) -> Self {
        Self { transport }
    }

    /// Render the transport badge
    pub fn show(&self, ui: &mut Ui, theme: &ServoTheme) {
        let (text, color) = match self.transport {
            Transport::Tcp => ("TCP", theme.colors.transport_tcp),
            Transport::Unix => ("UDS", theme.colors.transport_unix),
            Transport::Quic => ("QUIC", theme.colors.transport_quic),
            Transport::Unknown => return, // Don't show badge for unknown
        };

        let badge = Label::new(RichText::new(text).size(9.0).color(Color32::WHITE));

        ui.visuals_mut().widgets.noninteractive.bg_fill = color;
        ui.visuals_mut().widgets.noninteractive.corner_radius = Rounding::same(3);

        ui.add_sized(egui::vec2(28.0, 16.0), badge);
    }
}

/// Enhanced URL bar component
pub struct UrlBar {
    theme: ServoTheme,
}

impl UrlBar {
    pub fn new(theme: ServoTheme) -> Self {
        Self { theme }
    }

    /// Detect transport type from URL string
    pub fn detect_transport(url: &str) -> Transport {
        if url.contains("::unix") {
            Transport::Unix
        } else if url.contains("::tcp") {
            Transport::Tcp
        } else if url.contains("::quic") {
            Transport::Quic
        } else if url.starts_with("http://") || url.starts_with("https://") {
            Transport::Tcp
        } else {
            Transport::Unknown
        }
    }

    /// Detect security state from URL
    pub fn detect_security_state(url: &str) -> SecurityState {
        if url.starts_with("https://") {
            SecurityState::Secure
        } else if url.contains("::unix") {
            SecurityState::Secure // UDS is secure via filesystem permissions
        } else if url.starts_with("http://") {
            SecurityState::Insecure
        } else {
            SecurityState::Unknown
        }
    }

    /// Get security icon
    fn security_icon(security_state: SecurityState) -> &'static str {
        match security_state {
            SecurityState::Secure => "🔒",
            SecurityState::Insecure => "⚠",
            SecurityState::Unknown => "ℹ",
        }
    }

    /// Show the enhanced URL bar
    pub fn show(
        &mut self,
        ui: &mut Ui,
        location: &mut String,
        location_dirty: &mut bool,
        load_status: LoadStatus,
        on_go: &mut Option<String>,
        on_reload: &mut bool,
    ) -> egui::Response {
        let transport = Self::detect_transport(location);
        let security_state = Self::detect_security_state(location);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = self.theme.spacing.sm;

            // Security indicator
            let security_icon = Self::security_icon(security_state);
            let security_color = match security_state {
                SecurityState::Secure => self.theme.colors.success,
                SecurityState::Insecure => self.theme.colors.warning,
                SecurityState::Unknown => self.theme.colors.text_secondary,
            };
            ui.label(RichText::new(security_icon).color(security_color));

            // Transport badge
            if transport != Transport::Unknown {
                TransportBadge::new(transport).show(ui, &self.theme);
            }

            // URL input field
            let location_id = egui::Id::new("location_input");
            let location_field = ui.add_sized(
                ui.available_size() - egui::vec2(60.0, 0.0), // Leave space for reload button
                TextEdit::singleline(location)
                    .id(location_id)
                    .font(Typography::body())
                    .desired_width(f32::INFINITY),
            );

            if location_field.changed() {
                *location_dirty = true;
            }

            // Handle address bar shortcut
            if ui.input(|i| {
                if cfg!(target_os = "macos") {
                    i.clone().consume_key(Modifiers::COMMAND, Key::L)
                } else {
                    i.clone().consume_key(Modifiers::COMMAND, Key::L)
                        || i.clone().consume_key(Modifiers::ALT, Key::D)
                }
            }) {
                location_field.request_focus();
            }

            // Select all text when focused
            if location_field.gained_focus() {
                if let Some(mut state) = TextEditState::load(ui.ctx(), location_id) {
                    state.cursor.set_char_range(Some(CCursorRange::two(
                        CCursor::new(0),
                        CCursor::new(location.len()),
                    )));
                    state.store(ui.ctx(), location_id);
                }
            }

            // Navigate on Enter
            if location_field.lost_focus() && ui.input(|i| i.clone().key_pressed(Key::Enter)) {
                *on_go = Some(location.clone());
            }

            // Reload/Stop button
            match load_status {
                LoadStatus::Started | LoadStatus::HeadParsed => {
                    if ui
                        .add(
                            Button::new("⏹")
                                .min_size(egui::vec2(24.0, 24.0))
                                .corner_radius(self.theme.rounding.button),
                        )
                        .clicked()
                    {
                        // TODO: Implement stop functionality
                    }
                },
                LoadStatus::Complete => {
                    if ui
                        .add(
                            Button::new("↻")
                                .min_size(egui::vec2(24.0, 24.0))
                                .corner_radius(self.theme.rounding.button),
                        )
                        .clicked()
                    {
                        *on_reload = true;
                    }
                },
            }

            location_field
        })
        .inner
    }
}
