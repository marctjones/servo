/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Embedder DNS hook.
//!
//! When a handler is installed, every name is checked before any resolver runs.
//! Servo then dials the returned addresses. Standalone Servo keeps the system
//! resolver inside the TCP connect when no handler is required.

use std::future::Future;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::pin::Pin;
use std::sync::{Arc, OnceLock};

/// Resolves and filters names for Servo dials.
pub trait DnsHandler: Send + Sync {
    /// Refuse a host before any resolver runs. Called for names and IP literals.
    fn check_host(&self, host: &str) -> io::Result<()>;

    /// Resolve `host` to addresses. The handler chooses Tor, local, or system DNS.
    fn resolve(
        &self,
        host: String,
    ) -> Pin<Box<dyn Future<Output = io::Result<Vec<IpAddr>>> + Send + '_>>;

    /// Whether Tor dials should keep the hostname so Tor resolves it.
    /// When false, Servo resolves first and dials Tor by address.
    fn dns_over_tor(&self) -> bool;
}

static DNS_HANDLER: OnceLock<Arc<dyn DnsHandler>> = OnceLock::new();

/// Install the process-wide DNS handler. The first successful call wins.
pub fn install_dns_handler(handler: Arc<dyn DnsHandler>) -> Result<(), Arc<dyn DnsHandler>> {
    DNS_HANDLER.set(handler)
}

/// The installed DNS handler, if the embedder registered one.
pub fn dns_handler() -> Option<Arc<dyn DnsHandler>> {
    DNS_HANDLER.get().cloned()
}

/// Check a host against the installed handler, if any.
pub fn check_host(host: &str) -> io::Result<()> {
    if let Some(handler) = dns_handler() {
        handler.check_host(host)?;
    }
    Ok(())
}

/// Parse an IP literal, including a bracketed IPv6 host.
pub fn parse_ip_literal(host: &str) -> Option<IpAddr> {
    let trimmed = host
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or(host);
    trimmed.parse().ok()
}

/// Addresses to dial for `host`.
///
/// With no handler, the original host is returned as a single unresolved name
/// only when embedder dials are not required. Callers that receive an unresolved
/// name may use the system connect path.
pub async fn addresses_for_dial(host: &str) -> io::Result<DialTarget> {
    check_host(host)?;

    if let Some(ip) = parse_ip_literal(host) {
        return Ok(DialTarget::Addresses(vec![ip]));
    }

    if let Some(handler) = dns_handler() {
        let addrs = handler.resolve(host.to_string()).await?;
        if addrs.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "DNS handler returned no addresses",
            ));
        }
        return Ok(DialTarget::Addresses(addrs));
    }

    if crate::transport_dialer::embedder_dials_required() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "DNS handler is required and none is installed",
        ));
    }

    Ok(DialTarget::Unresolved(host.to_string()))
}

/// Host string a Tor dialer should receive.
///
/// `.onion` names and Tor DNS keep the hostname. Other modes resolve first and
/// return one address at a time through [`tor_dial_hosts`].
pub async fn tor_dial_hosts(host: &str) -> io::Result<Vec<String>> {
    check_host(host)?;

    if is_onion_host(host) {
        return Ok(vec![host.to_string()]);
    }

    if parse_ip_literal(host).is_some() {
        return Ok(vec![host.to_string()]);
    }

    let Some(handler) = dns_handler() else {
        if crate::transport_dialer::embedder_dials_required() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "DNS handler is required and none is installed",
            ));
        }
        return Ok(vec![host.to_string()]);
    };

    if handler.dns_over_tor() {
        return Ok(vec![host.to_string()]);
    }

    let addrs = handler.resolve(host.to_string()).await?;
    if addrs.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "DNS handler returned no addresses",
        ));
    }
    Ok(addrs.into_iter().map(|ip| ip.to_string()).collect())
}

/// Whether `host` is a Tor onion name.
pub fn is_onion_host(host: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    host == "onion" || host.ends_with(".onion")
}

/// Result of preparing a TCP dial.
#[derive(Debug)]
pub enum DialTarget {
    /// Already resolved, or an IP literal.
    Addresses(Vec<IpAddr>),
    /// Standalone Servo may pass this name to the system connect.
    Unresolved(String),
}

/// Socket addresses for a resolved dial.
pub fn socket_addrs(addrs: &[IpAddr], port: u16) -> Vec<SocketAddr> {
    addrs
        .iter()
        .copied()
        .map(|ip| SocketAddr::new(ip, port))
        .collect()
}
