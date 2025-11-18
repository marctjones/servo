/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Modern theme system for Servo UI
//!
//! Provides color schemes, spacing, and typography following best practices from
//! Windows 11 (Fluent Design), macOS, and GNOME (LibAdwaita).

use egui::{Color32, FontFamily, FontId, Rounding, Stroke, Visuals};

/// Main theme configuration
#[derive(Clone, Debug)]
pub struct ServoTheme {
    pub name: String,
    pub colors: ColorScheme,
    pub spacing: SpacingConfig,
    pub rounding: RoundingConfig,
}

/// Color scheme for light and dark themes
#[derive(Clone, Debug)]
pub struct ColorScheme {
    // Base colors
    pub primary: Color32,
    pub secondary: Color32,
    pub accent: Color32,
    pub background: Color32,
    pub surface: Color32,
    pub surface_variant: Color32,

    // Status colors
    pub error: Color32,
    pub warning: Color32,
    pub success: Color32,
    pub info: Color32,

    // Transport-specific colors (for extended URL spec)
    pub transport_tcp: Color32,
    pub transport_unix: Color32,
    pub transport_quic: Color32,

    // Text colors
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_disabled: Color32,

    // Interactive elements
    pub button_bg: Color32,
    pub button_hover: Color32,
    pub button_active: Color32,
    pub tab_active: Color32,
    pub tab_inactive: Color32,
    pub tab_hover: Color32,
}

/// Spacing configuration following 8px grid system
#[derive(Clone, Debug)]
pub struct SpacingConfig {
    pub xs: f32,      // 4px
    pub sm: f32,      // 8px
    pub md: f32,      // 12px
    pub lg: f32,      // 16px
    pub xl: f32,      // 24px
    pub xxl: f32,     // 32px

    pub toolbar_padding: f32,
    pub tab_padding: f32,
    pub button_padding: f32,
}

/// Rounding configuration for modern UI elements
#[derive(Clone, Debug)]
pub struct RoundingConfig {
    pub window: f32,
    pub panel: f32,
    pub button: f32,
    pub tab: f32,
    pub input: f32,
}

impl Default for ServoTheme {
    fn default() -> Self {
        Self::light()
    }
}

impl ServoTheme {
    /// Create a light theme
    pub fn light() -> Self {
        Self {
            name: "Light".to_string(),
            colors: ColorScheme::light(),
            spacing: SpacingConfig::default(),
            rounding: RoundingConfig::default(),
        }
    }

    /// Create a dark theme
    pub fn dark() -> Self {
        Self {
            name: "Dark".to_string(),
            colors: ColorScheme::dark(),
            spacing: SpacingConfig::default(),
            rounding: RoundingConfig::default(),
        }
    }

    /// Apply this theme to an egui context
    pub fn apply_to_context(&self, ctx: &egui::Context) {
        let mut visuals = if self.name == "Dark" {
            Visuals::dark()
        } else {
            Visuals::light()
        };

        // Apply custom colors
        visuals.widgets.noninteractive.bg_fill = self.colors.surface;
        visuals.widgets.inactive.bg_fill = self.colors.button_bg;
        visuals.widgets.hovered.bg_fill = self.colors.button_hover;
        visuals.widgets.active.bg_fill = self.colors.button_active;

        visuals.selection.bg_fill = self.colors.accent;
        visuals.selection.stroke = Stroke::new(1.0, self.colors.accent);

        // Apply rounding
        visuals.widgets.noninteractive.rounding = Rounding::same(self.rounding.button);
        visuals.widgets.inactive.rounding = Rounding::same(self.rounding.button);
        visuals.widgets.hovered.rounding = Rounding::same(self.rounding.button);
        visuals.widgets.active.rounding = Rounding::same(self.rounding.button);

        visuals.window_rounding = Rounding::same(self.rounding.window);
        visuals.panel_fill = self.colors.surface;

        ctx.set_visuals(visuals);

        // Apply spacing
        ctx.style_mut(|style| {
            style.spacing.item_spacing = egui::vec2(self.spacing.sm, self.spacing.sm);
            style.spacing.button_padding = egui::vec2(self.spacing.button_padding, self.spacing.xs);
            style.spacing.window_margin = egui::Margin::same(self.spacing.md);
        });
    }
}

impl ColorScheme {
    /// Light color scheme inspired by Windows 11 and macOS
    pub fn light() -> Self {
        Self {
            // Base colors
            primary: Color32::from_rgb(0, 120, 212),      // Microsoft blue
            secondary: Color32::from_rgb(118, 118, 118),
            accent: Color32::from_rgb(0, 120, 212),
            background: Color32::from_rgb(243, 243, 243),
            surface: Color32::from_rgb(255, 255, 255),
            surface_variant: Color32::from_rgb(248, 248, 248),

            // Status colors
            error: Color32::from_rgb(232, 17, 35),
            warning: Color32::from_rgb(255, 185, 0),
            success: Color32::from_rgb(16, 124, 16),
            info: Color32::from_rgb(0, 120, 212),

            // Transport colors
            transport_tcp: Color32::from_rgb(0, 120, 212),    // Blue for TCP
            transport_unix: Color32::from_rgb(16, 124, 16),   // Green for UDS (local/secure)
            transport_quic: Color32::from_rgb(136, 23, 152),  // Purple for QUIC

            // Text colors
            text_primary: Color32::from_rgb(0, 0, 0),
            text_secondary: Color32::from_rgb(96, 96, 96),
            text_disabled: Color32::from_rgb(161, 161, 161),

            // Interactive elements
            button_bg: Color32::from_rgb(251, 251, 251),
            button_hover: Color32::from_rgb(246, 246, 246),
            button_active: Color32::from_rgb(240, 240, 240),
            tab_active: Color32::from_rgb(255, 255, 255),
            tab_inactive: Color32::from_rgb(243, 243, 243),
            tab_hover: Color32::from_rgb(248, 248, 248),
        }
    }

    /// Dark color scheme inspired by Windows 11 dark mode and macOS dark mode
    pub fn dark() -> Self {
        Self {
            // Base colors
            primary: Color32::from_rgb(96, 181, 255),
            secondary: Color32::from_rgb(140, 140, 140),
            accent: Color32::from_rgb(96, 181, 255),
            background: Color32::from_rgb(32, 32, 32),
            surface: Color32::from_rgb(45, 45, 45),
            surface_variant: Color32::from_rgb(40, 40, 40),

            // Status colors
            error: Color32::from_rgb(255, 139, 139),
            warning: Color32::from_rgb(255, 200, 100),
            success: Color32::from_rgb(108, 203, 95),
            info: Color32::from_rgb(96, 181, 255),

            // Transport colors
            transport_tcp: Color32::from_rgb(96, 181, 255),    // Lighter blue for dark mode
            transport_unix: Color32::from_rgb(108, 203, 95),   // Lighter green for dark mode
            transport_quic: Color32::from_rgb(186, 104, 200),  // Lighter purple for dark mode

            // Text colors
            text_primary: Color32::from_rgb(255, 255, 255),
            text_secondary: Color32::from_rgb(200, 200, 200),
            text_disabled: Color32::from_rgb(118, 118, 118),

            // Interactive elements
            button_bg: Color32::from_rgb(51, 51, 51),
            button_hover: Color32::from_rgb(58, 58, 58),
            button_active: Color32::from_rgb(65, 65, 65),
            tab_active: Color32::from_rgb(45, 45, 45),
            tab_inactive: Color32::from_rgb(32, 32, 32),
            tab_hover: Color32::from_rgb(40, 40, 40),
        }
    }
}

impl Default for SpacingConfig {
    fn default() -> Self {
        Self {
            xs: 4.0,
            sm: 8.0,
            md: 12.0,
            lg: 16.0,
            xl: 24.0,
            xxl: 32.0,
            toolbar_padding: 8.0,
            tab_padding: 8.0,
            button_padding: 12.0,
        }
    }
}

impl Default for RoundingConfig {
    fn default() -> Self {
        Self {
            window: 12.0,
            panel: 8.0,
            button: 4.0,
            tab: 6.0,
            input: 4.0,
        }
    }
}

/// Typography helpers
pub struct Typography;

impl Typography {
    pub fn heading() -> FontId {
        FontId::new(16.0, FontFamily::Proportional)
    }

    pub fn body() -> FontId {
        FontId::new(13.0, FontFamily::Proportional)
    }

    pub fn body_small() -> FontId {
        FontId::new(11.0, FontFamily::Proportional)
    }

    pub fn caption() -> FontId {
        FontId::new(10.0, FontFamily::Proportional)
    }

    pub fn monospace() -> FontId {
        FontId::new(12.0, FontFamily::Monospace)
    }
}

/// Platform-specific styling adjustments
#[cfg(target_os = "windows")]
pub fn apply_platform_style(ctx: &egui::Context) {
    // Windows 11 Fluent Design
    ctx.set_pixels_per_point(1.25);
}

#[cfg(target_os = "macos")]
pub fn apply_platform_style(ctx: &egui::Context) {
    // macOS Retina display
    ctx.set_pixels_per_point(2.0);
}

#[cfg(target_os = "linux")]
pub fn apply_platform_style(_ctx: &egui::Context) {
    // Linux/GNOME styling - keep defaults
    // Could detect GNOME/KDE and apply specific themes
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
pub fn apply_platform_style(_ctx: &egui::Context) {
    // Other platforms - keep defaults
}
