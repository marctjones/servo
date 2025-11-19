/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Modern tab bar component with enhanced visual design

use crate::desktop::theme::ServoTheme;
use egui::{Button, Color32, Frame, RichText, Stroke, Ui};
use servo::WebView;
use servo::base::id::WebViewId;

/// Events that can be triggered by tab interactions
#[derive(Debug, Clone)]
pub enum TabEvent {
    Select(WebViewId),
    Close(WebViewId),
    New,
}

/// Modern tab bar component
pub struct TabBar {
    theme: ServoTheme,
    events: Vec<TabEvent>,
}

impl TabBar {
    pub fn new(theme: ServoTheme) -> Self {
        Self {
            theme,
            events: Vec::new(),
        }
    }

    /// Take all pending events
    pub fn take_events(&mut self) -> Vec<TabEvent> {
        std::mem::take(&mut self.events)
    }

    /// Render a single tab with modern styling
    fn render_tab(
        &mut self,
        ui: &mut Ui,
        webview: WebView,
        favicon_texture: Option<egui::load::SizedTexture>,
    ) {
        let label = match (webview.page_title(), webview.url()) {
            (Some(title), _) if !title.is_empty() => title,
            (_, Some(url)) => url.to_string(),
            _ => "New Tab".into(),
        };

        let selected = webview.focused();
        let webview_id = webview.id();

        // Modern tab styling
        let inactive_bg = self.theme.colors.tab_inactive;
        let active_bg = self.theme.colors.tab_active;
        let hover_bg = self.theme.colors.tab_hover;

        // Create tab frame with rounded corners
        let mut tab_frame = Frame::none()
            .corner_radius(self.theme.rounding.tab)
            .inner_margin(egui::Margin::symmetric(8, 6))
            .begin(ui);

        {
            let visuals = tab_frame.content_ui.visuals_mut();

            // Remove border strokes for cleaner look
            visuals.widgets.active.bg_stroke = Stroke::NONE;
            visuals.widgets.hovered.bg_stroke = Stroke::NONE;
            visuals.widgets.inactive.bg_stroke = Stroke::NONE;

            // Set background colors
            visuals.widgets.noninteractive.weak_bg_fill = inactive_bg;
            visuals.widgets.inactive.weak_bg_fill = inactive_bg;
            visuals.widgets.hovered.weak_bg_fill = hover_bg;
            visuals.widgets.active.weak_bg_fill = active_bg;
            visuals.selection.bg_fill = active_bg;

            // No expansion on hover/active for cleaner animations
            visuals.widgets.active.expansion = 0.0;
            visuals.widgets.hovered.expansion = 0.0;

            tab_frame.content_ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;

                // Favicon
                if let Some(favicon) = favicon_texture {
                    ui.add(
                        egui::Image::from_texture(favicon)
                            .fit_to_exact_size(egui::vec2(16.0, 16.0))
                            .bg_fill(Color32::TRANSPARENT)
                            .corner_radius(2.0),
                    );
                }

                // Tab title
                let truncate_len = 20;
                let truncated_label = if label.chars().count() > truncate_len {
                    let truncated: String = label.chars().take(truncate_len - 1).collect();
                    format!("{}…", truncated)
                } else {
                    label.clone()
                };

                let tab_button = ui
                    .add(
                        Button::new(RichText::new(&truncated_label).size(12.0).color(
                            if selected {
                                self.theme.colors.text_primary
                            } else {
                                self.theme.colors.text_secondary
                            },
                        ))
                        .frame(false)
                        .selected(selected),
                    )
                    .on_hover_ui(|ui| {
                        ui.label(&label);
                    });

                // Close button with hover effect
                let close_button = ui.add(
                    Button::new(
                        RichText::new("✕")
                            .size(11.0)
                            .color(self.theme.colors.text_secondary),
                    )
                    .fill(Color32::TRANSPARENT)
                    .frame(false)
                    .corner_radius(2.0)
                    .min_size(egui::vec2(16.0, 16.0)),
                );

                // Handle interactions
                if close_button.clicked()
                    || close_button.middle_clicked()
                    || tab_button.middle_clicked()
                {
                    self.events.push(TabEvent::Close(webview_id));
                } else if !selected && tab_button.clicked() {
                    self.events.push(TabEvent::Select(webview_id));
                }
            });
        }

        // Set final background color based on state
        let response = tab_frame.allocate_space(ui);
        let fill_color = if selected {
            active_bg
        } else if response.hovered() {
            hover_bg
        } else {
            inactive_bg
        };

        tab_frame.frame.fill = fill_color;

        // Add subtle shadow for active tab
        if selected {
            tab_frame.frame.shadow = egui::Shadow {
                offset: [0, 1],
                blur: 4,
                spread: 0,
                color: Color32::from_black_alpha(20),
            };
        }

        tab_frame.end(ui);
    }

    /// Show the complete tab bar
    pub fn show(
        &mut self,
        ui: &mut Ui,
        webviews: Vec<(WebViewId, WebView)>,
        favicon_textures: &std::collections::HashMap<
            WebViewId,
            (egui::TextureHandle, egui::load::SizedTexture),
        >,
    ) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = self.theme.spacing.xs;
            ui.add_space(self.theme.spacing.sm);

            // Render each tab
            for (id, webview) in webviews {
                let favicon = favicon_textures.get(&id).map(|(_, favicon)| *favicon);
                self.render_tab(ui, webview, favicon);
            }

            // New tab button
            if ui
                .add(
                    Button::new(
                        RichText::new("+")
                            .size(14.0)
                            .color(self.theme.colors.text_secondary),
                    )
                    .frame(false)
                    .min_size(egui::vec2(32.0, 26.0))
                    .corner_radius(self.theme.rounding.button),
                )
                .clicked()
            {
                self.events.push(TabEvent::New);
            }
        });
    }
}
