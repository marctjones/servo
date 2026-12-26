/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Embedder DNS hook.
//!
//! Page loads do not resolve names inside Servo. The install API stays so an
//! embedder that still registers a handler can do so. Servo does not run the
//! system resolver for a load.

use std::future::Future;
use std::io;
use std::net::IpAddr;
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

/// Whether `host` is a Tor onion name.
pub fn is_onion_host(host: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    host == "onion" || host.ends_with(".onion")
}
