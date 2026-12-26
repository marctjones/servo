/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Embedder dialer hooks for TCP and Unix sockets.
//!
//! Servo cannot depend on Rigging. Rigging installs these dialers before the
//! engine starts. When embedder dials are required, Servo refuses its own
//! `TcpStream` / Unix socket connect and does not fall back.
//!
//! When a DNS handler is installed, `dial_tcp` resolves through that handler
//! and then dials an address. The TCP dialer does not receive a hostname that
//! would make the system resolver run.

use std::future::Future;
use std::io;
use std::net::SocketAddr;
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

/// Dial TCP through the embedder, or through Servo when dials are not required.
pub async fn dial_tcp(host: &str, port: u16) -> io::Result<TcpStream> {
    match crate::dns::addresses_for_dial(host).await? {
        crate::dns::DialTarget::Addresses(addrs) => {
            connect_resolved(&crate::dns::socket_addrs(&addrs, port)).await
        },
        crate::dns::DialTarget::Unresolved(name) => connect_unresolved(&name, port).await,
    }
}

async fn connect_resolved(addrs: &[SocketAddr]) -> io::Result<TcpStream> {
    let mut last_error = io::Error::new(io::ErrorKind::NotFound, "no addresses to dial");
    for addr in addrs {
        match connect_one(&addr.ip().to_string(), addr.port()).await {
            Ok(stream) => return Ok(stream),
            Err(error) => last_error = error,
        }
    }
    Err(last_error)
}

async fn connect_unresolved(host: &str, port: u16) -> io::Result<TcpStream> {
    connect_one(host, port).await
}

async fn connect_one(host: &str, port: u16) -> io::Result<TcpStream> {
    if let Some(dialer) = tcp_dialer() {
        return dialer.connect(host.to_string(), port).await;
    }
    if embedder_dials_required() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "TCP dialer is required and none is installed",
        ));
    }
    TcpStream::connect((host, port)).await
}

/// Dial a Unix socket through the embedder, or through Servo when dials are not required.
pub async fn dial_unix(path: &str) -> io::Result<UnixStream> {
    if let Some(dialer) = unix_dialer() {
        return dialer.connect(path.to_string()).await;
    }
    if embedder_dials_required() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Unix dialer is required and none is installed",
        ));
    }
    UnixStream::connect(path).await
}
