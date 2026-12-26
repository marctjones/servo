/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Process-wide transport policy the embedder can set before the engine starts.
//!
//! Script reads the UDP flag so WebRTC cannot open a peer connection when UDP
//! is off. Until an embedder installs a policy, standalone Servo keeps TCP,
//! Unix, Tor, and UDP available.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::transport::Transport;

static POLICY_INSTALLED: AtomicBool = AtomicBool::new(false);
static TCP_ALLOWED: AtomicBool = AtomicBool::new(true);
static UNIX_ALLOWED: AtomicBool = AtomicBool::new(true);
static TOR_ALLOWED: AtomicBool = AtomicBool::new(true);
static UDP_ALLOWED: AtomicBool = AtomicBool::new(true);

/// Install which transports this process may use.
///
/// A transport left out of `tcp`, `unix`, and `tor` stays off. There is no
/// fallback onto a transport that is off. UDP is separate: turning it off
/// covers DNS over UDP, QUIC, and WebRTC.
pub fn set_transport_policy(tcp: bool, unix: bool, tor: bool, udp: bool) {
    TCP_ALLOWED.store(tcp, Ordering::SeqCst);
    UNIX_ALLOWED.store(unix, Ordering::SeqCst);
    TOR_ALLOWED.store(tor, Ordering::SeqCst);
    UDP_ALLOWED.store(udp, Ordering::SeqCst);
    POLICY_INSTALLED.store(true, Ordering::SeqCst);
}

/// Allow or deny UDP for this process. Deny covers DNS over UDP, QUIC, and WebRTC.
pub fn set_udp_allowed(allowed: bool) {
    UDP_ALLOWED.store(allowed, Ordering::SeqCst);
}

/// Whether UDP paths may run.
///
/// The embedder network is the authority. A missing network refuses UDP.
/// [`set_udp_allowed`] remains so the current Rigging pin still compiles.
pub fn udp_allowed() -> bool {
    let _ = UDP_ALLOWED.load(Ordering::SeqCst);
    crate::network_gate::udp_allowed()
}

/// Whether WebRTC may run. The embedder network is the authority.
pub fn webrtc_allowed() -> bool {
    crate::network_gate::webrtc_allowed()
}

/// Whether an embedder installed a transport policy.
pub fn policy_installed() -> bool {
    POLICY_INSTALLED.load(Ordering::SeqCst)
}

/// Whether `transport` may dial.
pub fn transport_allowed(transport: Transport) -> bool {
    if !policy_installed() {
        return true;
    }
    match transport {
        Transport::Tcp => TCP_ALLOWED.load(Ordering::SeqCst),
        Transport::Unix => UNIX_ALLOWED.load(Ordering::SeqCst),
        Transport::Tor => TOR_ALLOWED.load(Ordering::SeqCst),
        Transport::Quic => false,
    }
}

/// Choose the transport for an HTTP request.
///
/// `.onion` names use Tor when Tor is allowed. An ordinary TCP request uses
/// Tor when TCP is off and Tor is on, so a Tor-only policy sends those loads
/// through Tor. A disabled transport is never replaced by TCP or Unix.
pub fn route_http_transport(requested: Transport, onion: bool) -> Result<Transport, &'static str> {
    if onion {
        if transport_allowed(Transport::Tor) {
            return Ok(Transport::Tor);
        }
        return Err("Tor transport is disabled");
    }

    match requested {
        Transport::Unix => {
            if transport_allowed(Transport::Unix) {
                Ok(Transport::Unix)
            } else {
                Err("Unix transport is disabled")
            }
        },
        Transport::Tor => {
            if transport_allowed(Transport::Tor) {
                Ok(Transport::Tor)
            } else {
                Err("Tor transport is disabled")
            }
        },
        Transport::Quic => Err("QUIC transport is not available"),
        Transport::Tcp => {
            if transport_allowed(Transport::Tcp) {
                Ok(Transport::Tcp)
            } else if transport_allowed(Transport::Tor) {
                Ok(Transport::Tor)
            } else {
                Err("TCP transport is disabled")
            }
        },
    }
}
