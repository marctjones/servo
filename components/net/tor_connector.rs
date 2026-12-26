/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Embedder Tor dialer hook.
//!
//! Rigging installs an in-process Arti dialer here. Servo does not open a
//! SOCKS proxy and does not dial Tor itself. Page loads go through the
//! embedder network hook.

use std::future::Future;
use std::io;
use std::pin::Pin;
use std::sync::{Arc, OnceLock};

use tokio::io::{AsyncRead, AsyncWrite};

/// Byte stream returned by an in-process Tor dialer.
pub trait TorByteStream: AsyncRead + AsyncWrite + Send + Unpin {}

impl<T> TorByteStream for T where T: AsyncRead + AsyncWrite + Send + Unpin {}

/// In-process Tor dialer. Rigging installs an Arti implementation so Servo
/// can open Tor streams without a localhost SOCKS proxy.
pub trait TorDialer: Send + Sync {
    /// Bring the Tor client up. Called before the first Tor request.
    fn bootstrap(&self) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send + '_>>;

    /// Open a stream to `host`:`port` through Tor.
    fn connect(
        &self,
        host: String,
        port: u16,
    ) -> Pin<Box<dyn Future<Output = io::Result<Box<dyn TorByteStream>>> + Send + '_>>;
}

static TOR_DIALER: OnceLock<Arc<dyn TorDialer>> = OnceLock::new();

/// Install the process-wide Tor dialer. The first successful call wins.
pub fn install_tor_dialer(dialer: Arc<dyn TorDialer>) -> Result<(), Arc<dyn TorDialer>> {
    TOR_DIALER.set(dialer)
}

/// The installed in-process Tor dialer, if Rigging registered one.
pub fn tor_dialer() -> Option<Arc<dyn TorDialer>> {
    TOR_DIALER.get().cloned()
}
