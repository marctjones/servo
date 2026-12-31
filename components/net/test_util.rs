/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

use core::convert::Infallible;
use std::future::Future;
use std::io::{self, Cursor};
use std::net::TcpListener as StdTcpListener;
use std::pin::Pin;
use std::sync::{Arc, LazyLock, Mutex};

use crossbeam_channel::unbounded;
use embedder_traits::{EmbedderMsg, EmbedderProxy, EventLoopWaker, GenericEmbedderProxy};
use futures::future::ready;
use http_body_util::combinators::BoxBody;
use http_body_util::{BodyExt, Empty, Full};
use hyper::body::{Bytes, Incoming};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request as HyperRequest, Response as HyperResponse};
use hyper_util::rt::tokio::TokioIo;
use net_traits::AsyncRuntime;
use net_traits::blob_url_store::UrlWithBlobClaim;
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use servo_default_resources as _;
use servo_url::ServoUrl;
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::{self, TlsAcceptor};

use crate::async_runtime::{
    async_runtime_initialized, init_async_runtime, spawn_blocking_task, spawn_task,
};
pub use crate::hosts::replace_host_table;

static CRT_FILE: &[u8] = include_bytes!("tests/self_signed_certificate_for_testing.crt");
static PEM_FILE: &[u8] = include_bytes!("tests/privatekey_for_testing.key");

static ASYNC_RUNTIME: LazyLock<Arc<Mutex<Box<dyn AsyncRuntime>>>> =
    LazyLock::new(|| Arc::new(Mutex::new(init_async_runtime())));

pub fn create_embedder_proxy() -> EmbedderProxy {
    create_generic_embedder_proxy::<EmbedderMsg>()
}

pub fn create_generic_embedder_proxy<T>() -> GenericEmbedderProxy<T> {
    if !async_runtime_initialized() {
        let _init = ASYNC_RUNTIME.clone();
    }
    let (sender, _) = unbounded();
    let event_loop_waker = || {
        struct DummyEventLoopWaker {}
        impl DummyEventLoopWaker {
            fn new() -> DummyEventLoopWaker {
                DummyEventLoopWaker {}
            }
        }
        impl EventLoopWaker for DummyEventLoopWaker {
            fn wake(&self) {}
            fn clone_box(&self) -> Box<dyn EventLoopWaker> {
                Box::new(DummyEventLoopWaker {})
            }
        }

        Box::new(DummyEventLoopWaker::new())
    };

    GenericEmbedderProxy {
        sender: sender,
        event_loop_waker: event_loop_waker(),
    }
}

#[derive(Debug)]
pub struct Server {
    pub close_channel: tokio::sync::oneshot::Sender<()>,
    pub certificates: Option<Vec<CertificateDer<'static>>>,
}

impl Server {
    pub fn close(self) {
        self.close_channel.send(()).expect("err closing server:");
    }
}

pub fn make_server<H>(handler: H) -> (Server, UrlWithBlobClaim)
where
    H: Fn(HyperRequest<Incoming>, &mut HyperResponse<BoxBody<Bytes, hyper::Error>>)
        + Send
        + Sync
        + 'static,
{
    if !async_runtime_initialized() {
        let _ = &*ASYNC_RUNTIME;
    }
    let handler = Arc::new(handler);

    let listener = StdTcpListener::bind("0.0.0.0:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let listener = spawn_blocking_task(async move { TcpListener::from_std(listener).unwrap() });

    let url_string = format!("http://localhost:{}", listener.local_addr().unwrap().port());
    let url = UrlWithBlobClaim::new(ServoUrl::parse(&url_string).unwrap(), None);

    let graceful = hyper_util::server::graceful::GracefulShutdown::new();

    let (tx, mut rx) = tokio::sync::oneshot::channel::<()>();
    let server = async move {
        loop {
            let stream = tokio::select! {
                stream = listener.accept() => stream.unwrap().0,
                _val = &mut rx => {
                    let _ = graceful.shutdown();
                    break;
                }
            };

            let handler = handler.clone();

            let stream = stream.into_std().unwrap();
            stream
                .set_read_timeout(Some(std::time::Duration::new(5, 0)))
                .unwrap();
            let stream = TcpStream::from_std(stream).unwrap();
            let http = http1::Builder::new();
            let conn = http.serve_connection(
                TokioIo::new(stream),
                service_fn(move |req: HyperRequest<Incoming>| {
                    let mut response =
                        HyperResponse::new(Empty::new().map_err(|_| unreachable!()).boxed());
                    handler(req, &mut response);
                    ready(Ok::<_, Infallible>(response))
                }),
            );
            let conn = graceful.watch(conn);
            spawn_task(async move {
                let _ = conn.await;
            });
        }
    };

    let _ = spawn_task(server);
    (
        Server {
            close_channel: tx,
            certificates: None,
        },
        url,
    )
}

/// Given a path to a file containing PEM certificates, load and parse them into
/// a vector of RusTLS [Certificate]s.
fn load_certificates_from_pem() -> Result<Vec<CertificateDer<'static>>, Box<dyn std::error::Error>>
{
    let mut cursor = Cursor::new(CRT_FILE);
    Ok(CertificateDer::pem_reader_iter(&mut cursor).collect::<Result<Vec<_>, _>>()?)
}

/// Given a path to a file containing PEM keys, load and parse them into
/// a vector of RusTLS [PrivateKey]s.
fn load_private_key_from_file() -> Result<PrivateKeyDer<'static>, Box<dyn std::error::Error>> {
    let mut cursor = Cursor::new(PEM_FILE);
    let mut keys =
        PrivatePkcs8KeyDer::pem_reader_iter(&mut cursor).collect::<Result<Vec<_>, _>>()?;

    match keys.len() {
        0 => Err(format!("No PKCS8-encoded private key found").into()),
        1 => Ok(PrivateKeyDer::try_from(keys.remove(0))?),
        _ => Err(format!("More than one PKCS8-encoded private key found").into()),
    }
}

pub fn make_ssl_server<H>(handler: H) -> (Server, UrlWithBlobClaim)
where
    H: Fn(HyperRequest<Incoming>, &mut HyperResponse<BoxBody<Bytes, hyper::Error>>)
        + Send
        + Sync
        + 'static,
{
    if !async_runtime_initialized() {
        let _ = &*ASYNC_RUNTIME;
    }
    let handler = Arc::new(handler);
    let listener = StdTcpListener::bind("[::0]:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let listener = spawn_blocking_task(async move { TcpListener::from_std(listener).unwrap() });

    let url_string = format!("http://localhost:{}", listener.local_addr().unwrap().port());
    let url = UrlWithBlobClaim::new(ServoUrl::parse(&url_string).unwrap(), None);

    let certificates = load_certificates_from_pem().expect("Invalid certificate");
    let key = load_private_key_from_file().expect("Invalid key");

    let config = rustls::ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certificates.clone(), key)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidInput, err))
        .expect("Could not create rustls ServerConfig");
    let acceptor = TlsAcceptor::from(Arc::new(config));

    let (tx, mut rx) = tokio::sync::oneshot::channel::<()>();
    let server = async move {
        loop {
            let stream = tokio::select! {
                stream = listener.accept() => stream.unwrap().0,
                _ = &mut rx => break
            };

            let stream = stream.into_std().unwrap();
            stream
                .set_read_timeout(Some(std::time::Duration::new(5, 0)))
                .unwrap();
            let stream = TcpStream::from_std(stream).unwrap();

            let handler = handler.clone();
            let acceptor = acceptor.clone();

            let stream = match acceptor.accept(stream).await {
                Ok(stream) => stream,
                Err(_) => {
                    eprintln!("Error handling TLS stream.");
                    continue;
                },
            };

            let _ = http1::Builder::new()
                .serve_connection(
                    TokioIo::new(stream),
                    service_fn(move |req: HyperRequest<Incoming>| {
                        let mut response =
                            HyperResponse::new(Empty::new().map_err(|_| unreachable!()).boxed());
                        handler(req, &mut response);
                        ready(Ok::<_, Infallible>(response))
                    }),
                )
                .await;
        }
    };

    spawn_task(server);

    (
        Server {
            close_channel: tx,
            certificates: Some(certificates),
        },
        url,
    )
}

pub fn make_body(bytes: Vec<u8>) -> BoxBody<Bytes, hyper::Error> {
    Full::new(Bytes::from(bytes))
        .map_err(|_| unreachable!())
        .boxed()
}

/// Install a parser and a test network so existing net tests can load.
/// Production Servo does not install this network.
pub fn install_test_embedder() {
    static INSTALLED: std::sync::Once = std::sync::Once::new();
    INSTALLED.call_once(|| {
        let _ = servo_url::install_extended_url_parser(Arc::new(TestUrlParser));
        let _ = crate::network_hook::install(Arc::new(TestNetwork));
    });
}

struct TestUrlParser;

impl servo_url::ExtendedUrlParser for TestUrlParser {
    fn parse(&self, input: &str) -> Option<servo_url::ExtendedUrl> {
        parse_test_url(input)
    }

    fn join(&self, base: &str, input: &str) -> Option<servo_url::ExtendedUrl> {
        let base = url::Url::parse(base).ok()?;
        let joined = base.join(input).ok()?;
        parse_test_url(joined.as_str())
    }
}

fn parse_test_url(input: &str) -> Option<servo_url::ExtendedUrl> {
    let url = url::Url::parse(input).ok()?;
    Some(servo_url::ExtendedUrl {
        original: input.to_string(),
        scheme: url.scheme().to_string(),
        host: url.host_str().map(str::to_string),
        port: url.port(),
        path: url.path().to_string(),
        query: url.query().map(str::to_string),
        fragment: url.fragment().map(str::to_string),
    })
}

struct TestNetwork;

impl crate::network_hook::Network for TestNetwork {
    fn fetch(
        &self,
        request: crate::network_hook::DataRequest,
    ) -> Pin<Box<dyn Future<Output = Result<crate::network_hook::DataResponse, String>> + Send + '_>>
    {
        Box::pin(async move { test_http_fetch(request).await })
    }

    fn read_file(
        &self,
        url: String,
    ) -> Pin<Box<dyn Future<Output = Result<crate::network_hook::DataResponse, String>> + Send + '_>>
    {
        Box::pin(async move { test_file_read(&url).await })
    }

    fn list_directory(
        &self,
        url: String,
    ) -> Pin<
        Box<dyn Future<Output = Result<crate::network_hook::DirectoryListing, String>> + Send + '_>,
    > {
        Box::pin(async move { test_list_directory(&url).await })
    }
}

pub async fn test_list_directory(
    url: &str,
) -> Result<crate::network_hook::DirectoryListing, String> {
    let parsed = url::Url::parse(url).map_err(|error| error.to_string())?;
    let path = parsed
        .to_file_path()
        .map_err(|_| "file URL is not a local path".to_string())?;
    let mut reader = tokio::fs::read_dir(&path)
        .await
        .map_err(|error| error.to_string())?;
    let mut entries = Vec::new();
    while let Some(entry) = reader
        .next_entry()
        .await
        .map_err(|error| error.to_string())?
    {
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_dir = entry
            .file_type()
            .await
            .map(|kind| kind.is_dir())
            .unwrap_or(false);
        entries.push(crate::network_hook::DirectoryEntry { name, is_dir });
    }
    entries.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(crate::network_hook::DirectoryListing {
        path: path.display().to_string(),
        entries,
    })
}

pub async fn test_file_read(url: &str) -> Result<crate::network_hook::DataResponse, String> {
    let parsed = url::Url::parse(url).map_err(|error| error.to_string())?;
    let path = parsed
        .to_file_path()
        .map_err(|_| "file URL is not a local path".to_string())?;
    let body = tokio::fs::read(&path)
        .await
        .map_err(|error| error.to_string())?;
    Ok(crate::network_hook::DataResponse {
        url: url.to_string(),
        status: 200,
        headers: vec![
            (
                "Content-Type".into(),
                mime_guess::from_path(&path)
                    .first_or_octet_stream()
                    .to_string()
                    .into_bytes(),
            ),
            ("Content-Length".into(), body.len().to_string().into_bytes()),
        ],
        body,
        peer: crate::network_hook::Peer {
            remote_name: Some(path.display().to_string()),
            ..crate::network_hook::Peer::absent()
        },
    })
}

/// TLS settings for the current test fetch. The test network reads these
/// because certificate overrides live on the fetch context, not on the request.
#[derive(Clone)]
pub struct TestTlsPolicy {
    pub ca_certificates: crate::connector::CACertificates<'static>,
    pub ignore_certificate_errors: bool,
    pub override_manager: crate::connector::CertificateErrorOverrideManager,
    pub security: Arc<parking_lot::Mutex<Option<net_traits::TlsSecurityInfo>>>,
}

tokio::task_local! {
    pub static TEST_TLS: TestTlsPolicy;
}

pub async fn test_http_fetch(
    request: crate::network_hook::DataRequest,
) -> Result<crate::network_hook::DataResponse, String> {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let client = test_http_client();
    let (uri, host_header) = connect_uri(&request.url)?;
    let mut builder = HyperRequest::builder()
        .method(request.method.as_str())
        .uri(uri);
    if let Some(host) = host_header {
        builder = builder.header(http::header::HOST, host);
    }
    for (name, value) in &request.headers {
        if name.eq_ignore_ascii_case("host")
            && builder
                .headers_ref()
                .is_some_and(|h| h.contains_key(http::header::HOST))
        {
            continue;
        }
        builder = builder.header(name.as_str(), value.as_slice());
    }
    let hyper_request = builder
        .body(Full::new(Bytes::from(request.body)))
        .map_err(|error| error.to_string())?;
    let response = client.request(hyper_request).await.map_err(|error| {
        let mut text = error.to_string();
        let mut source = std::error::Error::source(&error);
        while let Some(cause) = source {
            text.push(' ');
            text.push_str(&cause.to_string());
            source = cause.source();
        }
        if text.contains("certificate")
            || text.contains("invalid peer")
            || text.contains("UnknownIssuer")
            || text.contains("CertNotValid")
        {
            format!("ssl: {text}")
        } else {
            text
        }
    })?;
    let status = response.status().as_u16();
    let headers = response
        .headers()
        .iter()
        .map(|(name, value)| (name.as_str().to_string(), value.as_bytes().to_vec()))
        .collect();
    let body = response
        .into_body()
        .collect()
        .await
        .map_err(|error| error.to_string())?
        .to_bytes()
        .to_vec();
    Ok(crate::network_hook::DataResponse {
        url: request.url,
        status,
        headers,
        body,
        peer: crate::network_hook::Peer::absent(),
    })
}

/// Rewrite the connect host through the test host table. Keep the original
/// host in the Host header so the request still names the URL host.
fn connect_uri(url: &str) -> Result<(String, Option<String>), String> {
    let mut parsed = url::Url::parse(url).map_err(|error| error.to_string())?;
    let Some(host) = parsed.host_str().map(str::to_string) else {
        return Ok((url.to_string(), None));
    };
    let replaced = crate::hosts::replace_host(&host);
    if replaced == host {
        return Ok((url.to_string(), None));
    }
    parsed
        .set_host(Some(replaced.as_ref()))
        .map_err(|error| error.to_string())?;
    let host_header = match parsed.port() {
        Some(port) => format!("{host}:{port}"),
        None => host,
    };
    Ok((parsed.to_string(), Some(host_header)))
}

fn test_http_client() -> hyper_util::client::legacy::Client<TestConnector, Full<Bytes>> {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let policy = TEST_TLS.try_with(|policy| policy.clone()).ok();
    let (ca, ignore, overrides) = match policy {
        Some(policy) => (
            policy.ca_certificates,
            policy.ignore_certificate_errors,
            policy.override_manager,
        ),
        None => (
            crate::connector::CACertificates::Default,
            false,
            crate::connector::CertificateErrorOverrideManager::new(),
        ),
    };
    let config = crate::connector::create_tls_config(ca, ignore, overrides);
    let https = hyper_rustls::HttpsConnectorBuilder::new()
        .with_tls_config(config)
        .https_or_http()
        .enable_http1()
        .build();
    hyper_util::client::legacy::Client::builder(hyper_util::rt::TokioExecutor::new())
        .build(TestConnector { inner: https })
}

#[derive(Clone)]
struct TestConnector {
    inner: hyper_rustls::HttpsConnector<hyper_util::client::legacy::connect::HttpConnector>,
}

impl tower::Service<http::Uri> for TestConnector {
    type Response = hyper_rustls::MaybeHttpsStream<TokioIo<TcpStream>>;
    type Error = Box<dyn std::error::Error + Send + Sync>;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(
        &mut self,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), Self::Error>> {
        tower::Service::poll_ready(&mut self.inner, cx)
    }

    fn call(&mut self, uri: http::Uri) -> Self::Future {
        let fut = self.inner.call(uri);
        Box::pin(async move {
            let stream = fut.await?;
            if let hyper_rustls::MaybeHttpsStream::Https(tls) = &stream {
                let connection = tls.inner().get_ref().1;
                let info = tls_security_from_connection(connection);
                let _ = TEST_TLS.try_with(|policy| {
                    *policy.security.lock() = Some(info);
                });
            }
            Ok(stream)
        })
    }
}

fn tls_security_from_connection(
    connection: &rustls::ClientConnection,
) -> net_traits::TlsSecurityInfo {
    let protocol_version = connection
        .protocol_version()
        .map(net_traits::ServoProtocolVersion);
    let cipher_suite = connection
        .negotiated_cipher_suite()
        .map(|suite| net_traits::ServoCipherSuite(suite.suite()));
    let state = if protocol_version.is_none() || cipher_suite.is_none() {
        net_traits::TlsSecurityState::Insecure
    } else {
        net_traits::TlsSecurityState::Secure
    };
    net_traits::TlsSecurityInfo {
        state,
        weakness_reasons: Vec::new(),
        protocol_version,
        cipher_suite,
        kea_group_name: connection
            .negotiated_key_exchange_group()
            .map(|group| net_traits::ServoNamedGroup(group.name())),
        signature_scheme_name: None,
        alpn_protocol: connection
            .alpn_protocol()
            .map(|proto| String::from_utf8_lossy(proto).into_owned()),
        certificate_chain_der: connection
            .peer_certificates()
            .map(|certs| certs.iter().map(|cert| cert.as_ref().to_vec()).collect())
            .unwrap_or_default(),
        certificate_transparency: None,
        hsts: false,
        hpkp: false,
        used_ech: false,
        used_delegated_credentials: false,
        used_ocsp: false,
        used_private_dns: false,
    }
}
