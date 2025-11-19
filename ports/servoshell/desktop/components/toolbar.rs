/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Modern toolbar component with navigation controls

use crate::desktop::theme::ServoTheme;
use egui::{Button, RichText, Ui};

/// Events that can be triggered by toolbar interactions
#[derive(Debug, Clone, Copy)]
pub enum ToolbarEvent {
    Back,
    Forward,
    Reload,
}

/// Modern toolbar component
pub struct Toolbar {
    theme: ServoTheme,
    events: Vec<ToolbarEvent>,
}

impl Toolbar {
    pub fn new(theme: ServoTheme) -> Self {
        Self {
            theme,
            events: Vec::new(),
        }
    }

    /// Take all pending events
    pub fn take_events(&mut self) -> Vec<ToolbarEvent> {
        std::mem::take(&mut self.events)
    }

    /// Create a modern toolbar button
    fn toolbar_button<'a>(text: &'a str, enabled: bool, theme: &'a ServoTheme) -> Button<'a> {
        Button::new(RichText::new(text).size(16.0).color(if enabled {
            theme.colors.text_primary
        } else {
            theme.colors.text_disabled
        }))
        .frame(true)
        .corner_radius(theme.rounding.button)
        .min_size(egui::vec2(32.0, 32.0))
    }

    /// Show navigation buttons
    pub fn show_navigation(&mut self, ui: &mut Ui, can_go_back: bool, can_go_forward: bool) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = self.theme.spacing.xs;

            // Back button
            if ui
                .add_enabled(
                    can_go_back,
                    Self::toolbar_button("⏴", can_go_back, &self.theme),
                )
                .clicked()
            {
                self.events.push(ToolbarEvent::Back);
            }

            // Forward button
            if ui
                .add_enabled(
                    can_go_forward,
                    Self::toolbar_button("⏵", can_go_forward, &self.theme),
                )
                .clicked()
            {
                self.events.push(ToolbarEvent::Forward);
            }

            // Reload button (handled in URL bar, but could be here too)
            // Keeping it separate for now to match the design
        });
    }
}
