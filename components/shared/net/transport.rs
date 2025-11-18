/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Transport layer types for network requests

use malloc_size_of_derive::MallocSizeOf;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Transport layer for network connections
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize, MallocSizeOf)]
pub enum Transport {
    /// TCP/IP networking (default for most schemes)
    Tcp,
    /// Unix domain sockets (IPC)
    Unix,
    /// Future: QUIC transport
    Quic,
}

impl Transport {
    /// Parse transport from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "tcp" => Some(Transport::Tcp),
            "unix" | "uds" | "ipc" => Some(Transport::Unix),
            "quic" => Some(Transport::Quic),
            _ => None,
        }
    }
}

impl fmt::Display for Transport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Transport::Tcp => write!(f, "tcp"),
            Transport::Unix => write!(f, "unix"),
            Transport::Quic => write!(f, "quic"),
        }
    }
}

impl Default for Transport {
    fn default() -> Self {
        Transport::Tcp
    }
}
