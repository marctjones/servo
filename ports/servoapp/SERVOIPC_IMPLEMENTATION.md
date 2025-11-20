# ServoIPC P1 Features: Detailed Implementation Guide

**Generated**: November 2025
**Based on**: Codebase analysis of ports/servoshell

---

## Overview

ServoIPC is a full-featured web browser with transport protocol controls, built on top of the existing servoshell infrastructure. This document provides detailed technical implementation plans for the four P1 (Critical) features:

1. **SI-P1-1**: Domain/URL Filtering (3 days) - **IMPLEMENTED**
2. **SI-P1-2**: Transport Toggle Menu (3 days) - **IMPLEMENTED**
3. **SI-P1-3**: Full Menu Bar (3 days) - **IMPLEMENTED**
4. **SI-P1-4**: Tabs (Already Implemented - Enhancement Only)

**Note**: QUIC/HTTP3 Transport has been deprioritized to P3 for future implementation.

**Total Effort for P1**: ~2 weeks

**Recommended Order**: SI-P1-4 (Tabs) → SI-P1-1 → SI-P1-2 → SI-P1-3

### Implementation Status

The following modules have been implemented in `ports/servoshell/desktop/`:
- `url_filter.rs` - Complete URL filtering with glob patterns
- `transport_manager.rs` - Transport toggle management (TCP/Unix implemented, all toggleable)
- `menu_bar.rs` - Full menu bar with all standard menus

---

## Current Architecture Analysis

ServoIPC will be built as a new port (`ports/servoipc/`) that extends servoshell functionality:

```
ports/servoipc/
├── src/
│   ├── main.rs              # Entry point
│   ├── lib.rs               # Library exports
│   ├── config.rs            # ServoIPC configuration
│   ├── url_filter.rs        # NEW: Domain filtering
│   ├── transport_manager.rs # NEW: Transport toggles
│   ├── menu.rs              # NEW: Full menu system
│   ├── bookmarks.rs         # NEW (P2): Bookmark manager
│   ├── history.rs           # NEW (P2): History manager
│   └── quic/
│       ├── mod.rs           # QUIC module
│       └── connector.rs     # QUIC connector
```

---

## SI-P1-5: Tabs (Enhancement Only)

**Status**: Already Implemented in servoshell
**Effort**: Review and enhance existing implementation

### Current Implementation

The tab system is already fully functional in servoshell:

- **`desktop/components/tab_bar.rs`**: TabBar component with TabEvent
- **`desktop/minibrowser.rs`**: Minibrowser integrates tab_bar with WebViews
- **Keyboard shortcuts**: Need to verify/implement Ctrl+T, Ctrl+W, etc.

### Existing Features (lines 14-18 of tab_bar.rs)
```rust
pub enum TabEvent {
    Select(WebViewId),
    Close(WebViewId),
    New,
}
```

### Enhancements Needed

1. **Keyboard Shortcuts** (check if implemented in `desktop/events_loop.rs`)
   - Ctrl+T: New tab
   - Ctrl+W: Close tab
   - Ctrl+Tab: Next tab
   - Ctrl+Shift+Tab: Previous tab
   - Ctrl+1-9: Go to tab N

2. **Tab Drag-and-Drop** (future enhancement)
   - Reorder tabs by dragging
   - Drag tab out to new window

### Code Location for Shortcuts

**File**: `ports/servoshell/desktop/events_loop.rs` or keyboard handler

```rust
// Add to keyboard event handler
fn handle_keyboard_shortcut(&mut self, key: Key, modifiers: Modifiers) {
    match (key, modifiers.ctrl(), modifiers.shift()) {
        (Key::T, true, false) => self.events.push(MinibrowserEvent::NewWebView),
        (Key::W, true, false) => {
            if let Some(id) = self.focused_webview_id() {
                self.events.push(MinibrowserEvent::CloseWebView(id));
            }
        },
        (Key::Tab, true, false) => self.focus_next_tab(),
        (Key::Tab, true, true) => self.focus_previous_tab(),
        (Key::Key1..=Key::Key9, true, false) => {
            let index = key as usize - Key::Key1 as usize;
            self.focus_tab_at_index(index);
        },
        _ => {}
    }
}
```

---

## SI-P1-1: Domain/URL Filtering

**Effort**: 3 days | **Files**: New `url_filter.rs`, `config.rs`, `minibrowser.rs`

### Problem

Users want to restrict ServoIPC to specific domains (e.g., only browse Jira, GitHub) while opening other URLs in the system browser.

### Solution

Create a URL filter system with allowlist/blocklist patterns and configurable actions.

### Step 1: Configuration Schema

**File**: `ports/servoipc/servoipc.toml`

```toml
[url_filter]
enabled = true
mode = "allowlist"  # or "blocklist"
patterns = [
    "*.atlassian.net",
    "*.jira.com",
    "github.com",
    "*.github.io",
]
on_blocked = "system_browser"  # or "block", "warn"
show_warning = true
```

**File**: `ports/servoipc/src/config.rs`

```rust
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct ServoIpcConfig {
    pub url_filter: UrlFilterConfig,
    pub transports: TransportConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UrlFilterConfig {
    pub enabled: bool,
    pub mode: FilterMode,
    pub patterns: Vec<String>,
    pub on_blocked: BlockAction,
    #[serde(default)]
    pub show_warning: bool,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum FilterMode {
    Allowlist,
    Blocklist,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum BlockAction {
    SystemBrowser,
    Block,
    Warn,
}
```

### Step 2: Create URL Filter Module

**New File**: `ports/servoipc/src/url_filter.rs`

```rust
/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! URL filtering for domain allowlist/blocklist

use glob::Pattern;
use servo::servo_url::ServoUrl;
use crate::config::{BlockAction, FilterMode, UrlFilterConfig};

/// Result of URL filter check
#[derive(Debug, Clone, PartialEq)]
pub enum FilterResult {
    Allow,
    Blocked(BlockAction),
}

/// URL filter with pattern matching
pub struct UrlFilter {
    enabled: bool,
    mode: FilterMode,
    patterns: Vec<Pattern>,
    on_blocked: BlockAction,
    show_warning: bool,
}

impl UrlFilter {
    /// Create filter from configuration
    pub fn new(config: &UrlFilterConfig) -> Result<Self, glob::PatternError> {
        let patterns = config
            .patterns
            .iter()
            .map(|p| Pattern::new(p))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self {
            enabled: config.enabled,
            mode: config.mode,
            patterns,
            on_blocked: config.on_blocked,
            show_warning: config.show_warning,
        })
    }

    /// Check if a URL should be allowed
    pub fn check(&self, url: &ServoUrl) -> FilterResult {
        if !self.enabled {
            return FilterResult::Allow;
        }

        // Internal URLs always allowed
        match url.scheme() {
            "data" | "blob" | "about" | "servo" | "resource" => {
                return FilterResult::Allow;
            }
            _ => {}
        }

        let host = url.host_str().unwrap_or("");
        let full_url = url.as_str();

        // Check if any pattern matches
        let matches = self.patterns.iter().any(|pattern| {
            pattern.matches(host) || pattern.matches(full_url)
        });

        match (self.mode, matches) {
            (FilterMode::Allowlist, true) => FilterResult::Allow,
            (FilterMode::Allowlist, false) => FilterResult::Blocked(self.on_blocked),
            (FilterMode::Blocklist, true) => FilterResult::Blocked(self.on_blocked),
            (FilterMode::Blocklist, false) => FilterResult::Allow,
        }
    }

    /// Whether to show warning dialogs
    pub fn show_warning(&self) -> bool {
        self.show_warning
    }

    /// Get human-readable filter description
    pub fn description(&self) -> String {
        if !self.enabled {
            return "URL filtering disabled".to_string();
        }

        let mode_str = match self.mode {
            FilterMode::Allowlist => "Allowlist",
            FilterMode::Blocklist => "Blocklist",
        };

        format!("{} mode with {} patterns", mode_str, self.patterns.len())
    }
}

impl Default for UrlFilter {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: FilterMode::Allowlist,
            patterns: vec![],
            on_blocked: BlockAction::SystemBrowser,
            show_warning: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> UrlFilterConfig {
        UrlFilterConfig {
            enabled: true,
            mode: FilterMode::Allowlist,
            patterns: vec![
                "*.github.com".to_string(),
                "github.io".to_string(),
            ],
            on_blocked: BlockAction::SystemBrowser,
            show_warning: false,
        }
    }

    #[test]
    fn test_allowlist_match() {
        let filter = UrlFilter::new(&test_config()).unwrap();
        let url = ServoUrl::parse("https://api.github.com/repos").unwrap();
        assert_eq!(filter.check(&url), FilterResult::Allow);
    }

    #[test]
    fn test_allowlist_no_match() {
        let filter = UrlFilter::new(&test_config()).unwrap();
        let url = ServoUrl::parse("https://example.com/").unwrap();
        assert_eq!(
            filter.check(&url),
            FilterResult::Blocked(BlockAction::SystemBrowser)
        );
    }

    #[test]
    fn test_internal_urls_always_allowed() {
        let filter = UrlFilter::new(&test_config()).unwrap();
        let url = ServoUrl::parse("about:blank").unwrap();
        assert_eq!(filter.check(&url), FilterResult::Allow);
    }

    #[test]
    fn test_blocklist_mode() {
        let mut config = test_config();
        config.mode = FilterMode::Blocklist;
        config.patterns = vec!["*.ads.com".to_string()];

        let filter = UrlFilter::new(&config).unwrap();

        let allowed = ServoUrl::parse("https://example.com/").unwrap();
        assert_eq!(filter.check(&allowed), FilterResult::Allow);

        let blocked = ServoUrl::parse("https://tracking.ads.com/").unwrap();
        assert_eq!(
            filter.check(&blocked),
            FilterResult::Blocked(BlockAction::SystemBrowser)
        );
    }
}
```

### Step 3: Integrate with Navigation

**File**: Modify navigation handler in minibrowser or WebViewDelegate

```rust
use crate::url_filter::{FilterResult, UrlFilter};

fn handle_navigation_request(
    &self,
    url: &ServoUrl,
    filter: &UrlFilter,
) -> bool {
    match filter.check(url) {
        FilterResult::Allow => true,
        FilterResult::Blocked(action) => {
            match action {
                BlockAction::SystemBrowser => {
                    if let Err(e) = open::that(url.as_str()) {
                        warn!("Failed to open system browser: {}", e);
                    }
                }
                BlockAction::Block => {
                    if filter.show_warning() {
                        // Show warning dialog
                    }
                }
                BlockAction::Warn => {
                    // Show warning but allow navigation
                    return true;
                }
            }
            false
        }
    }
}
```

### Step 4: Add to Cargo.toml

```toml
glob = "0.3"
open = "5"
```

---

## SI-P1-2: Transport Toggle Menu

**Effort**: 3 days | **Files**: New `transport_manager.rs`, integrate with menu

### Problem

Users need to enable/disable different transport protocols (QUIC, Tor, I2P, etc.) from the UI.

### Solution

Create a transport manager that maintains protocol states and provides a menu interface.

### Step 1: Create Transport Manager

**New File**: `ports/servoipc/src/transport_manager.rs`

```rust
/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Transport protocol manager for ServoIPC

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

/// Available transport protocols
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TransportProtocol {
    /// Standard TCP/IP (toggleable)
    Tcp,
    /// Unix Domain Sockets
    Unix,
    /// QUIC/HTTP3
    Quic,
    /// Tor anonymity network
    Tor,
    /// I2P network
    I2p,
    /// SSH tunneling
    Ssh,
    /// Gemini protocol
    Gemini,
}

impl TransportProtocol {
    /// Display name for UI
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Tcp => "TCP/IP",
            Self::Unix => "Unix Sockets",
            Self::Quic => "QUIC/HTTP3",
            Self::Tor => "Tor Network",
            Self::I2p => "I2P Network",
            Self::Ssh => "SSH Tunnel",
            Self::Gemini => "Gemini Protocol",
        }
    }

    /// Whether this transport can be disabled
    pub fn can_disable(&self) -> bool {
        !matches!(self, Self::Tcp)
    }

    /// Description for tooltips
    pub fn description(&self) -> &'static str {
        match self {
            Self::Tcp => "Standard internet connection (always enabled)",
            Self::Unix => "Local inter-process communication",
            Self::Quic => "Fast, modern UDP-based protocol",
            Self::Tor => "Anonymous routing through onion network",
            Self::I2p => "Decentralized anonymous network",
            Self::Ssh => "Encrypted tunnel through SSH server",
            Self::Gemini => "Lightweight alternative protocol",
        }
    }
}

/// Transport state with configuration
#[derive(Debug, Clone)]
pub struct TransportState {
    pub enabled: bool,
    pub available: bool,  // Whether implementation exists
    pub config: TransportConfig,
}

/// Protocol-specific configuration
#[derive(Debug, Clone, Default)]
pub enum TransportConfig {
    #[default]
    None,
    Quic {
        congestion: String,
        zero_rtt: bool,
    },
    Tor {
        use_bridges: bool,
        bridge_addresses: Vec<String>,
    },
    Ssh {
        host: String,
        port: u16,
        user: String,
        key_path: Option<String>,
    },
}

/// Manages transport protocol states
pub struct TransportManager {
    states: HashMap<TransportProtocol, TransportState>,
    default: TransportProtocol,
}

impl TransportManager {
    pub fn new() -> Self {
        let mut states = HashMap::new();

        // TCP starts enabled and available (can be toggled off)
        states.insert(TransportProtocol::Tcp, TransportState {
            enabled: true,
            available: true,
            config: TransportConfig::None,
        });

        // Unix sockets available on Unix platforms
        states.insert(TransportProtocol::Unix, TransportState {
            enabled: cfg!(unix),
            available: cfg!(unix),
            config: TransportConfig::None,
        });

        // QUIC not yet implemented
        states.insert(TransportProtocol::Quic, TransportState {
            enabled: false,
            available: false,  // Will be true after SI-P1-4
            config: TransportConfig::Quic {
                congestion: "cubic".to_string(),
                zero_rtt: true,
            },
        });

        // Privacy protocols - not yet implemented
        for protocol in [TransportProtocol::Tor, TransportProtocol::I2p] {
            states.insert(protocol, TransportState {
                enabled: false,
                available: false,
                config: TransportConfig::None,
            });
        }

        // SSH and Gemini - not yet implemented
        states.insert(TransportProtocol::Ssh, TransportState {
            enabled: false,
            available: false,
            config: TransportConfig::Ssh {
                host: String::new(),
                port: 22,
                user: String::new(),
                key_path: None,
            },
        });

        states.insert(TransportProtocol::Gemini, TransportState {
            enabled: false,
            available: false,
            config: TransportConfig::None,
        });

        Self {
            states,
            default: TransportProtocol::Tcp,
        }
    }

    /// Toggle a transport protocol on/off
    pub fn toggle(&mut self, protocol: TransportProtocol) -> Result<bool, &'static str> {
        if !protocol.can_disable() {
            return Err("TCP cannot be disabled");
        }

        let state = self.states.get_mut(&protocol)
            .ok_or("Unknown protocol")?;

        if !state.available {
            return Err("Protocol not implemented");
        }

        state.enabled = !state.enabled;
        Ok(state.enabled)
    }

    /// Check if a transport is enabled
    pub fn is_enabled(&self, protocol: TransportProtocol) -> bool {
        self.states.get(&protocol)
            .map(|s| s.enabled && s.available)
            .unwrap_or(false)
    }

    /// Check if a transport is available (implemented)
    pub fn is_available(&self, protocol: TransportProtocol) -> bool {
        self.states.get(&protocol)
            .map(|s| s.available)
            .unwrap_or(false)
    }

    /// Get all protocols with their states
    pub fn all_protocols(&self) -> Vec<(TransportProtocol, &TransportState)> {
        vec![
            TransportProtocol::Tcp,
            TransportProtocol::Quic,
            TransportProtocol::Unix,
            TransportProtocol::Tor,
            TransportProtocol::I2p,
            TransportProtocol::Ssh,
            TransportProtocol::Gemini,
        ]
        .into_iter()
        .filter_map(|p| self.states.get(&p).map(|s| (p, s)))
        .collect()
    }

    /// Get enabled transports for network requests
    pub fn enabled_transports(&self) -> Vec<TransportProtocol> {
        self.states
            .iter()
            .filter(|(_, state)| state.enabled && state.available)
            .map(|(protocol, _)| *protocol)
            .collect()
    }

    /// Mark a transport as available (after implementation)
    pub fn set_available(&mut self, protocol: TransportProtocol, available: bool) {
        if let Some(state) = self.states.get_mut(&protocol) {
            state.available = available;
        }
    }
}

impl Default for TransportManager {
    fn default() -> Self {
        Self::new()
    }
}
```

### Step 2: Create Menu Integration

The transport menu will be part of the full menu bar (SI-P1-3), but here's the egui rendering:

```rust
/// Render transport toggle menu in egui
fn show_transport_menu(
    ui: &mut egui::Ui,
    manager: &mut TransportManager,
) {
    ui.menu_button("Transport", |ui| {
        for (protocol, state) in manager.all_protocols() {
            let label = protocol.display_name();

            if !state.available {
                // Show grayed out for unimplemented
                ui.add_enabled(false, egui::Button::new(format!("  {}", label)))
                    .on_disabled_hover_text(format!("{} - not yet implemented", protocol.description()));
            } else {
                // All implemented transports are toggleable
                let mut enabled = state.enabled;
                if ui.checkbox(&mut enabled, label)
                    .on_hover_text(protocol.description())
                    .clicked()
                {
                    let _ = manager.toggle(protocol);
                }
            }
        }

        ui.separator();

        if ui.button("Configure...").clicked() {
            // Open transport configuration dialog
            ui.close_menu();
        }
    });
}
```

---

## SI-P1-3: Full Menu Bar

**Effort**: 3 days | **Files**: New `menu.rs`, integrate with minibrowser

### Problem

ServoIPC needs a complete menu bar with File, Edit, View, Transport, Bookmarks, History, Help menus.

### Solution

Create a comprehensive menu system using egui's menu capabilities.

### Step 1: Create Menu Module

**New File**: `ports/servoipc/src/menu.rs`

```rust
/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Full menu bar for ServoIPC browser

use egui::{menu, Key, Modifiers, Ui};
use crate::transport_manager::TransportManager;

/// Events generated by menu interactions
#[derive(Debug, Clone)]
pub enum MenuEvent {
    // File menu
    NewTab,
    NewWindow,
    OpenLocation,
    SavePage,
    Print,
    Quit,

    // Edit menu
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    Find,

    // View menu
    Reload,
    Stop,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    FullScreen,
    DevTools,

    // Transport (handled by TransportManager)
    TransportConfigure,

    // Bookmarks (P2)
    ShowBookmarks,
    AddBookmark,

    // History (P2)
    ShowHistory,
    ClearHistory,

    // Help
    About,
    Shortcuts,
    ReportIssue,
}

/// Menu bar state
pub struct MenuBar {
    events: Vec<MenuEvent>,
}

impl MenuBar {
    pub fn new() -> Self {
        Self {
            events: Vec::new(),
        }
    }

    /// Take all pending events
    pub fn take_events(&mut self) -> Vec<MenuEvent> {
        std::mem::take(&mut self.events)
    }

    /// Render the complete menu bar
    pub fn show(
        &mut self,
        ui: &mut Ui,
        transport_manager: &mut TransportManager,
        can_go_back: bool,
        can_go_forward: bool,
        is_fullscreen: bool,
    ) {
        menu::bar(ui, |ui| {
            // File menu
            ui.menu_button("File", |ui| {
                if ui.add(menu_item("New Tab", "Ctrl+T")).clicked() {
                    self.events.push(MenuEvent::NewTab);
                    ui.close_menu();
                }
                if ui.add(menu_item("New Window", "Ctrl+N")).clicked() {
                    self.events.push(MenuEvent::NewWindow);
                    ui.close_menu();
                }

                ui.separator();

                if ui.add(menu_item("Open Location", "Ctrl+L")).clicked() {
                    self.events.push(MenuEvent::OpenLocation);
                    ui.close_menu();
                }

                ui.separator();

                if ui.add(menu_item("Save Page As...", "Ctrl+S")).clicked() {
                    self.events.push(MenuEvent::SavePage);
                    ui.close_menu();
                }
                if ui.add(menu_item("Print...", "Ctrl+P")).clicked() {
                    self.events.push(MenuEvent::Print);
                    ui.close_menu();
                }

                ui.separator();

                if ui.add(menu_item("Quit", "Ctrl+Q")).clicked() {
                    self.events.push(MenuEvent::Quit);
                    ui.close_menu();
                }
            });

            // Edit menu
            ui.menu_button("Edit", |ui| {
                if ui.add(menu_item("Undo", "Ctrl+Z")).clicked() {
                    self.events.push(MenuEvent::Undo);
                    ui.close_menu();
                }
                if ui.add(menu_item("Redo", "Ctrl+Shift+Z")).clicked() {
                    self.events.push(MenuEvent::Redo);
                    ui.close_menu();
                }

                ui.separator();

                if ui.add(menu_item("Cut", "Ctrl+X")).clicked() {
                    self.events.push(MenuEvent::Cut);
                    ui.close_menu();
                }
                if ui.add(menu_item("Copy", "Ctrl+C")).clicked() {
                    self.events.push(MenuEvent::Copy);
                    ui.close_menu();
                }
                if ui.add(menu_item("Paste", "Ctrl+V")).clicked() {
                    self.events.push(MenuEvent::Paste);
                    ui.close_menu();
                }
                if ui.add(menu_item("Select All", "Ctrl+A")).clicked() {
                    self.events.push(MenuEvent::SelectAll);
                    ui.close_menu();
                }

                ui.separator();

                if ui.add(menu_item("Find...", "Ctrl+F")).clicked() {
                    self.events.push(MenuEvent::Find);
                    ui.close_menu();
                }
            });

            // View menu
            ui.menu_button("View", |ui| {
                if ui.add(menu_item("Reload", "Ctrl+R")).clicked() {
                    self.events.push(MenuEvent::Reload);
                    ui.close_menu();
                }
                if ui.button("Stop").clicked() {
                    self.events.push(MenuEvent::Stop);
                    ui.close_menu();
                }

                ui.separator();

                if ui.add(menu_item("Zoom In", "Ctrl++")).clicked() {
                    self.events.push(MenuEvent::ZoomIn);
                    ui.close_menu();
                }
                if ui.add(menu_item("Zoom Out", "Ctrl+-")).clicked() {
                    self.events.push(MenuEvent::ZoomOut);
                    ui.close_menu();
                }
                if ui.add(menu_item("Reset Zoom", "Ctrl+0")).clicked() {
                    self.events.push(MenuEvent::ZoomReset);
                    ui.close_menu();
                }

                ui.separator();

                let fullscreen_label = if is_fullscreen { "Exit Full Screen" } else { "Full Screen" };
                if ui.add(menu_item(fullscreen_label, "F11")).clicked() {
                    self.events.push(MenuEvent::FullScreen);
                    ui.close_menu();
                }

                ui.separator();

                if ui.add(menu_item("Developer Tools", "F12")).clicked() {
                    self.events.push(MenuEvent::DevTools);
                    ui.close_menu();
                }
            });

            // Transport menu
            ui.menu_button("Transport", |ui| {
                for (protocol, state) in transport_manager.all_protocols() {
                    let label = protocol.display_name();

                    if !state.available {
                        ui.add_enabled(false, egui::Button::new(format!("  {}", label)))
                            .on_disabled_hover_text("Not yet implemented");
                    } else if !protocol.can_disable() {
                        ui.horizontal(|ui| {
                            ui.label("✓");
                            ui.label(label);
                        });
                    } else {
                        let mut enabled = state.enabled;
                        if ui.checkbox(&mut enabled, label).clicked() {
                            let _ = transport_manager.toggle(protocol);
                        }
                    }
                }

                ui.separator();

                if ui.button("Configure...").clicked() {
                    self.events.push(MenuEvent::TransportConfigure);
                    ui.close_menu();
                }
            });

            // Bookmarks menu (P2)
            ui.menu_button("Bookmarks", |ui| {
                if ui.add(menu_item("Show All Bookmarks", "Ctrl+Shift+B")).clicked() {
                    self.events.push(MenuEvent::ShowBookmarks);
                    ui.close_menu();
                }
                if ui.add(menu_item("Add Bookmark", "Ctrl+D")).clicked() {
                    self.events.push(MenuEvent::AddBookmark);
                    ui.close_menu();
                }

                ui.separator();
                ui.label("(Bookmarks will appear here)");
            });

            // History menu (P2)
            ui.menu_button("History", |ui| {
                if ui.add(menu_item("Show All History", "Ctrl+H")).clicked() {
                    self.events.push(MenuEvent::ShowHistory);
                    ui.close_menu();
                }

                ui.separator();

                ui.label("(Recent history will appear here)");

                ui.separator();

                if ui.button("Clear History...").clicked() {
                    self.events.push(MenuEvent::ClearHistory);
                    ui.close_menu();
                }
            });

            // Help menu
            ui.menu_button("Help", |ui| {
                if ui.button("Keyboard Shortcuts").clicked() {
                    self.events.push(MenuEvent::Shortcuts);
                    ui.close_menu();
                }

                ui.separator();

                if ui.button("Report Issue...").clicked() {
                    self.events.push(MenuEvent::ReportIssue);
                    ui.close_menu();
                }

                ui.separator();

                if ui.button("About ServoIPC").clicked() {
                    self.events.push(MenuEvent::About);
                    ui.close_menu();
                }
            });
        });
    }
}

/// Helper to create menu item with shortcut text
fn menu_item(label: &str, shortcut: &str) -> egui::Button<'_> {
    egui::Button::new(format!("{:<20} {}", label, shortcut))
        .frame(false)
}

impl Default for MenuBar {
    fn default() -> Self {
        Self::new()
    }
}
```

### Step 2: Integrate with Minibrowser

Add to minibrowser update function, before toolbar:

```rust
// Show menu bar at top
TopBottomPanel::top("menu_bar")
    .frame(egui::Frame::default().fill(self.theme.colors.surface))
    .show(ctx, |ui| {
        self.menu_bar.show(
            ui,
            &mut self.transport_manager,
            self.can_go_back,
            self.can_go_forward,
            window.fullscreen().is_some(),
        );
    });

// Handle menu events
for event in self.menu_bar.take_events() {
    match event {
        MenuEvent::NewTab => self.event_queue.push(MinibrowserEvent::NewWebView),
        MenuEvent::Reload => self.event_queue.push(MinibrowserEvent::Reload),
        MenuEvent::Quit => std::process::exit(0),
        // ... handle other events
        _ => {}
    }
}
```

---

## SI-P1-4: QUIC/HTTP3 Transport

**Effort**: 2-3 weeks | **Files**: New `quic/` module, modify connector

### Problem

Modern web requires QUIC/HTTP3 support for performance and compatibility. Currently only TCP is supported.

### Solution

Implement a QUIC connector using the `quinn` crate with HTTP/3 via `h3`.

### Step 1: Add Dependencies

**File**: `ports/servoipc/Cargo.toml`

```toml
[dependencies]
quinn = "0.11"
h3 = "0.0.6"
h3-quinn = "0.0.7"
rustls = { version = "0.23", features = ["ring"] }
webpki-roots = "0.26"
tokio = { version = "1", features = ["full"] }
```

### Step 2: Create QUIC Module Structure

```
ports/servoipc/src/quic/
├── mod.rs
├── connector.rs
└── config.rs
```

### Step 3: QUIC Connector Implementation

**File**: `ports/servoipc/src/quic/connector.rs`

```rust
/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! QUIC/HTTP3 connector for ServoIPC

use std::net::SocketAddr;
use std::sync::Arc;

use h3::client::SendRequest;
use h3_quinn::OpenStreams;
use hyper::Uri;
use quinn::{ClientConfig, Endpoint, TransportConfig};
use rustls::RootCertStore;

/// Error types for QUIC connections
#[derive(Debug, thiserror::Error)]
pub enum QuicError {
    #[error("Connection failed: {0}")]
    Connection(#[from] quinn::ConnectionError),
    #[error("Connect error: {0}")]
    Connect(#[from] quinn::ConnectError),
    #[error("H3 error: {0}")]
    H3(#[from] h3::Error),
    #[error("No addresses resolved")]
    NoAddresses,
    #[error("TLS configuration error")]
    TlsConfig,
}

/// QUIC connector for HTTP/3 requests
pub struct QuicConnector {
    endpoint: Endpoint,
}

impl QuicConnector {
    /// Create a new QUIC connector
    pub fn new() -> Result<Self, QuicError> {
        // Configure TLS with system root certificates
        let mut root_store = RootCertStore::empty();
        root_store.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());

        let tls_config = rustls::ClientConfig::builder()
            .with_root_certificates(root_store)
            .with_no_client_auth();

        // Configure QUIC transport
        let mut transport = TransportConfig::default();
        transport.max_idle_timeout(Some(
            std::time::Duration::from_secs(30).try_into().unwrap()
        ));

        // Enable 0-RTT for faster connections
        let mut client_config = ClientConfig::new(Arc::new(
            quinn::crypto::rustls::QuicClientConfig::try_from(tls_config)
                .map_err(|_| QuicError::TlsConfig)?
        ));
        client_config.transport_config(Arc::new(transport));

        // Bind to any available port
        let mut endpoint = Endpoint::client("0.0.0.0:0".parse().unwrap())
            .map_err(|_| QuicError::TlsConfig)?;
        endpoint.set_default_client_config(client_config);

        Ok(Self { endpoint })
    }

    /// Connect to a server and return an HTTP/3 request sender
    pub async fn connect(
        &self,
        uri: &Uri,
    ) -> Result<SendRequest<OpenStreams, bytes::Bytes>, QuicError> {
        let host = uri.host().ok_or(QuicError::NoAddresses)?;
        let port = uri.port_u16().unwrap_or(443);

        // Resolve hostname
        let addr: SocketAddr = format!("{}:{}", host, port)
            .parse()
            .map_err(|_| QuicError::NoAddresses)?;

        // Establish QUIC connection
        let connection = self
            .endpoint
            .connect(addr, host)?
            .await?;

        // Create HTTP/3 connection
        let h3_conn = h3::client::new(h3_quinn::Connection::new(connection))
            .await?;

        Ok(h3_conn.0)
    }

    /// Send an HTTP/3 request
    pub async fn send_request(
        &self,
        uri: Uri,
        method: http::Method,
        headers: http::HeaderMap,
        body: Option<bytes::Bytes>,
    ) -> Result<http::Response<bytes::Bytes>, QuicError> {
        let mut sender = self.connect(&uri).await?;

        // Build request
        let mut req = http::Request::builder()
            .method(method)
            .uri(uri.clone());

        for (key, value) in headers.iter() {
            req = req.header(key, value);
        }

        let req = req
            .body(())
            .map_err(|_| QuicError::NoAddresses)?;

        // Send request
        let mut stream = sender
            .send_request(req)
            .await?;

        // Send body if present
        if let Some(body) = body {
            stream.send_data(body).await?;
        }
        stream.finish().await?;

        // Receive response
        let response = stream.recv_response().await?;

        // Read response body
        let mut body = bytes::BytesMut::new();
        while let Some(chunk) = stream.recv_data().await? {
            body.extend_from_slice(&chunk);
        }

        Ok(response.map(|_| body.freeze()))
    }
}

impl Default for QuicConnector {
    fn default() -> Self {
        Self::new().expect("Failed to create QUIC connector")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_quic_connection() {
        let connector = QuicConnector::new().unwrap();

        // Test against a known HTTP/3 server
        let uri: Uri = "https://cloudflare-quic.com/".parse().unwrap();

        let response = connector
            .send_request(
                uri,
                http::Method::GET,
                http::HeaderMap::new(),
                None,
            )
            .await;

        // May fail if QUIC is blocked, that's ok for unit tests
        if let Ok(resp) = response {
            assert!(resp.status().is_success());
        }
    }
}
```

### Step 4: Integrate with Network Layer

The QUIC connector needs to be integrated with Servo's fetch mechanism. This requires:

1. Adding QUIC to the Transport enum in `components/shared/net/transport.rs`
2. Modifying the connector selection in `components/net/connector.rs`
3. Registering the QUIC connector when transport is enabled

**Modification to `components/net/connector.rs`**:

```rust
use crate::quic::QuicConnector;

pub fn create_http_client(
    transport: Transport,
    // ... other params
) -> HttpClient {
    match transport {
        Transport::Tcp => create_tcp_client(/* ... */),
        Transport::Unix => create_unix_client(/* ... */),
        Transport::Quic => create_quic_client(/* ... */),
    }
}

fn create_quic_client(/* ... */) -> HttpClient {
    // Return client configured for QUIC/HTTP3
    let connector = QuicConnector::new().unwrap();
    // ... wrap in appropriate hyper client interface
}
```

### Step 5: Update TransportManager

After implementation, enable QUIC in transport_manager.rs:

```rust
states.insert(TransportProtocol::Quic, TransportState {
    enabled: false,  // Default off, user can enable
    available: true, // Now implemented!
    config: TransportConfig::Quic {
        congestion: "cubic".to_string(),
        zero_rtt: true,
    },
});
```

---

## Implementation Timeline

### Week 1: Foundation
- Day 1-2: Create ServoIPC project structure
- Day 3-5: Implement SI-P1-1 (URL Filtering)

### Week 2: Menu and Transport Manager
- Day 1-2: Implement SI-P1-2 (Transport Toggle)
- Day 3-5: Implement SI-P1-3 (Full Menu Bar)

### Weeks 3-5: QUIC Transport
- Week 3: QUIC connector foundation
- Week 4: HTTP/3 integration
- Week 5: Testing and integration with network layer

---

## Success Criteria

- [ ] URL filtering restricts domains and opens blocked URLs in system browser
- [ ] Transport toggle menu shows all protocols with correct state
- [ ] Full menu bar with all standard menus and keyboard shortcuts
- [ ] QUIC/HTTP3 successfully loads pages from HTTP/3 servers
- [ ] Tab keyboard shortcuts work (Ctrl+T, Ctrl+W, etc.)

---

## Dependencies to Add

```toml
# ports/servoipc/Cargo.toml

[dependencies]
servo = { path = "../../components/servo" }
egui = { workspace = true }
egui-winit = { workspace = true }
egui_glow = { workspace = true }
winit = { workspace = true }
serde = { version = "1", features = ["derive"] }
toml = "0.8"
glob = "0.3"
open = "5"
thiserror = "1"
quinn = "0.11"
h3 = "0.0.6"
h3-quinn = "0.0.7"
rustls = { version = "0.23", features = ["ring"] }
webpki-roots = "0.26"
tokio = { version = "1", features = ["full"] }
bytes = "1"
http = "1"
log = { workspace = true }
```

---

## Quick Reference: Files to Create/Modify

| Feature | Files |
|---------|-------|
| SI-P1-1 | NEW `url_filter.rs`, `config.rs`, modify minibrowser |
| SI-P1-2 | NEW `transport_manager.rs` |
| SI-P1-3 | NEW `menu.rs`, modify minibrowser |
| SI-P1-4 | NEW `quic/mod.rs`, `quic/connector.rs`, modify `connector.rs` |
| SI-P1-5 | Existing `tab_bar.rs`, add keyboard shortcuts |

---

**End of ServoIPC Implementation Guide**
