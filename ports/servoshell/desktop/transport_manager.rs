/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Transport protocol manager for ServoIPC
//!
//! Manages the state of various transport protocols and provides
//! a UI-friendly interface for toggling them on/off.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Available transport protocols
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TransportProtocol {
    /// Standard TCP/IP (always enabled)
    Tcp,
    /// Unix Domain Sockets (local IPC)
    Unix,
    /// QUIC/HTTP3 (not yet implemented)
    Quic,
    /// Tor anonymity network (not yet implemented)
    Tor,
    /// I2P network (not yet implemented)
    I2p,
    /// SSH tunneling (not yet implemented)
    Ssh,
    /// Gemini protocol (not yet implemented)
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

    /// Short name for badges/indicators
    pub fn short_name(&self) -> &'static str {
        match self {
            Self::Tcp => "TCP",
            Self::Unix => "UDS",
            Self::Quic => "QUIC",
            Self::Tor => "TOR",
            Self::I2p => "I2P",
            Self::Ssh => "SSH",
            Self::Gemini => "GMI",
        }
    }

    /// Whether this transport can be disabled
    /// All implemented transports can be toggled on/off
    pub fn can_disable(&self) -> bool {
        true
    }

    /// Description for tooltips
    pub fn description(&self) -> &'static str {
        match self {
            Self::Tcp => "Standard internet connection",
            Self::Unix => "Local inter-process communication via filesystem sockets",
            Self::Quic => "Fast, modern UDP-based protocol with built-in encryption",
            Self::Tor => "Anonymous routing through the onion network",
            Self::I2p => "Decentralized anonymous network using garlic routing",
            Self::Ssh => "Encrypted tunnel through an SSH server",
            Self::Gemini => "Lightweight alternative protocol for text content",
        }
    }

    /// Get all protocol variants in display order
    pub fn all() -> Vec<TransportProtocol> {
        vec![
            Self::Tcp,
            Self::Unix,
            Self::Quic,
            Self::Tor,
            Self::I2p,
            Self::Ssh,
            Self::Gemini,
        ]
    }
}

/// State of a transport protocol
#[derive(Debug, Clone)]
pub struct TransportState {
    /// Whether the transport is currently enabled by user
    pub enabled: bool,
    /// Whether the implementation is available
    pub available: bool,
}

/// Manages transport protocol states
pub struct TransportManager {
    states: HashMap<TransportProtocol, TransportState>,
}

impl TransportManager {
    /// Create a new transport manager with default states
    pub fn new() -> Self {
        let mut states = HashMap::new();

        // TCP always enabled and available
        states.insert(
            TransportProtocol::Tcp,
            TransportState {
                enabled: true,
                available: true,
            },
        );

        // Unix sockets available on Unix platforms
        #[cfg(unix)]
        let unix_available = true;
        #[cfg(not(unix))]
        let unix_available = false;

        states.insert(
            TransportProtocol::Unix,
            TransportState {
                enabled: unix_available,
                available: unix_available,
            },
        );

        // QUIC not yet implemented
        states.insert(
            TransportProtocol::Quic,
            TransportState {
                enabled: false,
                available: false,
            },
        );

        // Tor network - available via SOCKS5 proxy (requires local tor daemon)
        states.insert(
            TransportProtocol::Tor,
            TransportState {
                enabled: false,
                available: true, // Now available via SOCKS5 proxy
            },
        );

        states.insert(
            TransportProtocol::I2p,
            TransportState {
                enabled: false,
                available: false,
            },
        );

        // SSH tunneling - not yet implemented
        states.insert(
            TransportProtocol::Ssh,
            TransportState {
                enabled: false,
                available: false,
            },
        );

        // Gemini - not yet implemented
        states.insert(
            TransportProtocol::Gemini,
            TransportState {
                enabled: false,
                available: false,
            },
        );

        Self { states }
    }

    /// Toggle a transport protocol on/off
    pub fn toggle(&mut self, protocol: TransportProtocol) -> Result<bool, &'static str> {
        let state = self.states.get_mut(&protocol).ok_or("Unknown protocol")?;

        if !state.available {
            return Err("Protocol not yet implemented");
        }

        state.enabled = !state.enabled;
        Ok(state.enabled)
    }

    /// Set a transport's enabled state directly
    pub fn set_enabled(
        &mut self,
        protocol: TransportProtocol,
        enabled: bool,
    ) -> Result<(), &'static str> {
        let state = self.states.get_mut(&protocol).ok_or("Unknown protocol")?;

        if !state.available && enabled {
            return Err("Protocol not yet implemented");
        }

        state.enabled = enabled;
        Ok(())
    }

    /// Check if a transport is enabled
    pub fn is_enabled(&self, protocol: TransportProtocol) -> bool {
        self.states
            .get(&protocol)
            .map(|s| s.enabled && s.available)
            .unwrap_or(false)
    }

    /// Check if a transport is available (implemented)
    pub fn is_available(&self, protocol: TransportProtocol) -> bool {
        self.states
            .get(&protocol)
            .map(|s| s.available)
            .unwrap_or(false)
    }

    /// Get all protocols with their states in display order
    pub fn all_protocols(&self) -> Vec<(TransportProtocol, &TransportState)> {
        TransportProtocol::all()
            .into_iter()
            .filter_map(|p| self.states.get(&p).map(|s| (p, s)))
            .collect()
    }

    /// Get only enabled and available transports
    pub fn enabled_transports(&self) -> Vec<TransportProtocol> {
        self.states
            .iter()
            .filter(|(_, state)| state.enabled && state.available)
            .map(|(protocol, _)| *protocol)
            .collect()
    }

    /// Get only available (implemented) transports
    pub fn available_transports(&self) -> Vec<TransportProtocol> {
        self.states
            .iter()
            .filter(|(_, state)| state.available)
            .map(|(protocol, _)| *protocol)
            .collect()
    }

    /// Mark a transport as available (call after implementing a new transport)
    pub fn set_available(&mut self, protocol: TransportProtocol, available: bool) {
        if let Some(state) = self.states.get_mut(&protocol) {
            state.available = available;
            // If becoming unavailable, also disable
            if !available {
                state.enabled = false;
            }
        }
    }

    /// Get a summary of enabled transports for display
    pub fn status_summary(&self) -> String {
        let enabled: Vec<&str> = self
            .enabled_transports()
            .iter()
            .map(|p| p.short_name())
            .collect();

        if enabled.is_empty() {
            "No transports".to_string()
        } else {
            enabled.join(", ")
        }
    }

    /// Check if any non-TCP transport is enabled
    pub fn has_alternative_transport(&self) -> bool {
        self.enabled_transports()
            .iter()
            .any(|p| !matches!(p, TransportProtocol::Tcp))
    }
}

impl Default for TransportManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_manager() {
        let manager = TransportManager::new();

        // TCP should always be enabled
        assert!(manager.is_enabled(TransportProtocol::Tcp));
        assert!(manager.is_available(TransportProtocol::Tcp));

        // Unix should be available on Unix platforms
        #[cfg(unix)]
        {
            assert!(manager.is_available(TransportProtocol::Unix));
            assert!(manager.is_enabled(TransportProtocol::Unix));
        }

        // QUIC should not be available yet
        assert!(!manager.is_available(TransportProtocol::Quic));
        assert!(!manager.is_enabled(TransportProtocol::Quic));
    }

    #[test]
    fn test_tcp_can_be_toggled() {
        let mut manager = TransportManager::new();

        // TCP starts enabled
        assert!(manager.is_enabled(TransportProtocol::Tcp));

        // Toggle off
        let result = manager.toggle(TransportProtocol::Tcp);
        assert!(result.is_ok());
        assert!(!manager.is_enabled(TransportProtocol::Tcp));

        // Toggle back on
        let result = manager.toggle(TransportProtocol::Tcp);
        assert!(result.is_ok());
        assert!(manager.is_enabled(TransportProtocol::Tcp));
    }

    #[test]
    #[cfg(unix)]
    fn test_toggle_unix() {
        let mut manager = TransportManager::new();

        // Unix starts enabled
        assert!(manager.is_enabled(TransportProtocol::Unix));

        // Toggle off
        let result = manager.toggle(TransportProtocol::Unix);
        assert!(result.is_ok());
        assert!(!manager.is_enabled(TransportProtocol::Unix));

        // Toggle back on
        let result = manager.toggle(TransportProtocol::Unix);
        assert!(result.is_ok());
        assert!(manager.is_enabled(TransportProtocol::Unix));
    }

    #[test]
    fn test_cannot_enable_unavailable() {
        let mut manager = TransportManager::new();

        // Try to enable QUIC (not implemented)
        let result = manager.set_enabled(TransportProtocol::Quic, true);
        assert!(result.is_err());
        assert!(!manager.is_enabled(TransportProtocol::Quic));
    }

    #[test]
    fn test_enabled_transports() {
        let manager = TransportManager::new();
        let enabled = manager.enabled_transports();

        // Should include TCP
        assert!(enabled.contains(&TransportProtocol::Tcp));

        // On Unix, should also include Unix sockets
        #[cfg(unix)]
        assert!(enabled.contains(&TransportProtocol::Unix));
    }

    #[test]
    fn test_status_summary() {
        let manager = TransportManager::new();
        let summary = manager.status_summary();

        // Should contain TCP
        assert!(summary.contains("TCP"));

        #[cfg(unix)]
        assert!(summary.contains("UDS"));
    }

    #[test]
    fn test_protocol_display_names() {
        assert_eq!(TransportProtocol::Tcp.display_name(), "TCP/IP");
        assert_eq!(TransportProtocol::Unix.display_name(), "Unix Sockets");
        assert_eq!(TransportProtocol::Quic.display_name(), "QUIC/HTTP3");
        assert_eq!(TransportProtocol::Tor.display_name(), "Tor Network");
    }

    #[test]
    fn test_protocol_descriptions() {
        let desc = TransportProtocol::Tcp.description();
        assert!(desc.contains("Standard"));

        let desc = TransportProtocol::Unix.description();
        assert!(desc.contains("filesystem"));
    }

    #[test]
    fn test_set_available() {
        let mut manager = TransportManager::new();

        // Mark QUIC as available
        manager.set_available(TransportProtocol::Quic, true);
        assert!(manager.is_available(TransportProtocol::Quic));

        // Now we can enable it
        let result = manager.set_enabled(TransportProtocol::Quic, true);
        assert!(result.is_ok());
        assert!(manager.is_enabled(TransportProtocol::Quic));

        // Mark it unavailable again
        manager.set_available(TransportProtocol::Quic, false);
        assert!(!manager.is_available(TransportProtocol::Quic));
        assert!(!manager.is_enabled(TransportProtocol::Quic)); // Should auto-disable
    }

    #[test]
    fn test_all_protocols_order() {
        let protocols = TransportProtocol::all();
        assert_eq!(protocols[0], TransportProtocol::Tcp);
        assert_eq!(protocols[1], TransportProtocol::Unix);
        assert_eq!(protocols.len(), 7);
    }
}
