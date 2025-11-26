/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Transport toggle buttons for the browser toolbar
//!
//! Provides quick toggle buttons for available transport protocols.

use egui::{Color32, RichText, Ui};

use crate::desktop::theme::ServoTheme;
use crate::desktop::transport_manager::{TransportManager, TransportProtocol};

/// Events emitted by the transport toggle
#[derive(Debug, Clone)]
pub enum TransportToggleEvent {
    /// Toggle a transport protocol on/off
    Toggle(TransportProtocol),
}

/// Transport toggle buttons component
pub struct TransportToggle {
    theme: ServoTheme,
    events: Vec<TransportToggleEvent>,
}

impl TransportToggle {
    /// Create a new transport toggle component
    pub fn new(theme: ServoTheme) -> Self {
        Self {
            theme,
            events: Vec::new(),
        }
    }

    /// Show the transport toggle buttons
    /// Only shows available transports that can be toggled
    pub fn show(&mut self, ui: &mut Ui, manager: &TransportManager) {
        // Only show main toggleable transports: TCP, Unix, Tor
        let quick_transports = [
            TransportProtocol::Tcp,
            TransportProtocol::Unix,
            TransportProtocol::Tor,
        ];

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;

            for protocol in quick_transports {
                if let Some(state) = manager.get_protocol(protocol) {
                    if state.available {
                        let enabled = state.enabled;
                        let short_name = protocol.short_name();

                        // Use theme colors based on transport type
                        let (bg_color, text_color) = if enabled {
                            (
                                self.get_transport_color(protocol),
                                Color32::WHITE,
                            )
                        } else {
                            (
                                self.theme.colors.surface_variant,
                                self.theme.colors.text_secondary,
                            )
                        };

                        // Create a small toggle button
                        let button = egui::Button::new(
                            RichText::new(short_name)
                                .color(text_color)
                                .size(10.0),
                        )
                        .fill(bg_color)
                        .rounding(egui::Rounding::same(3.0))
                        .min_size(egui::vec2(32.0, 18.0));

                        let tooltip = if enabled {
                            format!("{} enabled - click to disable", protocol.display_name())
                        } else {
                            format!("{} disabled - click to enable", protocol.display_name())
                        };

                        if ui.add(button).on_hover_text(tooltip).clicked() {
                            self.events.push(TransportToggleEvent::Toggle(protocol));
                        }
                    }
                }
            }
        });
    }

    /// Get the color for a transport type
    fn get_transport_color(&self, protocol: TransportProtocol) -> Color32 {
        match protocol {
            TransportProtocol::Tcp => self.theme.colors.transport_tcp,
            TransportProtocol::Unix => self.theme.colors.transport_unix,
            TransportProtocol::Quic => self.theme.colors.transport_quic,
            TransportProtocol::Tor => Color32::from_rgb(148, 103, 189), // Purple for Tor
            TransportProtocol::I2p => Color32::from_rgb(255, 127, 14), // Orange for I2P
            TransportProtocol::Ssh => Color32::from_rgb(44, 160, 44),  // Green for SSH
            TransportProtocol::Gemini => Color32::from_rgb(31, 119, 180), // Blue for Gemini
        }
    }

    /// Take all pending events
    pub fn take_events(&mut self) -> Vec<TransportToggleEvent> {
        std::mem::take(&mut self.events)
    }
}
