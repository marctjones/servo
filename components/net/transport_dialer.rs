/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Embedder dialer hooks for TCP and Unix sockets.
//!
//! Rigging installs these dialers before the engine starts. Page loads go
//! through the embedder network hook. Servo does not open sockets itself.

use std::future::Future;
use std::io;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use tokio::net::{TcpStream, UnixStream};

/// Opens a TCP stream to `host`:`port`.
///
/// After DNS resolution, `host` is an IP address string.
pub trait TcpDialer: Send + Sync {
    fn connect(
        &self,
        host: String,
        port: u16,
    ) -> Pin<Box<dyn Future<Output = io::Result<TcpStream>> + Send + '_>>;
}

/// Opens a Unix domain socket at `path`.
pub trait UnixDialer: Send + Sync {
    fn connect(
        &self,
        path: String,
    ) -> Pin<Box<dyn Future<Output = io::Result<UnixStream>> + Send + '_>>;
}

static TCP_DIALER: OnceLock<Arc<dyn TcpDialer>> = OnceLock::new();
static UNIX_DIALER: OnceLock<Arc<dyn UnixDialer>> = OnceLock::new();
static EMBEDDER_DIALS_REQUIRED: AtomicBool = AtomicBool::new(false);

/// Require that TCP, Unix, and Tor dials use installed embedder dialers.
/// After this call, Servo will not open those sockets itself.
pub fn require_embedder_dials() {
    EMBEDDER_DIALS_REQUIRED.store(true, Ordering::SeqCst);
}

/// Whether the embedder required its own dialers.
pub fn embedder_dials_required() -> bool {
    EMBEDDER_DIALS_REQUIRED.load(Ordering::SeqCst)
}

/// Install the process-wide TCP dialer. The first successful call wins.
pub fn install_tcp_dialer(dialer: Arc<dyn TcpDialer>) -> Result<(), Arc<dyn TcpDialer>> {
    TCP_DIALER.set(dialer)
}

/// The installed TCP dialer, if the embedder registered one.
pub fn tcp_dialer() -> Option<Arc<dyn TcpDialer>> {
    TCP_DIALER.get().cloned()
}

/// Install the process-wide Unix dialer. The first successful call wins.
pub fn install_unix_dialer(dialer: Arc<dyn UnixDialer>) -> Result<(), Arc<dyn UnixDialer>> {
    UNIX_DIALER.set(dialer)
}

/// The installed Unix dialer, if the embedder registered one.
pub fn unix_dialer() -> Option<Arc<dyn UnixDialer>> {
    UNIX_DIALER.get().cloned()
}
