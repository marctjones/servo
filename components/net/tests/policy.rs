/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Loads follow the embedder transport policy. Servo does not dial.

use std::future::Future;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::os::unix::net::UnixListener;
use std::pin::Pin;
use std::sync::{Arc, Mutex, Once};
use std::time::Duration;

use content_security_policy as csp;
use http_body_util::combinators::BoxBody;
use hyper::body::{Bytes, Incoming};
use hyper::{Request as HyperRequest, Response as HyperResponse};
use net::fetch::cors_cache::CorsCache;
use net::fetch::methods::{self, FetchContext};
use net::filemanager_thread::FileManager;
use net::network_hook::{self, DataRequest, DataResponse, Network, Peer};
use net::protocols::ProtocolRegistry;
use net::request_interceptor::RequestInterceptor;
use net::test_util::{
    create_generic_embedder_proxy, make_body, make_server, make_ssl_server, test_file_read,
    test_http_fetch,
};
use net_traits::FetchTaskTarget;
use net_traits::blob_url_store::{BlobTokenCommunicator, UrlWithBlobClaim};
use net_traits::filemanager_thread::FileTokenCheck;
use net_traits::request::{Destination, Referrer, Request, RequestBuilder, RequestMode};
use net_traits::response::{Response, ResponseBody};
use parking_lot::RwLock;
use rustc_hash::FxHashMap;
use servo_base::id::TEST_WEBVIEW_ID;
use servo_url::{ExtendedUrl, ExtendedUrlParser, ServoUrl};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::sync::Mutex as TokioMutex;

#[derive(Clone, Copy)]
struct Policy {
    tcp: bool,
    unix: bool,
    tor: bool,
    file: bool,
}

static SERIAL: Mutex<()> = Mutex::new(());
static POLICY: Mutex<Policy> = Mutex::new(Policy {
    tcp: true,
    unix: true,
    tor: false,
    file: true,
});
static LAST_EGRESS: Mutex<Option<&'static str>> = Mutex::new(None);
static INSTALL: Once = Once::new();

struct Collector {
    sender: Option<tokio::sync::oneshot::Sender<Response>>,
}

impl FetchTaskTarget for Collector {
    fn process_request_body(&mut self, _: &Request) {}
    fn process_response(&mut self, _: &Request, _: &Response) {}
    fn process_response_chunk(&mut self, _: &Request, _: bytes::Bytes) {}
    fn process_response_eof(&mut self, _: &Request, response: &Response) {
        let _ = self.sender.take().unwrap().send(response.clone());
    }
    fn process_csp_violations(&mut self, _: &Request, _: Vec<csp::Violation>) {}
    fn process_response_length_hint(&mut self, _: &Request, _: usize) {}
}

struct PolicyParser;

impl ExtendedUrlParser for PolicyParser {
    fn parse(&self, input: &str) -> Option<ExtendedUrl> {
        parse_policy_url(input)
    }

    fn join(&self, base: &str, input: &str) -> Option<ExtendedUrl> {
        if input.contains("://") || input.contains("::") {
            return self.parse(input);
        }
        let base = ordinary_url(base).ok()?;
        let joined = url::Url::parse(&base).ok()?.join(input).ok()?;
        self.parse(joined.as_str())
    }
}

struct PolicyNetwork;

impl Network for PolicyNetwork {
    fn fetch(
        &self,
        request: DataRequest,
    ) -> Pin<Box<dyn Future<Output = Result<DataResponse, String>> + Send + '_>> {
        Box::pin(async move { policy_fetch(request).await })
    }

    fn read_file(
        &self,
        url: String,
    ) -> Pin<Box<dyn Future<Output = Result<DataResponse, String>> + Send + '_>> {
        Box::pin(async move {
            let policy = *POLICY.lock().unwrap();
            if !policy.file {
                return Err("file egress is off".into());
            }
            *LAST_EGRESS.lock().unwrap() = Some("file");
            test_file_read(&url).await
        })
    }
}

fn parse_policy_url(input: &str) -> Option<ExtendedUrl> {
    if let Some((scheme, transport, rest)) = split_extended(input) {
        if transport == "unix" {
            let (socket, path) = split_unix(rest)?;
            return Some(ExtendedUrl {
                original: input.to_string(),
                scheme: scheme.to_string(),
                host: None,
                port: None,
                path: format!("{socket}{path}"),
                query: None,
                fragment: None,
            });
        }
        let ordinary = format!("{scheme}://{rest}");
        let url = url::Url::parse(&ordinary).ok()?;
        return Some(ExtendedUrl {
            original: input.to_string(),
            scheme: scheme.to_string(),
            host: url.host_str().map(str::to_string),
            port: url.port(),
            path: url.path().to_string(),
            query: url.query().map(str::to_string),
            fragment: url.fragment().map(str::to_string),
        });
    }
    let url = url::Url::parse(input).ok()?;
    Some(ExtendedUrl {
        original: input.to_string(),
        scheme: url.scheme().to_string(),
        host: url.host_str().map(str::to_string),
        port: url.port(),
        path: url.path().to_string(),
        query: url.query().map(str::to_string),
        fragment: url.fragment().map(str::to_string),
    })
}

fn split_extended(input: &str) -> Option<(&str, &str, &str)> {
    let scheme_end = input.find(':')?;
    let scheme = &input[..scheme_end];
    let rest = input[scheme_end + 1..].strip_prefix(':')?;
    let authority = rest.find("//")?;
    let transport = &rest[..authority];
    let after = &rest[authority + 2..];
    Some((scheme, transport, after))
}

fn split_unix(rest: &str) -> Option<(&str, &str)> {
    let sock = rest.find(".sock")?;
    let end = sock + 5;
    if rest.len() > end && rest.as_bytes()[end] == b'/' {
        Some((&rest[..end], &rest[end..]))
    } else {
        Some((rest, "/"))
    }
}

fn ordinary_url(input: &str) -> Result<String, String> {
    if let Some((scheme, transport, rest)) = split_extended(input) {
        if transport == "unix" {
            return Err("unix URL is not an HTTP origin".into());
        }
        return Ok(format!("{scheme}://{rest}"));
    }
    Ok(input.to_string())
}

fn pinned_transport(input: &str) -> Option<&'static str> {
    split_extended(input).map(|(_, transport, _)| match transport {
        "tcp" => "tcp",
        "unix" => "unix",
        "tor" => "tor",
        _ => "unknown",
    })
}

async fn policy_fetch(mut request: DataRequest) -> Result<DataResponse, String> {
    let policy = *POLICY.lock().unwrap();
    let original = request.url.clone();
    let egress = choose_egress(&original, policy)?;
    *LAST_EGRESS.lock().unwrap() = Some(egress);
    if egress == "unix" {
        return unix_fetch(&original).await;
    }
    request.url = ordinary_url(&original)?;
    let mut response = test_http_fetch(request).await?;
    response.url = original;
    response.peer = Peer {
        remote_name: Some(egress.to_string()),
        ..Peer::absent()
    };
    Ok(response)
}

fn choose_egress(url: &str, policy: Policy) -> Result<&'static str, String> {
    match pinned_transport(url) {
        Some("tcp") if policy.tcp => Ok("tcp"),
        Some("tcp") => Err("TCP transport is disabled".into()),
        Some("unix") if policy.unix => Ok("unix"),
        Some("unix") => Err("Unix transport is disabled".into()),
        Some("tor") if policy.tor => Ok("tor"),
        Some("tor") => Err("Tor transport is disabled".into()),
        Some(_) => Err("pinned transport is not available".into()),
        None if policy.tcp => Ok("tcp"),
        None if policy.tor => Ok("tor"),
        None => Err("TCP transport is disabled".into()),
    }
}

async fn unix_fetch(original: &str) -> Result<DataResponse, String> {
    let rest = split_extended(original)
        .map(|(_, _, rest)| rest)
        .ok_or_else(|| "unix URL is missing a socket path".to_string())?;
    let (socket, path) =
        split_unix(rest).ok_or_else(|| "unix URL is missing a socket path".to_string())?;
    let mut stream = UnixStream::connect(socket)
        .await
        .map_err(|error| error.to_string())?;
    let request = format!("GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    stream
        .write_all(request.as_bytes())
        .await
        .map_err(|error| error.to_string())?;
    let mut bytes = Vec::new();
    stream
        .read_to_end(&mut bytes)
        .await
        .map_err(|error| error.to_string())?;
    let text = String::from_utf8_lossy(&bytes);
    let body = text
        .split("\r\n\r\n")
        .nth(1)
        .unwrap_or("")
        .as_bytes()
        .to_vec();
    Ok(DataResponse {
        url: original.to_string(),
        status: 200,
        headers: vec![("Content-Type".into(), b"text/plain".to_vec())],
        body,
        peer: Peer {
            remote_name: Some(socket.to_string()),
            ..Peer::absent()
        },
    })
}

fn install_policy_embedder() {
    INSTALL.call_once(|| {
        servo_url::install_extended_url_parser(Arc::new(PolicyParser)).unwrap();
        network_hook::install(Arc::new(PolicyNetwork)).unwrap();
    });
}

fn set_policy(tcp: bool, unix: bool, tor: bool, file: bool) {
    *POLICY.lock().unwrap() = Policy {
        tcp,
        unix,
        tor,
        file,
    };
    *LAST_EGRESS.lock().unwrap() = None;
}

fn last_egress() -> Option<&'static str> {
    *LAST_EGRESS.lock().unwrap()
}

fn fetch_context(ignore_certificate_errors: bool) -> FetchContext {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let sender = create_generic_embedder_proxy();
    FetchContext {
        state: Arc::new(net::http_loader::HttpState {
            hsts_list: RwLock::new(net::hsts::HstsList::default()),
            cookie_jar: RwLock::new(net::cookie_storage::CookieStorage::new(150)),
            auth_cache: RwLock::new(net::resource_thread::AuthCache::default()),
            cors_cache: RwLock::new(CorsCache::default()),
            history_states: RwLock::new(FxHashMap::default()),
            http_cache: net::http_cache::HttpCache::new(
                net::http_cache::HttpCacheAssignment::Public,
            ),
            override_manager: net::connector::CertificateErrorOverrideManager::new(),
            embedder_proxy: sender.clone(),
        }),
        user_agent: "policy".into(),
        devtools_chan: None,
        filemanager: FileManager::new(sender.clone(), BlobTokenCommunicator::stub_for_testing()),
        file_token: FileTokenCheck::NotRequired,
        request_interceptor: Arc::new(TokioMutex::new(RequestInterceptor::new(sender))),
        cancellation_listener: Arc::new(Default::default()),
        protocols: Arc::new(ProtocolRegistry::with_internal_protocols()),
        websocket_chan: None,
        ca_certificates: net::connector::CACertificates::Default,
        ignore_certificate_errors,
        preloaded_resources: Default::default(),
        in_flight_keep_alive_records: Default::default(),
    }
}

fn fetch(url: ServoUrl, context: &mut FetchContext) -> Response {
    let request = RequestBuilder::new(
        Some(TEST_WEBVIEW_ID),
        UrlWithBlobClaim::new(url.clone(), None),
        Referrer::NoReferrer,
    )
    .destination(Destination::Document)
    .origin(url.origin())
    .policy_container(Default::default())
    .build();
    let mut request = request;
    request.mode = RequestMode::Navigate;
    let (sender, receiver) = tokio::sync::oneshot::channel();
    let mut target = Collector {
        sender: Some(sender),
    };
    net::async_runtime::spawn_blocking_task(async move {
        methods::fetch(request, &mut target, context).await;
        receiver.await.unwrap()
    })
}

fn body_of(response: &Response) -> Vec<u8> {
    match &*response.actual_response().body.lock() {
        ResponseBody::Done(body) => body.clone(),
        other => panic!("expected a finished body, got {other:?}"),
    }
}

fn listener_idle(listener: &TcpListener) {
    listener.set_nonblocking(true).unwrap();
    std::thread::sleep(Duration::from_millis(50));
    assert!(
        listener.accept().is_err(),
        "the local listener received a connection"
    );
}

#[test]
fn tcp_on_loads_http_and_https() {
    let _guard = SERIAL.lock().unwrap();
    install_policy_embedder();
    set_policy(true, true, false, true);

    let handler = |_: HyperRequest<Incoming>,
                   response: &mut HyperResponse<BoxBody<Bytes, hyper::Error>>| {
        *response.body_mut() = make_body(b"tcp-ok".to_vec());
    };
    let (server, url) = make_server(handler);
    let mut context = fetch_context(false);
    let response = fetch(url.url(), &mut context);
    assert!(
        !response.is_network_error(),
        "HTTP should load while TCP is on"
    );
    assert_eq!(body_of(&response), b"tcp-ok");
    assert_eq!(last_egress(), Some("tcp"));
    server.close();

    let ssl_handler = |_: HyperRequest<Incoming>,
                       response: &mut HyperResponse<BoxBody<Bytes, hyper::Error>>| {
        *response.body_mut() = make_body(b"tls-ok".to_vec());
    };
    let (ssl, mut ssl_url) = make_ssl_server(ssl_handler);
    ssl_url.as_mut_url().set_scheme("https").unwrap();
    let mut ssl_context = fetch_context(false);
    for certificate in ssl.certificates.as_ref().unwrap() {
        ssl_context.state.override_manager.add_override(certificate);
    }
    let ssl_response = fetch(ssl_url.url(), &mut ssl_context);
    assert!(
        !ssl_response.is_network_error(),
        "HTTPS should load while TCP is on"
    );
    assert_eq!(body_of(&ssl_response), b"tls-ok");
    assert_eq!(last_egress(), Some("tcp"));
    ssl.close();
}

#[test]
fn tcp_off_fails_ordinary_http_unless_tor_carries_it() {
    let _guard = SERIAL.lock().unwrap();
    install_policy_embedder();

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let url = ServoUrl::parse(&format!("http://127.0.0.1:{port}/policy-off")).unwrap();

    set_policy(false, true, false, true);
    let mut context = fetch_context(false);
    let refused = fetch(url.clone(), &mut context);
    assert!(
        refused.is_network_error(),
        "ordinary HTTP must fail when TCP and Tor are off"
    );
    listener_idle(&listener);

    let handler = |_: HyperRequest<Incoming>,
                   response: &mut HyperResponse<BoxBody<Bytes, hyper::Error>>| {
        *response.body_mut() = make_body(b"tor-ok".to_vec());
    };
    let (server, tor_url) = make_server(handler);
    set_policy(false, true, true, true);
    let mut tor_context = fetch_context(false);
    let carried = fetch(tor_url.url(), &mut tor_context);
    assert!(
        !carried.is_network_error(),
        "ordinary HTTP should load over Tor when TCP is off"
    );
    assert_eq!(body_of(&carried), b"tor-ok");
    assert_eq!(last_egress(), Some("tor"));
    server.close();

    let ssl_handler = |_: HyperRequest<Incoming>,
                       response: &mut HyperResponse<BoxBody<Bytes, hyper::Error>>| {
        *response.body_mut() = make_body(b"tor-tls".to_vec());
    };
    let (ssl, mut ssl_url) = make_ssl_server(ssl_handler);
    ssl_url.as_mut_url().set_scheme("https").unwrap();
    let mut ssl_context = fetch_context(false);
    for certificate in ssl.certificates.as_ref().unwrap() {
        ssl_context.state.override_manager.add_override(certificate);
    }
    let ssl_response = fetch(ssl_url.url(), &mut ssl_context);
    assert!(
        !ssl_response.is_network_error(),
        "ordinary HTTPS should load over Tor when TCP is off"
    );
    assert_eq!(body_of(&ssl_response), b"tor-tls");
    assert_eq!(last_egress(), Some("tor"));
    ssl.close();
}

#[test]
fn pinned_tcp_fails_when_tcp_is_off() {
    let _guard = SERIAL.lock().unwrap();
    install_policy_embedder();
    set_policy(false, true, true, true);

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let url = ServoUrl::parse(&format!("http::tcp//127.0.0.1:{port}/pinned")).unwrap();
    let mut context = fetch_context(false);
    let response = fetch(url, &mut context);
    assert!(
        response.is_network_error(),
        "a pinned TCP load must fail when TCP is off"
    );
    listener_idle(&listener);
}

#[test]
fn unix_and_file_load_when_tcp_is_off() {
    let _guard = SERIAL.lock().unwrap();
    install_policy_embedder();
    set_policy(false, true, false, true);

    let socket = std::env::temp_dir().join(format!(
        "servo-policy-{}.sock",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket).unwrap();
    std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf = [0u8; 512];
            let _ = stream.read(&mut buf);
            let _ = stream.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 7\r\nConnection: close\r\n\r\nunix-ok",
            );
        }
    });
    let unix_url = ServoUrl::parse(&format!("http::unix//{}/hello", socket.display())).unwrap();
    let mut context = fetch_context(false);
    let unix_response = fetch(unix_url.clone(), &mut context);
    assert!(
        !unix_response.is_network_error(),
        "a Unix load should work when TCP is off and Unix is on: url={} error={:?}",
        unix_url.as_str(),
        unix_response.get_network_error()
    );
    assert_eq!(body_of(&unix_response), b"unix-ok");
    assert_eq!(last_egress(), Some("unix"));
    let _ = std::fs::remove_file(&socket);

    let path = std::env::temp_dir().join("servo-policy-file.html");
    std::fs::write(&path, b"<html>file-ok</html>").unwrap();
    let file_url = ServoUrl::from_file_path(&path).unwrap();
    let mut file_context = fetch_context(false);
    let file_response = fetch(file_url, &mut file_context);
    assert!(
        !file_response.is_network_error(),
        "a file load should work when TCP is off and file egress is on"
    );
    assert_eq!(body_of(&file_response), b"<html>file-ok</html>");
    assert_eq!(last_egress(), Some("file"));

    set_policy(false, false, false, false);
    let unix_off = ServoUrl::parse(&format!("http::unix//{}/hello", socket.display())).unwrap();
    let mut off_context = fetch_context(false);
    let unix_refused = fetch(unix_off, &mut off_context);
    assert!(unix_refused.is_network_error());
    let file_refused = fetch(ServoUrl::from_file_path(&path).unwrap(), &mut off_context);
    assert!(file_refused.is_network_error());
}
